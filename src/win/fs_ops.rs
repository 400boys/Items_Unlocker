//! High-reliability Windows file and folder operations paired with unlocking.
//!
//! Includes safety guards (blocking drive roots & protected Windows system paths),
//! attribute stripping (`READONLY | HIDDEN | SYSTEM`), long-path (`\\?\`) support,
//! cross-volume move fallback, timestamp preservation via Rust 1.99's `std::fs::set_times`,
//! and optional reboot-scheduled deletion via `MoveFileExW(..., MOVEFILE_DELAY_UNTIL_REBOOT)`.

use std::fs::{self, FileTimes, Metadata};
use std::os::windows::fs::FileTimesExt;
use std::path::{Path, PathBuf};

use super::ffi;
use super::unlocker::{UnlockMode, unlock_paths};
use super::{normalize_win_path, path_to_wide_null, to_extended_path};

/// Post-unlock action to execute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    UnlockOnly,
    Delete {
        schedule_reboot_if_locked: bool,
    },
    Rename {
        new_name: String,
    },
    Move {
        dest_dir: PathBuf,
    },
    Copy {
        dest_dir: PathBuf,
    },
}

/// Validation error returned when a target or destination violates Windows safety rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    LocalDriveRoot(PathBuf),
    ProtectedSystemPath(PathBuf),
    InvalidFileName(String),
    DestinationInsideSource { source: PathBuf, dest: PathBuf },
    PathNotFound(PathBuf),
}

impl core::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::LocalDriveRoot(p) => write!(f, "Cannot operate on local drive root: {}", p.display()),
            Self::ProtectedSystemPath(p) => write!(f, "Protected system path rejected: {}", p.display()),
            Self::InvalidFileName(name) => write!(f, "Invalid Windows filename: '{name}'"),
            Self::DestinationInsideSource { source, dest } => write!(
                f,
                "Destination '{}' cannot be inside source directory '{}'",
                dest.display(),
                source.display()
            ),
            Self::PathNotFound(p) => write!(f, "Path does not exist: {}", p.display()),
        }
    }
}

/// Per-item execution result.
#[derive(Debug, Clone)]
pub struct OpItemResult {
    pub source: PathBuf,
    pub destination: Option<PathBuf>,
    pub unlocked: bool,
    pub handles_closed: usize,
    pub processes_terminated: Vec<u32>,
    pub action_succeeded: bool,
    pub reboot_scheduled: bool,
    pub message: String,
}

/// Checks whether `path` is a local drive root (`C:\`, `D:\`, etc.).
#[must_use]
pub fn is_drive_root(path: &Path) -> bool {
    let norm = normalize_win_path(path);
    let b = norm.as_bytes();
    b.len() == 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

/// Checks whether `path` points to a protected Windows OS directory or critical boot file.
#[must_use]
pub fn is_protected_system_path(path: &Path) -> bool {
    let norm = normalize_win_path(path).to_ascii_lowercase();

    // Block boot-critical files at drive root
    if let Some(rest) = norm.strip_prefix("c:\\") {
        if matches!(
            rest,
            "boot" | "pagefile.sys" | "hiberfil.sys" | "swapfile.sys" | "bootmgr" | "ntldr" | "documents and settings"
        ) {
            return true;
        }
    } else if norm.ends_with(":\\pagefile.sys")
        || norm.ends_with(":\\hiberfil.sys")
        || norm.ends_with(":\\swapfile.sys")
        || norm.ends_with(":\\boot")
    {
        return true;
    }

    // Block Windows directory & System32 / SysWOW64
    if let Some(win_dir) = get_windows_dir() {
        let win_low = normalize_win_path(&win_dir).to_ascii_lowercase();
        if norm == win_low || norm.starts_with(&format!("{win_low}\\")) {
            return true;
        }
    }

    // Block exact Program Files / Common Files / AppData roots (allowing individual sub-items
    // unless they are the root itself or WindowsApps)
    for env_key in ["ProgramFiles", "ProgramFiles(x86)", "ProgramData", "APPDATA", "LOCALAPPDATA"] {
        if let Ok(val) = std::env::var(env_key) {
            let low = normalize_win_path(Path::new(&val)).to_ascii_lowercase();
            if !low.is_empty() && norm == low {
                return true;
            }
        }
    }

    norm.ends_with("\\windowsapps") || norm.contains("\\system volume information")
}

fn get_windows_dir() -> Option<PathBuf> {
    let mut buf = [0u16; 260];
    let len = unsafe { ffi::GetWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) };
    if len > 0 && (len as usize) < buf.len() {
        Some(PathBuf::from(super::decode_utf16_z(&buf[..len as usize])))
    } else {
        std::env::var("WINDIR").ok().map(PathBuf::from)
    }
}

