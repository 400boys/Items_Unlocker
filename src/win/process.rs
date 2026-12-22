//! Process inspection, image path resolution, critical-process safety checks, and termination.

use core::ffi::c_void;
use std::path::PathBuf;

use super::ffi;
use super::handle::OwnedHandle;
use super::{decode_utf16_z, path_to_wide_null, strip_verbatim_prefix};

/// Checks whether a process is marked critical by Windows (`ProcessBreakOnTermination`).
///
/// Terminating a critical Windows process triggers an immediate BSOD
/// (`CRITICAL_PROCESS_DIED`). We NEVER terminate critical processes, PID 0, PID 4, or ourselves.
#[must_use]
pub fn is_critical_process(pid: u32) -> bool {
    if pid == 0 || pid == 4 || pid == unsafe { ffi::GetCurrentProcessId() } {
        return true;
    }

    let raw = unsafe { ffi::OpenProcess(ffi::PROCESS_QUERY_LIMITED_INFORMATION, ffi::FALSE, pid) };
    let Some(handle) = (unsafe { OwnedHandle::from_raw(raw) }) else {
        return false;
    };

    let mut is_critical: u32 = 0;
    let status = unsafe {
        ffi::NtQueryInformationProcess(
            handle.as_raw(),
            ffi::PROCESS_BREAK_ON_TERMINATION,
            (&mut is_critical as *mut u32).cast::<c_void>(),
            core::mem::size_of::<u32>() as u32,
            core::ptr::null_mut(),
        )
    };
    status >= 0 && is_critical != 0
}

/// Resolves the full Win32 executable path of a process via `QueryFullProcessImageNameW`,
/// reusing a caller-supplied scratch UTF-16 buffer to avoid heap churn.
pub fn query_process_image_path_into(pid: u32, scratch: &mut Vec<u16>) -> Option<PathBuf> {
    let raw = unsafe { ffi::OpenProcess(ffi::PROCESS_QUERY_LIMITED_INFORMATION, ffi::FALSE, pid) };
    let handle = unsafe { OwnedHandle::from_raw(raw) }?;

    if scratch.capacity() < 512 {
        scratch.reserve(512 - scratch.capacity());
    }

    // Rust 1.99 `Vec::into_parts` / `Vec::from_parts`: zero-copy buffer handoff to Win32.
    let (ptr, _len, cap) = Vec::into_parts(core::mem::take(scratch));
    let mut size = cap as u32;
    let ok = unsafe { ffi::QueryFullProcessImageNameW(handle.as_raw(), 0, ptr.as_ptr(), &mut size) };
    let returned = if ok != 0 { size as usize } else { 0 };
    // SAFETY: `ptr`, `0`, `cap` are the exact original allocation parts.
    *scratch = unsafe { Vec::from_parts(ptr, returned.min(cap), cap) };

    if ok != 0 && returned > 0 {
        let s = decode_utf16_z(&scratch[..returned]);
        Some(strip_verbatim_prefix(&PathBuf::from(s)))
    } else {
        None
    }
}

/// Extracts the file name component of a process image path, with fallback for system PIDs.
#[must_use]
pub fn process_display_name(pid: u32, image_path: Option<&PathBuf>) -> String {
    match pid {
        0 => return "System Idle Process".to_string(),
        4 => return "System".to_string(),
        _ => {}
    }
    if let Some(p) = image_path
        && let Some(name) = p.file_name()
    {
        return name.to_string_lossy().into_owned();
    }
    if let Some(p) = query_process_image_path_into(pid, &mut Vec::with_capacity(512))
        && let Some(name) = p.file_name()
    {
        return name.to_string_lossy().into_owned();
    }
    format!("<PID {pid}>")
}

/// Result of attempting to terminate a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminateOutcome {
    Terminated,
    AlreadyExited,
    SkippedCritical(u32),
    AccessDenied(u32),
    Failed(u32, u32),
}

