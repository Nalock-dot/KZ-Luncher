//! Lets `KZ-Luncher.exe` start without `WebView2Loader.dll` next to it.
//!
//! The GNU toolchain can only link WebView2's loader as a DLL, which Windows would look for before
//! `main` runs. These functions take the place of the imported ones: they load Microsoft's DLL,
//! embedded in the executable, on first use. MSVC builds link the loader statically instead.

use std::ffi::{c_void, OsStr};
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

static LOADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/WebView2Loader.dll"));

type HResult = i32;
/// HRESULT for ERROR_MOD_NOT_FOUND.
const MODULE_NOT_FOUND: HResult = 0x8007_007E_u32 as i32;

/// Write the loader into `dir`, unless the same bytes are already there.
fn unpack(dir: &Path) -> Option<PathBuf> {
    let dest = dir.join("WebView2Loader.dll");
    let up_to_date = || fs::read(&dest).is_ok_and(|bytes| bytes == LOADER);
    if !up_to_date() {
        fs::create_dir_all(dir).ok()?;
        let tmp = dir.join(format!("WebView2Loader.{}.tmp", std::process::id()));
        fs::write(&tmp, LOADER).ok()?;
        if fs::rename(&tmp, &dest).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
    up_to_date().then_some(dest)
}

fn load(path: &Path) -> Option<usize> {
    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain([0]).collect();
    let module = unsafe {
        LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32)
    };
    (!module.is_null()).then_some(module as usize)
}

fn function(name: &std::ffi::CStr) -> Option<unsafe extern "system" fn() -> isize> {
    static MODULE: OnceLock<Option<usize>> = OnceLock::new();
    let module = (*MODULE.get_or_init(|| {
        let data = std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join(".kz-luncher"));
        [data, Some(std::env::temp_dir().join("kz-luncher"))]
            .into_iter()
            .flatten()
            .find_map(|dir| load(&unpack(&dir.join("runtime-webview2"))?))
    }))?;
    unsafe { GetProcAddress(module as _, name.as_ptr().cast()) }
}

/// Define each loader function under its own name and under the `__imp_` name imports go through.
macro_rules! forward {
    ($($name:ident, $imp:ident, $imp_name:literal, ($($arg:ident: $ty:ty),*);)*) => {$(
        #[no_mangle]
        unsafe extern "system" fn $name($($arg: $ty),*) -> HResult {
            const NAME: &std::ffi::CStr =
                match std::ffi::CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => name,
                    Err(_) => panic!("nom de fonction invalide"),
                };
            match function(NAME) {
                Some(f) => {
                    let f: unsafe extern "system" fn($($ty),*) -> HResult = std::mem::transmute(f);
                    f($($arg),*)
                }
                None => MODULE_NOT_FOUND,
            }
        }
        #[export_name = $imp_name]
        static $imp: unsafe extern "system" fn($($ty),*) -> HResult = $name;
    )*};
}

forward! {
    CompareBrowserVersions, IMP_COMPARE, "__imp_CompareBrowserVersions",
        (version1: *const u16, version2: *const u16, result: *mut i32);
    CreateCoreWebView2Environment, IMP_CREATE, "__imp_CreateCoreWebView2Environment",
        (handler: *mut c_void);
    CreateCoreWebView2EnvironmentWithOptions, IMP_CREATE_OPTIONS, "__imp_CreateCoreWebView2EnvironmentWithOptions",
        (browser_folder: *const u16, data_folder: *const u16, options: *mut c_void, handler: *mut c_void);
    GetAvailableCoreWebView2BrowserVersionString, IMP_VERSION, "__imp_GetAvailableCoreWebView2BrowserVersionString",
        (browser_folder: *const u16, version: *mut *mut u16);
    GetAvailableCoreWebView2BrowserVersionStringWithOptions, IMP_VERSION_OPTIONS, "__imp_GetAvailableCoreWebView2BrowserVersionStringWithOptions",
        (browser_folder: *const u16, options: *mut c_void, version: *mut *mut u16);
}
