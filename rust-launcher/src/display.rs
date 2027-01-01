//! Screen refresh rate and graphics card choice (Windows).

use std::path::{Path, PathBuf};

/// Refresh rate of the main screen, in Hz.
#[cfg(windows)]
pub fn primary_refresh_rate() -> Option<u32> {
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
    let mut mode: DEVMODEW = unsafe { std::mem::zeroed() };
    mode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
    let ok = unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut mode) } != 0;
    // 0 and 1 mean "hardware default".
    (ok && mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency)
}

#[cfg(not(windows))]
pub fn primary_refresh_rate() -> Option<u32> {
    None
}

/// The program that will really run: Oracle's "javapath" shortcut starts another Java.
fn real_java(java_exe: &Path) -> PathBuf {
    let is_install = java_exe
        .parent()
        .and_then(|bin| bin.parent())
        .is_some_and(|home| home.join("lib").is_dir());
    if is_install {
        return java_exe.to_path_buf();
    }
    let mut cmd = std::process::Command::new(java_exe);
    cmd.args(["-XshowSettings:properties", "-version"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let text = cmd.output().map(|o| String::from_utf8_lossy(&o.stderr).to_string()).unwrap_or_default();
    java_home_in(&text)
        .zip(java_exe.file_name())
        .map(|(home, name)| home.join("bin").join(name))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| java_exe.to_path_buf())
}

pub fn java_home_in(settings: &str) -> Option<PathBuf> {
    let line = settings.lines().find_map(|l| l.trim().strip_prefix("java.home = "))?;
    Some(PathBuf::from(line.trim()))
}

const FAST_GPU: &str = "GpuPreference=2;";
/// Java paths this launcher added to the Windows graphics settings, one per line.
const GPU_RECORD: &str = "graphics-java.txt";

/// Windows graphics settings: one value per program, under the current user.
#[cfg(windows)]
mod gpu_registry {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    use windows_sys::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s).encode_wide().chain([0]).collect()
    }

    fn key() -> Vec<u16> {
        wide("Software\\Microsoft\\DirectX\\UserGpuPreferences")
    }

    pub fn exists(program: &str) -> bool {
        unsafe { RegGetValueW(HKEY_CURRENT_USER, key().as_ptr(), wide(program).as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), null_mut()) == 0 }
    }

    pub fn get(program: &str) -> Option<String> {
        let mut text = [0u16; 256];
        let mut bytes = std::mem::size_of_val(&text) as u32;
        let status = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, key().as_ptr(), wide(program).as_ptr(), RRF_RT_REG_SZ, null_mut(), text.as_mut_ptr().cast(), &mut bytes)
        };
        let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
        (status == 0).then(|| String::from_utf16_lossy(&text[..end]))
    }

    pub fn set(program: &str, value: &str) -> bool {
        let data = wide(value);
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key().as_ptr(), wide(program).as_ptr(), REG_SZ, data.as_ptr().cast(), (data.len() * 2) as u32) == 0 }
    }

    pub fn delete(program: &str) -> bool {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key().as_ptr(), wide(program).as_ptr()) == 0 }
    }
}

#[cfg(not(windows))]
mod gpu_registry {
    pub fn exists(_program: &str) -> bool { true }
    pub fn get(_program: &str) -> Option<String> { None }
    pub fn set(_program: &str, _value: &str) -> bool { false }
    pub fn delete(_program: &str) -> bool { false }
}

/// Ask Windows to run this Java on the fastest graphics card (laptops often have two).
/// Only call it once the player agreed. A choice already made in the Windows settings is kept.
/// Returns true when the choice was just made.
pub fn prefer_fast_gpu(java_exe: &Path, root_dir: &Path) -> bool {
    let program = real_java(java_exe).to_string_lossy().to_string();
    if gpu_registry::exists(&program) {
        return false;
    }
    // Written first: a change that cannot be undone later must not be made.
    let record = root_dir.join(GPU_RECORD);
    let mut lines = std::fs::read_to_string(&record).unwrap_or_default();
    if !lines.lines().any(|l| l == program) {
        lines.push_str(&program);
        lines.push('\n');
        if std::fs::write(&record, lines).is_err() {
            return false;
        }
    }
    gpu_registry::set(&program, FAST_GPU)
}

/// Undo what `prefer_fast_gpu` did, except where the player has changed the choice since.
pub fn undo_fast_gpu(root_dir: &Path) {
    let record = root_dir.join(GPU_RECORD);
    let Ok(lines) = std::fs::read_to_string(&record) else { return };
    let mut all_done = true;
    for program in lines.lines().filter(|l| !l.is_empty()) {
        if gpu_registry::get(program).as_deref() == Some(FAST_GPU) {
            all_done &= gpu_registry::delete(program);
        }
    }
    if all_done {
        let _ = std::fs::remove_file(&record);
    }
}