/// Validates a single Windows filename (for Rename) against NTFS/Win32 rules.
pub fn validate_windows_filename(name: &str) -> Result<(), ValidationError> {
    if name.is_empty() || name == "." || name == ".." {
        return Err(ValidationError::InvalidFileName(name.to_string()));
    }
    if name.encode_utf16().count() > 255 {
        return Err(ValidationError::InvalidFileName(name.to_string()));
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err(ValidationError::InvalidFileName(name.to_string()));
    }
    if name.chars().any(|c| c < ' ' || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return Err(ValidationError::InvalidFileName(name.to_string()));
    }

    // Check DOS reserved device names (case-insensitive, even with extension e.g. CON.txt)
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    ) {
        return Err(ValidationError::InvalidFileName(name.to_string()));
    }

    Ok(())
}

/// Validates that `dest_dir` is not identical to or a subdirectory of `source_dir`.
pub fn validate_not_subdir(source: &Path, dest_dir: &Path) -> Result<(), ValidationError> {
    let src_low = normalize_win_path(source).to_ascii_lowercase();
    let dst_low = normalize_win_path(dest_dir).to_ascii_lowercase();
    if dst_low == src_low || dst_low.starts_with(&format!("{src_low}\\")) {
        return Err(ValidationError::DestinationInsideSource {
            source: source.to_path_buf(),
            dest: dest_dir.to_path_buf(),
        });
    }
    Ok(())
}

/// Clears `READONLY`, `HIDDEN`, and `SYSTEM` attributes on a path so delete/rename/move succeeds.
pub fn clear_blocking_attributes(path: &Path) {
    let ext = to_extended_path(path);
    let wide = path_to_wide_null(&ext);
    let attrs = unsafe { ffi::GetFileAttributesW(wide.as_ptr()) };
    if attrs == ffi::INVALID_FILE_ATTRIBUTES {
        return;
    }
    let mask = ffi::FILE_ATTRIBUTE_READONLY | ffi::FILE_ATTRIBUTE_HIDDEN | ffi::FILE_ATTRIBUTE_SYSTEM;
    if (attrs & mask) != 0 {
        let cleaned = (attrs & !mask) | ffi::FILE_ATTRIBUTE_NORMAL;
        unsafe {
            let _ = ffi::SetFileAttributesW(wide.as_ptr(), cleaned);
        }
    }
}

/// Recursively clears blocking attributes on a directory tree (non-following symlinks).
fn clear_attributes_recursive(path: &Path) {
    clear_blocking_attributes(path);
    if let Ok(meta) = fs::symlink_metadata(path)
        && meta.is_dir()
        && !meta.file_type().is_symlink()
        && let Ok(entries) = fs::read_dir(path)
    {
        for entry in entries.flatten() {
            clear_attributes_recursive(&entry.path());
        }
    }
}

/// Recursively copies a file or directory, preserving exact creation/access/write timestamps
/// using Rust 1.99's `std::fs::set_times`.
pub fn copy_recursive(from: &Path, to: &Path) -> std::io::Result<()> {
    let src_ext = to_extended_path(from);
    let dst_ext = to_extended_path(to);
    let meta = fs::symlink_metadata(&src_ext)?;

    if meta.is_dir() && !meta.file_type().is_symlink() {
        fs::create_dir_all(&dst_ext)?;
        for entry in fs::read_dir(&src_ext)? {
            let entry = entry?;
            let child_dst = dst_ext.join(entry.file_name());
            copy_recursive(&entry.path(), &child_dst)?;
        }
        apply_times_from_metadata(&dst_ext, &meta);
        Ok(())
    } else if meta.file_type().is_symlink() {
        // Recreate symlink or copy target cleanly
        let target = fs::read_link(&src_ext)?;
        if let Ok(()) = std::os::windows::fs::symlink_file(&target, &dst_ext) {
            Ok(())
        } else if let Ok(()) = std::os::windows::fs::symlink_dir(&target, &dst_ext) {
            Ok(())
        } else {
            fs::copy(&src_ext, &dst_ext)?;
            apply_times_from_metadata(&dst_ext, &meta);
            Ok(())
        }
    } else {
        if let Some(parent) = dst_ext.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        clear_blocking_attributes(&dst_ext);
        fs::copy(&src_ext, &dst_ext)?;
        apply_times_from_metadata(&dst_ext, &meta);
        Ok(())
    }
}

