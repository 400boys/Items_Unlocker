//! Native Windows 10/11 Explorer Context Menu integration via clean Registry cascading verbs.
//!
//! Unlike legacy ATL COM DLL injection (`IObitUnlockerExtension.dll`), Windows 10/11 natively
//! supports multi-level cascading menus (`SubCommands`) under `HKCU\Software\Classes\*` and
//! `Directory\shell\Items_Unlocker`:
//!   - Zero DLL loaded into `explorer.exe` (zero crash risk, zero locked-file reboot loops).
//!   - Works immediately without restarting Windows or Explorer.
//!   - Cleanly uninstalls with a single click / CLI command.

use std::io;

use super::ffi;
use super::handle::{RegKey, RegRoot};

const SHELL_ROOTS: &[&str] = &[
    r"Software\Classes\*\shell\Items_Unlocker",
    r"Software\Classes\Directory\shell\Items_Unlocker",
    r"Software\Classes\Folder\shell\Items_Unlocker",
];

/// Installs the cascading Explorer right-click menu for the current user (no admin required).
pub fn install_context_menu() -> io::Result<()> {
    let exe = ffi::current_exe_path();
    let exe_str = exe.to_string_lossy().into_owned();
    let icon_val = format!("\"{exe_str}\",0");

    for base in SHELL_ROOTS {
        let root = RegKey::create(RegRoot::CurrentUser, base, ffi::KEY_WRITE)?;
        root.set_sz("MUIVerb", "Items_Unlocker")?;
        root.set_sz("Icon", &icon_val)?;
        root.set_sz("SubCommands", "")?;

        let shell_sub = format!("{base}\\shell");
        let _shell_key = RegKey::create(RegRoot::CurrentUser, &shell_sub, ffi::KEY_WRITE)?;

        let entries = [
            ("01_unlock", "Débloquer / Unlock", &format!("\"{exe_str}\" /None \"%1\"")),
            ("02_delete", "Débloquer && Supprimer / Unlock && Delete", &format!("\"{exe_str}\" /Delete \"%1\"")),
            ("03_rename", "Débloquer && Renommer / Unlock && Rename", &format!("\"{exe_str}\" /Rename \"%1\"")),
            ("04_move", "Débloquer && Déplacer / Unlock && Move", &format!("\"{exe_str}\" /Move \"%1\"")),
            ("05_copy", "Débloquer && Copier / Unlock && Copy", &format!("\"{exe_str}\" /Copy \"%1\"")),
        ];

        for (sub_name, label, cmd) in entries {
            let item_key_path = format!("{shell_sub}\\{sub_name}");
            let item_key = RegKey::create(RegRoot::CurrentUser, &item_key_path, ffi::KEY_WRITE)?;
            item_key.set_sz("MUIVerb", label)?;
            item_key.set_sz("Icon", &icon_val)?;

            let cmd_key_path = format!("{item_key_path}\\command");
            let cmd_key = RegKey::create(RegRoot::CurrentUser, &cmd_key_path, ffi::KEY_WRITE)?;
            cmd_key.set_sz("", cmd)?;
        }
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

/// Uninstalls the Explorer context menu cleanly.
pub fn uninstall_context_menu() -> io::Result<()> {
    for base in SHELL_ROOTS {
        RegKey::delete_tree(RegRoot::CurrentUser, base)?;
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

/// Returns `true` if the Explorer context menu is currently installed for the current user.
#[must_use]
pub fn is_context_menu_installed() -> bool {
    SHELL_ROOTS
        .iter()
        .all(|base| RegKey::open(RegRoot::CurrentUser, base, ffi::KEY_READ).is_ok())
}
