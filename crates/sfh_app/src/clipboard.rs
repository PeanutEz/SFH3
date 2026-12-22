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
/// macOS and Linux: the clipboard programs of the system. macOS always has
/// them. A Linux desktop may need `wl-clipboard`, `xclip` or `xsel` installed.
#[cfg(any(not(windows), test))]
mod programs {
    use super::*;
    use std::io::Write;
    use std::process::{Command, Stdio};

    type Program = &'static [&'static str];

    pub fn readers(os: &str, wayland: bool) -> Vec<Program> {
        if os == "macos" {
            return vec![&["pbpaste"]];
        }
        let mut list: Vec<Program> = vec![
            &["xclip", "-selection", "clipboard", "-o"],
            &["xsel", "--clipboard", "--output"],
        ];
        if wayland {
            list.insert(0, &["wl-paste", "--no-newline"]);
        }
        list
    }
    pub fn writers(os: &str, wayland: bool) -> Vec<Program> {
        if os == "macos" {
            return vec![&["pbcopy"]];
        }
        let mut list: Vec<Program> = vec![
            &["xclip", "-selection", "clipboard"],
            &["xsel", "--clipboard", "--input"],
        ];
        if wayland {
            list.insert(0, &["wl-copy"]);
        }
        list
    }
    /// Runs the first installed program, feeding it `input`. Returns its output.
    pub fn run(list: &[Program], input: Option<&str>) -> io::Result<String> {
        for program in list {
            let mut command = Command::new(program[0]);
            command.args(&program[1..]).stderr(Stdio::null());
            // The copy programs leave a background process that owns the text.
            // A captured output would wait for that process to end.
            if input.is_some() {
                command.stdin(Stdio::piped()).stdout(Stdio::null());
            } else {
                command.stdin(Stdio::null()).stdout(Stdio::piped());
            }
            let mut child = match command.spawn() {
                Ok(child) => child,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
                stdin.write_all(text.as_bytes())?;
            }
            let output = child.wait_with_output()?;
            if !output.status.success() {
                return Err(io::Error::other("Clipboard has no text"));
            }
            return String::from_utf8(output.stdout)
                .map_err(|_| io::Error::other("Clipboard text is invalid"));
        }
        Err(io::Error::other(
            "Install wl-clipboard or xclip to copy and paste",
        ))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn wayland_tools_come_first_and_macos_uses_its_own() {
            assert_eq!(readers("macos", false), [&["pbpaste"][..]]);
            assert_eq!(writers("macos", false), [&["pbcopy"][..]]);
            assert_eq!(readers("linux", true)[0][0], "wl-paste");
            assert_eq!(writers("linux", true)[0][0], "wl-copy");
            assert_eq!(readers("linux", false)[0][0], "xclip");
            assert_eq!(writers("linux", false)[0][0], "xclip");
        }

        #[test]
        fn missing_programs_say_what_to_install() {
            let error = run(&[&["sfh3-no-such-program"]], Some("code")).unwrap_err();
            assert!(error.to_string().contains("Install"));
        }
    }
}
#[cfg(not(windows))]
fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
}
#[cfg(not(windows))]
pub fn read() -> io::Result<String> {
    programs::run(&programs::readers(std::env::consts::OS, wayland()), None)
}
#[cfg(not(windows))]
pub fn write(text: &str) -> io::Result<()> {
    programs::run(
        &programs::writers(std::env::consts::OS, wayland()),
        Some(text),
    )
    .map(drop)
}
