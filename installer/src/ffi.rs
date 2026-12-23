//! Minimal pure-Rust Win32 / COM FFI surface for the Items_Unlocker setup wizard.
//! Only the APIs actually needed by the installer are declared — zero dependencies.
#![allow(non_camel_case_types, non_snake_case, dead_code, clippy::upper_case_acronyms)]

use core::ffi::c_void;

pub type BOOL = i32;
pub type DWORD = u32;
pub type WORD = u16;
pub type UINT = u32;
pub type LONG = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type HANDLE = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HFONT = *mut c_void;
pub type HICON = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HKEY = *mut c_void;
pub type HRESULT = i32;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

// ============================================================================
// Constants — window / control
// ============================================================================

pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_DISABLED: DWORD = 0x0800_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_VSCROLL: DWORD = 0x0020_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_GROUP: DWORD = 0x0002_0000;
pub const WS_OVERLAPPED: DWORD = 0x0000_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_EX_ACCEPTFILES: DWORD = 0x0000_0010;

pub const BS_PUSHBUTTON: DWORD = 0x0000_0000;
pub const BS_DEFPUSHBUTTON: DWORD = 0x0000_0001;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const BS_AUTORADIOBUTTON: DWORD = 0x0000_0009;

pub const ES_LEFT: DWORD = 0x0000_0000;
pub const ES_AUTOHSCROLL: DWORD = 0x0000_0080;
pub const ES_MULTILINE: DWORD = 0x0000_0004;
pub const ES_READONLY: DWORD = 0x0000_0400;

pub const SS_LEFT: DWORD = 0x0000_0000;
pub const SS_CENTER: DWORD = 0x0000_0001;
pub const SS_CENTERIMAGE: DWORD = 0x0000_0200;
pub const SS_ENDELLIPSIS: DWORD = 0x0000_4000;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_CTLCOLORSTATIC: UINT = 0x0138;
pub const WM_CTLCOLORBTN: UINT = 0x0135;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_GETFONT: UINT = 0x0031;
pub const WM_GETMINMAXINFO: UINT = 0x0024;
pub const WM_SETICON: UINT = 0x0080;

pub const BM_GETCHECK: UINT = 0x00F0;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_CHECKED: UINT = 1;
pub const BST_UNCHECKED: UINT = 0;

pub const PBM_SETRANGE32: UINT = 0x0406;
pub const PBM_SETPOS: UINT = 0x0402;

pub const WM_APP_STEP: UINT = 0x8000;

pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNORMAL: i32 = 1;

pub const IDC_ARROW: *const u16 = 32512 as *const u16;

pub const PM_REMOVE: UINT = 0x0001;

pub const MB_OK: UINT = 0x0000_0000;
pub const MB_YESNO: UINT = 0x0000_0004;
pub const MB_ICONERROR: UINT = 0x0000_0010;
pub const MB_ICONQUESTION: UINT = 0x0000_0020;
pub const MB_ICONINFORMATION: UINT = 0x0000_0040;
pub const MB_SETFOREGROUND: UINT = 0x0001_0000;
pub const IDYES: i32 = 6;

pub const DT_LEFT: UINT = 0x0000_0000;
pub const DT_CENTER: UINT = 0x0000_0001;
pub const DT_RIGHT: UINT = 0x0000_0002;
pub const DT_VCENTER: UINT = 0x0000_0004;
pub const DT_SINGLELINE: UINT = 0x0000_0020;
pub const DT_WORDBREAK: UINT = 0x0000_0010;
pub const DT_END_ELLIPSIS: UINT = 0x0000_8000;
pub const DT_NOPREFIX: UINT = 0x0000_0800;

pub const PS_SOLID: i32 = 0;
pub const TRANSPARENT_BK: i32 = 1;

pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const DEFAULT_CHARSET: DWORD = 1;
pub const CLEARTYPE_QUALITY: DWORD = 5;

pub const LOGPIXELSX: i32 = 88;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;

pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTCOLOR: UINT = 0x0000_0000;
pub const LR_DEFAULTSIZE: UINT = 0x0000_0040;

