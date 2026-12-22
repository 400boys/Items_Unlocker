//! Direct Windows Win32 & NT ABI declarations (`unsafe extern "system"`, Rust 2024).
//!
//! Verified against Windows 11 SDK 10.0.28000.0 (`RestartManager.h`, `ShObjIdl_core.h`,
//! `winnt.h`, `winbase.h`, `winternl.h`). Zero external crate dependencies.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

use core::ffi::c_void;

pub type BOOL = i32;
pub type DWORD = u32;
pub type UINT = u32;
pub type ULONG = u32;
pub type USHORT = u16;
pub type LONG = i32;
pub type WORD = u16;
pub type BYTE = u8;
pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HFONT = *mut c_void;
pub type HDC = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HDROP = *mut c_void;
pub type HKEY = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HPEN = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HIMAGELIST = *mut c_void;
pub type COLORREF = DWORD;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type NTSTATUS = i32;
pub type HRESULT = i32;
pub type ACCESS_MASK = u32;
pub type REGSAM = u32;

// ============================================================================
// Common Win32 / NT Constants
// ============================================================================

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
pub const MAX_PATH: usize = 260;

pub const S_OK: HRESULT = 0;
pub const ERROR_SUCCESS: DWORD = 0;
pub const ERROR_INSUFFICIENT_BUFFER: DWORD = 122;
pub const ERROR_MORE_DATA: DWORD = 234;
pub const ERROR_NO_MORE_FILES: DWORD = 18;
pub const ERROR_ACCESS_DENIED: DWORD = 5;
pub const ERROR_SHARING_VIOLATION: DWORD = 32;
pub const ERROR_LOCK_VIOLATION: DWORD = 33;

pub const STATUS_SUCCESS: NTSTATUS = 0;
pub const STATUS_INFO_LENGTH_MISMATCH: NTSTATUS = 0xC000_0004u32 as i32;
pub const STATUS_BUFFER_OVERFLOW: NTSTATUS = 0x8000_0005u32 as i32;
pub const STATUS_BUFFER_TOO_SMALL: NTSTATUS = 0xC000_0023u32 as i32;

// Process access rights
pub const PROCESS_TERMINATE: ACCESS_MASK = 0x0001;
pub const PROCESS_QUERY_INFORMATION: ACCESS_MASK = 0x0400;
pub const PROCESS_QUERY_LIMITED_INFORMATION: ACCESS_MASK = 0x1000;
pub const PROCESS_VM_READ: ACCESS_MASK = 0x0010;
pub const PROCESS_DUP_HANDLE: ACCESS_MASK = 0x0040;
pub const SYNCHRONIZE: ACCESS_MASK = 0x0010_0000;

// DuplicateHandle options
pub const DUPLICATE_CLOSE_SOURCE: DWORD = 0x0000_0001;
pub const DUPLICATE_SAME_ACCESS: DWORD = 0x0000_0002;

// File types
pub const FILE_TYPE_UNKNOWN: DWORD = 0x0000;
pub const FILE_TYPE_DISK: DWORD = 0x0001;
pub const FILE_TYPE_CHAR: DWORD = 0x0002;
pub const FILE_TYPE_PIPE: DWORD = 0x0003;

// File attributes
pub const FILE_ATTRIBUTE_READONLY: DWORD = 0x0000_0001;
pub const FILE_ATTRIBUTE_HIDDEN: DWORD = 0x0000_0002;
pub const FILE_ATTRIBUTE_SYSTEM: DWORD = 0x0000_0004;
pub const FILE_ATTRIBUTE_DIRECTORY: DWORD = 0x0000_0010;
pub const FILE_ATTRIBUTE_NORMAL: DWORD = 0x0000_0080;
pub const FILE_ATTRIBUTE_REPARSE_POINT: DWORD = 0x0000_0400;
pub const INVALID_FILE_ATTRIBUTES: DWORD = 0xFFFF_FFFF;

// MoveFileEx flags
pub const MOVEFILE_REPLACE_EXISTING: DWORD = 0x0000_0001;
pub const MOVEFILE_COPY_ALLOWED: DWORD = 0x0000_0002;
pub const MOVEFILE_DELAY_UNTIL_REBOOT: DWORD = 0x0000_0004;
pub const MOVEFILE_WRITE_THROUGH: DWORD = 0x0000_0008;

// CreateFile flags
pub const FILE_FLAG_BACKUP_SEMANTICS: DWORD = 0x0200_0000;
pub const OPEN_EXISTING: DWORD = 3;

// SystemInformationClass
pub const SYSTEM_EXTENDED_HANDLE_INFORMATION: ULONG = 64;

// ObjectInformationClass
pub const OBJECT_BASIC_INFORMATION: ULONG = 0;
pub const OBJECT_NAME_INFORMATION: ULONG = 1;
pub const OBJECT_TYPE_INFORMATION: ULONG = 2;

// ProcessInformationClass
pub const PROCESS_BASIC_INFORMATION: ULONG = 0;
pub const PROCESS_WOW64_INFORMATION: ULONG = 26;
pub const PROCESS_BREAK_ON_TERMINATION: ULONG = 29;

// FormatMessage flags
pub const FORMAT_MESSAGE_FROM_SYSTEM: DWORD = 0x0000_1000;
pub const FORMAT_MESSAGE_IGNORE_INSERTS: DWORD = 0x0000_0200;

// CreateToolhelp32Snapshot flags
pub const TH32CS_SNAPMODULE: DWORD = 0x0000_0008;
pub const TH32CS_SNAPMODULE32: DWORD = 0x0000_0010;

