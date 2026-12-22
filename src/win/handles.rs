//! Ultra-fast, deadlock-free Windows lock detection engine.
//!
//! Combines three complementary, 100% user-mode mechanisms:
//! 1. **Windows Restart Manager (`rstrtmgr.dll`)** — fast official lock detection for files,
//!    services, Explorer, and COM/WM consumers.
//! 2. **NT Extended Handle Table (`NtQuerySystemInformation(SystemExtendedHandleInformation)`)** —
//!    pre-filtered in L1 cache by `ObjectTypeIndex` (discovered dynamically from a local File handle),
//!    grouped by PID (one `OpenProcess` per candidate PID), screened against synchronous pipe-hang
//!    access masks and `GetFileType != FILE_TYPE_DISK`, then resolved via `NtQueryObject` into a
//!    single reusable UTF-16 buffer (zero per-handle heap churn via Rust 1.99 `Vec::into_parts`).
//! 3. **Loaded Module / DLL Scanner (`CreateToolhelp32Snapshot`)** — detects DLLs loaded from
//!    target directories that Restart Manager or file handles alone might miss.

use core::ffi::c_void;
use core::mem::DropGuard;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::ffi;
use super::handle::{OwnedHandle, RmSession};
use super::process::{
    DriveNtCache, nt_eq_or_child, process_display_name, query_process_cwd_nt,
    query_process_image_path_into, scan_process_modules_matching,
};
use super::{decode_utf16_z, fast_u32_string, format_hex_u32, normalize_win_path, to_wide_null};

/// Kind of lock held by a process on a target item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LockKind {
    RestartManager,
    FileHandle,
    LoadedModule,
    ProcessImage,
    WorkingDirectory,
}

impl LockKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RestartManager => "RestartManager",
            Self::FileHandle => "File Handle",
            Self::LoadedModule => "Loaded DLL",
            Self::ProcessImage => "Running EXE",
            Self::WorkingDirectory => "Working Dir (CWD)",
        }
    }
}

/// A single locking process entry aggregated for a specific target file or directory.
#[derive(Debug, Clone)]
pub struct LockInfo {
    pub pid: u32,
    pub process_name: String,
    pub image_path: Option<PathBuf>,
    pub kinds: Vec<LockKind>,
    pub handle_count: usize,
    pub access_mask: u32,
    pub matched_object: String,
    pub detail: String,
}

/// Aggregated lock report for one target file or folder.
#[derive(Debug, Clone)]
pub struct TargetLockReport {
    pub target_path: PathBuf,
    pub is_dir: bool,
    pub exists: bool,
    pub locks: Vec<LockInfo>,
    /// Number of active processes that returned `ERROR_ACCESS_DENIED` (typically higher-elevation
    /// processes when `Items_Unlocker` is run without Administrator privileges).
    pub access_denied_processes: usize,
}

impl TargetLockReport {
    #[must_use]
    pub const fn is_locked(&self) -> bool {
        !self.locks.is_empty()
    }
}

/// Prepared target metadata for fast in-memory NT device-path matching.
#[derive(Debug, Clone)]
pub struct PreparedTarget {
    pub original: PathBuf,
    pub dos_norm: String,
    pub nt_path: String,
    pub is_dir: bool,
    pub exists: bool,
}

/// Converts a DOS/Win32 path (`C:\foo\bar`) into its native NT device path
/// (`\Device\HarddiskVolume3\foo\bar`).
#[must_use]
pub fn dos_path_to_nt_path(path: &Path) -> String {
    let norm = normalize_win_path(path);
    let bytes = norm.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        let drive = [
            bytes[0].to_ascii_uppercase() as u16,
            b':' as u16,
            0u16,
        ];
        let mut target = [0u16; 512];
        let len = unsafe { ffi::QueryDosDeviceW(drive.as_ptr(), target.as_mut_ptr(), target.len() as u32) };
        if len > 0 {
            let device = decode_utf16_z(&target[..len as usize]);
            let rest = &norm[2..];
            let mut nt = String::with_capacity(device.len() + rest.len());
            nt.push_str(&device);
            nt.push_str(rest);
            return nt;
        }
    }
    norm
}