pub const ICC_PROGRESS_CLASS: DWORD = 0x0000_0020;

// DWM — Windows 11 Fluent frame
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: DWORD = 20;
pub const DWMWA_BORDER_COLOR: DWORD = 34;
pub const DWMWA_CAPTION_COLOR: DWORD = 35;
pub const DWMWA_TEXT_COLOR: DWORD = 36;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: DWORD = 33;
pub const DWMWCP_ROUND: u32 = 2;

// Registry
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002 as HKEY;
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001 as HKEY;
pub const KEY_READ: REGSAM = 0x0002_0019;
pub const KEY_WRITE: REGSAM = 0x0002_0006;
pub const KEY_ALL_ACCESS: REGSAM = 0x000F_003F;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;

// Shell folder CSIDLs
pub const CSIDL_PROGRAM_FILES: i32 = 0x0026;
pub const CSIDL_COMMON_DESKTOPDIRECTORY: i32 = 0x0019;
pub const CSIDL_COMMON_PROGRAMS: i32 = 0x0017;
pub const SHGFP_TYPE_CURRENT: DWORD = 0;

pub const BIF_RETURNONLYFSDIRS: u32 = 0x0000_0001;
pub const BIF_EDITBOX: u32 = 0x0000_0010;
pub const BIF_NEWDIALOGSTYLE: u32 = 0x0000_0040;

pub const SHCNE_ASSOCCHANGED: DWORD = 0x0800_0000;
pub const SHCNF_IDLIST: UINT = 0x0000;

pub const COINIT_APARTMENTTHREADED: DWORD = 0x0000_0002;
pub const CLSCTX_INPROC_SERVER: DWORD = 0x0000_0001;
pub const S_OK: HRESULT = 0;

pub const CREATE_NO_WINDOW: DWORD = 0x0800_0000;
pub const MAX_PATH_LEN: usize = 260;