/// Safely terminates `pid`, unconditionally refusing to kill critical system processes or self.
pub fn safe_terminate_process(pid: u32) -> TerminateOutcome {
    if is_critical_process(pid) {
        return TerminateOutcome::SkippedCritical(pid);
    }

    let raw = unsafe { ffi::OpenProcess(ffi::PROCESS_TERMINATE, ffi::FALSE, pid) };
    let Some(handle) = (unsafe { OwnedHandle::from_raw(raw) }) else {
        let err = unsafe { ffi::GetLastError() };
        return if err == 5 {
            TerminateOutcome::AccessDenied(pid)
        } else if err == 87 {
            // ERROR_INVALID_PARAMETER -> process already exited
            TerminateOutcome::AlreadyExited
        } else {
            TerminateOutcome::Failed(pid, err)
        };
    };

    if unsafe { ffi::TerminateProcess(handle.as_raw(), 1) } != 0 {
        TerminateOutcome::Terminated
    } else {
        let err = unsafe { ffi::GetLastError() };
        if err == 5 {
            TerminateOutcome::AccessDenied(pid)
        } else {
            TerminateOutcome::Failed(pid, err)
        }
    }
}

/// Cached `A:..Z:` -> `\Device\HarddiskVolumeX` table to avoid repeated `QueryDosDeviceW` calls.
#[derive(Default)]
pub struct DriveNtCache {
    entries: [Option<String>; 26],
}

impl DriveNtCache {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: core::array::from_fn(|_| None),
        }
    }

    pub fn dos_to_nt(&mut self, path: &str, out: &mut String) -> Option<()> {
        let bytes = path.as_bytes();
        if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
            let idx = (bytes[0].to_ascii_uppercase() - b'A') as usize;
            if self.entries[idx].is_none() {
                let drive = [bytes[0].to_ascii_uppercase() as u16, b':' as u16, 0u16];
                let mut target = [0u16; 260];
                let len = unsafe {
                    ffi::QueryDosDeviceW(drive.as_ptr(), target.as_mut_ptr(), target.len() as u32)
                };
                if len > 0 {
                    self.entries[idx] = Some(decode_utf16_z(&target[..len as usize]));
                } else {
                    return None;
                }
            }
            if let Some(ref dev) = self.entries[idx] {
                out.clear();
                out.push_str(dev);
                out.push_str(&path[2..]);
                return Some(());
            }
        }
        None
    }
}

