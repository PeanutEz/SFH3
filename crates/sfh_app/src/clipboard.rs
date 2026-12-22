//! Unicode clipboard support for the source squad-code copy/paste buttons.
use std::io;
#[cfg(windows)]
mod native {
    use super::*;
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(owner: Handle) -> i32;
        fn GetForegroundWindow() -> Handle;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn GetClipboardData(format: u32) -> Handle;
        fn SetClipboardData(format: u32, data: Handle) -> Handle;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalAlloc(flags: u32, size: usize) -> Handle;
        fn GlobalFree(data: Handle) -> Handle;
        fn GlobalLock(data: Handle) -> Handle;
        fn GlobalUnlock(data: Handle) -> i32;
        fn GlobalSize(data: Handle) -> usize;
    }
    struct Open;
    impl Drop for Open {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }
    fn open() -> io::Result<Open> {
        if unsafe { OpenClipboard(GetForegroundWindow()) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(Open)
        }
    }
    pub fn read() -> io::Result<String> {
        let _open = open()?;
        unsafe {
            let data = GetClipboardData(13);
            if data.is_null() {
                return Err(io::Error::other("Clipboard has no text"));
            }
            let len = GlobalSize(data) / 2;
            if len == 0 || len > 65536 {
                return Err(io::Error::other("Clipboard text is too large"));
            }
            let ptr = GlobalLock(data).cast::<u16>();
            if ptr.is_null() {
                return Err(io::Error::last_os_error());
            }
            let units = std::slice::from_raw_parts(ptr, len);
            let end = units.iter().position(|c| *c == 0).unwrap_or(len);
            let text = String::from_utf16(&units[..end])
                .map_err(|_| io::Error::other("Clipboard text is invalid"));
            GlobalUnlock(data);
            text
        }
    }
    pub fn write(text: &str) -> io::Result<()> {
        let _open = open()?;
        let units: Vec<_> = text.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let data = GlobalAlloc(2, units.len() * 2);
            if data.is_null() {
                return Err(io::Error::last_os_error());
            }
            let ptr = GlobalLock(data).cast::<u16>();
            if ptr.is_null() {
                GlobalFree(data);
                return Err(io::Error::last_os_error());
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), ptr, units.len());
            GlobalUnlock(data);
            if EmptyClipboard() == 0 || SetClipboardData(13, data).is_null() {
                GlobalFree(data);
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}
#[cfg(windows)]
pub use native::{read, write};
#[cfg(not(windows))]
pub fn read() -> io::Result<String> {
    Err(io::Error::other("Clipboard is available on Windows"))
}
#[cfg(not(windows))]
pub fn write(_: &str) -> io::Result<()> {
    Err(io::Error::other("Clipboard is available on Windows"))
}
