//! Open web links and folders with Windows, without going through a command interpreter.

use std::ffi::OsStr;
use std::path::Path;
use url::Url;

/// Normalize a link coming from the UI. Only `http` and `https` with a host are accepted.
pub fn web_url(raw: &str) -> Option<String> {
    let url = Url::parse(raw.trim()).ok()?;
    let is_web = matches!(url.scheme(), "http" | "https") && url.host_str().is_some();
    is_web.then(|| url.to_string())
}

/// Open a link in the default browser. Anything that is not a web link is ignored.
pub fn open_url(raw: &str) {
    if let Some(url) = web_url(raw) {
        shell_open(OsStr::new(&url));
    }
}

/// Show a folder in the file explorer. Files are refused: "opening" one could run it.
pub fn open_folder(path: &Path) {
    if path.is_dir() {
        shell_open(path.as_os_str());
    }
}

#[cfg(windows)]
fn shell_open(target: &OsStr) {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let file: Vec<u16> = target.encode_wide().chain(Some(0)).collect();
    unsafe {
        let com = CoInitializeEx(
            null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        );
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        if com >= 0 {
            CoUninitialize();
        }
    }
}

#[cfg(not(windows))]
fn shell_open(target: &OsStr) {
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
}
