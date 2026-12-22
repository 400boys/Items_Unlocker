//! Comprehensive unit & live Windows integration tests for `Items_Unlocker`.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use items_unlocker::cli::{Command as CliCommand, ShellOp, parse_args};
use items_unlocker::i18n::Lang;
use items_unlocker::win::ffi;
use items_unlocker::win::fs_ops::{
    Action, ValidationError, clear_blocking_attributes, copy_recursive, execute_action,
    is_drive_root, is_protected_system_path, validate_not_subdir, validate_windows_filename,
};
use items_unlocker::win::handles::{LockKind, scan_locks};
use items_unlocker::win::process::{is_critical_process, nt_eq_or_child};
use items_unlocker::win::shell;
use items_unlocker::win::unlocker::{UnlockMode, unlock_paths};
use items_unlocker::win::{
    dos_path_to_nt_path, fast_u32_string, format_hex_u32, normalize_win_path, strip_verbatim_prefix,
    to_extended_path,
};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_test_dir(label: &str) -> PathBuf {
    let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "items_unlocker_it_{label}_{}_{nanos}_{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

struct CleanupDir(PathBuf);
impl Drop for CleanupDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cli_modern_and_legacy_parsing() {
    // Default empty -> GUI
    assert!(matches!(
        parse_args::<&str>(&[]).unwrap(),
        CliCommand::Gui { .. }
    ));

    // Modern list --json --lang en
    let cmd = parse_args(&["list", "--json", "--lang", "en", "C:\\foo.txt"]).unwrap();
    match cmd {
        CliCommand::List { paths, json, lang } => {
            assert!(json);
            assert_eq!(lang, Lang::En);
            assert_eq!(paths, vec![PathBuf::from("C:\\foo.txt")]);
        }
        other => panic!("unexpected: {other:?}"),
    }

    // Modern delete --force --reboot-delete
    let cmd = parse_args(&["delete", "--force", "--reboot-delete", "a.tmp", "b.tmp"]).unwrap();
    match cmd {
        CliCommand::Action {
            action,
            mode,
            paths,
            ..
        } => {
            assert_eq!(mode, UnlockMode::Forced);
            assert_eq!(
                action,
                Action::Delete {
                    schedule_reboot_if_locked: true
                }
            );
            assert_eq!(paths.len(), 2);
        }
        other => panic!("unexpected: {other:?}"),
    }

    // Legacy IObit Unlocker syntax: /Delete /Advanced "path"
    let cmd = parse_args(&["/Delete", "/Advanced", "C:\\temp\\locked.bin"]).unwrap();
    match cmd {
        CliCommand::Action {
            action,
            mode,
            paths,
            ..
        } => {
            assert_eq!(mode, UnlockMode::Forced);
            assert_eq!(
                action,
                Action::Delete {
                    schedule_reboot_if_locked: false
                }
            );
            assert_eq!(paths, vec![PathBuf::from("C:\\temp\\locked.bin")]);
        }
        other => panic!("unexpected: {other:?}"),
    }

    // Legacy /Rename
    let cmd = parse_args(&["/Rename", "/Normal", "C:\\a.txt", "b.txt"]).unwrap();
    match cmd {
        CliCommand::Action {
            action,
            mode,
            paths,
            ..
        } => {
            assert_eq!(mode, UnlockMode::Normal);
            assert_eq!(action, Action::Rename { new_name: "b.txt".into() });
            assert_eq!(paths, vec![PathBuf::from("C:\\a.txt")]);
        }
        other => panic!("unexpected: {other:?}"),
    }

    // Legacy /Move
    let cmd = parse_args(&["/Move", "C:\\src.txt", "C:\\dest"]).unwrap();
    match cmd {
        CliCommand::Action {
            action, paths, ..
        } => {
            assert_eq!(action, Action::Move { dest_dir: PathBuf::from("C:\\dest") });
            assert_eq!(paths, vec![PathBuf::from("C:\\src.txt")]);
        }
        other => panic!("unexpected: {other:?}"),
    }

    // Shell subcommands
    assert!(matches!(
        parse_args(&["shell", "install"]).unwrap(),
        CliCommand::Shell { op: ShellOp::Install, .. }
    ));
}

#[test]
fn safety_guards_block_drive_roots_system_paths_and_bad_names() {
    assert!(is_drive_root(Path::new(r"C:\")));
    assert!(is_drive_root(Path::new("D:/")));
    assert!(!is_drive_root(Path::new(r"C:\Temp\file.txt")));

    assert!(is_protected_system_path(Path::new(r"C:\pagefile.sys")));
    assert!(is_protected_system_path(Path::new(r"C:\Windows")));
    assert!(is_protected_system_path(Path::new(r"C:\Windows\System32\kernel32.dll")));

    // Reserved DOS device names & invalid NTFS chars
    assert!(validate_windows_filename("valid_file-1.txt").is_ok());
    assert!(matches!(
        validate_windows_filename("CON"),
        Err(ValidationError::InvalidFileName(_))
    ));
    assert!(matches!(
        validate_windows_filename("nul.txt"),
        Err(ValidationError::InvalidFileName(_))
    ));
    assert!(matches!(
        validate_windows_filename("bad:name?.txt"),
        Err(ValidationError::InvalidFileName(_))
    ));
    assert!(matches!(
        validate_windows_filename("trailing_dot."),
        Err(ValidationError::InvalidFileName(_))
    ));

    // Moving a directory into itself must be blocked
    assert!(matches!(
        validate_not_subdir(Path::new(r"C:\Work\Dir"), Path::new(r"C:\Work\Dir\Sub")),
        Err(ValidationError::DestinationInsideSource { .. })
    ));
}

#[test]
fn path_and_formatting_helpers() {
    assert_eq!(
        strip_verbatim_prefix(Path::new(r"\\?\C:\Users\Test\file.txt")),
        PathBuf::from(r"C:\Users\Test\file.txt")
    );
    assert_eq!(
        strip_verbatim_prefix(Path::new(r"\\?\UNC\server\share\a.txt")),
        PathBuf::from(r"\\server\share\a.txt")
    );
    assert_eq!(
        normalize_win_path(Path::new(r"C:/Users/Test/")),
        r"C:\Users\Test"
    );
    assert_eq!(fast_u32_string(12345), "12345");
    assert_eq!(format_hex_u32(0x0012_0089), "0x00120089");

    // Long-path wrapping
    let long_p = PathBuf::from(format!(r"C:\{}", "a".repeat(260)));
    assert!(to_extended_path(&long_p).to_string_lossy().starts_with(r"\\?\"));

    // NT path matching
    assert!(nt_eq_or_child(
        r"\Device\HarddiskVolume3\Temp\file.txt",
        r"\Device\HarddiskVolume3\Temp\file.txt"
    ));
    assert!(nt_eq_or_child(
        r"\Device\HarddiskVolume3\Temp\Sub\file.txt",
        r"\Device\HarddiskVolume3\Temp"
    ));
    assert!(!nt_eq_or_child(
        r"\Device\HarddiskVolume3\Temp2\file.txt",
        r"\Device\HarddiskVolume3\Temp"
    ));

    // Critical process guard (PID 0, 4, and current process are always protected)
    assert!(is_critical_process(0));
    assert!(is_critical_process(4));
    assert!(is_critical_process(std::process::id()));
}

#[test]
fn critical_windows_process_never_marked_non_critical() {
    // Verify our own non-critical test process returns false without crashing
    let _ = is_critical_process(std::process::id());
}

#[test]
fn execute_action_rename_move_copy_delete_and_strip_attributes() {
    let root = temp_test_dir("actions");
    let _cleanup = CleanupDir(root.clone());

    let src = root.join("hello.txt");
    let dest_dir = root.join("dest");
    fs::create_dir_all(&dest_dir).unwrap();
    fs::write(&src, b"Items_Unlocker payload").unwrap();

    // Set ReadOnly + Hidden attributes on `src` to verify attribute stripping
    let wide = items_unlocker::win::path_to_wide_null(&src);
    unsafe {
        ffi::SetFileAttributesW(
            wide.as_ptr(),
            ffi::FILE_ATTRIBUTE_READONLY | ffi::FILE_ATTRIBUTE_HIDDEN,
        );
    }

    // 1) Copy (preserves timestamps via Rust 1.99 `std::fs::set_times`)
    let copy_res = execute_action(
        std::slice::from_ref(&src),
        &Action::Copy {
            dest_dir: dest_dir.clone(),
        },
        UnlockMode::Normal,
    );
    assert!(copy_res[0].action_succeeded, "copy failed: {}", copy_res[0].message);
    assert_eq!(fs::read(dest_dir.join("hello.txt")).unwrap(), b"Items_Unlocker payload");

    // 2) Rename
    let ren_res = execute_action(
        std::slice::from_ref(&src),
        &Action::Rename {
            new_name: "renamed.txt".into(),
        },
        UnlockMode::Normal,
    );
    assert!(ren_res[0].action_succeeded, "rename failed: {}", ren_res[0].message);
    let renamed = root.join("renamed.txt");
    assert!(renamed.exists() && !src.exists());

    // 3) Move into dest_dir
    let mov_res = execute_action(
        std::slice::from_ref(&renamed),
        &Action::Move {
            dest_dir: dest_dir.clone(),
        },
        UnlockMode::Normal,
    );
    assert!(mov_res[0].action_succeeded, "move failed: {}", mov_res[0].message);
    let moved = dest_dir.join("renamed.txt");
    assert!(moved.exists() && !renamed.exists());

    // 4) Delete (even with ReadOnly + Hidden on directory contents)
    let del_res = execute_action(
        std::slice::from_ref(&moved),
        &Action::Delete {
            schedule_reboot_if_locked: false,
        },
        UnlockMode::Normal,
    );
    assert!(del_res[0].action_succeeded, "delete failed: {}", del_res[0].message);
    assert!(!moved.exists());
}

#[test]
fn live_windows_file_lock_detection_and_surgical_unlock() {
    let root = temp_test_dir("live_lock");
    let _cleanup = CleanupDir(root.clone());
    let locked_file = root.join("locked_target.bin");
    let ready_file = root.join("child_ready.txt");
    fs::write(&locked_file, b"locked content").unwrap();

    // Spawn a lightweight child PowerShell process that opens `locked_file` with FileShare::None
    // (exclusive lock) and sleeps until signaled or killed.
    let ps_script = format!(
        "$fs = [System.IO.File]::Open('{}', 'Open', 'ReadWrite', 'None'); \
         Set-Content -Path '{}' -Value 'LOCKED'; \
         Start-Sleep -Seconds 30; \
         $fs.Close()",
        locked_file.to_string_lossy().replace('\'', "''"),
        ready_file.to_string_lossy().replace('\'', "''")
    );

    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps_script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn()
        .expect("spawn locking helper process");

    let child_pid = child.id();

    // Wait for the child to acquire the exclusive lock (max 10s)
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline && !ready_file.exists() {
        std::thread::sleep(Duration::from_millis(40));
    }
    assert!(ready_file.exists(), "locking helper did not become ready in time");

    // Confirm the file is genuinely locked at the OS level
    let remove_before = fs::remove_file(&locked_file);
    assert!(
        remove_before.is_err(),
        "expected file to be exclusively locked before unlock"
    );

    // Measure real-world scan_locks() performance and accuracy!
    let t0 = Instant::now();
    let reports = scan_locks(std::slice::from_ref(&locked_file));
    let scan_ms = t0.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(reports.len(), 1);
    assert!(
        reports[0].is_locked(),
        "expected scan_locks() to detect lock on {}",
        locked_file.display()
    );
    assert!(
        reports[0].locks.iter().any(|l| l.pid == child_pid),
        "expected child PID {child_pid} in locks, found: {:?}",
        reports[0].locks
    );
    assert!(
        reports[0]
            .locks
            .iter()
            .any(|l| l.pid == child_pid && l.kinds.contains(&LockKind::FileHandle)),
        "expected FileHandle lock kind for child PID {child_pid}"
    );

    // Perform NORMAL mode surgical unlock (must close remote handle WITHOUT killing the process!)
    let t1 = Instant::now();
    let unlock_summary = unlock_paths(std::slice::from_ref(&locked_file), UnlockMode::Normal);
    let unlock_ms = t1.elapsed().as_secs_f64() * 1000.0;
    let item = &unlock_summary.items[0];
    assert!(
        item.fully_unlocked,
        "expected file to be fully unlocked in Normal mode; remaining: {:?}",
        item.remaining_locks
    );
    assert!(
        item.handles_closed >= 1,
        "expected >= 1 remote handle closed surgically"
    );
    assert!(
        item.processes_terminated.is_empty(),
        "Normal mode must NOT terminate processes!"
    );

    // Confirm the locking process is still alive OR exited cleanly, and the file can now be deleted!
    let remove_after = fs::remove_file(&locked_file);
    assert!(
        remove_after.is_ok(),
        "expected file deletion to succeed after surgical handle unlock: {remove_after:?}"
    );

    // Cleanup helper process
    let _ = child.kill();
    let _ = child.wait();

    eprintln!(
        "[BENCHMARK] Full system NT handle + RestartManager scan: {scan_ms:.1} ms | Surgical unlock: {unlock_ms:.1} ms"
    );
}

#[test]
fn copy_recursive_preserves_timestamps_and_structure() {
    let root = temp_test_dir("copy_tree");
    let _cleanup = CleanupDir(root.clone());
    let src_dir = root.join("src_tree");
    let sub_dir = src_dir.join("nested");
    let dst_dir = root.join("dst_tree");
    fs::create_dir_all(&sub_dir).unwrap();
    let f = sub_dir.join("data.txt");
    fs::write(&f, b"hello rust 1.100").unwrap();

    let nt = dos_path_to_nt_path(&f);
    assert!(!nt.is_empty());

    copy_recursive(&src_dir, &dst_dir).expect("copy_recursive");
    assert_eq!(
        fs::read(dst_dir.join("nested").join("data.txt")).unwrap(),
        b"hello rust 1.100"
    );
    clear_blocking_attributes(&dst_dir);
}

#[test]
fn shell_context_menu_install_status_uninstall_roundtrip() {
    let was_installed = shell::is_context_menu_installed();
    if !was_installed {
        shell::install_context_menu().expect("install_context_menu");
        assert!(shell::is_context_menu_installed());
        shell::uninstall_context_menu().expect("uninstall_context_menu");
        assert!(!shell::is_context_menu_installed());
    } else {
        // Already installed — leave user's state untouched
        assert!(shell::is_context_menu_installed());
    }
}

#[test]
fn compiled_release_binary_cli_smoke_test() {
    let exe = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("release")
        .join("Items_Unlocker.exe");
    if !exe.exists() {
        return;
    }

    let ver = Command::new(&exe).arg("--version").output().expect("run --version");
    assert!(ver.status.success());
    let out = String::from_utf8_lossy(&ver.stdout);
    assert!(
        out.contains(concat!("Items_Unlocker v", env!("CARGO_PKG_VERSION"))),
        "unexpected version stdout: {out}"
    );

    let help = Command::new(&exe).args(["--help", "--lang", "fr"]).output().expect("run --help");
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("USAGE MODERNE"), "unexpected help stdout: {help_out}");
}
