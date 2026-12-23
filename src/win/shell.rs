//! Native Windows 10/11 Explorer Context Menu integration via clean Registry verbs.
//!
//! Registers a direct top-level **`Items_Unlocker`** entry with the embedded gear-padlock
//! icon on all files (`*\shell\Items_Unlocker`) and directories (`Directory\shell\Items_Unlocker`):
//!   - Zero ATL/COM DLL injected into `explorer.exe` (zero crash risk, zero locked-file reboot loops).
//!   - Appears right in the classic right-click menu alongside 7-Zip / Defender, with the app's icon.
//!   - Works immediately without restarting Windows or Explorer.
//!   - Cleanly uninstalls with a single click / CLI command (`Items_Unlocker shell uninstall`).

use std::io;

use super::ffi;
use super::handle::{RegKey, RegRoot};

const SHELL_ROOTS: &[&str] = &[
    r"Software\Classes\*\shell\Items_Unlocker",
    r"Software\Classes\Directory\shell\Items_Unlocker",
];

const LEGACY_ROOTS: &[&str] = &[
    r"Software\Classes\*\shell\Items_Unlocker",
    r"Software\Classes\Directory\shell\Items_Unlocker",
    r"Software\Classes\Folder\shell\Items_Unlocker",
];

/// Installs the direct Explorer right-click entry **`Items_Unlocker`** (with icon) for the current user.
pub fn install_context_menu() -> io::Result<()> {
    let exe = ffi::current_exe_path();
    let exe_str = exe.to_string_lossy().into_owned();
    let icon_val = format!("\"{exe_str}\",0");
    let cmd_val = format!("\"{exe_str}\" \"%1\"");

    // Clean any older subkeys (such as legacy cascading `shell` children or `Folder` root).
    for legacy in LEGACY_ROOTS {
        let _ = RegKey::delete_tree(RegRoot::CurrentUser, legacy);
    }

    for base in SHELL_ROOTS {
        let root = RegKey::create(RegRoot::CurrentUser, base, ffi::KEY_WRITE)?;
        root.set_sz("", "Items_Unlocker")?;
        root.set_sz("MUIVerb", "Items_Unlocker")?;
        root.set_sz("Icon", &icon_val)?;
        root.set_sz("MultiSelectModel", "Player")?;

        let cmd_key = RegKey::create(RegRoot::CurrentUser, &format!("{base}\\command"), ffi::KEY_WRITE)?;
        cmd_key.set_sz("", &cmd_val)?;
    }

    unsafe {
        ffi::SHChangeNotify(
            ffi::SHCNE_ASSOCCHANGED,
            ffi::SHCNF_IDLIST,
            core::ptr::null(),
            core::ptr::null(),
        );
    }

    Ok(())
}

/// Uninstalls the Explorer context menu cleanly (per-user entries).
pub fn uninstall_context_menu() -> io::Result<()> {
    for legacy in LEGACY_ROOTS {
        let _ = RegKey::delete_tree(RegRoot::CurrentUser, legacy);
    }

    unsafe {
        ffi::SHChangeNotify(
            ffi::SHCNE_ASSOCCHANGED,
            ffi::SHCNF_IDLIST,
            core::ptr::null(),
            core::ptr::null(),
        );
    }

    Ok(())
}

/// Returns `true` if the Explorer context menu is installed either machine-wide (`HKLM`)
/// or for the current user (`HKCU`).
#[must_use]
pub fn is_context_menu_installed() -> bool {
    let hklm_roots = [
        r"SOFTWARE\Classes\*\shell\Items_Unlocker",
        r"SOFTWARE\Classes\Directory\shell\Items_Unlocker",
    ];
    SHELL_ROOTS
        .iter()
        .all(|base| RegKey::open(RegRoot::CurrentUser, base, ffi::KEY_READ).is_ok())
        || hklm_roots
            .iter()
            .all(|base| RegKey::open(RegRoot::LocalMachine, base, ffi::KEY_READ).is_ok())
}