/// Resolves and prepares a list of user-supplied paths into normalized NT targets.
#[must_use]
pub fn prepare_targets(paths: &[PathBuf]) -> Vec<PreparedTarget> {
    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        let meta = std::fs::metadata(p).ok();
        let exists = meta.is_some();
        let is_dir = meta.as_ref().is_some_and(std::fs::Metadata::is_dir);

        // Prefer canonicalized path when it exists so symlinks/junctions resolve cleanly.
        let resolved = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        let dos_norm = normalize_win_path(&resolved);
        let nt_path = dos_path_to_nt_path(&resolved);

        out.push(PreparedTarget {
            original: p.clone(),
            dos_norm,
            nt_path,
            is_dir,
            exists,
        });
    }
    out
}

/// Performs a complete, non-blocking lock scan across all specified paths.
#[must_use]
pub fn scan_locks(paths: &[PathBuf]) -> Vec<TargetLockReport> {
    let targets = prepare_targets(paths);
    if targets.is_empty() {
        return Vec::new();
    }

    // Map: target_index -> (pid -> LockAccumulator)
    let mut per_target: Vec<BTreeMap<u32, LockAccumulator>> =
        (0..targets.len()).map(|_| BTreeMap::new()).collect();

    // 1) Restart Manager pass (file targets)
    scan_via_restart_manager(&targets, &mut per_target);

    // 2) NT System Extended Handle pass (files AND directories + children!)
    let (active_pids, access_denied_total) = scan_via_nt_handles(&targets, &mut per_target);

    // 3) Loaded DLL / Module pass + Process Image & Current Working Directory (CWD) pass
    let mut drives = DriveNtCache::new();
    scan_via_loaded_modules(&targets, &active_pids, &mut drives, &mut per_target);
    scan_via_image_and_cwd(&targets, &active_pids, &mut drives, &mut per_target);

    // 4) Resolve process names & full executable image paths once per unique PID.
    let mut unique_pids: Vec<u32> = Vec::new();
    for map in &per_target {
        for &pid in map.keys() {
            unique_pids.push(pid);
        }
    }
    unique_pids.sort_unstable();
    unique_pids.dedup();

    let mut proc_meta: BTreeMap<u32, (String, Option<PathBuf>)> = BTreeMap::new();
    let mut path_scratch: Vec<u16> = Vec::with_capacity(512);
    for pid in unique_pids {
        let img = query_process_image_path_into(pid, &mut path_scratch);
        let name = process_display_name(pid, img.as_ref());
        proc_meta.insert(pid, (name, img));
    }

    // 5) Build final reports preserving caller target order.
    let mut reports = Vec::with_capacity(targets.len());
    for (target, acc_map) in targets.into_iter().zip(per_target) {
        let mut locks = Vec::with_capacity(acc_map.len());
        for (pid, acc) in acc_map {
            let (process_name, image_path) = proc_meta
                .get(&pid)
                .cloned()
                .unwrap_or_else(|| (fast_u32_string(pid), None));

            let mut detail_parts = Vec::with_capacity(4);
            if acc.handle_count > 0 {
                let mut s = String::with_capacity(32);
                s.push_str("Handles: ");
                s.push_str(&super::fast_usize_string(acc.handle_count));
                if acc.access_mask != 0 {
                    s.push_str(" (");
                    s.push_str(&format_hex_u32(acc.access_mask));
                    s.push(')');
                }
                detail_parts.push(s);
            }
            if acc.from_rm {
                if !acc.rm_app_name.is_empty() {
                    let mut s = String::with_capacity(12 + acc.rm_app_name.len());
                    s.push_str("RM App: ");
                    s.push_str(&acc.rm_app_name);
                    detail_parts.push(s);
                } else {
                    detail_parts.push(String::from("Restart Manager"));
                }
                if !acc.rm_service.is_empty() {
                    let mut s = String::with_capacity(10 + acc.rm_service.len());
                    s.push_str("Service: ");
                    s.push_str(&acc.rm_service);
                    detail_parts.push(s);
                }
            }
            if !acc.modules.is_empty() {
                let mut s = String::with_capacity(24);
                s.push_str("DLL: ");
                for (i, m) in acc.modules.iter().take(3).enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(m);
                }
                if acc.modules.len() > 3 {
                    s.push_str(" (+");
                    s.push_str(&super::fast_usize_string(acc.modules.len() - 3));
                    s.push(')');
                }
                detail_parts.push(s);
            }
            if acc.from_cwd {
                detail_parts.push(String::from("CWD"));
            }
            if acc.from_image {
                detail_parts.push(String::from("EXE"));
            }

            locks.push(LockInfo {
                pid,
                process_name,
                image_path,
                kinds: acc.kinds,
                handle_count: acc.handle_count,
                access_mask: acc.access_mask,
                matched_object: acc.matched_object,
                detail: detail_parts.join(" | "),
            });
        }
        locks.sort_by_key(|l| l.pid);
        reports.push(TargetLockReport {
            target_path: target.original,
            is_dir: target.is_dir,
            exists: target.exists,
            locks,
            access_denied_processes: access_denied_total,
        });
    }

    reports
}