fn apply_times_from_metadata(dst: &Path, src_meta: &Metadata) {
    let mut times = FileTimes::new();
    let mut any = false;
    if let Ok(m) = src_meta.modified() {
        times = times.set_modified(m);
        any = true;
    }
    if let Ok(a) = src_meta.accessed() {
        times = times.set_accessed(a);
        any = true;
    }
    if let Ok(c) = src_meta.created() {
        times = times.set_created(c);
        any = true;
    }
    if any {
        let _ = fs::set_times(dst, times);
    }
}

/// Removes a file or directory recursively, clearing stubborn Windows attributes first.
pub fn force_remove(path: &Path) -> std::io::Result<()> {
    let ext = to_extended_path(path);
    clear_attributes_recursive(&ext);
    match fs::symlink_metadata(&ext) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => fs::remove_dir_all(&ext),
        Ok(_) => fs::remove_file(&ext),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Schedules a file or empty directory for deletion upon the next Windows reboot
/// via `MoveFileExW(..., MOVEFILE_DELAY_UNTIL_REBOOT)` (requires Administrator).
pub fn schedule_delete_on_reboot(path: &Path) -> bool {
    let wide = path_to_wide_null(path);
    unsafe {
        ffi::MoveFileExW(
            wide.as_ptr(),
            core::ptr::null(),
            ffi::MOVEFILE_DELAY_UNTIL_REBOOT,
        ) != 0
    }
}

/// Executes an unlock + post-action workflow on a batch of paths.
#[must_use]
pub fn execute_action(paths: &[PathBuf], action: &Action, mode: UnlockMode) -> Vec<OpItemResult> {
    let unlock_summary = unlock_paths(paths, mode);
    let mut out = Vec::with_capacity(unlock_summary.items.len());

    for item in unlock_summary.items {
        let src = item.target_path;

        if let Err(val_err) = validate_target_for_action(&src, action) {
            out.push(OpItemResult {
                source: src,
                destination: None,
                unlocked: item.fully_unlocked,
                handles_closed: item.handles_closed,
                processes_terminated: item.processes_terminated,
                action_succeeded: false,
                reboot_scheduled: false,
                message: val_err.to_string(),
            });
            continue;
        }

        match action {
            Action::UnlockOnly => {
                let term_len = item.processes_terminated.len();
                let handles_closed = item.handles_closed;
                let unlocked = item.fully_unlocked;
                let remaining = item.remaining_locks.len();
                let msg = if unlocked {
                    if handles_closed == 0 && term_len == 0 {
                        String::from("Already unlocked")
                    } else {
                        format!("Unlocked ({handles_closed} handle(s) closed, {term_len} process(es) terminated)")
                    }
                } else {
                    format!("{remaining} lock(s) still active")
                };
                out.push(OpItemResult {
                    source: src,
                    destination: None,
                    unlocked,
                    handles_closed,
                    processes_terminated: item.processes_terminated,
                    action_succeeded: unlocked,
                    reboot_scheduled: false,
                    message: msg,
                });
            }

            Action::Delete {
                schedule_reboot_if_locked,
            } => match force_remove(&src) {
                Ok(()) => {
                    notify_shell();
                    out.push(OpItemResult {
                        source: src,
                        destination: None,
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: true,
                        reboot_scheduled: false,
                        message: String::from("Unlocked and deleted"),
                    });
                }
                Err(err) => {
                    let mut reboot_scheduled = false;
                    if *schedule_reboot_if_locked && !item.fully_unlocked {
                        reboot_scheduled = schedule_delete_recursive(&src);
                    }
                    let msg = if reboot_scheduled {
                        format!("Scheduled for deletion on next reboot ({err})")
                    } else {
                        format!("Delete failed: {err}")
                    };
                    out.push(OpItemResult {
                        source: src,
                        destination: None,
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled,
                        message: msg,
                    });
                }
            },

            Action::Rename { new_name } => {
                if let Err(e) = validate_windows_filename(new_name) {
                    out.push(OpItemResult {
                        source: src,
                        destination: None,
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: e.to_string(),
                    });
                    continue;
                }
                let Some(parent) = src.parent() else {
                    out.push(OpItemResult {
                        source: src,
                        destination: None,
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: String::from("Cannot determine parent directory"),
                    });
                    continue;
                };
                let dst = parent.join(new_name);
                clear_blocking_attributes(&src);
                match move_path_smart(&src, &dst) {
                    Ok(()) => {
                        notify_shell();
                        out.push(OpItemResult {
                            source: src,
                            destination: Some(dst),
                            unlocked: item.fully_unlocked,
                            handles_closed: item.handles_closed,
                            processes_terminated: item.processes_terminated,
                            action_succeeded: true,
                            reboot_scheduled: false,
                            message: String::from("Unlocked and renamed"),
                        });
                    }
                    Err(err) => out.push(OpItemResult {
                        source: src,
                        destination: Some(dst),
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: format!("Rename failed: {err}"),
                    }),
                }
            }

            Action::Move { dest_dir } => {
                if let Err(e) = validate_not_subdir(&src, dest_dir) {
                    out.push(OpItemResult {
                        source: src,
                        destination: Some(dest_dir.clone()),
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: e.to_string(),
                    });
                    continue;
                }
                let Some(fname) = src.file_name() else {
                    out.push(OpItemResult {
                        source: src,
                        destination: Some(dest_dir.clone()),
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: String::from("Source has no file name"),
                    });
                    continue;
                };
                let dst = dest_dir.join(fname);
                clear_blocking_attributes(&src);
                match move_path_smart(&src, &dst) {
                    Ok(()) => {
                        notify_shell();
                        out.push(OpItemResult {
                            source: src,
                            destination: Some(dst),
                            unlocked: item.fully_unlocked,
                            handles_closed: item.handles_closed,
                            processes_terminated: item.processes_terminated,
                            action_succeeded: true,
                            reboot_scheduled: false,
                            message: String::from("Unlocked and moved"),
                        });
                    }
                    Err(err) => out.push(OpItemResult {
                        source: src,
                        destination: Some(dst),
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: format!("Move failed: {err}"),
                    }),
                }
            }

            Action::Copy { dest_dir } => {
                let Some(fname) = src.file_name() else {
                    out.push(OpItemResult {
                        source: src,
                        destination: Some(dest_dir.clone()),
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: String::from("Source has no file name"),
                    });
                    continue;
                };
                let dst = dest_dir.join(fname);
                match copy_recursive(&src, &dst) {
                    Ok(()) => {
                        notify_shell();
                        out.push(OpItemResult {
                            source: src,
                            destination: Some(dst),
                            unlocked: item.fully_unlocked,
                            handles_closed: item.handles_closed,
                            processes_terminated: item.processes_terminated,
                            action_succeeded: true,
                            reboot_scheduled: false,
                            message: String::from("Unlocked and copied"),
                        });
                    }
                    Err(err) => out.push(OpItemResult {
                        source: src,
                        destination: Some(dst),
                        unlocked: item.fully_unlocked,
                        handles_closed: item.handles_closed,
                        processes_terminated: item.processes_terminated,
                        action_succeeded: false,
                        reboot_scheduled: false,
                        message: format!("Copy failed: {err}"),
                    }),
                }
            }
        }
    }

    out
}

fn validate_target_for_action(path: &Path, action: &Action) -> Result<(), ValidationError> {
    if is_drive_root(path) {
        return Err(ValidationError::LocalDriveRoot(path.to_path_buf()));
    }
    if is_protected_system_path(path) {
        return Err(ValidationError::ProtectedSystemPath(path.to_path_buf()));
    }
    if !matches!(action, Action::UnlockOnly) && !path.exists() {
        return Err(ValidationError::PathNotFound(path.to_path_buf()));
    }
    Ok(())
}

fn move_path_smart(src: &Path, dst: &Path) -> std::io::Result<()> {
    let src_ext = to_extended_path(src);
    let dst_ext = to_extended_path(dst);

    if dst_ext.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("Destination already exists: {}", dst.display()),
        ));
    }

    // Try atomic same-volume rename first.
    match fs::rename(&src_ext, &dst_ext) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Cross-volume fallback: copy recursively preserving timestamps, then delete source.
            copy_recursive(&src_ext, &dst_ext)?;
            force_remove(&src_ext)?;
            Ok(())
        }
    }
}

fn schedule_delete_recursive(path: &Path) -> bool {
    let mut all_ok = true;
    if let Ok(meta) = fs::symlink_metadata(path)
        && meta.is_dir()
        && !meta.file_type().is_symlink()
        && let Ok(entries) = fs::read_dir(path)
    {
        for entry in entries.flatten() {
            if !schedule_delete_recursive(&entry.path()) {
                all_ok = false;
            }
        }
    }
    if !schedule_delete_on_reboot(path) {
        all_ok = false;
    }
    all_ok
}

fn notify_shell() {
    unsafe {
        ffi::SHChangeNotify(
            ffi::SHCNE_ASSOCCHANGED,
            ffi::SHCNF_IDLIST,
            core::ptr::null(),
            core::ptr::null(),
        );
    }
}
