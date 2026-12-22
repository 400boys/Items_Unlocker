//! Multi-stage Windows unlocking engine (100% user-mode, zero kernel driver needed).
//!
//! Stage 1: Windows Restart Manager graceful release (`RmShutdown`).
//! Stage 2: Surgical remote handle closure (`DuplicateHandle` + `DUPLICATE_CLOSE_SOURCE`) —
//!          releases the exact locking file/directory handles WITHOUT killing the owning process.
//! Stage 3 (Forced Mode only): Safe termination of remaining processes still locking the target
//!          (for example, processes holding loaded DLLs or memory-mapped views), strictly
//!          refusing to terminate critical Windows processes (`ProcessBreakOnTermination`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::ffi;
use super::handle::{OwnedHandle, RmSession};
use super::handles::{
    LockInfo, LockKind, TargetLockReport, dos_path_to_nt_path, prepare_targets, scan_locks,
};
use super::process::{
    TerminateOutcome, is_critical_process, nt_eq_or_child, safe_terminate_process,
};
use super::{normalize_win_path, to_wide_null};

/// Unlock execution mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlockMode {
    /// Non-destructive: releases handles via Restart Manager & `DUPLICATE_CLOSE_SOURCE`
    /// without terminating owning processes.
    Normal,
    /// Forced: performs surgical handle release first, then terminates stubborn non-critical
    /// locking processes if locks remain.
    Forced,
}

/// Outcome of unlocking a single target item.
#[derive(Debug, Clone)]
pub struct UnlockItemResult {
    pub target_path: PathBuf,
    pub fully_unlocked: bool,
    pub handles_closed: usize,
    pub processes_terminated: Vec<u32>,
    pub skipped_critical: Vec<u32>,
    pub access_denied_pids: Vec<u32>,
    pub remaining_locks: Vec<LockInfo>,
    pub notes: Vec<String>,
}

/// Aggregate report for an unlock batch.
#[derive(Debug, Clone)]
pub struct UnlockSummary {
    pub items: Vec<UnlockItemResult>,
}

impl UnlockSummary {
    #[must_use]
    pub fn all_succeeded(&self) -> bool {
        self.items.iter().all(|i| i.fully_unlocked)
    }
}