#[derive(Default)]
struct LockAccumulator {
    kinds: Vec<LockKind>,
    handle_count: usize,
    access_mask: u32,
    from_rm: bool,
    from_cwd: bool,
    from_image: bool,
    rm_app_name: String,
    rm_service: String,
    modules: Vec<String>,
    matched_object: String,
}

impl LockAccumulator {
    fn add_kind(&mut self, kind: LockKind) {
        if !self.kinds.contains(&kind) {
            self.kinds.push(kind);
        }
    }
}

fn scan_via_restart_manager(
    targets: &[PreparedTarget],
    per_target: &mut [BTreeMap<u32, LockAccumulator>],
) {
    let file_targets: Vec<(usize, &PreparedTarget)> = targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.exists && !t.is_dir)
        .collect();
    if file_targets.is_empty() {
        return;
    }

    let Some(api) = ffi::rstrtmgr() else {
        return;
    };
    let Ok(session) = RmSession::start() else {
        return;
    };

    let wide_paths: Vec<Vec<u16>> = file_targets
        .iter()
        .map(|(_, t)| to_wide_null(&t.dos_norm))
        .collect();
    let ptrs: Vec<*const u16> = wide_paths.iter().map(|w| w.as_ptr()).collect();

    let rc = unsafe {
        (api.register_resources)(
            session.raw(),
            ptrs.len() as u32,
            ptrs.as_ptr(),
            0,
            core::ptr::null(),
            0,
            core::ptr::null(),
        )
    };
    if rc != ffi::ERROR_SUCCESS {
        return;
    }

    let mut needed: u32 = 0;
    let mut count: u32 = 0;
    let mut reboot_reason: u32 = 0;
    let rc = unsafe {
        (api.get_list)(
            session.raw(),
            &mut needed,
            &mut count,
            core::ptr::null_mut(),
            &mut reboot_reason,
        )
    };
    if rc != ffi::ERROR_MORE_DATA || needed == 0 {
        return;
    }

    let mut infos: Vec<ffi::RmProcessInfo> = vec![unsafe { core::mem::zeroed() }; needed as usize];
    count = needed;
    let rc = unsafe {
        (api.get_list)(
            session.raw(),
            &mut needed,
            &mut count,
            infos.as_mut_ptr(),
            &mut reboot_reason,
        )
    };
    if rc != ffi::ERROR_SUCCESS {
        return;
    }

    for info in &infos[..count as usize] {
        let pid = info.process.dw_process_id;
        if pid == 0 {
            continue;
        }
        let app_name = decode_utf16_z(&info.str_app_name);
        let svc_name = decode_utf16_z(&info.str_service_short_name);
        // Restart Manager returns all processes affecting ANY registered file in the batch.
        // Attribute to the registered file targets (if only 1 file, exact; if multiple, mark each
        // and NT handle scan + module scan will refine exact attribution).
        for (idx, target) in &file_targets {
            let entry = per_target[*idx].entry(pid).or_default();
            entry.from_rm = true;
            entry.add_kind(LockKind::RestartManager);
            if entry.rm_app_name.is_empty() && !app_name.is_empty() {
                entry.rm_app_name.clone_from(&app_name);
            }
            if entry.rm_service.is_empty() && !svc_name.is_empty() {
                entry.rm_service.clone_from(&svc_name);
            }
            if entry.matched_object.is_empty() {
                entry.matched_object.clone_from(&target.dos_norm);
            }
        }
    }
}

