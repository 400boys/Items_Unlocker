//! Safe RAII wrappers for Win32, NT, Restart Manager, Registry, and COM lifetimes.
//!
//! Uses Rust 1.100's stabilized `core::mem::DropGuard` for deterministic scope cleanup.

use core::ffi::c_void;
use core::mem::DropGuard;
use core::ptr::NonNull;
use std::io;
use std::path::PathBuf;

use super::ffi;

/// Owned Windows `HANDLE` that calls `CloseHandle` on drop.
#[derive(Debug)]
pub struct OwnedHandle(NonNull<c_void>);

impl OwnedHandle {
    /// Wraps a non-null, non-`INVALID_HANDLE_VALUE` raw handle.
    ///
    /// # Safety
    /// Caller guarantees `raw` is a valid owned Windows handle not closed elsewhere.
    #[inline]
    pub unsafe fn from_raw(raw: ffi::HANDLE) -> Option<Self> {
        NonNull::new(raw).map(Self)
    }

    #[inline]
    #[must_use]
    pub const fn as_raw(&self) -> ffi::HANDLE {
        self.0.as_ptr()
    }
}

impl Drop for OwnedHandle {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            let _ = ffi::CloseHandle(self.0.as_ptr());
        }
    }
}

/// Owned Restart Manager session that guarantees `RmEndSession` on drop.
pub struct RmSession {
    handle: u32,
}

impl RmSession {
    /// Starts a new Restart Manager session with a unique session key.
    pub fn start() -> Result<Self, u32> {
        let api = ffi::rstrtmgr().ok_or(126u32)?; // ERROR_MOD_NOT_FOUND
        let mut handle: u32 = 0;
        let mut key_buf = [0u16; 64];
        let rc = unsafe { (api.start_session)(&mut handle, 0, key_buf.as_mut_ptr()) };
        if rc == ffi::ERROR_SUCCESS {
            Ok(Self { handle })
        } else {
            Err(rc)
        }
    }

    #[inline]
    #[must_use]
    pub const fn raw(&self) -> u32 {
        self.handle
    }
}

impl Drop for RmSession {
    #[inline]
    fn drop(&mut self) {
        if let Some(api) = ffi::rstrtmgr() {
            unsafe {
                let _ = (api.end_session)(self.handle);
            }
        }
    }
}

/// Strongly-typed predefined Windows registry root hive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegRoot {
    ClassesRoot,
    CurrentUser,
    LocalMachine,
}

impl RegRoot {
    #[inline]
    const fn as_hkey(self) -> ffi::HKEY {
        match self {
            Self::ClassesRoot => ffi::HKEY_CLASSES_ROOT,
            Self::CurrentUser => ffi::HKEY_CURRENT_USER,
            Self::LocalMachine => ffi::HKEY_LOCAL_MACHINE,
        }
    }
}

/// Owned Registry `HKEY` closed automatically via `RegCloseKey`.
pub struct RegKey(ffi::HKEY);

impl RegKey {
    pub fn create(root: RegRoot, subkey: &str, access: ffi::REGSAM) -> io::Result<Self> {
        let wide = super::to_wide_null(subkey);
        let mut out: ffi::HKEY = core::ptr::null_mut();
        let status = unsafe {
            ffi::RegCreateKeyExW(
                root.as_hkey(),
                wide.as_ptr(),
                0,
                core::ptr::null(),
                ffi::REG_OPTION_NON_VOLATILE,
                access | ffi::KEY_WOW64_64KEY,
                core::ptr::null(),
                &mut out,
                core::ptr::null_mut(),
            )
        };
        if status == 0 {
            Ok(Self(out))
        } else {
            Err(io::Error::from_raw_os_error(status))
        }
    }

    pub fn open(root: RegRoot, subkey: &str, access: ffi::REGSAM) -> io::Result<Self> {
        let wide = super::to_wide_null(subkey);
        let mut out: ffi::HKEY = core::ptr::null_mut();
        let status = unsafe {
            ffi::RegOpenKeyExW(
                root.as_hkey(),
                wide.as_ptr(),
                0,
                access | ffi::KEY_WOW64_64KEY,
                &mut out,
            )
        };
        if status == 0 {
            Ok(Self(out))
        } else {
            Err(io::Error::from_raw_os_error(status))
        }
    }

    pub fn set_sz(&self, name: &str, value: &str) -> io::Result<()> {
        let name_w = super::to_wide_null(name);
        let val_w = super::to_wide_null(value);
        let byte_len = (val_w.len() * 2) as u32;
        let status = unsafe {
            ffi::RegSetValueExW(
                self.0,
                name_w.as_ptr(),
                0,
                ffi::REG_SZ,
                val_w.as_ptr().cast::<u8>(),
                byte_len,
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(status))
        }
    }

    pub fn delete_tree(root: RegRoot, subkey: &str) -> io::Result<()> {
        let wide = super::to_wide_null(subkey);
        let status = unsafe { ffi::RegDeleteTreeW(root.as_hkey(), wide.as_ptr()) };
        if status == 0 || status == 2 {
            // 2 = ERROR_FILE_NOT_FOUND
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(status))
        }
    }
}

impl Drop for RegKey {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            let _ = ffi::RegCloseKey(self.0);
        }
    }
}