// ============================================================================
// Structs
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WndClassExW {
    pub cb_size: UINT,
    pub style: UINT,
    pub lpfn_wnd_proc: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: HICON,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
pub struct Msg {
    pub hwnd: HWND,
    pub message: UINT,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: DWORD,
    pub pt: Point,
}

#[repr(C)]
pub struct PaintStruct {
    pub hdc: HDC,
    pub f_erase: BOOL,
    pub rc_paint: Rect,
    pub f_restore: BOOL,
    pub f_inc_update: BOOL,
    pub rgb_reserved: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitmapInfoHeader {
    pub bi_size: DWORD,
    pub bi_width: LONG,
    pub bi_height: LONG,
    pub bi_planes: WORD,
    pub bi_bit_count: WORD,
    pub bi_compression: DWORD,
    pub bi_size_image: DWORD,
    pub bi_x_pels_per_meter: LONG,
    pub bi_y_pels_per_meter: LONG,
    pub bi_clr_used: DWORD,
    pub bi_clr_important: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitmapInfo {
    pub bmi_header: BitmapInfoHeader,
    pub bmi_colors: [DWORD; 1],
}

/// `SHBrowseForFolderW` descriptor (x64, 64 bytes).
#[repr(C)]
pub struct BrowseInfoW {
    pub hwnd_owner: HWND,
    pub pidl_root: *mut c_void,
    pub psz_display_name: *mut u16,
    pub lpsz_title: *const u16,
    pub ul_flags: UINT,
    pub lpfn: Option<unsafe extern "system" fn(HWND, UINT, LPARAM, LPARAM) -> i32>,
    pub l_param: LPARAM,
    pub i_image: i32,
}

#[repr(C)]
pub struct InitCommonControlsEx {
    pub dw_size: DWORD,
    pub dw_icc: DWORD,
}

/// `STARTUPINFOW` (x64, 104 bytes) — used for the detached self-cleanup `cmd.exe` spawn.
#[repr(C)]
pub struct StartupInfoW {
    pub cb: DWORD,
    pub lp_reserved: *const u16,
    pub lp_desktop: *const u16,
    pub lp_title: *const u16,
    pub dw_x: DWORD,
    pub dw_y: DWORD,
    pub dw_x_size: DWORD,
    pub dw_y_size: DWORD,
    pub dw_x_count_chars: DWORD,
    pub dw_y_count_chars: DWORD,
    pub dw_fill_attribute: DWORD,
    pub dw_flags: DWORD,
    pub w_show_window: WORD,
    pub cb_reserved2: WORD,
    pub lp_reserved2: *const u8,
    pub h_std_input: HANDLE,
    pub h_std_output: HANDLE,
    pub h_std_error: HANDLE,
}

/// `PROCESS_INFORMATION` (x64, 24 bytes).
#[repr(C)]
pub struct ProcessInformation {
    pub h_process: HANDLE,
    pub h_thread: HANDLE,
    pub dw_process_id: DWORD,
    pub dw_thread_id: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid {
    pub d0: u32,
    pub d1: u16,
    pub d2: u16,
    pub d3: [u8; 8],
}

/// `CLSID_ShellLink` — `{00021401-0000-0000-C000-000000000046}`.
pub const CLSID_SHELL_LINK: Guid = Guid {
    d0: 0x0002_1401,
    d1: 0x0000,
    d2: 0x0000,
    d3: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
/// `IID_IShellLinkW` — `{000214F9-0000-0000-C000-000000000046}`.
pub const IID_ISHELL_LINK_W: Guid = Guid {
    d0: 0x0002_14F9,
    d1: 0x0000,
    d2: 0x0000,
    d3: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
/// `IID_IPersistFile` — `{0000010B-0000-0000-C000-000000000046}`.
pub const IID_IPERSIST_FILE: Guid = Guid {
    d0: 0x0000_010B,
    d1: 0x0000,
    d2: 0x0000,
    d3: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

// ============================================================================
// kernel32.dll
// ============================================================================

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    pub fn GetModuleFileNameW(h_module: HINSTANCE, lp_filename: *mut u16, n_size: DWORD) -> DWORD;
    pub fn CreateProcessW(
        lp_application_name: *const u16,
        lp_command_line: *mut u16,
        lp_process_attributes: *const c_void,
        lp_thread_attributes: *const c_void,
        b_inherit_handles: BOOL,
        dw_creation_flags: DWORD,
        lp_environment: *const c_void,
        lp_current_directory: *const u16,
        lp_startup_info: *const c_void,
        lp_process_information: *mut c_void,
    ) -> BOOL;
    pub fn CloseHandle(h_object: HANDLE) -> BOOL;
    pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HINSTANCE;
    pub fn GetProcAddress(h_module: HINSTANCE, lp_proc_name: *const u8) -> *mut c_void;
}

// ============================================================================
// user32.dll
// ============================================================================

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassExW(lp_wc: *const WndClassExW) -> u16;
    pub fn CreateWindowExW(
        dw_ex_style: DWORD,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: DWORD,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        hwnd_parent: HWND,
        h_menu: HKEY,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, b_repaint: BOOL) -> BOOL;
    pub fn GetMessageW(lp_msg: *mut Msg, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    pub fn PeekMessageW(lp_msg: *mut Msg, hwnd: HWND, min: UINT, max: UINT, remove: UINT) -> BOOL;
    pub fn TranslateMessage(lp_msg: *const Msg) -> BOOL;
    pub fn DispatchMessageW(lp_msg: *const Msg) -> LRESULT;
    pub fn PostQuitMessage(n_exit_code: i32);
    pub fn SendMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn PostMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    pub fn SetWindowTextW(hwnd: HWND, lp_string: *const u16) -> BOOL;
    pub fn GetWindowTextW(hwnd: HWND, lp_string: *mut u16, n_max: i32) -> i32;
    pub fn EnableWindow(hwnd: HWND, b_enable: BOOL) -> BOOL;
    pub fn InvalidateRect(hwnd: HWND, lp_rect: *const Rect, b_erase: BOOL) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, lp_rect: *mut Rect) -> BOOL;
    pub fn BeginPaint(hwnd: HWND, lp_paint: *mut PaintStruct) -> HDC;
    pub fn EndPaint(hwnd: HWND, lp_paint: *const PaintStruct) -> BOOL;
    pub fn FillRect(hdc: HDC, lprc: *const Rect, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch: i32, lprc: *mut Rect, format: UINT) -> i32;
    pub fn MessageBoxW(hwnd: HWND, lp_text: *const u16, lp_caption: *const u16, u_type: UINT) -> i32;
    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn LoadImageW(
        h_instance: HINSTANCE,
        lp_name: *const u16,
        u_type: UINT,
        cx: i32,
        cy: i32,
        fu_load: UINT,
    ) -> HICON;
    pub fn DestroyIcon(h_icon: HICON) -> BOOL;
    pub fn SetCursor(h_cursor: HCURSOR) -> HCURSOR;
    pub fn GetSystemMetrics(n_index: i32) -> i32;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn SetWindowLongPtrW(hwnd: HWND, index: i32, value: isize) -> isize;
}

/// `MAKEINTRESOURCEW` — resource-ID to pointer conversion.
#[inline]
#[must_use]
pub const fn make_int_res(id: u16) -> *const u16 {
    id as usize as *const u16
}

// ============================================================================
// gdi32.dll
// ============================================================================

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        orient: i32,
        weight: i32,
        italic: DWORD,
        underline: DWORD,
        strike: DWORD,
        charset: DWORD,
        out_prec: DWORD,
        clip_prec: DWORD,
        quality: DWORD,
        pitch_family: DWORD,
        face: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: DWORD) -> HBRUSH;
    pub fn CreatePen(style: i32, width: i32, color: DWORD) -> HGDIOBJ;
    pub fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(obj: HGDIOBJ) -> BOOL;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lp_point: *const Point) -> BOOL;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
    pub fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> BOOL;
    pub fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    pub fn SetBkColor(hdc: HDC, color: DWORD) -> DWORD;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn GetTextExtentPoint32W(hdc: HDC, lp_string: *const u16, cch: i32, lp_size: *mut Point) -> BOOL;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    pub fn StretchDIBits(
        hdc: HDC,
        dst_x: i32,
        dst_y: i32,
        dst_w: i32,
        dst_h: i32,
        src_x: i32,
        src_y: i32,
        src_w: i32,
        src_h: i32,
        lp_bits: *const c_void,
        lp_bmi: *const BitmapInfo,
        usage: UINT,
        rop: DWORD,
    ) -> i32;
}

pub const HALFTONE: i32 = 4;
pub const DIB_RGB_COLORS: UINT = 0;
pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const BI_RGB: DWORD = 0;

// ============================================================================
// advapi32.dll (registry)
// ============================================================================

#[link(name = "advapi32")]
unsafe extern "system" {
    pub fn RegCreateKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        reserved: DWORD,
        lp_class: *const u16,
        dw_options: DWORD,
        sam_desired: REGSAM,
        lp_security_attributes: *const c_void,
        phk_result: *mut HKEY,
        lpdw_disposition: *mut DWORD,
    ) -> LONG;
    pub fn RegOpenKeyExW(h_key: HKEY, lp_sub_key: *const u16, opts: DWORD, sam: REGSAM, phk: *mut HKEY) -> LONG;
    pub fn RegQueryValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        lp_reserved: *const DWORD,
        lp_type: *mut DWORD,
        lp_data: *mut u8,
        lpcb_data: *mut DWORD,
    ) -> LONG;
    pub fn RegSetValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        reserved: DWORD,
        dw_type: DWORD,
        lp_data: *const u8,
        cb_data: DWORD,
    ) -> LONG;
    pub fn RegDeleteTreeW(h_key: HKEY, lp_sub_key: *const u16) -> LONG;
    pub fn RegCloseKey(h_key: HKEY) -> LONG;
}

