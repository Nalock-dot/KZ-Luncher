//! Mojang Piston Meta API client, parallel downloader, and SHA-1 verifier.

use crate::http_util::http_agent;
use crate::security::validate_download_url;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
pub const RESOURCES_BASE_URL: &str = "https://resources.download.minecraft.net";
const MANIFEST_CACHE_TTL_SECS: u64 = 1800;
const MAX_DOWNLOAD_BYTES: u64 = 4 * 1024 * 1024 * 1024;

pub type ProgressCb<'a> = &'a (dyn Fn(&str, usize, usize) + Send + Sync);

pub fn get_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

pub fn get_os_arch() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x64"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x86"
    }
}

pub fn check_rules(rules: Option<&[Value]>) -> bool {
    let Some(rules) = rules else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let current_os = get_os_name();
    let current_arch = get_os_arch();
    let mut allowed = false;

    for rule in rules {
        if rule
            .get("features")
            .and_then(|f| f.as_object())
            .map(|m| !m.is_empty())
            .unwrap_or(false)
        {
            continue;
        }
        let action = rule
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("allow");
        let mut matches = true;
        if let Some(os_rule) = rule.get("os").and_then(|v| v.as_object()) {
            if let Some(name) = os_rule.get("name").and_then(|v| v.as_str()) {
                if name != current_os {
                    matches = false;
                }
            }
            if let Some(arch) = os_rule.get("arch").and_then(|v| v.as_str()) {
                if arch != current_arch {
                    matches = false;
                }
            }
        }
        if matches {
            allowed = action == "allow";
        }
    }
    allowed
}

