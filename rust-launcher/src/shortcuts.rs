//! Windows Desktop shortcut (.lnk) generator targeting the native Rust KZ-Luncher.exe.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn safe_shortcut_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
        .take(48)
        .collect();
    if cleaned.is_empty() {
        "Instance".to_string()
    } else {
        cleaned
    }
}

pub fn create_instance_desktop_shortcut(
    instance_id: &str,
    instance_name: &str,
) -> Result<PathBuf, String> {
    if !cfg!(windows) {
        return Err("Les raccourcis Bureau .lnk sont uniquement disponibles sur Windows.".to_string());
    }

    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
    let desktop = PathBuf::from(profile).join("Desktop");
    let _ = fs::create_dir_all(&desktop);
    let lnk_name = format!("KZ - {}.lnk", safe_shortcut_name(instance_name));
    let lnk_path = desktop.join(&lnk_name);

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let work_dir = exe
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    let esc = |s: &str| s.replace('\'', "''");
    let target_s = exe.to_string_lossy();
    let args = format!("--launch \"{instance_id}\"");

    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{}'); \
         $s.TargetPath = '{}'; \
         $s.Arguments = '{}'; \
         $s.WorkingDirectory = '{}'; \
         $s.IconLocation = '{},0'; \
         $s.Save()",
        esc(&lnk_path.to_string_lossy()),
        esc(&target_s),
        esc(&args),
        esc(&work_dir.to_string_lossy()),
        esc(&target_s),
    );

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(lnk_path)
}