/// Runs `f` inside an initialized COM STA apartment, guaranteeing balanced `CoUninitialize`
/// using Rust 1.100's `core::mem::DropGuard`.
pub fn with_com_sta<R>(f: impl FnOnce() -> R) -> R {
    let hr = unsafe { ffi::CoInitializeEx(core::ptr::null(), ffi::COINIT_APARTMENTTHREADED) };
    let should_uninit = hr == ffi::S_OK || hr == 1; // S_OK or S_FALSE
    let _com_guard = DropGuard::new((), |()| {
        if should_uninit {
            unsafe { ffi::CoUninitialize() };
        }
    });
    f()
}

/// Opens the modern Windows `IFileOpenDialog` (files or folders, single or multi-select)
/// via direct COM vtable bindings — zero external crates.
///
/// # Safety
/// If `owner` is non-null, it must be a valid Win32 `HWND` owned by the calling thread.
pub unsafe fn pick_paths_dialog(
    owner: ffi::HWND,
    title: &str,
    pick_folders: bool,
    multi_select: bool,
) -> Vec<PathBuf> {
    with_com_sta(|| {
        let mut dialog_ptr: *mut c_void = core::ptr::null_mut();
        let hr = unsafe {
            ffi::CoCreateInstance(
                &ffi::CLSID_FILE_OPEN_DIALOG,
                core::ptr::null_mut(),
                ffi::CLSCTX_INPROC_SERVER,
                &ffi::IID_IFILE_OPEN_DIALOG,
                &mut dialog_ptr,
            )
        };
        if hr < 0 || dialog_ptr.is_null() {
            return Vec::new();
        }
        let _dlg_guard = DropGuard::new(dialog_ptr, |ptr| unsafe {
            let vtbl = *(ptr as *const *const ffi::IUnknownVtbl);
            ((*vtbl).release)(ptr);
        });

        let title_w = super::to_wide_null(title);
        let mut options = if pick_folders {
            ffi::FOS_PICKFOLDERS | ffi::FOS_FORCEFILESYSTEM | ffi::FOS_NOCHANGEDIR
        } else {
            ffi::FOS_FORCEFILESYSTEM | ffi::FOS_FILEMUSTEXIST | ffi::FOS_NOCHANGEDIR
        };
        if multi_select && !pick_folders {
            options |= ffi::FOS_ALLOWMULTISELECT;
        }

        unsafe {
            let vtbl = *(dialog_ptr as *const *const ffi::IFileOpenDialogVtbl);
            let _ = ((*vtbl).set_options)(dialog_ptr, options);
            let _ = ((*vtbl).set_title)(dialog_ptr, title_w.as_ptr());

            let show_hr = ((*vtbl).show)(dialog_ptr, owner);
            if show_hr < 0 {
                return Vec::new();
            }

            let mut results = Vec::new();
            if multi_select && !pick_folders {
                let mut array_ptr: *mut c_void = core::ptr::null_mut();
                if ((*vtbl).get_results)(dialog_ptr, &mut array_ptr) >= 0 && !array_ptr.is_null() {
                    let _arr_guard = DropGuard::new(array_ptr, |ptr| {
                        let iv = *(ptr as *const *const ffi::IUnknownVtbl);
                        ((*iv).release)(ptr);
                    });
                    let av = *(array_ptr as *const *const ffi::IShellItemArrayVtbl);
                    let mut count: u32 = 0;
                    if ((*av).get_count)(array_ptr, &mut count) >= 0 {
                        results.reserve(count as usize);
                        for idx in 0..count {
                            let mut item_ptr: *mut c_void = core::ptr::null_mut();
                            if ((*av).get_item_at)(array_ptr, idx, &mut item_ptr) >= 0
                                && !item_ptr.is_null()
                            {
                                let _item_guard = DropGuard::new(item_ptr, |ptr| {
                                    let iv = *(ptr as *const *const ffi::IUnknownVtbl);
                                    ((*iv).release)(ptr);
                                });
                                if let Some(p) = shell_item_to_path(item_ptr) {
                                    results.push(p);
                                }
                            }
                        }
                    }
                }
            } else {
                let mut item_ptr: *mut c_void = core::ptr::null_mut();
                if ((*vtbl).get_result)(dialog_ptr, &mut item_ptr) >= 0 && !item_ptr.is_null() {
                    let _item_guard = DropGuard::new(item_ptr, |ptr| {
                        let iv = *(ptr as *const *const ffi::IUnknownVtbl);
                        ((*iv).release)(ptr);
                    });
                    if let Some(p) = shell_item_to_path(item_ptr) {
                        results.push(p);
                    }
                }
            }
            results
        }
    })
}

fn shell_item_to_path(item_ptr: *mut c_void) -> Option<PathBuf> {
    unsafe {
        let sv = *(item_ptr as *const *const ffi::IShellItemVtbl);
        let mut str_ptr: *mut u16 = core::ptr::null_mut();
        if ((*sv).get_display_name)(item_ptr, ffi::SIGDN_FILESYSPATH, &mut str_ptr) >= 0
            && !str_ptr.is_null()
        {
            let _str_guard = DropGuard::new(str_ptr, |p| {
                ffi::CoTaskMemFree(p.cast::<c_void>());
            });
            let mut len = 0usize;
            while *str_ptr.add(len) != 0 {
                len += 1;
            }
            let slice = core::slice::from_raw_parts(str_ptr, len);
            let s = super::decode_utf16_z(slice);
            Some(PathBuf::from(s))
        } else {
            None
        }
    }
}