/// Releases all locks held on `paths`.
///
/// If `mode == UnlockMode::Normal`, only Restart Manager + surgical handle closure are used.
/// If `mode == UnlockMode::Forced`, stubborn processes still holding locks (such as loaded DLLs
/// or re-acquired handles) are terminated safely (never killing critical system processes).
#[must_use]
pub fn unlock_paths(paths: &[PathBuf], mode: UnlockMode) -> UnlockSummary {
    let initial_reports = scan_locks(paths);
    let mut results: Vec<UnlockItemResult> = initial_reports
        .iter()
        .map(|r| UnlockItemResult {
            target_path: r.target_path.clone(),
            fully_unlocked: !r.is_locked(),
            handles_closed: 0,
            processes_terminated: Vec::new(),
            skipped_critical: Vec::new(),
            access_denied_pids: Vec::new(),
            remaining_locks: r.locks.clone(),
            notes: Vec::new(),
        })
        .collect();

    // Collect indices of locked targets.
    let locked_indices: Vec<usize> = initial_reports
        .iter()
        .enumerate()
        .filter(|(_, r)| r.is_locked())
        .map(|(i, _)| i)
        .collect();

    if locked_indices.is_empty() {
        return UnlockSummary { items: results };
    }

    // Stage 1: Windows Restart Manager shutdown for locked file targets.
    rm_shutdown_targets(&initial_reports, &locked_indices, mode, &mut results);

    // Stage 2: Surgical NT handle closure across ALL locked targets (files AND directories).
    let locked_paths_for_handles: Vec<PathBuf> = locked_indices
        .iter()
        .map(|&i| initial_reports[i].target_path.clone())
        .collect();

    let closed_per_target = close_matching_remote_handles(&locked_paths_for_handles);
    for (&idx, &count) in &closed_per_target {
        results[idx].handles_closed += count;
    }

    // Re-scan after non-destructive release.
    let mid_reports = scan_locks(paths);
    for (i, rep) in mid_reports.iter().enumerate() {
        results[i].remaining_locks.clone_from(&rep.locks);
        results[i].fully_unlocked = !rep.is_locked();
    }

    // Stage 3 (Forced Mode only): Terminate remaining non-critical locking processes.
    if mode == UnlockMode::Forced {
        let mut pids_to_kill: Vec<u32> = Vec::new();
        for res in &results {
            for lock in &res.remaining_locks {
                pids_to_kill.push(lock.pid);
            }
        }
        pids_to_kill.sort_unstable();
        pids_to_kill.dedup();

        if !pids_to_kill.is_empty() {
            for pid in pids_to_kill {
                match safe_terminate_process(pid) {
                    TerminateOutcome::Terminated | TerminateOutcome::AlreadyExited => {
                        for res in &mut results {
                            if res.remaining_locks.iter().any(|l| l.pid == pid)
                                && !res.processes_terminated.contains(&pid)
                            {
                                res.processes_terminated.push(pid);
                            }
                        }
                    }
                    TerminateOutcome::SkippedCritical(p) => {
                        for res in &mut results {
                            if res.remaining_locks.iter().any(|l| l.pid == p)
                                && !res.skipped_critical.contains(&p)
                            {
                                res.skipped_critical.push(p);
                                res.notes.push(format!(
                                    "Skipped critical Windows process PID {p} (protected against BSOD)"
                                ));
                            }
                        }
                    }
                    TerminateOutcome::AccessDenied(p) => {
                        for res in &mut results {
                            if res.remaining_locks.iter().any(|l| l.pid == p)
                                && !res.access_denied_pids.contains(&p)
                            {
                                res.access_denied_pids.push(p);
                                res.notes.push(format!(
                                    "Access denied terminating PID {p} — try running as Administrator"
                                ));
                            }
                        }
                    }
                    TerminateOutcome::Failed(p, err) => {
                        for res in &mut results {
                            if res.remaining_locks.iter().any(|l| l.pid == p) {
                                res.notes.push(format!("TerminateProcess failed for PID {p} (Win32 {err})"));
                            }
                        }
                    }
                }
            }

            // Wait briefly (up to 150ms) for terminated processes to release kernel object teardown.
            std::thread::sleep(std::time::Duration::from_millis(120));

            // Second surgical handle sweep in case a dying process or another handle still lingered.
            let still_locked: Vec<(usize, PathBuf)> = results
                .iter()
                .enumerate()
                .filter(|(_, r)| !r.remaining_locks.is_empty())
                .map(|(i, r)| (i, r.target_path.clone()))
                .collect();
            if !still_locked.is_empty() {
                let sub_paths: Vec<PathBuf> = still_locked.iter().map(|(_, p)| p.clone()).collect();
                let closed2 = close_matching_remote_handles(&sub_paths);
                for (sub_idx, &cnt) in &closed2 {
                    let orig_idx = still_locked[*sub_idx].0;
                    results[orig_idx].handles_closed += cnt;
                }
            }

            // Final verification scan.
            let final_reports = scan_locks(paths);
            for (i, rep) in final_reports.iter().enumerate() {
                results[i].remaining_locks.clone_from(&rep.locks);
                results[i].fully_unlocked = !rep.is_locked();
            }
        }
    }

    // Add helpful hint if access was denied without elevation.
    for res in &mut results {
        if !res.fully_unlocked
            && res.access_denied_pids.is_empty()
            && !res.remaining_locks.is_empty()
            && mode == UnlockMode::Normal
        {
            res.notes.push(String::from(
                "Some locks remain (e.g. loaded DLL or process still running). Try Forced Mode.",
            ));
        }
    }

    UnlockSummary { items: results }
}

fn rm_shutdown_targets(
    initial_reports: &[TargetLockReport],
    locked_indices: &[usize],
    mode: UnlockMode,
    results: &mut [UnlockItemResult],
) {
    let rm_files: Vec<String> = locked_indices
        .iter()
        .filter(|&&i| !initial_reports[i].is_dir && initial_reports[i].locks.iter().any(|l| l.kinds.contains(&LockKind::RestartManager)))
        .map(|&i| normalize_win_path(&initial_reports[i].target_path))
        .collect();
    if rm_files.is_empty() {
        return;
    }

    let Some(api) = ffi::rstrtmgr() else {
        return;
    };
    let Ok(session) = RmSession::start() else {
        return;
    };
    let wide_paths: Vec<Vec<u16>> = rm_files.iter().map(|p| to_wide_null(p)).collect();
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

    let mut flags = ffi::RM_SHUTDOWN_ONLY_REGISTERED;
    if mode == UnlockMode::Forced {
        flags |= ffi::RM_FORCE_SHUTDOWN;
    }
    let rc = unsafe { (api.shutdown)(session.raw(), flags, core::ptr::null()) };
    if rc == ffi::ERROR_SUCCESS {
        for &idx in locked_indices {
            if !initial_reports[idx].is_dir {
                results[idx]
                    .notes
                    .push(String::from("Released via Windows Restart Manager"));
            }
        }
    }
}