/// 16-byte aligned native heap buffer backed by `HeapAlloc`/`HeapReAlloc`/`HeapFree`.
pub(crate) struct NativeHeapBuf {
    ptr: *mut u8,
    len: usize,
}

impl NativeHeapBuf {
    fn alloc(len: usize) -> Option<Self> {
        let heap = unsafe { ffi::GetProcessHeap() };
        let ptr = unsafe { ffi::HeapAlloc(heap, 0, len) }.cast::<u8>();
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr, len })
        }
    }

    fn realloc(&mut self, new_len: usize) -> bool {
        let heap = unsafe { ffi::GetProcessHeap() };
        let new_ptr = unsafe { ffi::HeapReAlloc(heap, 0, self.ptr.cast::<c_void>(), new_len) }.cast::<u8>();
        if new_ptr.is_null() {
            false
        } else {
            self.ptr = new_ptr;
            self.len = new_len;
            true
        }
    }

    pub(crate) fn as_ptr(&self) -> *mut c_void {
        self.ptr.cast::<c_void>()
    }
}

impl Drop for NativeHeapBuf {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            let heap = unsafe { ffi::GetProcessHeap() };
            unsafe {
                let _ = ffi::HeapFree(heap, 0, self.ptr.cast::<c_void>());
            }
        }
    }
}

/// Public crate-internal accessors for the unlocking engine.
pub(crate) fn query_system_handles_for_unlock() -> Option<(NativeHeapBuf, u16)> {
    query_system_handles_with_file_type()
}

pub(crate) fn query_handle_nt_name_public(
    dup_handle: ffi::HANDLE,
    scratch_u16: &mut Vec<u16>,
    out_name: &mut String,
) -> bool {
    query_handle_nt_name(dup_handle, scratch_u16, out_name)
}

/// Takes a single consistent snapshot of `SystemExtendedHandleInformation` (class 64)
/// together with the exact `ObjectTypeIndex` for disk `"File"` handles on this Windows build.
///
/// Crucially, the probe `File` handle is opened *before* `NtQuerySystemInformation` and held
/// open until after the snapshot completes, eliminating any LIFO handle-value reuse collision.
fn query_system_handles_with_file_type() -> Option<(NativeHeapBuf, u16)> {
    let self_pid = unsafe { ffi::GetCurrentProcessId() } as usize;
    let exe = super::ffi::current_exe_path();
    let exe_w = to_wide_null(&super::normalize_win_path(&exe));
    let raw = unsafe {
        ffi::CreateFileW(
            exe_w.as_ptr(),
            0x0080, // FILE_READ_ATTRIBUTES
            0x0007, // FILE_SHARE_READ | WRITE | DELETE
            core::ptr::null(),
            ffi::OPEN_EXISTING,
            0,
            core::ptr::null_mut(),
        )
    };
    let probe = unsafe { OwnedHandle::from_raw(raw) }?;
    let probe_val = probe.as_raw() as usize;

    let mut len: usize = 4 * 1024 * 1024; // 4 MiB initial buffer (fits on 1st try on most hosts)
    let mut buf = NativeHeapBuf::alloc(len)?;

    for _ in 0..12 {
        let mut ret_len: u32 = 0;
        let status = unsafe {
            ffi::NtQuerySystemInformation(
                ffi::SYSTEM_EXTENDED_HANDLE_INFORMATION,
                buf.as_ptr(),
                len as u32,
                &mut ret_len,
            )
        };
        if status == ffi::STATUS_SUCCESS {
            let header = buf.as_ptr().cast::<ffi::SystemHandleInformationExHeader>();
            let count = unsafe { (*header).number_of_handles };
            if count == 0 {
                return None;
            }
            let entries_ptr = unsafe {
                buf.as_ptr()
                    .cast::<u8>()
                    .add(core::mem::size_of::<ffi::SystemHandleInformationExHeader>())
            }
            .cast::<ffi::SystemHandleTableEntryInfoEx>();
            let entries = unsafe { core::slice::from_raw_parts(entries_ptr, count) };

            for e in entries {
                if e.unique_process_id == self_pid && e.handle_value == probe_val {
                    return Some((buf, e.object_type_index));
                }
            }
            return None;
        }
        if status != ffi::STATUS_INFO_LENGTH_MISMATCH {
            return None;
        }
        let needed = (ret_len as usize).saturating_add(1024 * 1024);
        len = needed.max(len.saturating_mul(2));
        if !buf.realloc(len) {
            return None;
        }
    }
    drop(probe);
    None
}