/// Reads a process's Current Working Directory (`PEB->ProcessParameters->CurrentDirectory.DosPath`)
/// and converts it to its NT device path (`\Device\HarddiskVolumeX\...`).
#[must_use]
pub fn query_process_cwd_nt(pid: u32, drives: &mut DriveNtCache) -> Option<String> {
    if pid == 0 || pid == 4 {
        return None;
    }
    let raw = unsafe {
        ffi::OpenProcess(
            ffi::PROCESS_QUERY_INFORMATION | ffi::PROCESS_VM_READ,
            ffi::FALSE,
            pid,
        )
    };
    let handle = unsafe { OwnedHandle::from_raw(raw) }?;

    let mut pbi: ffi::ProcessBasicInformation = unsafe { core::mem::zeroed() };
    let status = unsafe {
        ffi::NtQueryInformationProcess(
            handle.as_raw(),
            ffi::PROCESS_BASIC_INFORMATION,
            (&mut pbi as *mut ffi::ProcessBasicInformation).cast::<c_void>(),
            core::mem::size_of::<ffi::ProcessBasicInformation>() as u32,
            core::ptr::null_mut(),
        )
    };
    if status < 0 || pbi.peb_base_address.is_null() {
        return None;
    }

    // x64 PEB: `ProcessParameters` pointer sits at offset 0x20
    let mut proc_params: usize = 0;
    let ok = unsafe {
        ffi::ReadProcessMemory(
            handle.as_raw(),
            pbi.peb_base_address.cast::<u8>().add(0x20).cast::<c_void>(),
            (&mut proc_params as *mut usize).cast::<c_void>(),
            core::mem::size_of::<usize>(),
            core::ptr::null_mut(),
        )
    };
    if ok == 0 || proc_params == 0 {
        return None;
    }

    // x64 RTL_USER_PROCESS_PARAMETERS: `CurrentDirectory.DosPath` (`UNICODE_STRING`) sits at offset 0x38
    let mut ustr: ffi::UnicodeString = unsafe { core::mem::zeroed() };
    let ok = unsafe {
        ffi::ReadProcessMemory(
            handle.as_raw(),
            (proc_params + 0x38) as *const c_void,
            (&mut ustr as *mut ffi::UnicodeString).cast::<c_void>(),
            core::mem::size_of::<ffi::UnicodeString>(),
            core::ptr::null_mut(),
        )
    };
    if ok == 0 || ustr.length < 4 || ustr.buffer.is_null() {
        return None;
    }

    let char_count = ((ustr.length / 2) as usize).min(1024);
    let mut wide = vec![0u16; char_count];
    let ok = unsafe {
        ffi::ReadProcessMemory(
            handle.as_raw(),
            ustr.buffer.cast::<c_void>(),
            wide.as_mut_ptr().cast::<c_void>(),
            char_count * 2,
            core::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }

    let dos = decode_utf16_z(&wide);
    let mut nt = String::with_capacity(dos.len() + 32);
    if drives.dos_to_nt(&dos, &mut nt).is_some() {
        Some(nt)
    } else {
        Some(dos)
    }
}

/// Enumerates loaded DLL/module paths in `pid` that fall under any of `nt_prefixes`.
pub fn scan_process_modules_matching(
    pid: u32,
    nt_prefixes: &[String],
    drives: &mut DriveNtCache,
    out: &mut Vec<(PathBuf, String)>,
) {
    if nt_prefixes.is_empty() || pid == 0 || pid == 4 {
        return;
    }
    let snap = unsafe { ffi::CreateToolhelp32Snapshot(ffi::TH32CS_SNAPMODULE | ffi::TH32CS_SNAPMODULE32, pid) };
    let Some(snap_handle) = (unsafe { OwnedHandle::from_raw(snap) }) else {
        return;
    };

    let mut entry: ffi::ModuleEntry32W = unsafe { core::mem::zeroed() };
    entry.dw_size = core::mem::size_of::<ffi::ModuleEntry32W>() as u32;

    if unsafe { ffi::Module32FirstW(snap_handle.as_raw(), &mut entry) } == 0 {
        return;
    }

    let mut scratch_nt = String::with_capacity(260);
    loop {
        let mod_len = entry.sz_module.iter().position(|&c| c == 0).unwrap_or(entry.sz_module.len());
        let path_len = entry.sz_exe_path.iter().position(|&c| c == 0).unwrap_or(entry.sz_exe_path.len());
        let mod_path_str = decode_utf16_z(&entry.sz_exe_path[..path_len]);
        let mod_name = decode_utf16_z(&entry.sz_module[..mod_len]);

        if drives.dos_to_nt(&mod_path_str, &mut scratch_nt).is_some()
            && nt_prefixes.iter().any(|p| nt_eq_or_child(&scratch_nt, p))
        {
            out.push((PathBuf::from(&mod_path_str), mod_name));
        }

        if unsafe { ffi::Module32NextW(snap_handle.as_raw(), &mut entry) } == 0 {
            break;
        }
    }
}

/// Returns `true` if `candidate` equals `prefix` or lies strictly beneath `prefix\`
/// (case-insensitive on Windows).
#[inline]
#[must_use]
pub fn nt_eq_or_child(candidate: &str, prefix: &str) -> bool {
    let c_len = candidate.len();
    let p_len = prefix.len();
    if c_len < p_len {
        return false;
    }
    // Fast case-insensitive UTF-16 comparison on Windows paths
    if !candidate.is_char_boundary(p_len) {
        return false;
    }
    if !candidate[..p_len].eq_ignore_ascii_case(prefix) {
        // Fallback for non-ASCII Unicode case folding
        let c_u16: Vec<u16> = candidate.encode_utf16().collect();
        let p_u16: Vec<u16> = prefix.encode_utf16().collect();
        if c_u16.len() < p_u16.len() {
            return false;
        }
        if !compare_utf16_ci(&c_u16[..p_u16.len()], &p_u16) {
            return false;
        }
        return c_u16.len() == p_u16.len() || c_u16[p_u16.len()] == b'\\' as u16;
    }
    c_len == p_len || candidate.as_bytes()[p_len] == b'\\'
}

#[inline]
fn compare_utf16_ci(a: &[u16], b: &[u16]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b.iter()).all(|(&x, &y)| {
        let lx = if (b'A' as u16..=b'Z' as u16).contains(&x) { x + 32 } else { x };
        let ly = if (b'A' as u16..=b'Z' as u16).contains(&y) { y + 32 } else { y };
        lx == ly
    })
}

/// Ensures a DOS path is well-formed before passing to `path_to_wide_null`.
#[inline]
pub fn wide_from_str(s: &str) -> Vec<u16> {
    path_to_wide_null(&PathBuf::from(s))
}
