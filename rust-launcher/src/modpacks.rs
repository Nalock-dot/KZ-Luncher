//! Modrinth .mrpack Modpack installer & exporter (from Modrinth API or local .mrpack archive).

use crate::instances::{GameInstance, InstanceManager};
use crate::modrinth::{get_best_project_version, lookup_files_by_sha1};
use crate::mojang::{compute_file_sha1, download_file, ProgressCb};
use crate::security::{
    check_unpacked_size, copy_limited, is_safe_filename, safe_relative_path, scan_mod_jar,
    validate_download_url, JarScanResult,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const MAX_PACK_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_INDEX_BYTES: u64 = 32 * 1024 * 1024;

/// Destination of an `overrides/` entry relative to the game folder, `None` for folder entries.
fn override_path(member: &str, strip_prefix: &str) -> Result<Option<PathBuf>, String> {
    let rel = member
        .strip_prefix(strip_prefix)
        .unwrap_or(member)
        .trim_start_matches(['/', '\\']);
    if rel.is_empty() || member.ends_with('/') {
        return Ok(None);
    }
    safe_relative_path(rel)
        .map(Some)
        .ok_or_else(|| format!("Chemin interdit dans l'archive : {member}"))
}

fn safe_extract_member(
    zf: &mut ZipArchive<File>,
    member: &str,
    target_root: &Path,
    strip_prefix: &str,
    max_bytes: u64,
) -> Result<u64, String> {
    let Some(rel) = override_path(member, strip_prefix)? else {
        return Ok(0);
    };
    let dest = target_root.join(rel);
    if let Some(p) = dest.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let src = zf.by_name(member).map_err(|e| e.to_string())?;
    let mut dst = File::create(&dest).map_err(|e| e.to_string())?;
    copy_limited(src, &mut dst, max_bytes).map_err(|e| format!("{member} : {e}"))
}

/// Suspicious mods of a freshly installed pack. A pack can ship any `.jar`, not only files
/// published on Modrinth.
fn scan_pack_jars(game_dir: &Path) -> Vec<JarScanResult> {
    let jars: Vec<PathBuf> = WalkDir::new(game_dir)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("jar")))
        .collect();
    let next = AtomicUsize::new(0);
    let alerts = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..8usize.min(jars.len()) {
            s.spawn(|| {
                while let Some(jar) = jars.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let scan = scan_mod_jar(jar);
                    if !scan.safe {
                        alerts.lock().unwrap().push(scan);
                    }
                }
            });
        }
    });
    let mut alerts = alerts.into_inner().unwrap();
    alerts.sort_by(|a, b| a.filename.cmp(&b.filename));
    alerts
}