pub fn compute_file_sha1(file_path: &Path) -> Result<String, String> {
    let mut f = File::open(file_path).map_err(|e| e.to_string())?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn verify_sha1(file_path: &Path, expected_sha1: Option<&str>) -> bool {
    if !file_path.exists() {
        return false;
    }
    let Some(expected) = expected_sha1.filter(|s| !s.is_empty()) else {
        return true;
    };
    compute_file_sha1(file_path)
        .map(|h| h.eq_ignore_ascii_case(expected))
        .unwrap_or(false)
}

pub fn download_file(
    url: &str,
    dest: &Path,
    expected_sha1: Option<&str>,
    timeout_secs: u64,
) -> Result<u64, String> {
    validate_download_url(url, false)?;
    if verify_sha1(dest, expected_sha1) {
        return Ok(0);
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let agent = http_agent(timeout_secs);
    let mut last_err = String::new();
    for attempt in 0..3 {
        match agent.get(url).call() {
            Ok(resp) => {
                let mut reader = resp.into_reader();
                let tmp_path = dest.with_file_name(format!(
                    "{}.tmp",
                    dest.file_name().unwrap_or_default().to_string_lossy()
                ));
                let mut out = File::create(&tmp_path).map_err(|e| e.to_string())?;
                let mut buf = [0u8; 65536];
                let mut written = 0u64;
                loop {
                    let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                    if n == 0 {
                        break;
                    }
                    out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                    written += n as u64;
                    if written > MAX_DOWNLOAD_BYTES {
                        drop(out);
                        let _ = fs::remove_file(&tmp_path);
                        return Err(format!("Fichier trop gros refusé ({url})"));
                    }
                }
                drop(out);
                fs::rename(&tmp_path, dest).map_err(|e| e.to_string())?;
                if let Some(exp) = expected_sha1.filter(|s| !s.is_empty()) {
                    if !verify_sha1(dest, Some(exp)) {
                        let _ = fs::remove_file(dest);
                        return Err(format!(
                            "Erreur SHA-1 pour {}",
                            dest.file_name().unwrap_or_default().to_string_lossy()
                        ));
                    }
                }
                return Ok(written);
            }
            Err(e) => {
                last_err = format!("Téléchargement échoué ({url}): {e}");
                if attempt < 2 {
                    std::thread::sleep(Duration::from_millis(350 * (attempt + 1)));
                }
            }
        }
    }
    Err(last_err)
}

pub fn maven_name_to_path(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return name.replace(':', "/") + ".jar";
    }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let classifier = if parts.len() > 3 {
        format!("-{}", parts[3])
    } else {
        String::new()
    };
    format!("{group}/{artifact}/{version}/{artifact}-{version}{classifier}.jar")
}

pub fn maven_artifact_key(name: &str) -> (String, String, String) {
    let parts: Vec<&str> = name.split(':').collect();
    let group = parts.first().copied().unwrap_or("").to_string();
    let artifact = parts.get(1).copied().unwrap_or("").to_string();
    let classifier = parts.get(3).copied().unwrap_or("").to_string();
    (group, artifact, classifier)
}

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub path: PathBuf,
    pub sha1: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MojangClient {
    pub versions_dir: PathBuf,
    pub libraries_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub cache_dir: Option<PathBuf>,
    manifest_cache: Arc<Mutex<Option<Value>>>,
}

impl MojangClient {
    pub fn new(
        versions_dir: PathBuf,
        libraries_dir: PathBuf,
        assets_dir: PathBuf,
        cache_dir: Option<PathBuf>,
    ) -> Self {
        Self {
            versions_dir,
            libraries_dir,
            assets_dir,
            cache_dir,
            manifest_cache: Arc::new(Mutex::new(None)),
        }
    }

    pub fn fetch_version_manifest(&self, force: bool) -> Result<Value, String> {
        if !force {
            if let Ok(guard) = self.manifest_cache.lock() {
                if let Some(v) = guard.as_ref() {
                    return Ok(v.clone());
                }
            }
        }

        let cache_file = self.cache_dir.as_ref().map(|d| d.join("version_manifest_v2.json"));
        if !force {
            if let Some(cf) = &cache_file {
                if let Ok(md) = fs::metadata(cf) {
                    let fresh = md
                        .modified()
                        .ok()
                        .and_then(|m| SystemTime::now().duration_since(m).ok())
                        .map(|d| d.as_secs() < MANIFEST_CACHE_TTL_SECS)
                        .unwrap_or(false);
                    if fresh {
                        if let Ok(txt) = fs::read_to_string(cf) {
                            if let Ok(val) = serde_json::from_str::<Value>(&txt) {
                                if let Ok(mut g) = self.manifest_cache.lock() {
                                    *g = Some(val.clone());
                                }
                                return Ok(val);
                            }
                        }
                    }
                }
            }
        }

        match http_agent(15).get(VERSION_MANIFEST_URL).call() {
            Ok(resp) => {
                let data = resp
                    .into_json::<Value>()
                    .map_err(|e| format!("Manifest Mojang invalide : {e}"))?;
                if let Ok(mut g) = self.manifest_cache.lock() {
                    *g = Some(data.clone());
                }
                if let Some(cf) = &cache_file {
                    if let Some(p) = cf.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    if let Ok(s) = serde_json::to_string(&data) {
                        let _ = fs::write(cf, s);
                    }
                }
                Ok(data)
            }
            Err(e) => {
                if let Some(cf) = &cache_file {
                    if let Ok(txt) = fs::read_to_string(cf) {
                        if let Ok(val) = serde_json::from_str::<Value>(&txt) {
                            if let Ok(mut g) = self.manifest_cache.lock() {
                                *g = Some(val.clone());
                            }
                            return Ok(val);
                        }
                    }
                }
                Err(format!("Impossible de joindre Mojang : {e}"))
            }
        }
    }

    pub fn list_versions(&self, include_snapshots: bool) -> Result<Vec<Value>, String> {
        let manifest = self.fetch_version_manifest(false)?;
        let mut out = Vec::new();
        if let Some(arr) = manifest.get("versions").and_then(|v| v.as_array()) {
            for entry in arr {
                let v_type = entry.get("type").and_then(|v| v.as_str()).unwrap_or("");
                if v_type == "release" || (include_snapshots && v_type == "snapshot") {
                    out.push(json!({
                        "id": entry.get("id").and_then(|v| v.as_str()).unwrap_or(""),
                        "type": v_type,
                        "releaseTime": entry.get("releaseTime").and_then(|v| v.as_str()).unwrap_or(""),
                        "url": entry.get("url").and_then(|v| v.as_str()).unwrap_or(""),
                    }));
                }
            }
        }
        Ok(out)
    }

    pub fn get_version_json(&self, version_id: &str) -> Result<Value, String> {
        let version_dir = self.versions_dir.join(version_id);
        let json_path = version_dir.join(format!("{version_id}.json"));
        if json_path.exists() {
            let txt = fs::read_to_string(&json_path).map_err(|e| e.to_string())?;
            return serde_json::from_str::<Value>(&txt).map_err(|e| e.to_string());
        }

        let manifest = self.fetch_version_manifest(false)?;
        let target_url = manifest
            .get("versions")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter().find(|e| {
                    e.get("id").and_then(|v| v.as_str()) == Some(version_id)
                })
            })
            .and_then(|e| e.get("url").and_then(|v| v.as_str()))
            .ok_or_else(|| format!("Version Minecraft introuvable : {version_id}"))?;

        let data: Value = http_agent(15)
            .get(target_url)
            .call()
            .map_err(|e| format!("Téléchargement profil {version_id} impossible : {e}"))?
            .into_json()
            .map_err(|e| e.to_string())?;
        fs::create_dir_all(&version_dir).map_err(|e| e.to_string())?;
        if let Ok(s) = serde_json::to_string_pretty(&data) {
            let _ = fs::write(&json_path, s);
        }
        Ok(data)
    }

    pub fn collect_download_tasks(
        &self,
        version_data: &Value,
        base_version_id: Option<&str>,
    ) -> Result<Vec<DownloadTask>, String> {
        let mut tasks = Vec::new();
        let client_version_id = base_version_id
            .or_else(|| version_data.get("id").and_then(|v| v.as_str()))
            .unwrap_or("unknown");

        // 1. Client JAR
        if let Some(client_dl) = version_data.pointer("/downloads/client") {
            if let Some(url) = client_dl.get("url").and_then(|v| v.as_str()) {
                let client_jar = self
                    .versions_dir
                    .join(client_version_id)
                    .join(format!("{client_version_id}.jar"));
                tasks.push(DownloadTask {
                    url: url.to_string(),
                    path: client_jar,
                    sha1: client_dl
                        .get("sha1")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                });
            }
        }

        // 2. Libraries & Natives
        let os_name = get_os_name();
        let arch_bits = if get_os_arch() == "x64" { "64" } else { "32" };
        if let Some(libs) = version_data.get("libraries").and_then(|v| v.as_array()) {
            for lib in libs {
                let rules = lib.get("rules").and_then(|v| v.as_array()).map(|a| a.as_slice());
                if !check_rules(rules) {
                    continue;
                }
                let downloads = lib.get("downloads");
                let artifact = downloads.and_then(|d| d.get("artifact"));
                if let Some(art) = artifact {
                    if let (Some(url), Some(path)) = (
                        art.get("url").and_then(|v| v.as_str()),
                        art.get("path").and_then(|v| v.as_str()),
                    ) {
                        tasks.push(DownloadTask {
                            url: url.to_string(),
                            path: self.libraries_dir.join(path),
                            sha1: art
                                .get("sha1")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string()),
                        });
                    }
                }

                if let Some(nat_template) = lib
                    .get("natives")
                    .and_then(|n| n.get(os_name))
                    .and_then(|v| v.as_str())
                {
                    let native_key = nat_template.replace("${arch}", arch_bits);
                    if let Some(nat_dl) = downloads
                        .and_then(|d| d.get("classifiers"))
                        .and_then(|c| c.get(&native_key))
                    {
                        if let (Some(url), Some(path)) = (
                            nat_dl.get("url").and_then(|v| v.as_str()),
                            nat_dl.get("path").and_then(|v| v.as_str()),
                        ) {
                            tasks.push(DownloadTask {
                                url: url.to_string(),
                                path: self.libraries_dir.join(path),
                                sha1: nat_dl
                                    .get("sha1")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string()),
                            });
                        }
                    }
                }

                // Third-party Maven libraries (Fabric / Quilt)
                if artifact.is_none() {
                    if let (Some(name), Some(base_url)) = (
                        lib.get("name").and_then(|v| v.as_str()),
                        lib.get("url").and_then(|v| v.as_str()),
                    ) {
                        let maven_path = maven_name_to_path(name);
                        let clean_base = base_url.trim_end_matches('/');
                        tasks.push(DownloadTask {
                            url: format!("{clean_base}/{maven_path}"),
                            path: self.libraries_dir.join(&maven_path),
                            sha1: None,
                        });
                    }
                }
            }
        }

        // 3. Asset Index & Objects
        if let Some(asset_index) = version_data.get("assetIndex") {
            if let (Some(index_id), Some(index_url)) = (
                asset_index.get("id").and_then(|v| v.as_str()),
                asset_index.get("url").and_then(|v| v.as_str()),
            ) {
                let index_path = self.assets_dir.join("indexes").join(format!("{index_id}.json"));
                let expected = asset_index.get("sha1").and_then(|v| v.as_str());
                download_file(index_url, &index_path, expected, 30)?;
                let txt = fs::read_to_string(&index_path).map_err(|e| e.to_string())?;
                let index_data: Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
                if let Some(objs) = index_data.get("objects").and_then(|v| v.as_object()) {
                    for obj in objs.values() {
                        if let Some(obj_hash) = obj.get("hash").and_then(|v| v.as_str()) {
                            if obj_hash.len() >= 2 {
                                let prefix = &obj_hash[..2];
                                tasks.push(DownloadTask {
                                    url: format!("{RESOURCES_BASE_URL}/{prefix}/{obj_hash}"),
                                    path: self.assets_dir.join("objects").join(prefix).join(obj_hash),
                                    sha1: Some(obj_hash.to_string()),
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(tasks)
    }

    pub fn ensure_version_files(
        &self,
        version_data: &Value,
        base_version_id: Option<&str>,
        progress_cb: Option<ProgressCb<'_>>,
        max_workers: usize,
    ) -> Result<(), String> {
        if let Some(cb) = progress_cb {
            cb("Vérification de l'intégrité des fichiers (SHA-1)...", 0, 1);
        }

        let tasks = self.collect_download_tasks(version_data, base_version_id)?;
        let pending: Vec<DownloadTask> = tasks
            .into_iter()
            .filter(|t| !verify_sha1(&t.path, t.sha1.as_deref()))
            .collect();
        let total = pending.len();

        if total == 0 {
            if let Some(cb) = progress_cb {
                cb("Tous les fichiers sont vérifiés et prêts", 1, 1);
            }
            return Ok(());
        }

        let workers = max_workers.clamp(1, 16).min(total);
        let next_idx = Arc::new(AtomicUsize::new(0));
        let completed = Arc::new(AtomicUsize::new(0));
        let total_bytes = Arc::new(AtomicU64::new(0));
        let first_err: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let started = Instant::now();

        std::thread::scope(|s| {
            for _ in 0..workers {
                let pending_ref = &pending;
                let next_idx = Arc::clone(&next_idx);
                let completed = Arc::clone(&completed);
                let total_bytes = Arc::clone(&total_bytes);
                let first_err = Arc::clone(&first_err);
                let last_emit = Arc::clone(&last_emit);

                s.spawn(move || loop {
                    if first_err.lock().map(|g| g.is_some()).unwrap_or(false) {
                        return;
                    }
                    let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                    if idx >= pending_ref.len() {
                        return;
                    }
                    let task = &pending_ref[idx];
                    match download_file(&task.url, &task.path, task.sha1.as_deref(), 30) {
                        Ok(written) => {
                            let bytes = total_bytes.fetch_add(written, Ordering::Relaxed) + written;
                            let done = completed.fetch_add(1, Ordering::Relaxed) + 1;
                            if let Some(cb) = progress_cb {
                                let should_emit = done == total
                                    || last_emit
                                        .lock()
                                        .map(|mut t| {
                                            if t.elapsed() >= Duration::from_millis(80) {
                                                *t = Instant::now();
                                                true
                                            } else {
                                                false
                                            }
                                        })
                                        .unwrap_or(false);
                                if should_emit {
                                    let elapsed = started.elapsed().as_secs_f64().max(0.1);
                                    let mbps = (bytes as f64 / (1024.0 * 1024.0)) / elapsed;
                                    let speed = if mbps >= 0.1 {
                                        format!(" · {mbps:.1} MB/s")
                                    } else {
                                        String::new()
                                    };
                                    let fname = task
                                        .path
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("fichier");
                                    cb(
                                        &format!("Téléchargement ({done}/{total}){speed} — {fname}"),
                                        done,
                                        total,
                                    );
                                }
                            }
                        }
                        Err(err) => {
                            if let Ok(mut g) = first_err.lock() {
                                if g.is_none() {
                                    *g = Some(err);
                                }
                            }
                            return;
                        }
                    }
                });
            }
        });

        if let Some(err) = first_err.lock().ok().and_then(|mut g| g.take()) {
            return Err(err);
        }
        Ok(())
    }
}