// Restart Manager constants
pub const CCH_RM_MAX_APP_NAME: usize = 255;
pub const CCH_RM_MAX_SVC_NAME: usize = 63;
pub const RM_FORCE_SHUTDOWN: DWORD = 0x0000_0001;
pub const RM_SHUTDOWN_ONLY_REGISTERED: DWORD = 0x0000_0010;

// Registry constants
pub const HKEY_CLASSES_ROOT: HKEY = 0x8000_0000u32 as isize as HKEY;
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as isize as HKEY;
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as isize as HKEY;
pub const KEY_READ: REGSAM = 0x20019;
pub const KEY_WRITE: REGSAM = 0x20006;
pub const KEY_SET_VALUE: REGSAM = 0x0002;
pub const KEY_CREATE_SUB_KEY: REGSAM = 0x0004;
pub const KEY_WOW64_64KEY: REGSAM = 0x0100;
pub const REG_SZ: DWORD = 1;
pub const REG_OPTION_NON_VOLATILE: DWORD = 0;

// Shell / COM constants
pub const COINIT_APARTMENTTHREADED: DWORD = 0x2;
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1;
pub const FOS_NOCHANGEDIR: DWORD = 0x0000_0008;
pub const FOS_PICKFOLDERS: DWORD = 0x0000_0020;
pub const FOS_FORCEFILESYSTEM: DWORD = 0x0000_0040;
pub const FOS_ALLOWMULTISELECT: DWORD = 0x0000_0200;
pub const FOS_FILEMUSTEXIST: DWORD = 0x0000_1000;
pub const SIGDN_FILESYSPATH: DWORD = 0x8005_8000;
pub const SHCNE_ASSOCCHANGED: LONG = 0x0800_0000;
pub const SHCNF_IDLIST: UINT = 0x0000;

// GUI / User32 / GDI32 / ComCtl32 constants
pub const WS_OVERLAPPED: DWORD = 0x0000_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_MINIMIZE: DWORD = 0x2000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_DISABLED: DWORD = 0x0800_0000;
pub const WS_CLIPSIBLINGS: DWORD = 0x0400_0000;
pub const WS_CLIPCHILDREN: DWORD = 0x0200_0000;
pub const WS_MAXIMIZE: DWORD = 0x0100_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_VSCROLL: DWORD = 0x0020_0000;
pub const WS_HSCROLL: DWORD = 0x0010_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_THICKFRAME: DWORD = 0x0004_0000;
pub const WS_GROUP: DWORD = 0x0002_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_MAXIMIZEBOX: DWORD = 0x0001_0000;
pub const WS_OVERLAPPEDWINDOW: DWORD =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

pub const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;
pub const WS_EX_ACCEPTFILES: DWORD = 0x0000_0010;

pub const BS_PUSHBUTTON: DWORD = 0x0000_0000;
pub const BS_DEFPUSHBUTTON: DWORD = 0x0000_0001;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const BS_OWNERDRAW: DWORD = 0x0000_000B;
pub const BS_SPLITBUTTON: DWORD = 0x0000_000C;
pub const BST_CHECKED: WPARAM = 1;
pub const BST_UNCHECKED: WPARAM = 0;

pub const ODS_SELECTED: UINT = 0x0001;
pub const ODS_DISABLED: UINT = 0x0004;
pub const ODS_FOCUS: UINT = 0x0010;
pub const ODS_NOACCEL: UINT = 0x0100;

pub const DRAWITEM_CTL_TYPE_BUTTON: UINT = 4; // ODT_BUTTON

pub const DT_LEFT: UINT = 0x0000_0000;
pub const DT_CENTER: UINT = 0x0000_0001;
pub const DT_RIGHT: UINT = 0x0000_0002;
pub const DT_VCENTER: UINT = 0x0000_0004;
pub const DT_SINGLELINE: UINT = 0x0000_0020;
pub const DT_WORDBREAK: UINT = 0x0000_0010;
pub const DT_CALCRECT: UINT = 0x0000_0400;
pub const DT_END_ELLIPSIS: UINT = 0x0000_8000;
pub const DT_NOPREFIX: UINT = 0x0000_0800;

pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const PS_SOLID: i32 = 0;
pub const PS_NULL: i32 = 5;
pub const NULL_BRUSH: i32 = 5;
pub const NULL_PEN: i32 = 8;
pub const TRANSPARENT_BK: i32 = 1;
pub const OPAQUE_BK: i32 = 2;

pub const EM_SETSEL: UINT = 0x00B1;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_DRAWITEM: UINT = 0x002B;
pub const WM_CONTEXTMENU: UINT = 0x007B;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_SETCURSOR: UINT = 0x0020;
pub const HTCLIENT: i32 = 1;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const VK_DELETE: WPARAM = 0x2E;
pub const VK_RETURN: WPARAM = 0x0D;
pub const VK_ESCAPE: WPARAM = 0x1B;

pub const TME_LEAVE: DWORD = 0x0000_0002;

pub const SS_LEFT: DWORD = 0x0000_0000;
pub const SS_CENTERIMAGE: DWORD = 0x0000_0200;
pub const SS_ENDELLIPSIS: DWORD = 0x0000_4000;
pub const SS_CENTER: DWORD = 0x0000_0001;
pub const SS_NOTIFY: DWORD = 0x0000_0100;

pub const ES_AUTOHSCROLL: DWORD = 0x0080;
pub const ES_READONLY: DWORD = 0x0800;