pub fn install_mrpack_file(
    mrpack_path: &Path,
    instances: &InstanceManager,
    custom_name: &str,
    progress_cb: Option<ProgressCb<'_>>,
) -> Result<Value, String> {
    if !mrpack_path.exists() {
        return Err(format!("Fichier introuvable : {}", mrpack_path.display()));
    }

    let file = File::open(mrpack_path).map_err(|e| e.to_string())?;
    let mut zf = ZipArchive::new(file).map_err(|e| format!("Archive .mrpack invalide : {e}"))?;

    let mut index_str = String::new();
    {
        let idx_entry = zf
            .by_name("modrinth.index.json")
            .map_err(|_| "Archive .mrpack invalide (modrinth.index.json manquant).".to_string())?;
        idx_entry
            .take(MAX_INDEX_BYTES)
            .read_to_string(&mut index_str)
            .map_err(|e| e.to_string())?;
    }
    let index: Value = serde_json::from_str(&index_str).map_err(|e| e.to_string())?;
    let deps = index
        .get("dependencies")
        .and_then(|v| v.as_object())
        .ok_or("Dépendances manquantes dans le modpack.")?;
    let mc_version = deps
        .get("minecraft")
        .and_then(|v| v.as_str())
        .ok_or("Version Minecraft manquante dans le modpack.")?;

    let (loader, loader_version) = if let Some(v) = deps.get("fabric-loader").and_then(|v| v.as_str()) {
        ("fabric", v)
    } else if let Some(v) = deps.get("quilt-loader").and_then(|v| v.as_str()) {
        ("quilt", v)
    } else if let Some(v) = deps.get("neoforge").and_then(|v| v.as_str()) {
        ("neoforge", v)
    } else if let Some(v) = deps.get("forge").and_then(|v| v.as_str()) {
        ("forge", v)
    } else {
        ("vanilla", "")
    };

    let pack_name = if !custom_name.trim().is_empty() {
        custom_name.trim().to_string()
    } else {
        index
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                mrpack_path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            })
    };

    let source_name = mrpack_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    // Validate everything the pack wants to write before creating anything on disk:
    // a rejected pack must leave no instance behind.
    check_unpacked_size(&mut zf, MAX_PACK_BYTES)?;
    if !is_safe_filename(mc_version) || (!loader_version.is_empty() && !is_safe_filename(loader_version)) {
        return Err("Version Minecraft ou loader invalide dans le modpack.".to_string());
    }
    let mut planned: Vec<(String, PathBuf, Option<String>)> = Vec::new();
    if let Some(files) = index.get("files").and_then(|v| v.as_array()) {
        for entry in files {
            if entry.pointer("/env/client").and_then(|v| v.as_str()) == Some("unsupported") {
                continue;
            }
            let Some(url) = entry
                .get("downloads")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
            else {
                continue;
            };
            let Some(raw_path) = entry.get("path").and_then(|v| v.as_str()) else {
                continue;
            };
            let rel = safe_relative_path(raw_path)
                .ok_or_else(|| format!("Chemin interdit dans le modpack : {raw_path}"))?;
            validate_download_url(url, true)?;
            let sha1 = entry
                .pointer("/hashes/sha1")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            planned.push((url.to_string(), rel, sha1));
        }
    }
    let member_names: Vec<String> = (0..zf.len())
        .filter_map(|i| zf.by_index(i).ok().map(|f| f.name().to_string()))
        .collect();
    for member in &member_names {
        for prefix in ["overrides/", "client-overrides/"] {
            if member.starts_with(prefix) {
                override_path(member, prefix)?;
            }
        }
    }

    let mut created = instances.create_instance(
        &pack_name,
        mc_version,
        loader,
        "cube",
        0,
        "#10b981",
        loader_version,
        &source_name,
    )?;
    let inst_id = created
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or("ID instance manquant")?
        .to_string();
    match fill_pack_instance(&mut zf, &member_names, planned, &pack_name, instances, &inst_id, progress_cb) {
        Ok(alerts) => {
            created["security_alerts"] = json!(alerts);
            Ok(created)
        }
        Err(e) => {
            // Half a modpack does not start: do not leave it in the list.
            instances.delete_instance(&inst_id);
            Err(e)
        }
    }
}

