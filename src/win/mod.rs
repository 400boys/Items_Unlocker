//! Pure-Rust Windows & NT native layer (zero external crates).

pub mod ffi;
pub mod fs_ops;
pub mod handle;
pub mod handles;
pub mod process;
pub mod shell;
pub mod unlocker;

pub use handles::dos_path_to_nt_path;

use std::fmt::{self, NumBuffer, Write as _};
use std::path::{Path, PathBuf};

/// Converts a Rust `&str` to a NUL-terminated UTF-16 buffer suitable for Win32 `W` APIs.
#[inline]
#[must_use]
pub fn to_wide_null(s: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(s.len() + 1);
    out.extend(s.encode_utf16());
    out.push(0);
    out
}

/// Converts an `OsStr` / `Path` to a NUL-terminated UTF-16 buffer without lossy UTF-8 round-trip.
#[inline]
#[must_use]
pub fn path_to_wide_null(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let mut out = Vec::with_capacity(path.as_os_str().len() + 1);
    out.extend(path.as_os_str().encode_wide());
    out.push(0);
    out
}

/// Decodes a UTF-16LE slice (trimmed at the first NUL or exact length) directly via
/// Rust 1.98's stabilized `String::from_utf16le_lossy`.
#[inline]
#[must_use]
pub fn decode_utf16_z(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let slice = &buf[..len];
    // SAFETY: Any valid `&[u16]` can be viewed as little-endian bytes on x86_64 Windows.
    let bytes = unsafe { core::slice::from_raw_parts(slice.as_ptr().cast::<u8>(), slice.len() * 2) };
    String::from_utf16le_lossy(bytes)
}

/// Formats any `u32` into a stack `String` via Rust 1.98's `core::fmt::NumBuffer`
/// (bypassing `core::fmt::Formatter` dynamic dispatch).
#[inline]
#[must_use]
pub fn fast_u32_string(val: u32) -> String {
    let mut buf = NumBuffer::new();
    let s = val.format_into(&mut buf);
    let mut out = String::with_capacity(s.len());
    let _ = out.write_str(s);
    out
}

/// Formats any `usize` into a stack `String` via Rust 1.98's `core::fmt::NumBuffer`.
#[inline]
#[must_use]
pub fn fast_usize_string(val: usize) -> String {
    let mut buf = NumBuffer::new();
    let s = val.format_into(&mut buf);
    let mut out = String::with_capacity(s.len());
    let _ = out.write_str(s);
    out
}

/// Formats a 32-bit access mask as `0xXXXXXXXX` using `NumBuffer` + hex lookup table.
#[must_use]
pub fn format_hex_u32(val: u32) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(10);
    out.push_str("0x");
    let bytes = val.to_be_bytes();
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

/// Strips Windows extended-length prefixes (`\\?\`, `\\?\UNC\`) cleanly.
#[inline]
#[must_use]
pub fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let Some(s) = path.to_str() else {
        return path.to_path_buf();
    };
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        let mut unc = String::with_capacity(rest.len() + 2);
        unc.push_str(r"\\");
        unc.push_str(rest);
        PathBuf::from(unc)
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        PathBuf::from(path.trim_prefix(r"\\?\"))
    }
}

/// Adds the Windows extended-length prefix (`\\?\`) when needed for paths > 240 chars.
#[must_use]
pub fn to_extended_path(path: &Path) -> PathBuf {
    let clean = strip_verbatim_prefix(path);
    let Some(s) = clean.to_str() else {
        return clean;
    };
    if s.len() < 240 {
        return clean;
    }
    if let Some(rest) = s.strip_prefix(r"\\") {
        let mut ext = String::with_capacity(rest.len() + 8);
        ext.push_str(r"\\?\UNC\");
        ext.push_str(rest);
        PathBuf::from(ext)
    } else {
        let mut ext = String::with_capacity(s.len() + 4);
        ext.push_str(r"\\?\");
        ext.push_str(s);
        PathBuf::from(ext)
    }
}

/// Normalizes a Windows path for case-insensitive comparison (`\` separators, no trailing `\`).
#[must_use]
pub fn normalize_win_path(path: &Path) -> String {
    let clean = strip_verbatim_prefix(path);
    let raw = clean.to_string_lossy();
    let trimmed = raw.trim_suffix(['\\', '/']);
    let mut norm = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if ch == '/' {
            norm.push('\\');
        } else {
            norm.push(ch);
        }
    }
    if norm.len() == 2 && norm.as_bytes()[1] == b':' {
        norm.push('\\');
    }
    norm
}

/// Compact display helper for error types.
pub struct WinError {
    pub code: u32,
    pub context: &'static str,
}

impl WinError {
    #[must_use]
    pub const fn new(code: u32, context: &'static str) -> Self {
        Self { code, context }
    }

    #[must_use]
    pub fn last(context: &'static str) -> Self {
        Self::new(unsafe { ffi::GetLastError() }, context)
    }
}

impl fmt::Debug for WinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (Win32 error {})", self.context, self.code)
    }
}

impl fmt::Display for WinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u16; 512];
        let len = unsafe {
            ffi::FormatMessageW(
                ffi::FORMAT_MESSAGE_FROM_SYSTEM | ffi::FORMAT_MESSAGE_IGNORE_INSERTS,
                core::ptr::null(),
                self.code,
                0,
                buf.as_mut_ptr(),
                buf.len() as u32,
                core::ptr::null(),
            )
        };
        let mut nbuf = NumBuffer::new();
        let code_str = self.code.format_into(&mut nbuf);
        if len > 0 {
            let msg = decode_utf16_z(&buf[..len as usize]);
            let trimmed = msg.trim_suffix(['\r', '\n', ' ']);
            write!(f, "{} (error {}): {}", self.context, code_str, trimmed)
        } else {
            write!(f, "{} (Win32 error {})", self.context, code_str)
        }
    }
}

impl std::error::Error for WinError {}