/// Closes all remote disk-file handles pointing to any path in `paths` using
/// `DuplicateHandle(..., DUPLICATE_CLOSE_SOURCE)` and returns closed counts per target index.
fn close_matching_remote_handles(paths: &[PathBuf]) -> BTreeMap<usize, usize> {
    let targets = prepare_targets(paths);
    let mut closed_map: BTreeMap<usize, usize> = BTreeMap::new();
    let Some((buf, file_type_idx)) = super::handles::query_system_handles_for_unlock() else {
        return closed_map;
    };

    let header = buf.as_ptr().cast::<ffi::SystemHandleInformationExHeader>();
    let count = unsafe { (*header).number_of_handles };
    if count == 0 {
        return closed_map;
    }
    let entries_ptr = unsafe {
        buf.as_ptr()
            .cast::<u8>()
            .add(core::mem::size_of::<ffi::SystemHandleInformationExHeader>())
    }
    .cast::<ffi::SystemHandleTableEntryInfoEx>();
    let entries = unsafe { core::slice::from_raw_parts(entries_ptr, count) };

    let self_pid = unsafe { ffi::GetCurrentProcessId() } as usize;
    let self_proc = unsafe { ffi::GetCurrentProcess() };

    let mut by_pid: BTreeMap<usize, Vec<(usize, u32)>> = BTreeMap::new();
    for e in entries {
        if e.object_type_index != file_type_idx || e.granted_access == 0 {
            continue;
        }
        if e.unique_process_id == self_pid || e.unique_process_id <= 4 {
            continue;
        }
        by_pid
            .entry(e.unique_process_id)
            .or_default()
            .push((e.handle_value, e.granted_access));
    }

    let mut scratch_u16: Vec<u16> = Vec::with_capacity(1024);
    let mut name_buf = String::with_capacity(512);

    for (pid_usize, handles) in by_pid {
        let Ok(pid) = u32::try_from(pid_usize) else {
            continue;
        };
        let raw_proc = unsafe { ffi::OpenProcess(ffi::PROCESS_DUP_HANDLE, ffi::FALSE, pid) };
        let Some(proc_handle) = (unsafe { OwnedHandle::from_raw(raw_proc) }) else {
            continue;
        };

        for (handle_val, access_mask) in handles {
            if access_mask == 0x0010_0000 {
                continue;
            }

            // First duplicate WITHOUT closing to safely verify type & NT device path.
            let mut dup: ffi::HANDLE = core::ptr::null_mut();
            if unsafe {
                ffi::DuplicateHandle(
                    proc_handle.as_raw(),
                    handle_val as ffi::HANDLE,
                    self_proc,
                    &mut dup,
                    0,
                    ffi::FALSE,
                    ffi::DUPLICATE_SAME_ACCESS,
                )
            } == 0
            {
                continue;
            }
            let Some(dup_handle) = (unsafe { OwnedHandle::from_raw(dup) }) else {
                continue;
            };

            if unsafe { ffi::GetFileType(dup_handle.as_raw()) } != ffi::FILE_TYPE_DISK {
                continue;
            }

            if !super::handles::query_handle_nt_name_public(
                dup_handle.as_raw(),
                &mut scratch_u16,
                &mut name_buf,
            ) {
                continue;
            }

            let mut matched_indices: Vec<usize> = Vec::new();
            for (idx, t) in targets.iter().enumerate() {
                if nt_eq_or_child(&name_buf, &t.nt_path) {
                    matched_indices.push(idx);
                }
            }
            if matched_indices.is_empty() {
                continue;
            }

            // Close the exact source handle in the remote process!
            let mut close_dup: ffi::HANDLE = core::ptr::null_mut();
            if unsafe {
                ffi::DuplicateHandle(
                    proc_handle.as_raw(),
                    handle_val as ffi::HANDLE,
                    self_proc,
                    &mut close_dup,
                    0,
                    ffi::FALSE,
                    ffi::DUPLICATE_CLOSE_SOURCE,
                )
            } != 0
            {
                // Immediately close our local copy so the file object is released now.
                if !close_dup.is_null() {
                    unsafe {
                        let _ = ffi::CloseHandle(close_dup);
                    }
                }
                for idx in matched_indices {
                    *closed_map.entry(idx).or_insert(0) += 1;
                }
            }
        }
    }

    // Double-check we reference `dos_path_to_nt_path` indirectly through `prepare_targets`.
    let _ = dos_path_to_nt_path;
    let _ = is_critical_process;
    closed_map
}