/// Download and unpack a validated pack into its new instance, then return its suspicious mods.
fn fill_pack_instance(
    zf: &mut ZipArchive<File>,
    member_names: &[String],
    planned: Vec<(String, PathBuf, Option<String>)>,
    pack_name: &str,
    instances: &InstanceManager,
    inst_id: &str,
    progress_cb: Option<ProgressCb<'_>>,
) -> Result<Vec<JarScanResult>, String> {
    let game_dir = instances.instance_game_dir(inst_id);
    let manifest = instances
        .get_instance(inst_id)
        .ok_or("Instance introuvable après sa création.")?;

    let tasks: Vec<(String, PathBuf, Option<String>)> = planned
        .into_iter()
        .map(|(url, rel, sha1)| (url, game_dir.join(rel), sha1))
        .collect();

    let total = tasks.len();
    if let Some(cb) = progress_cb {
        cb(
            &format!("Téléchargement du modpack {pack_name} ({total} fichiers)..."),
            0,
            total.max(1),
        );
    }

    if total > 0 {
        let workers = 12usize.min(total);
        let next_idx = Arc::new(AtomicUsize::new(0));
        let completed = Arc::new(AtomicUsize::new(0));
        let first_err: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

        std::thread::scope(|s| {
            for _ in 0..workers {
                let tasks_ref = &tasks;
                let next_idx = Arc::clone(&next_idx);
                let completed = Arc::clone(&completed);
                let first_err = Arc::clone(&first_err);
                s.spawn(move || loop {
                    if first_err.lock().map(|g| g.is_some()).unwrap_or(false) {
                        return;
                    }
                    let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                    if idx >= tasks_ref.len() {
                        return;
                    }
                    let (url, path, sha1) = &tasks_ref[idx];
                    match download_file(url, path, sha1.as_deref(), 30) {
                        Ok(_) => {
                            let done = completed.fetch_add(1, Ordering::Relaxed) + 1;
                            if let Some(cb) = progress_cb {
                                let fname = path.file_name().unwrap_or_default().to_string_lossy();
                                cb(
                                    &format!("Modpack {pack_name} ({done}/{total}) : {fname}"),
                                    done,
                                    total,
                                );
                            }
                        }
                        Err(e) => {
                            if let Ok(mut g) = first_err.lock() {
                                if g.is_none() {
                                    *g = Some(e);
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
    }

    if let Some(cb) = progress_cb {
        cb(
            &format!("Extraction des configurations ({pack_name})..."),
            total.max(1),
            total.max(1),
        );
    }
    let mut remaining = MAX_PACK_BYTES;
    for member in member_names {
        for prefix in ["overrides/", "client-overrides/"] {
            if member.starts_with(prefix) {
                remaining -= safe_extract_member(zf, member, &game_dir, prefix, remaining)?;
            }
        }
    }
    // A pack may ship its own `instance.json`: the launcher's version always wins.
    instances.save_instance(&manifest)?;

    if let Some(cb) = progress_cb {
        cb(&format!("Analyse des mods ({pack_name})..."), total.max(1), total.max(1));
    }
    Ok(scan_pack_jars(&game_dir))
}

pub fn install_modrinth_modpack(
    project_id: &str,
    title: &str,
    instances: &InstanceManager,
    cache_dir: &Path,
    progress_cb: Option<ProgressCb<'_>>,
) -> Result<Value, String> {
    if let Some(cb) = progress_cb {
        cb(&format!("Récupération du modpack {title}..."), 0, 100);
    }
    let chosen = get_best_project_version(project_id, "", "", "modpack")?;
    let files = chosen
        .get("files")
        .and_then(|v| v.as_array())
        .ok_or("Aucun fichier .mrpack trouvé pour ce modpack.")?;
    let primary = files
        .iter()
        .find(|f| f.get("primary").and_then(|v| v.as_bool()).unwrap_or(false))
        .or_else(|| files.first())
        .ok_or("Aucun fichier .mrpack trouvé pour ce modpack.")?;

    let filename = primary
        .get("filename")
        .and_then(|v| v.as_str())
        .ok_or("Nom .mrpack manquant")?;
    if !is_safe_filename(filename) {
        return Err("Nom de fichier .mrpack refusé.".to_string());
    }
    let url = primary
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or("URL .mrpack manquante")?;
    let sha1 = primary.pointer("/hashes/sha1").and_then(|v| v.as_str());

    let mrpack_path = cache_dir.join("modpacks").join(filename);
    download_file(url, &mrpack_path, sha1, 60)?;

    install_mrpack_file(&mrpack_path, instances, title, progress_cb)
}

pub fn export_instance_mrpack(
    instance: &GameInstance,
    game_dir: &Path,
    dest_path: &Path,
    resolve_modrinth: bool,
) -> Result<Value, String> {
    let mut deps = Map::new();
    deps.insert("minecraft".into(), Value::from(instance.mc_version.clone()));
    if instance.loader == "fabric" && !instance.loader_version.is_empty() {
        deps.insert(
            "fabric-loader".into(),
            Value::from(instance.loader_version.clone()),
        );
    } else if instance.loader == "quilt" && !instance.loader_version.is_empty() {
        deps.insert(
            "quilt-loader".into(),
            Value::from(instance.loader_version.clone()),
        );
    } else if instance.loader == "neoforge" && !instance.loader_version.is_empty() {
        deps.insert(
            "neoforge".into(),
            Value::from(instance.loader_version.clone()),
        );
    } else if instance.loader == "forge" && !instance.loader_version.is_empty() {
        deps.insert(
            "forge".into(),
            Value::from(instance.loader_version.clone()),
        );
    }

    let mods_dir = game_dir.join("mods");
    let mut jar_files: Vec<PathBuf> = fs::read_dir(&mods_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jar"))
        .collect();
    jar_files.sort();

    let mut sha1_map: HashMap<String, PathBuf> = HashMap::new();
    for j in &jar_files {
        if let Ok(h) = compute_file_sha1(j) {
            sha1_map.insert(h, j.clone());
        }
    }

    let matched = if resolve_modrinth && !sha1_map.is_empty() {
        let hashes: Vec<String> = sha1_map.keys().cloned().collect();
        lookup_files_by_sha1(&hashes)
    } else {
        HashMap::new()
    };

    let mut index_files = Vec::new();
    let mut override_jars = Vec::new();

    for (sha1_hex, jar_path) in &sha1_map {
        let matched_file = matched.get(sha1_hex).and_then(|ver| {
            ver.get("files").and_then(|v| v.as_array()).and_then(|arr| {
                arr.iter().find(|f| {
                    f.pointer("/hashes/sha1")
                        .and_then(|v| v.as_str())
                        .map(|s| s.eq_ignore_ascii_case(sha1_hex))
                        .unwrap_or(false)
                })
            })
        });
        if let Some(fobj) = matched_file {
            if let Some(url) = fobj.get("url").and_then(|v| v.as_str()) {
                let file_size = fs::metadata(jar_path).map(|m| m.len()).unwrap_or(0);
                let hashes = fobj
                    .get("hashes")
                    .cloned()
                    .unwrap_or_else(|| json!({"sha1": sha1_hex}));
                index_files.push(json!({
                    "path": format!("mods/{}", jar_path.file_name().unwrap_or_default().to_string_lossy()),
                    "hashes": hashes,
                    "env": {"client": "required", "server": "optional"},
                    "downloads": [url],
                    "fileSize": file_size,
                }));
                continue;
            }
        }
        override_jars.push(jar_path.clone());
    }

    let index_payload = json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1.0.0",
        "name": instance.name,
        "summary": format!("Exported from KZ-Luncher ({} {})", instance.mc_version, instance.loader),
        "files": index_files,
        "dependencies": deps,
    });

    if let Some(p) = dest_path.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let file = File::create(dest_path).map_err(|e| e.to_string())?;
    let mut zf = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    zf.start_file("modrinth.index.json", opts)
        .map_err(|e| e.to_string())?;
    let idx_bytes = serde_json::to_string_pretty(&index_payload).map_err(|e| e.to_string())?;
    zf.write_all(idx_bytes.as_bytes()).map_err(|e| e.to_string())?;

    for jar_path in &override_jars {
        let name = format!(
            "overrides/mods/{}",
            jar_path.file_name().unwrap_or_default().to_string_lossy()
        );
        if zf.start_file(name, opts).is_ok() {
            if let Ok(raw) = fs::read(jar_path) {
                let _ = zf.write_all(&raw);
            }
        }
    }

    let opts_file = game_dir.join("options.txt");
    if opts_file.is_file() {
        if zf.start_file("overrides/options.txt", opts).is_ok() {
            if let Ok(raw) = fs::read(&opts_file) {
                let _ = zf.write_all(&raw);
            }
        }
    }

    let cfg_dir = game_dir.join("config");
    if cfg_dir.is_dir() {
        for entry in WalkDir::new(&cfg_dir).into_iter().flatten() {
            if entry.file_type().is_file() {
                if let Ok(rel) = entry.path().strip_prefix(game_dir) {
                    let arc = format!("overrides/{}", rel.to_string_lossy().replace('\\', "/"));
                    if zf.start_file(arc, opts).is_ok() {
                        if let Ok(raw) = fs::read(entry.path()) {
                            let _ = zf.write_all(&raw);
                        }
                    }
                }
            }
        }
    }

    zf.finish().map_err(|e| e.to_string())?;
    Ok(json!({
        "path": dest_path.to_string_lossy(),
        "modrinth_files": index_files.len(),
        "override_mods": override_jars.len(),
    }))
}