/// Pure `SYNCHRONIZE`-only handles cannot carry data locks; pipes are safely filtered afterwards
/// by `GetFileType == FILE_TYPE_DISK` without triggering `NtQueryObject` hangs.
#[inline]
const fn is_unqueryable_sync_mask(access: u32) -> bool {
    access == 0x0010_0000
}

/// Queries `ObjectNameInformation` into a reusable aligned `Vec<u16>` scratch buffer
/// using Rust 1.99's `Vec::into_parts` / `Vec::from_parts` for zero steady-state allocations.
fn query_handle_nt_name(
    dup_handle: ffi::HANDLE,
    scratch_u16: &mut Vec<u16>,
    out_name: &mut String,
) -> bool {
    let mut cap_u16 = scratch_u16.capacity().max(512);
    if scratch_u16.capacity() < cap_u16 {
        scratch_u16.reserve(cap_u16 - scratch_u16.capacity());
    }

    for _ in 0..4 {
        let (ptr, _old_len, cap) = Vec::into_parts(core::mem::take(scratch_u16));
        let byte_cap = cap.saturating_mul(2).min(u32::MAX as usize) as u32;
        let mut ret_len: u32 = 0;

        let status = unsafe {
            ffi::NtQueryObject(
                dup_handle,
                ffi::OBJECT_NAME_INFORMATION,
                ptr.as_ptr().cast::<c_void>(),
                byte_cap,
                &mut ret_len,
            )
        };

        let mut matched = false;
        let mut needs_larger = false;
        if status == ffi::STATUS_SUCCESS || status == ffi::STATUS_BUFFER_OVERFLOW {
            let header = ptr.as_ptr().cast::<ffi::ObjectNameInformation>();
            let name = unsafe { (*header).name };
            let char_count = (name.length as usize) / 2;
            if char_count > 0 && !name.buffer.is_null() && (char_count + 2) <= cap {
                let slice = unsafe { core::slice::from_raw_parts(name.buffer, char_count) };
                *out_name = decode_utf16_z(slice);
                matched = !out_name.is_empty();
            } else if status == ffi::STATUS_BUFFER_OVERFLOW || char_count > 0 {
                needs_larger = true;
            }
        } else if status == ffi::STATUS_BUFFER_TOO_SMALL && (ret_len as usize) > byte_cap as usize {
            needs_larger = true;
        }

        // SAFETY: Restore exact original allocation `(ptr, 0, cap)` so scratch buffer is reused.
        *scratch_u16 = unsafe { Vec::from_parts(ptr, 0, cap) };

        if matched {
            return true;
        }
        if !needs_larger {
            return false;
        }
        let next_cap = ((ret_len as usize) / 2 + 64).max(cap.saturating_mul(2)).min(65536);
        if next_cap <= cap {
            return false;
        }
        cap_u16 = next_cap;
        scratch_u16.reserve(cap_u16.saturating_sub(scratch_u16.capacity()));
    }
    false
}

