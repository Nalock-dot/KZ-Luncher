//! GitHub Releases auto-update checker & self-updater for KZ-Luncher.

use crate::http_util::http_agent;
use crate::mojang::download_file;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Command;
use zip::ZipArchive;

pub const APP_VERSION: &str = "2.0.0";
pub const DISCORD_INVITE_URL: &str = "https://discord.com/invite/K4ZOKU";

pub fn parse_semver(version_str: &str) -> Vec<u32> {
    let clean = version_str
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('-')
        .next()
        .unwrap_or("");
    let parts: Vec<u32> = clean
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect();
    if parts.is_empty() {
        vec![0]
    } else {
        parts
    }
}

pub fn check_github_update(repo_slug: &str, current_version: &str) -> Value {
    let slug = repo_slug.trim().trim_matches('/');
    let base = || {
        json!({
            "current_version": current_version,
            "latest_version": current_version,
            "update_available": false,
            "release_url": "",
            "download_url": "",
            "notes": "",
        })
    };
    if slug.is_empty() || !slug.contains('/') {
        return base();
    }

    let url = format!("https://api.github.com/repos/{slug}/releases/latest");
    let Ok(resp) = http_agent(8).get(&url).call() else {
        return base();
    };
    if resp.status() != 200 {
        return base();
    }
    let Ok(data) = resp.into_json::<Value>() else {
        return base();
    };
    let latest_tag = data
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if latest_tag.is_empty() {
        return base();
    }

    let is_newer = parse_semver(latest_tag) > parse_semver(current_version);
    let notes: String = data
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(500)
        .collect();

    // Find best downloadable asset (.exe preferred, fallback portable .zip)
    let mut exe_url = String::new();
    let mut zip_url = String::new();
    if let Some(assets) = data.get("assets").and_then(|v| v.as_array()) {
        for a in assets {
            let name = a
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let dl = a
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if name.ends_with(".exe") && !name.contains("setup") {
                exe_url = dl.to_string();
            } else if name.ends_with(".zip") && name.contains("portable") {
                zip_url = dl.to_string();
            }
        }
    }
    let download_url = if !exe_url.is_empty() { exe_url } else { zip_url };

    json!({
        "current_version": current_version,
        "latest_version": latest_tag.trim_start_matches(['v', 'V']),
        "update_available": is_newer,
        "release_url": data.get("html_url").and_then(|v| v.as_str()).unwrap_or(""),
        "download_url": download_url,
        "notes": notes,
    })
}

/// Download a newer KZ-Luncher.exe (or extract it from the portable ZIP) and schedule a clean
/// self-replace + relaunch after the current process exits.
pub fn download_and_apply_update(download_url: &str) -> Result<Value, String> {
    let url = download_url.trim();
    if url.is_empty() {
        return Err("Aucune URL de téléchargement disponible pour cette release.".to_string());
    }
    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp_dir = std::env::temp_dir().join("kz_luncher_updater");
    let _ = fs::create_dir_all(&tmp_dir);

    let staged_exe: PathBuf = tmp_dir.join("KZ-Luncher-new.exe");
    if url.to_ascii_lowercase().ends_with(".zip") {
        let zip_path = tmp_dir.join("update.zip");
        download_file(url, &zip_path, None, 120)?;
        let file = File::open(&zip_path).map_err(|e| e.to_string())?;
        let mut zf = ZipArchive::new(file).map_err(|e| format!("Archive invalide : {e}"))?;
        let mut found = false;
        for i in 0..zf.len() {
            let mut entry = zf.by_index(i).map_err(|e| e.to_string())?;
            if entry.name().to_ascii_lowercase().ends_with("kz-luncher.exe") {
                let mut out = File::create(&staged_exe).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                found = true;
                break;
            }
        }
        if !found {
            return Err("KZ-Luncher.exe introuvable dans l'archive de mise à jour.".to_string());
        }
    } else {
        download_file(url, &staged_exe, None, 120)?;
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let bat_path = tmp_dir.join("apply_update.bat");
        let cur = current_exe.to_string_lossy();
        let src = staged_exe.to_string_lossy();
        let script = format!(
            "@echo off\r\ntimeout /t 2 /nobreak >nul\r\ncopy /Y \"{src}\" \"{cur}\" >nul\r\nstart \"\" \"{cur}\"\r\ndel \"%~f0\" >nul 2>&1\r\n"
        );
        fs::write(&bat_path, script).map_err(|e| e.to_string())?;
        Command::new("cmd")
            .args(["/C", &bat_path.to_string_lossy()])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| format!("Impossible de lancer le script de mise à jour : {e}"))?;
    }

    Ok(json!({ "restarting": true }))
}