pub type REGSAM = u32;

// ============================================================================
// shell32.dll
// ============================================================================

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn SHBrowseForFolderW(lp_bi: *mut BrowseInfoW) -> *mut c_void;
    pub fn SHGetPathFromIDListW(pidl: *const c_void, psz_path: *mut u16) -> BOOL;
    pub fn SHGetFolderPathW(hwnd: HWND, csidl: i32, h_token: HANDLE, dw_flags: DWORD, psz_path: *mut u16) -> HRESULT;
    pub fn SHChangeNotify(w_event_id: DWORD, dw_flags: UINT, dw_item1: *const c_void, dw_item2: *const c_void);
    pub fn ShellExecuteW(
        hwnd: HWND,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> HINSTANCE;
}

// ============================================================================
// comctl32.dll (modern progress bar)
// ============================================================================

#[link(name = "comctl32")]
unsafe extern "system" {
    pub fn InitCommonControlsEx(lp_icc: *const InitCommonControlsEx) -> BOOL;
}

// ============================================================================
// ole32.dll (COM for IShellLinkW shortcuts)
// ============================================================================

#[link(name = "ole32")]
unsafe extern "system" {
    pub fn CoInitializeEx(reserved: *const c_void, co_init: DWORD) -> HRESULT;
    pub fn CoCreateInstance(
        rclsid: *const Guid,
        p_outer: *const c_void,
        dw_cls_context: DWORD,
        riid: *const Guid,
        ppv: *mut *mut c_void,
    ) -> HRESULT;
    pub fn CoTaskMemFree(pv: *const c_void);
}