/// Scans the entire NT handle table for disk-file handles matching any target path.
/// Returns `(active_pids, access_denied_pid_count)`.
fn scan_via_nt_handles(
    targets: &[PreparedTarget],
    per_target: &mut [BTreeMap<u32, LockAccumulator>],
) -> (Vec<u32>, usize) {
    let Some((buf, file_type_idx)) = query_system_handles_with_file_type() else {
        return (Vec::new(), 0);
    };

    let header = buf.as_ptr().cast::<ffi::SystemHandleInformationExHeader>();
    let count = unsafe { (*header).number_of_handles };
    if count == 0 {
        return (Vec::new(), 0);
    }
    let entries_ptr = unsafe { buf.as_ptr().cast::<u8>().add(core::mem::size_of::<ffi::SystemHandleInformationExHeader>()) }
        .cast::<ffi::SystemHandleTableEntryInfoEx>();
    let entries = unsafe { core::slice::from_raw_parts(entries_ptr, count) };

    let self_pid = unsafe { ffi::GetCurrentProcessId() } as usize;
    let self_proc = unsafe { ffi::GetCurrentProcess() };

    // Group candidate File handles by PID so we call `OpenProcess` at most ONCE per process!
    let mut by_pid: BTreeMap<usize, Vec<(usize, u32)>> = BTreeMap::new();
    for e in entries {
        if e.object_type_index != file_type_idx {
            continue;
        }
        if is_unqueryable_sync_mask(e.granted_access) {
            continue;
        }
        if e.granted_access == 0 {
            continue;
        }
        by_pid
            .entry(e.unique_process_id)
            .or_default()
            .push((e.handle_value, e.granted_access));
    }

    let active_pids: Vec<u32> = by_pid
        .keys()
        .filter_map(|&p| u32::try_from(p).ok())
        .collect();

    let mut scratch_u16: Vec<u16> = Vec::with_capacity(1024);
    let mut name_buf = String::with_capacity(512);
    let mut access_denied_count: usize = 0;

    for (pid_usize, handles) in by_pid {
        if pid_usize == self_pid || pid_usize <= 4 {
            continue;
        }
        let Ok(pid) = u32::try_from(pid_usize) else {
            continue;
        };

        let raw_proc = unsafe { ffi::OpenProcess(ffi::PROCESS_DUP_HANDLE, ffi::FALSE, pid) };
        let Some(proc_handle) = (unsafe { OwnedHandle::from_raw(raw_proc) }) else {
            if unsafe { ffi::GetLastError() } == ffi::ERROR_ACCESS_DENIED {
                // Distinguish elevated processes (readable with LIMITED_INFO) from exited/PPL ones
                let probe = unsafe {
                    ffi::OpenProcess(ffi::PROCESS_QUERY_LIMITED_INFORMATION, ffi::FALSE, pid)
                };
                if !probe.is_null() {
                    unsafe {
                        let _ = ffi::CloseHandle(probe);
                    }
                    access_denied_count += 1;
                }
            }
            continue;
        };

        let _scope_guard = DropGuard::new(pid, |_| {});

        for (handle_val, access_mask) in handles {
            let mut dup: ffi::HANDLE = core::ptr::null_mut();
            let dup_ok = unsafe {
                ffi::DuplicateHandle(
                    proc_handle.as_raw(),
                    handle_val as ffi::HANDLE,
                    self_proc,
                    &mut dup,
                    0,
                    ffi::FALSE,
                    ffi::DUPLICATE_SAME_ACCESS,
                )
            };
            if dup_ok == 0 {
                continue;
            }
            let Some(dup_handle) = (unsafe { OwnedHandle::from_raw(dup) }) else {
                continue;
            };

            if unsafe { ffi::GetFileType(dup_handle.as_raw()) } != ffi::FILE_TYPE_DISK {
                continue;
            }

            if !query_handle_nt_name(dup_handle.as_raw(), &mut scratch_u16, &mut name_buf) {
                continue;
            }

            for (idx, target) in targets.iter().enumerate() {
                if nt_eq_or_child(&name_buf, &target.nt_path) {
                    let acc = per_target[idx].entry(pid).or_default();
                    acc.handle_count += 1;
                    acc.access_mask |= access_mask;
                    acc.add_kind(LockKind::FileHandle);
                    if acc.matched_object.is_empty() {
                        acc.matched_object.clone_from(&name_buf);
                    }
                }
            }
        }
    }

    (active_pids, access_denied_count)
}

