//! GitHub Releases auto-update checker & self-updater for KZ-Luncher.

use crate::http_util::{get_text, http_agent};
use crate::mojang::download_file;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use zip::ZipArchive;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DISCORD_INVITE_URL: &str = "https://discord.com/invite/K4ZOKU";
const CHECKSUMS_ASSET: &str = "SHA256SUMS.txt";

/// Replaces the launcher once it has closed, retrying while Windows still holds the file. Paths
/// come as environment variables: `cmd` reads this file in the console code page, which would
/// garble the accents of a Windows user name.
const UPDATE_SCRIPT: &str = "@echo off\r\n\
set KZ_TRIES=0\r\n\
:retry\r\n\
\"%SystemRoot%\\System32\\ping.exe\" -n 2 127.0.0.1 >nul\r\n\
copy /Y \"%KZ_NEW%\" \"%KZ_EXE%\" >nul 2>&1 && goto done\r\n\
set /a KZ_TRIES+=1 >nul\r\n\
if %KZ_TRIES% LSS 20 goto retry\r\n\
:done\r\n\
if defined KZ_RELAUNCH start \"\" /D \"%KZ_HOME%\" \"%KZ_EXE%\"\r\n\
del \"%~f0\" >nul 2>&1\r\n";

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

/// `owner/name` made of the characters GitHub allows, nothing that could bend the URL.
pub fn is_valid_repo_slug(slug: &str) -> bool {
    let part_ok = |p: &str| {
        !p.is_empty()
            && p != "."
            && p != ".."
            && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    matches!(slug.split_once('/'), Some((owner, name)) if part_ok(owner) && part_ok(name))
}

/// True only for a file attached to a release of `repo_slug` on github.com.
pub fn is_release_asset_url(repo_slug: &str, url: &str) -> bool {
    let prefix = format!("https://github.com/{repo_slug}/releases/download/").to_ascii_lowercase();
    let low = url.to_ascii_lowercase();
    is_valid_repo_slug(repo_slug)
        && low.starts_with(&prefix)
        && !low.contains("..")
        && !low.contains("%2e")
}

/// Find the hash of `asset_name` in a `SHA256SUMS.txt` (`<hex>  <file>` lines).
pub fn expected_sha256(sums: &str, asset_name: &str) -> Option<String> {
    sums.trim_start_matches('\u{feff}').lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        (name.eq_ignore_ascii_case(asset_name)
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| hash.to_ascii_lowercase())
    })
}

fn file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|e| e.to_string())?;
    Ok(hex::encode(hasher.finalize()))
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
            "checksums_url": "",
            "notes": "",
        })
    };
    if !is_valid_repo_slug(slug) {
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
    let mut checksums_url = String::new();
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
            } else if name.eq_ignore_ascii_case(CHECKSUMS_ASSET) {
                checksums_url = dl.to_string();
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
        "checksums_url": checksums_url,
        "notes": notes,
    })
}

/// Download the latest release of `repo_slug`, check it against the release's SHA256SUMS.txt and
/// schedule a self-replace + relaunch after the current process exits.
///
/// The download address is read from GitHub here: the interface cannot choose it.
pub fn download_and_apply_update(repo_slug: &str) -> Result<Value, String> {
    let slug = repo_slug.trim().trim_matches('/');
    let info = check_github_update(slug, APP_VERSION);
    let field = |key: &str| info.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string();
    if info.get("update_available").and_then(|v| v.as_bool()) != Some(true) {
        return Err("Aucune mise à jour disponible.".to_string());
    }
    let url = field("download_url");
    let sums_url = field("checksums_url");
    if !is_release_asset_url(slug, &url) {
        return Err("Aucun fichier de mise à jour valide dans cette release.".to_string());
    }
    if !is_release_asset_url(slug, &sums_url) {
        return Err(format!(
            "Release sans {CHECKSUMS_ASSET} : mise à jour automatique refusée."
        ));
    }
    let asset_name = url.rsplit('/').next().unwrap_or("").to_string();
    let expected = expected_sha256(&get_text(&sums_url, 20)?, &asset_name)
        .ok_or_else(|| format!("{asset_name} absent de {CHECKSUMS_ASSET} : mise à jour refusée."))?;

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp_dir = std::env::temp_dir().join("kz_luncher_updater");
    let _ = fs::create_dir_all(&tmp_dir);

    let staged_exe: PathBuf = tmp_dir.join("KZ-Luncher-new.exe");
    let is_zip = asset_name.to_ascii_lowercase().ends_with(".zip");
    let downloaded = if is_zip {
        tmp_dir.join("update.zip")
    } else {
        staged_exe.clone()
    };
    // download_file keeps an existing file when it has no SHA-1 to compare: remove the leftovers
    // of a previous update first.
    let _ = fs::remove_file(&staged_exe);
    let _ = fs::remove_file(&downloaded);
    download_file(&url, &downloaded, None, 120)?;
    if file_sha256(&downloaded)? != expected {
        let _ = fs::remove_file(&downloaded);
        return Err("Fichier téléchargé corrompu ou modifié (SHA-256 différent).".to_string());
    }

    if is_zip {
        let file = File::open(&downloaded).map_err(|e| e.to_string())?;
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
    }

    spawn_replace_script(&tmp_dir, &staged_exe, &current_exe, true)
        .map_err(|e| format!("Impossible de lancer le script de mise à jour : {e}"))?;

    Ok(json!({ "restarting": true }))
}

/// Run `UPDATE_SCRIPT` from `work_dir`, without a window.
pub fn spawn_replace_script(
    work_dir: &Path,
    new_exe: &Path,
    current_exe: &Path,
    relaunch: bool,
) -> std::io::Result<Child> {
    fs::write(work_dir.join("apply_update.bat"), UPDATE_SCRIPT)?;
    let mut cmd = Command::new("cmd");
    cmd.args(["/D", "/C", r".\apply_update.bat"])
        .current_dir(work_dir)
        .env("KZ_NEW", new_exe)
        .env("KZ_EXE", current_exe)
        .env("KZ_HOME", current_exe.parent().unwrap_or(work_dir))
        .env_remove("KZ_RELAUNCH")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if relaunch {
        cmd.env("KZ_RELAUNCH", "1");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.spawn()
}