pub const LVS_REPORT: DWORD = 0x0001;
pub const LVS_SINGLESEL: DWORD = 0x0004;
pub const LVS_SHOWSELALWAYS: DWORD = 0x0008;
pub const LVS_EX_FULLROWSELECT: DWORD = 0x0020;
pub const LVS_EX_GRIDLINES: DWORD = 0x0001;
pub const LVS_EX_DOUBLEBUFFER: DWORD = 0x0001_0000;
pub const LVM_FIRST: UINT = 0x1000;
pub const LVM_SETBKCOLOR: UINT = LVM_FIRST + 1;
pub const LVM_GETITEMCOUNT: UINT = LVM_FIRST + 4;
pub const LVM_DELETEALLITEMS: UINT = LVM_FIRST + 9;
pub const LVM_GETNEXTITEM: UINT = LVM_FIRST + 12;
pub const LVM_SETCOLUMNWIDTH: UINT = LVM_FIRST + 30;
pub const LVM_SETTEXTBKCOLOR: UINT = LVM_FIRST + 38;
pub const LVM_SETITEMSTATE: UINT = LVM_FIRST + 43;
pub const LVM_SETEXTENDEDLISTVIEWSTYLE: UINT = LVM_FIRST + 54;
pub const LVM_INSERTITEMW: UINT = LVM_FIRST + 77;
pub const LVM_SETCOLUMNW: UINT = LVM_FIRST + 96;
pub const LVM_INSERTCOLUMNW: UINT = LVM_FIRST + 97;
pub const LVM_SETITEMTEXTW: UINT = LVM_FIRST + 116;
pub const LVNI_SELECTED: UINT = 0x0002;
pub const LVCF_FMT: UINT = 0x0001;
pub const LVCF_WIDTH: UINT = 0x0002;
pub const LVCF_TEXT: UINT = 0x0004;
pub const LVCF_SUBITEM: UINT = 0x0008;
pub const LVIF_TEXT: UINT = 0x0001;
pub const LVIF_PARAM: UINT = 0x0004;
pub const LVCFMT_LEFT: i32 = 0;
pub const LVCFMT_RIGHT: i32 = 1;
pub const LVN_FIRST: u32 = 0xFFFF_FF64; // -100
pub const LVN_ITEMCHANGED: u32 = LVN_FIRST - 1;
pub const LVN_COLUMNCLICK: u32 = LVN_FIRST - 8;
pub const NM_FIRST: u32 = 0;
pub const NM_CLICK: u32 = NM_FIRST.wrapping_sub(2);
pub const NM_RCLICK: u32 = NM_FIRST.wrapping_sub(5);
pub const NM_CUSTOMDRAW: u32 = NM_FIRST.wrapping_sub(12);

// CustomDraw constants
pub const CDDS_PREPAINT: DWORD = 0x0000_0001;
pub const CDDS_ITEM: DWORD = 0x0001_0000;
pub const CDDS_ITEMPREPAINT: DWORD = CDDS_ITEM | CDDS_PREPAINT;
pub const CDDS_SUBITEM: DWORD = 0x0002_0000;
pub const CDIS_SELECTED: UINT = 0x0001;
pub const CDRF_DODEFAULT: i32 = 0x0000_0000;
pub const CDRF_NEWFONT: i32 = 0x0000_0002;
pub const CDRF_SKIPDEFAULT: i32 = 0x0000_0004;
pub const CDRF_NOTIFYITEMDRAW: i32 = 0x0000_0020;
pub const CDRF_NOTIFYSUBITEMDRAW: i32 = 0x0000_0020;

// DWM Windows 11 attributes (dwmapi.h)
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: DWORD = 20;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: DWORD = 33;
pub const DWMWA_BORDER_COLOR: DWORD = 34;
pub const DWMWA_CAPTION_COLOR: DWORD = 35;
pub const DWMWA_TEXT_COLOR: DWORD = 36;
pub const DWMWCP_ROUND: DWORD = 2;

// ImageList flags (CommCtrl.h)
pub const ILC_COLOR32: UINT = 0x0020;
pub const LVM_SETIMAGELIST: UINT = LVM_FIRST + 3;
pub const LVSIL_SMALL: WPARAM = 1;
pub const LVM_GETSUBITEMRECT: UINT = LVM_FIRST + 56;
pub const LVIR_BOUNDS: i32 = 0;
pub const LVM_SETTEXTCOLOR: UINT = LVM_FIRST + 36;

pub const BCN_FIRST: u32 = 0xFFFF_FB60; // -1256
pub const BCN_DROPDOWN: u32 = BCN_FIRST + 2;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_SETFOCUS: UINT = 0x0007;
pub const WM_CTLCOLORBTN: UINT = 0x0135;
pub const WM_CTLCOLORSTATIC: UINT = 0x0138;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_GETMINMAXINFO: UINT = 0x0024;
pub const WM_NOTIFY: UINT = 0x004E;
pub const WM_DROPFILES: UINT = 0x0233;
pub const WM_COPYGLOBALDATA: UINT = 0x0049;
pub const WM_COPYDATA: UINT = 0x004A;
pub const MSGFLT_ALLOW: DWORD = 1;
pub const WM_APP: UINT = 0x8000;
pub const WM_APP_SCAN_DONE: UINT = WM_APP + 1;
pub const WM_APP_ACTION_DONE: UINT = WM_APP + 2;

pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_HIDE: i32 = 0;

pub const MB_OK: UINT = 0x0000_0000;
pub const MB_YESNO: UINT = 0x0000_0004;
pub const MB_ICONERROR: UINT = 0x0000_0010;
pub const MB_ICONQUESTION: UINT = 0x0000_0020;
pub const MB_ICONWARNING: UINT = 0x0000_0030;
pub const MB_ICONINFORMATION: UINT = 0x0000_0040;
pub const IDYES: i32 = 6;

pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const DEFAULT_CHARSET: DWORD = 1;
pub const CLEARTYPE_QUALITY: DWORD = 5;
pub const COLOR_WINDOW: i32 = 5;
pub const COLOR_BTNFACE: i32 = 15;
pub const TRANSPARENT: i32 = 1;

pub const MF_STRING: UINT = 0x0000_0000;
pub const MF_SEPARATOR: UINT = 0x0000_0800;
pub const MF_POPUP: UINT = 0x0000_0010;
pub const TPM_LEFTALIGN: UINT = 0x0000;
pub const TPM_TOPALIGN: UINT = 0x0000;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;

pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_WAIT: *const u16 = 32514 as *const u16;

pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTCOLOR: UINT = 0x0000_0000;
pub const WM_SETICON: UINT = 0x0080;
pub const ICON_SMALL: WPARAM = 0;
pub const ICON_BIG: WPARAM = 1;

/// `MAKEINTRESOURCEW` — wraps a resource ID into the pointer form
/// `LoadIconW` / `LoadImageW` expect for ordinal resource lookups.
///
/// NOTE: this must NOT be `core::ptr::dangling::<u16>()`, whose value is the u16
/// *alignment* (`0x2`) and therefore silently selects resource ID 2 instead of the
/// requested one (e.g. `RT_GROUP_ICON` ID 1), making `LoadIconW` return NULL.
#[inline]
#[must_use]
pub const fn make_int_res(id: u16) -> *const u16 {
    id as usize as *const u16
}

pub const LOGPIXELSX: i32 = 88;
pub const SM_CXVSCROLL: i32 = 2;
pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const USER_DEFAULT_SCREEN_DPI: u32 = 96;

pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;
pub const HALFTONE: i32 = 4;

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrackMouseEventStruct {
    pub cb_size: DWORD,
    pub dw_flags: DWORD,
    pub hwnd_track: HWND,
    pub dw_hover_time: DWORD,
}

pub const ICC_LISTVIEW_CLASSES: DWORD = 0x0000_0001;
pub const ICC_STANDARD_CLASSES: DWORD = 0x0000_4000;

pub const SIZE_MINIMIZED: WPARAM = 1;