/// Scans processes that have loaded DLLs inside any target directory (or matching a target DLL file).
fn scan_via_loaded_modules(
    targets: &[PreparedTarget],
    active_pids: &[u32],
    drives: &mut DriveNtCache,
    per_target: &mut [BTreeMap<u32, LockAccumulator>],
) {
    let relevant_targets: Vec<(usize, &PreparedTarget)> = targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.is_dir || t.dos_norm.to_ascii_lowercase().ends_with(".dll"))
        .collect();
    if relevant_targets.is_empty() {
        return;
    }

    let nt_prefixes: Vec<String> = relevant_targets
        .iter()
        .map(|(_, t)| t.nt_path.clone())
        .collect();

    let self_pid = unsafe { ffi::GetCurrentProcessId() };
    let mut matched_mods: Vec<(PathBuf, String)> = Vec::new();
    let mut nt_mod = String::with_capacity(260);

    for &pid in active_pids {
        if pid == 0 || pid == 4 || pid == self_pid {
            continue;
        }
        matched_mods.clear();
        scan_process_modules_matching(pid, &nt_prefixes, drives, &mut matched_mods);
        if matched_mods.is_empty() {
            continue;
        }

        for (mod_path, mod_name) in &matched_mods {
            let Some(mod_str) = mod_path.to_str() else {
                continue;
            };
            if drives.dos_to_nt(mod_str, &mut nt_mod).is_none() {
                continue;
            }
            for (idx, target) in &relevant_targets {
                if nt_eq_or_child(&nt_mod, &target.nt_path) {
                    let acc = per_target[*idx].entry(pid).or_default();
                    acc.add_kind(LockKind::LoadedModule);
                    if !acc.modules.iter().any(|m| m.eq_ignore_ascii_case(mod_name)) {
                        acc.modules.push(mod_name.clone());
                    }
                    if acc.matched_object.is_empty() {
                        acc.matched_object.clone_from(&nt_mod);
                    }
                }
            }
        }
    }
}

/// Scans processes whose executable image or Current Working Directory (`PEB->CurrentDirectory`)
/// resides inside a target directory (catches shells, terminals, runtimes, and EXEs).
fn scan_via_image_and_cwd(
    targets: &[PreparedTarget],
    active_pids: &[u32],
    drives: &mut DriveNtCache,
    per_target: &mut [BTreeMap<u32, LockAccumulator>],
) {
    let dir_indices: Vec<usize> = targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.is_dir)
        .map(|(i, _)| i)
        .collect();
    if dir_indices.is_empty() {
        return;
    }

    let self_pid = unsafe { ffi::GetCurrentProcessId() };
    let mut path_scratch: Vec<u16> = Vec::with_capacity(512);
    let mut nt_buf = String::with_capacity(260);

    for &pid in active_pids {
        if pid == 0 || pid == 4 || pid == self_pid {
            continue;
        }
        if let Some(img_path) = query_process_image_path_into(pid, &mut path_scratch)
            && let Some(img_str) = img_path.to_str()
            && drives.dos_to_nt(img_str, &mut nt_buf).is_some()
        {
            for &idx in &dir_indices {
                if nt_eq_or_child(&nt_buf, &targets[idx].nt_path) {
                    let acc = per_target[idx].entry(pid).or_default();
                    acc.from_image = true;
                    acc.add_kind(LockKind::ProcessImage);
                    if acc.matched_object.is_empty() {
                        acc.matched_object.clone_from(&nt_buf);
                    }
                }
            }
        }

        if let Some(cwd_nt) = query_process_cwd_nt(pid, drives) {
            for &idx in &dir_indices {
                if nt_eq_or_child(&cwd_nt, &targets[idx].nt_path) {
                    let acc = per_target[idx].entry(pid).or_default();
                    acc.from_cwd = true;
                    acc.add_kind(LockKind::WorkingDirectory);
                    if acc.matched_object.is_empty() {
                        acc.matched_object.clone_from(&cwd_nt);
                    }
                }
            }
        }
    }
}

impl PreparedTarget {
    #[must_use]
    pub fn display_path(&self) -> &Path {
        &self.original
    }
}