// ============================================================================
// Safe-ish helpers
// ============================================================================

/// Returns the current user's Windows locale name (e.g. `"fr-FR"`).
#[must_use]
pub fn user_default_locale_name() -> Option<String> {
    let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len > 1 {
        Some(decode_utf16_z(&buf[..(len as usize - 1)]))
    } else {
        None
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
}

/// Returns the full path of the currently running executable.
#[must_use]
pub fn current_exe_path() -> String {
    let mut buf = vec![0u16; 1024];
    let len = unsafe { GetModuleFileNameW(core::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as DWORD) };
    if len > 0 && (len as usize) < buf.len() {
        decode_utf16_z(&buf[..len as usize])
    } else {
        "Items_Unlocker_Setup.exe".to_string()
    }
}

/// Decodes a NUL-terminated UTF-16 slice into a Rust `String`.
#[must_use]
pub fn decode_utf16_z(slice: &[u16]) -> String {
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf16_lossy(&slice[..end])
}

/// Converts a Rust string into a NUL-terminated UTF-16 buffer.
#[must_use]
pub fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

/// Applies the Windows 11 Fluent frame via lazy-loaded `dwmapi.dll`
/// (zero import-library dependency on MinGW): rounded corners + light caption colors.
pub fn apply_fluent_frame(hwnd: HWND) {
    type DwmSetWindowAttributeFn =
        unsafe extern "system" fn(HWND, DWORD, *const c_void, DWORD) -> HRESULT;
    let dll_w = to_wide_null("dwmapi.dll");
    let hmod = unsafe { LoadLibraryW(dll_w.as_ptr()) };
    if hmod.is_null() {
        return;
    }
    let proc = unsafe { GetProcAddress(hmod, c"DwmSetWindowAttribute".as_ptr().cast::<u8>()) };
    if proc.is_null() {
        return;
    }
    let set_attr: DwmSetWindowAttributeFn = unsafe { core::mem::transmute(proc) };
    unsafe {
        let dark: BOOL = FALSE;
        set_attr(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark as *const BOOL).cast::<c_void>(),
            4,
        );
        let round: u32 = DWMWCP_ROUND;
        set_attr(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&round as *const u32).cast::<c_void>(),
            4,
        );
        let caption: u32 = 0x00FC_FAF8; // #F8FAFC (COLORREF 0x00BBGGRR)
        set_attr(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption as *const u32).cast::<c_void>(),
            4,
        );
        let border: u32 = 0x00F0_E2E2; // #E2E8F0
        set_attr(hwnd, DWMWA_BORDER_COLOR, (&border as *const u32).cast::<c_void>(), 4);
        let text: u32 = 0x002A_170F; // #0F172A
        set_attr(hwnd, DWMWA_TEXT_COLOR, (&text as *const u32).cast::<c_void>(), 4);
    }
}