// ============================================================================
// Structs
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessBasicInformation {
    pub exit_status: NTSTATUS,
    pub peb_base_address: *mut c_void,
    pub affinity_mask: usize,
    pub base_priority: LONG,
    pub unique_process_id: usize,
    pub inherited_from_unique_process_id: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeString {
    pub length: USHORT,
    pub maximum_length: USHORT,
    pub buffer: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemHandleTableEntryInfoEx {
    pub object: *mut c_void,
    pub unique_process_id: usize,
    pub handle_value: usize,
    pub granted_access: ACCESS_MASK,
    pub creator_back_trace_index: USHORT,
    pub object_type_index: USHORT,
    pub handle_attributes: ULONG,
    pub reserved: ULONG,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemHandleInformationExHeader {
    pub number_of_handles: usize,
    pub reserved: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectNameInformation {
    pub name: UnicodeString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEntry32W {
    pub dw_size: DWORD,
    pub th32_module_id: DWORD,
    pub th32_process_id: DWORD,
    pub glblcnt_usage: DWORD,
    pub proccnt_usage: DWORD,
    pub mod_base_addr: *mut u8,
    pub mod_base_size: DWORD,
    pub h_module: HMODULE,
    pub sz_module: [u16; 256],
    pub sz_exe_path: [u16; 260],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RmUniqueProcess {
    pub dw_process_id: DWORD,
    pub process_start_time_low: DWORD,
    pub process_start_time_high: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RmProcessInfo {
    pub process: RmUniqueProcess,
    pub str_app_name: [u16; CCH_RM_MAX_APP_NAME + 1],
    pub str_service_short_name: [u16; CCH_RM_MAX_SVC_NAME + 1],
    pub application_type: DWORD,
    pub app_status: DWORD,
    pub ts_session_id: DWORD,
    pub b_restartable: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

/// CLSID_FileOpenDialog = {DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}
pub const CLSID_FILE_OPEN_DIALOG: Guid = Guid {
    data1: 0xDC1C_5A9C,
    data2: 0xE88A,
    data3: 0x4DDE,
    data4: [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7],
};

/// IID_IFileOpenDialog = {D57C7288-D4AD-4768-BE02-9D969532D960}
pub const IID_IFILE_OPEN_DIALOG: Guid = Guid {
    data1: 0xD57C_7288,
    data2: 0xD4AD,
    data3: 0x4768,
    data4: [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60],
};

#[repr(C)]
pub struct IUnknownVtbl {
    pub query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub release: unsafe extern "system" fn(*mut c_void) -> ULONG,
}

#[repr(C)]
pub struct IShellItemVtbl {
    pub query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub release: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub bind_to_handler: *const c_void,
    pub get_parent: *const c_void,
    pub get_display_name: unsafe extern "system" fn(*mut c_void, DWORD, *mut *mut u16) -> HRESULT,
}

#[repr(C)]
pub struct IShellItemArrayVtbl {
    pub query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub release: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub bind_to_handler: *const c_void,
    pub get_property_store: *const c_void,
    pub get_property_description_list: *const c_void,
    pub get_attributes: *const c_void,
    pub get_count: unsafe extern "system" fn(*mut c_void, *mut DWORD) -> HRESULT,
    pub get_item_at: unsafe extern "system" fn(*mut c_void, DWORD, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
pub struct IFileOpenDialogVtbl {
    pub query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub release: unsafe extern "system" fn(*mut c_void) -> ULONG,
    pub show: unsafe extern "system" fn(*mut c_void, HWND) -> HRESULT,
    pub set_file_types: *const c_void,
    pub set_file_type_index: *const c_void,
    pub get_file_type_index: *const c_void,
    pub advise: *const c_void,
    pub unadvise: *const c_void,
    pub set_options: unsafe extern "system" fn(*mut c_void, DWORD) -> HRESULT,
    pub get_options: unsafe extern "system" fn(*mut c_void, *mut DWORD) -> HRESULT,
    pub set_default_folder: *const c_void,
    pub set_folder: *const c_void,
    pub get_folder: *const c_void,
    pub get_current_selection: *const c_void,
    pub set_file_name: *const c_void,
    pub get_file_name: *const c_void,
    pub set_title: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    pub set_ok_button_label: *const c_void,
    pub set_file_name_label: *const c_void,
    pub get_result: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    pub add_place: *const c_void,
    pub set_default_extension: *const c_void,
    pub close: *const c_void,
    pub get_results: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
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
#[derive(Clone, Copy)]
pub struct MinMaxInfo {
    pub reserved: Point,
    pub max_size: Point,
    pub max_position: Point,
    pub min_track_size: Point,
    pub max_track_size: Point,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Msg {
    pub hwnd: HWND,
    pub message: UINT,
    pub wparam: WPARAM,
    pub lparam: LPARAM,
    pub time: DWORD,
    pub pt: Point,
}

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
pub struct InitCommonControlsEx {
    pub dw_size: DWORD,
    pub dw_icc: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LvColumnW {
    pub mask: UINT,
    pub fmt: i32,
    pub cx: i32,
    pub psz_text: *mut u16,
    pub cch_text_max: i32,
    pub i_sub_item: i32,
    pub i_image: i32,
    pub i_order: i32,
    pub cx_min: i32,
    pub cx_default: i32,
    pub cx_ideal: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LvItemW {
    pub mask: UINT,
    pub i_item: i32,
    pub i_sub_item: i32,
    pub state: UINT,
    pub state_mask: UINT,
    pub psz_text: *mut u16,
    pub cch_text_max: i32,
    pub i_image: i32,
    pub l_param: LPARAM,
    pub i_indent: i32,
    pub i_group_id: i32,
    pub c_columns: UINT,
    pub pu_columns: *mut UINT,
    pub pi_col_fmt: *mut i32,
    pub i_group: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmHdr {
    pub hwnd_from: HWND,
    pub id_from: usize,
    pub code: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmListView {
    pub hdr: NmHdr,
    pub i_item: i32,
    pub i_sub_item: i32,
    pub u_new_state: UINT,
    pub u_old_state: UINT,
    pub u_changed: UINT,
    pub pt_action: Point,
    pub l_param: LPARAM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmBcDropDown {
    pub hdr: NmHdr,
    pub rc_button: Rect,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmCustomDraw {
    pub hdr: NmHdr,
    pub dw_draw_stage: DWORD,
    pub hdc: HDC,
    pub rc: Rect,
    pub dw_item_spec: usize,
    pub u_item_state: UINT,
    pub l_item_param: LPARAM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmLvCustomDraw {
    pub nmcd: NmCustomDraw,
    pub clr_text: COLORREF,
    pub clr_text_bk: COLORREF,
    pub i_sub_item: i32,
    pub dw_item_type: DWORD,
    pub clr_face: COLORREF,
    pub i_icon_effect: i32,
    pub i_icon_phase: i32,
    pub i_part_id: i32,
    pub i_state_id: i32,
    pub rc_text: Rect,
    pub u_align: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileTime {
    pub dw_low_date_time: DWORD,
    pub dw_high_date_time: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PaintStruct {
    pub hdc: HDC,
    pub f_erase: BOOL,
    pub rc_paint: Rect,
    pub f_restore: BOOL,
    pub f_inc_update: BOOL,
    pub rgb_reserved: [BYTE; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrawItemStruct {
    pub ctl_type: UINT,
    pub ctl_id: UINT,
    pub item_id: UINT,
    pub item_action: UINT,
    pub item_state: UINT,
    pub hwnd_item: HWND,
    pub hdc: HDC,
    pub rc_item: Rect,
    pub item_data: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemTime {
    pub w_year: WORD,
    pub w_month: WORD,
    pub w_day_of_week: WORD,
    pub w_day: WORD,
    pub w_hour: WORD,
    pub w_minute: WORD,
    pub w_second: WORD,
    pub w_milliseconds: WORD,
}

// ============================================================================
// kernel32.dll
// ============================================================================

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetLastError() -> DWORD;
    pub fn SetLastError(dw_err_code: DWORD);
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetCurrentProcessId() -> DWORD;
    pub fn CloseHandle(h_object: HANDLE) -> BOOL;
    pub fn DuplicateHandle(
        h_source_process_handle: HANDLE,
        h_source_handle: HANDLE,
        h_target_process_handle: HANDLE,
        lp_target_handle: *mut HANDLE,
        dw_desired_access: ACCESS_MASK,
        b_inherit_handle: BOOL,
        dw_options: DWORD,
    ) -> BOOL;
    pub fn OpenProcess(dw_desired_access: ACCESS_MASK, b_inherit_handle: BOOL, dw_process_id: DWORD) -> HANDLE;
    pub fn TerminateProcess(h_process: HANDLE, u_exit_code: UINT) -> BOOL;
    pub fn GetFileType(h_file: HANDLE) -> DWORD;
    pub fn GetFileAttributesW(lp_file_name: *const u16) -> DWORD;
    pub fn SetFileAttributesW(lp_file_name: *const u16, dw_file_attributes: DWORD) -> BOOL;
    pub fn GetFileTime(
        h_file: HANDLE,
        lp_creation_time: *mut FileTime,
        lp_last_access_time: *mut FileTime,
        lp_last_write_time: *mut FileTime,
    ) -> BOOL;
    pub fn FileTimeToSystemTime(lp_file_time: *const FileTime, lp_system_time: *mut SystemTime) -> BOOL;
    pub fn CreateFileW(
        lp_file_name: *const u16,
        dw_desired_access: ACCESS_MASK,
        dw_share_mode: DWORD,
        lp_security_attributes: *const c_void,
        dw_creation_disposition: DWORD,
        dw_flags_and_attributes: DWORD,
        h_template_file: HANDLE,
    ) -> HANDLE;
    pub fn QueryDosDeviceW(
        lp_device_name: *const u16,
        lp_target_path: *mut u16,
        ucch_max: DWORD,
    ) -> DWORD;
    pub fn GetLogicalDriveStringsW(n_buffer_length: DWORD, lp_buffer: *mut u16) -> DWORD;
    pub fn QueryFullProcessImageNameW(
        h_process: HANDLE,
        dw_flags: DWORD,
        lp_exe_name: *mut u16,
        lpdw_size: *mut DWORD,
    ) -> BOOL;
    pub fn GetFinalPathNameByHandleW(
        h_file: HANDLE,
        lpsz_file_path: *mut u16,
        cch_file_path: DWORD,
        dw_flags: DWORD,
    ) -> DWORD;
    pub fn MoveFileExW(lp_existing_file_name: *const u16, lp_new_file_name: *const u16, dw_flags: DWORD) -> BOOL;
    pub fn CreateToolhelp32Snapshot(dw_flags: DWORD, th32_process_id: DWORD) -> HANDLE;
    pub fn Module32FirstW(h_snapshot: HANDLE, lpme: *mut ModuleEntry32W) -> BOOL;
    pub fn Module32NextW(h_snapshot: HANDLE, lpme: *mut ModuleEntry32W) -> BOOL;
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
    pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HMODULE;
    pub fn GetProcAddress(h_module: HMODULE, lp_proc_name: *const u8) -> *mut c_void;
    pub fn GetModuleFileNameW(h_module: HMODULE, lp_filename: *mut u16, n_size: DWORD) -> DWORD;
    pub fn GetWindowsDirectoryW(lp_buffer: *mut u16, u_size: UINT) -> UINT;
    pub fn GetSystemDirectoryW(lp_buffer: *mut u16, u_size: UINT) -> UINT;
    pub fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
    pub fn FormatMessageW(
        dw_flags: DWORD,
        lp_source: *const c_void,
        dw_message_id: DWORD,
        dw_language_id: DWORD,
        lp_buffer: *mut u16,
        n_size: DWORD,
        arguments: *const c_void,
    ) -> DWORD;
    pub fn GetStdHandle(n_std_handle: DWORD) -> HANDLE;
    pub fn GetConsoleMode(h_console_handle: HANDLE, lp_mode: *mut DWORD) -> BOOL;
    pub fn SetConsoleMode(h_console_handle: HANDLE, dw_mode: DWORD) -> BOOL;
    pub fn AttachConsole(dw_parent_process_id: DWORD) -> BOOL;
    pub fn AllocConsole() -> BOOL;
    pub fn GetProcessHeap() -> HANDLE;
    pub fn HeapAlloc(h_heap: HANDLE, dw_flags: DWORD, dw_bytes: usize) -> *mut c_void;
    pub fn HeapReAlloc(h_heap: HANDLE, dw_flags: DWORD, lp_mem: *mut c_void, dw_bytes: usize) -> *mut c_void;
    pub fn HeapFree(h_heap: HANDLE, dw_flags: DWORD, lp_mem: *mut c_void) -> BOOL;
    pub fn ReadProcessMemory(
        h_process: HANDLE,
        lp_base_address: *const c_void,
        lp_buffer: *mut c_void,
        n_size: usize,
        lp_number_of_bytes_read: *mut usize,
    ) -> BOOL;
}

// ============================================================================
// ntdll.dll
// ============================================================================

#[link(name = "ntdll")]
unsafe extern "system" {
    pub fn NtQuerySystemInformation(
        system_information_class: ULONG,
        system_information: *mut c_void,
        system_information_length: ULONG,
        return_length: *mut ULONG,
    ) -> NTSTATUS;
    pub fn NtQueryObject(
        handle: HANDLE,
        object_information_class: ULONG,
        object_information: *mut c_void,
        object_information_length: ULONG,
        return_length: *mut ULONG,
    ) -> NTSTATUS;
    pub fn NtQueryInformationProcess(
        process_handle: HANDLE,
        process_information_class: ULONG,
        process_information: *mut c_void,
        process_information_length: ULONG,
        return_length: *mut ULONG,
    ) -> NTSTATUS;
}

// ============================================================================
// rstrtmgr.dll (Windows Restart Manager — lazily loaded via LoadLibraryW/OnceLock)
// ============================================================================

pub type FnRmStartSession =
    unsafe extern "system" fn(*mut DWORD, DWORD, *mut u16) -> DWORD;
pub type FnRmRegisterResources = unsafe extern "system" fn(
    DWORD,
    UINT,
    *const *const u16,
    UINT,
    *const RmUniqueProcess,
    UINT,
    *const *const u16,
) -> DWORD;
pub type FnRmGetList = unsafe extern "system" fn(
    DWORD,
    *mut UINT,
    *mut UINT,
    *mut RmProcessInfo,
    *mut DWORD,
) -> DWORD;
pub type FnRmShutdown = unsafe extern "system" fn(DWORD, ULONG, *const c_void) -> DWORD;
pub type FnRmEndSession = unsafe extern "system" fn(DWORD) -> DWORD;

pub struct RstrtmgrApi {
    pub start_session: FnRmStartSession,
    pub register_resources: FnRmRegisterResources,
    pub get_list: FnRmGetList,
    pub shutdown: FnRmShutdown,
    pub end_session: FnRmEndSession,
}

static RSTRTMGR_API: std::sync::OnceLock<Option<RstrtmgrApi>> = std::sync::OnceLock::new();

/// Lazily resolves Windows Restart Manager entry points from `rstrtmgr.dll`
/// without requiring a static `-lrstrtmgr` import library.
#[must_use]
pub fn rstrtmgr() -> Option<&'static RstrtmgrApi> {
    RSTRTMGR_API
        .get_or_init(|| unsafe {
            let dll_w = crate::win::to_wide_null("rstrtmgr.dll");
            let hmod = LoadLibraryW(dll_w.as_ptr());
            if hmod.is_null() {
                return None;
            }
            let p_start = GetProcAddress(hmod, c"RmStartSession".as_ptr().cast::<u8>());
            let p_reg = GetProcAddress(hmod, c"RmRegisterResources".as_ptr().cast::<u8>());
            let p_get = GetProcAddress(hmod, c"RmGetList".as_ptr().cast::<u8>());
            let p_shut = GetProcAddress(hmod, c"RmShutdown".as_ptr().cast::<u8>());
            let p_end = GetProcAddress(hmod, c"RmEndSession".as_ptr().cast::<u8>());
            if p_start.is_null() || p_reg.is_null() || p_get.is_null() || p_shut.is_null() || p_end.is_null() {
                return None;
            }
            Some(RstrtmgrApi {
                start_session: core::mem::transmute::<*mut c_void, FnRmStartSession>(p_start),
                register_resources: core::mem::transmute::<*mut c_void, FnRmRegisterResources>(p_reg),
                get_list: core::mem::transmute::<*mut c_void, FnRmGetList>(p_get),
                shutdown: core::mem::transmute::<*mut c_void, FnRmShutdown>(p_shut),
                end_session: core::mem::transmute::<*mut c_void, FnRmEndSession>(p_end),
            })
        })
        .as_ref()
}

// ============================================================================
// user32.dll
// ============================================================================

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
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
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, n_width: i32, n_height: i32, b_repaint: BOOL) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, lp_rect: *mut Rect) -> BOOL;
    pub fn GetWindowRect(hwnd: HWND, lp_rect: *mut Rect) -> BOOL;
    pub fn BeginPaint(hwnd: HWND, lp_paint: *mut PaintStruct) -> HDC;
    pub fn EndPaint(hwnd: HWND, lp_paint: *const PaintStruct) -> BOOL;
    pub fn FillRect(hdc: HDC, lprc: *const Rect, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut Rect, format: UINT) -> i32;
    pub fn GetMessageW(lp_msg: *mut Msg, hwnd: HWND, w_msg_filter_min: UINT, w_msg_filter_max: UINT) -> BOOL;
    pub fn TranslateMessage(lp_msg: *const Msg) -> BOOL;
    pub fn DispatchMessageW(lp_msg: *const Msg) -> LRESULT;
    pub fn PostMessageW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> BOOL;
    pub fn PostQuitMessage(n_exit_code: i32);
    pub fn DefWindowProcW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn SendMessageW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn SetWindowTextW(hwnd: HWND, lp_string: *const u16) -> BOOL;
    pub fn GetWindowTextW(hwnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
    pub fn EnableWindow(hwnd: HWND, b_enable: BOOL) -> BOOL;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn MessageBoxW(hwnd: HWND, lp_text: *const u16, lp_caption: *const u16, u_type: UINT) -> i32;
    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    pub fn LoadImageW(
        h_instance: HINSTANCE,
        lp_name: *const u16,
        u_type: UINT,
        cx_desired: i32,
        cy_desired: i32,
        fu_load: UINT,
    ) -> HICON;
    pub fn DestroyIcon(h_icon: HICON) -> BOOL;
    pub fn SetCursor(h_cursor: HCURSOR) -> HCURSOR;
    pub fn GetSystemMetrics(n_index: i32) -> i32;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn CreateMenu() -> HMENU;
    pub fn AppendMenuW(h_menu: HMENU, u_flags: UINT, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
    pub fn SetMenu(hwnd: HWND, h_menu: HMENU) -> BOOL;
    pub fn TrackPopupMenu(h_menu: HMENU, u_flags: UINT, x: i32, y: i32, n_reserved: i32, hwnd: HWND, prc_rect: *const Rect) -> BOOL;
    pub fn DestroyMenu(h_menu: HMENU) -> BOOL;
    pub fn GetCursorPos(lp_point: *mut Point) -> BOOL;
    pub fn IsDlgButtonChecked(hdlg: HWND, n_id_button: i32) -> UINT;
    pub fn CheckDlgButton(hdlg: HWND, n_id_button: i32, u_check: UINT) -> BOOL;
    pub fn GetKeyState(n_virt_key: i32) -> i16;
    pub fn InvalidateRect(hwnd: HWND, lp_rect: *const Rect, b_erase: BOOL) -> BOOL;
    pub fn TrackMouseEvent(lp_event_track: *mut TrackMouseEventStruct) -> BOOL;
    pub fn ChangeWindowMessageFilterEx(
        hwnd: HWND,
        message: UINT,
        action: DWORD,
        p_change_filter_struct: *mut c_void,
    ) -> BOOL;
}

// ============================================================================
// gdi32.dll
// ============================================================================

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: DWORD,
        b_underline: DWORD,
        b_strike_out: DWORD,
        i_char_set: DWORD,
        i_out_precision: DWORD,
        i_clip_precision: DWORD,
        i_quality: DWORD,
        i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn CreatePen(i_style: i32, c_width: i32, color: COLORREF) -> HPEN;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn GetTextExtentPoint32W(hdc: HDC, lp_string: *const u16, c: i32, psizl: *mut Point) -> BOOL;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut Point) -> BOOL;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
    pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> BOOL;
    pub fn Polygon(hdc: HDC, apt: *const Point, cpt: i32) -> BOOL;
    pub fn BitBlt(
        hdc: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: HDC,
        x1: i32,
        y1: i32,
        rop: DWORD,
    ) -> BOOL;
    pub fn SetDIBitsToDevice(
        hdc: HDC,
        x_dest: i32,
        y_dest: i32,
        w: DWORD,
        h: DWORD,
        x_src: i32,
        y_src: i32,
        start_scan: UINT,
        c_lines: UINT,
        lpv_bits: *const c_void,
        lpbmi: *const BitmapInfo,
        color_use: UINT,
    ) -> i32;
    pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    pub fn StretchDIBits(
        hdc: HDC,
        x_dest: i32,
        y_dest: i32,
        dest_width: i32,
        dest_height: i32,
        x_src: i32,
        y_src: i32,
        src_width: i32,
        src_height: i32,
        lp_bits: *const c_void,
        lpbmi: *const BitmapInfo,
        usage: UINT,
        rop: DWORD,
    ) -> i32;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
}

// ============================================================================
// comctl32.dll
// ============================================================================

#[link(name = "comctl32")]
unsafe extern "system" {
    pub fn InitCommonControlsEx(picce: *const InitCommonControlsEx) -> BOOL;
}

// ============================================================================
// shell32.dll
// ============================================================================

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn DragAcceptFiles(hwnd: HWND, f_accept: BOOL);
    pub fn DragQueryFileW(h_drop: HDROP, i_file: UINT, lpsz_file: *mut u16, cch: UINT) -> UINT;
    pub fn DragFinish(h_drop: HDROP);
    pub fn SHChangeNotify(w_event_id: LONG, u_flags: UINT, dw_item1: *const c_void, dw_item2: *const c_void);
}

// ============================================================================
// ole32.dll
// ============================================================================

#[link(name = "ole32")]
unsafe extern "system" {
    pub fn CoInitializeEx(pv_reserved: *const c_void, dw_co_init: DWORD) -> HRESULT;
    pub fn CoUninitialize();
    pub fn CoCreateInstance(
        rclsid: *const Guid,
        p_unk_outer: *mut c_void,
        dw_cls_context: DWORD,
        riid: *const Guid,
        ppv: *mut *mut c_void,
    ) -> HRESULT;
    pub fn CoTaskMemFree(pv: *mut c_void);
}

// ============================================================================
// advapi32.dll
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
    pub fn RegOpenKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        ul_options: DWORD,
        sam_desired: REGSAM,
        phk_result: *mut HKEY,
    ) -> LONG;
    pub fn RegSetValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        reserved: DWORD,
        dw_type: DWORD,
        lp_data: *const BYTE,
        cb_data: DWORD,
    ) -> LONG;
    pub fn RegQueryValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        lp_reserved: *const DWORD,
        lp_type: *mut DWORD,
        lp_data: *mut BYTE,
        lpcb_data: *mut DWORD,
    ) -> LONG;
    pub fn RegDeleteTreeW(h_key: HKEY, lp_sub_key: *const u16) -> LONG;
    pub fn RegCloseKey(h_key: HKEY) -> LONG;
}

// ============================================================================
// shell32.dll
// ============================================================================

#[link(name = "shell32")]
unsafe extern "system" {
    /// Opens a document or URL with its default shell handler (author portfolio link).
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
// Safe helper functions wrapping FFI
// ============================================================================

/// Returns the current user's Windows locale name (e.g. `"fr-FR"`, `"en-US"`).
#[must_use]
pub fn user_default_locale_name() -> Option<String> {
    let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH = 85
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len > 1 {
        Some(crate::win::decode_utf16_z(&buf[..(len as usize - 1)]))
    } else {
        None
    }
}

/// Returns the full path of the currently running executable.
#[must_use]
pub fn current_exe_path() -> std::path::PathBuf {
    let mut buf = vec![0u16; 1024];
    let len = unsafe { GetModuleFileNameW(core::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as DWORD) };
    if len > 0 && (len as usize) < buf.len() {
        std::path::PathBuf::from(crate::win::decode_utf16_z(&buf[..len as usize]))
    } else {
        std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("Items_Unlocker.exe"))
    }
}

/// Enables ANSI / VT100 virtual terminal processing on stdout when attached to a modern console.
pub fn enable_console_vt() -> bool {
    const STD_OUTPUT_HANDLE: DWORD = 0xFFFF_FFF5; // -11
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: DWORD = 0x0004;
    let h = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    if h.is_null() || h == INVALID_HANDLE_VALUE {
        return false;
    }
    let mut mode: DWORD = 0;
    if unsafe { GetConsoleMode(h, &mut mode) } != 0 {
        unsafe {
            let _ = SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
        true
    } else {
        false
    }
}
