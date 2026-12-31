//! Java runtime detection and Adoptium Temurin auto-installer (Java 8, 17, 21).

use crate::http_util::http_agent;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use walkdir::WalkDir;
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstall {
    pub path: String,
    pub major: u32,
    pub raw: String,
}

pub fn parse_java_major(version_output: &str) -> Option<u32> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"version "(\d+)(?:\.(\d+))?"#).unwrap());
    let caps = re.captures(version_output)?;
    let first: u32 = caps.get(1)?.as_str().parse().ok()?;
    if first == 1 {
        if let Some(second) = caps.get(2) {
            return second.as_str().parse().ok();
        }
    }
    Some(first)
}

pub fn probe_java_executable(java_exe: &Path) -> Option<JavaInstall> {
    if !java_exe.is_file() {
        return None;
    }
    let mut cmd = Command::new(java_exe);
    cmd.arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let combined = format!("{stderr}\n{stdout}");
    let major = parse_java_major(&combined)?;
    let first_line = combined.lines().next().unwrap_or("").to_string();
    Some(JavaInstall {
        path: java_exe.to_string_lossy().to_string(),
        major,
        raw: first_line,
    })
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let cand = dir.join(binary);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

pub fn detect_java_installations(runtimes_dir: Option<&Path>) -> Vec<JavaInstall> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Some(rdir) = runtimes_dir {
        if rdir.exists() {
            for e in WalkDir::new(rdir).max_depth(5).into_iter().flatten() {
                if e.file_type().is_file()
                    && e.file_name().to_string_lossy().eq_ignore_ascii_case("javaw.exe")
                {
                    candidates.push(e.path().to_path_buf());
                }
            }
        }
    }

    for bin in ["javaw.exe", "java.exe", "javaw", "java"] {
        if let Some(p) = find_in_path(bin) {
            candidates.push(p);
        }
    }

    for env_var in ["JAVA_HOME", "ProgramFiles", "ProgramFiles(x86)"] {
        let Ok(base) = std::env::var(env_var) else {
            continue;
        };
        let base_path = PathBuf::from(&base);
        if env_var == "JAVA_HOME" {
            candidates.push(base_path.join("bin").join("javaw.exe"));
        } else {
            for vendor in [
                "Java",
                "Eclipse Adoptium",
                "AdoptOpenJDK",
                "Zulu",
                "Microsoft",
                "BellSoft",
            ] {
                let vdir = base_path.join(vendor);
                if vdir.exists() {
                    for e in WalkDir::new(vdir).max_depth(5).into_iter().flatten() {
                        if e.file_type().is_file()
                            && e.file_name().to_string_lossy().eq_ignore_ascii_case("javaw.exe")
                        {
                            candidates.push(e.path().to_path_buf());
                        }
                    }
                }
            }
        }
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut found: Vec<JavaInstall> = Vec::new();
    for cand in candidates {
        let norm = fs::canonicalize(&cand)
            .unwrap_or_else(|_| cand.clone())
            .to_string_lossy()
            .to_ascii_lowercase();
        if !seen.insert(norm) {
            continue;
        }
        if let Some(info) = probe_java_executable(&cand) {
            found.push(info);
        }
    }
    found.sort_by(|a, b| {
        b.major
            .cmp(&a.major)
            .then(is_java_shim(&a.path).cmp(&is_java_shim(&b.path)))
    });
    found
}

/// Oracle puts small relays in `...\Oracle\Java\javapath` that start the real Java as another
/// process. The real one is preferred when both exist.
fn is_java_shim(path: &str) -> bool {
    path.replace('/', "\\").to_ascii_lowercase().contains("\\javapath\\")
}

pub fn select_best_java(
    required_major: u32,
    runtimes_dir: &Path,
    configured_path: &str,
) -> Option<String> {
    if !configured_path.trim().is_empty() {
        if let Some(info) = probe_java_executable(Path::new(configured_path)) {
            if required_major <= 8 && info.major == 8 {
                return Some(info.path);
            }
            if required_major > 8 && info.major >= required_major {
                return Some(info.path);
            }
        }
    }

    let installs = detect_java_installations(Some(runtimes_dir));
    for inst in &installs {
        if inst.major == required_major {
            return Some(inst.path.clone());
        }
    }
    if required_major <= 8 {
        return None;
    }
    for inst in &installs {
        if inst.major >= required_major {
            return Some(inst.path.clone());
        }
    }
    None
}

pub fn install_temurin_jre(
    major_version: u32,
    runtimes_dir: &Path,
    progress_cb: Option<&dyn Fn(&str, usize, usize)>,
) -> Result<String, String> {
    let target_dir = runtimes_dir.join(format!("temurin-{major_version}"));
    if target_dir.exists() {
        for e in WalkDir::new(&target_dir).into_iter().flatten() {
            if e.file_type().is_file()
                && e.file_name().to_string_lossy().eq_ignore_ascii_case("javaw.exe")
            {
                return Ok(e.path().to_string_lossy().to_string());
            }
        }
    }

    let url = format!(
        "https://api.adoptium.net/v3/binary/latest/{major_version}/ga/windows/x64/jre/hotspot/normal/eclipse"
    );
    if let Some(cb) = progress_cb {
        cb(
            &format!("Téléchargement de Java {major_version} (Eclipse Temurin)..."),
            0,
            100,
        );
    }

    let resp = http_agent(120)
        .get(&url)
        .call()
        .map_err(|e| format!("Téléchargement Java {major_version} échoué : {e}"))?;
    let total_size: u64 = resp
        .header("content-length")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    fs::create_dir_all(runtimes_dir).map_err(|e| e.to_string())?;
    let zip_path = runtimes_dir.join(format!("temurin-{major_version}.zip"));
    let mut reader = resp.into_reader();
    let mut out = File::create(&zip_path).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 131072];
    let mut downloaded = 0u64;
    let started = Instant::now();
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        downloaded += n as u64;
        if let Some(cb) = progress_cb {
            if total_size > 0
                && (last_emit.elapsed() >= Duration::from_millis(100) || downloaded >= total_size)
            {
                last_emit = Instant::now();
                let pct = ((downloaded * 90) / total_size).min(90) as usize;
                let mbps = (downloaded as f64 / (1024.0 * 1024.0))
                    / started.elapsed().as_secs_f64().max(0.1);
                cb(
                    &format!("Téléchargement Java {major_version} ({pct}% · {mbps:.1} MB/s)..."),
                    pct,
                    100,
                );
            }
        }
    }
    drop(out);

    if let Some(cb) = progress_cb {
        cb(&format!("Extraction de Java {major_version}..."), 94, 100);
    }

    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    let zfile = File::open(&zip_path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(zfile).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let dest = target_dir.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&dest);
        } else {
            if let Some(p) = dest.parent() {
                let _ = fs::create_dir_all(p);
            }
            let mut f = File::create(&dest).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
        }
    }
    let _ = fs::remove_file(&zip_path);

    for e in WalkDir::new(&target_dir).into_iter().flatten() {
        if e.file_type().is_file()
            && e.file_name().to_string_lossy().eq_ignore_ascii_case("javaw.exe")
        {
            if let Some(cb) = progress_cb {
                cb(&format!("Java {major_version} installé et prêt"), 100, 100);
            }
            return Ok(e.path().to_string_lossy().to_string());
        }
    }
    Err(format!(
        "javaw.exe introuvable après extraction de Java {major_version}"
    ))
}
