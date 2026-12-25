//! Modrinth API v2 client with automatic dependency resolution, updates, and 1-Click FPS Boost Pack.

use crate::http_util::http_agent;
use crate::mojang::{compute_file_sha1, download_file, ProgressCb};
use crate::optimizer::ULTRA_FPS_MODS;
use crate::security::scan_mod_jar;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const MODRINTH_API: &str = "https://api.modrinth.com/v2";

pub fn search_projects(
    query: &str,
    project_type: &str,
    mc_version: &str,
    loader: &str,
    limit: usize,
    category: &str,
    sort_by: &str,
) -> Result<Vec<Value>, String> {
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    if !mc_version.is_empty() && project_type != "modpack" {
        facets.push(vec![format!("versions:{mc_version}")]);
    }
    if !loader.is_empty() && project_type == "mod" && loader != "vanilla" {
        facets.push(vec![format!("categories:{loader}")]);
    }
    if !category.is_empty() {
        facets.push(vec![format!("categories:{category}")]);
    }

    let valid_sorts = ["downloads", "updated", "newest", "relevance", "follows"];
    let index_choice = if valid_sorts.contains(&sort_by) {
        sort_by
    } else if query.is_empty() {
        "downloads"
    } else {
        "relevance"
    };

    let facets_str = serde_json::to_string(&facets).unwrap_or_else(|_| "[]".to_string());
    let limit_str = limit.to_string();
    let resp = http_agent(15)
        .get(&format!("{MODRINTH_API}/search"))
        .query("query", query)
        .query("facets", &facets_str)
        .query("limit", &limit_str)
        .query("index", index_choice)
        .call()
        .map_err(|e| format!("Recherche Modrinth échouée : {e}"))?;

    let data: Value = resp.into_json().map_err(|e| e.to_string())?;
    let hits = data
        .get("hits")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    Ok(hits
        .into_iter()
        .map(|h| {
            let cats: Vec<Value> = h
                .get("categories")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().take(3).cloned().collect())
                .unwrap_or_default();
            let last_ver: Vec<Value> = h
                .get("versions")
                .and_then(|v| v.as_array())
                .and_then(|a| a.last().cloned())
                .map(|v| vec![v])
                .unwrap_or_default();
            json!({
                "project_id": h.get("project_id").and_then(|v| v.as_str()).unwrap_or(""),
                "slug": h.get("slug").and_then(|v| v.as_str()).unwrap_or(""),
                "title": h.get("title").and_then(|v| v.as_str()).unwrap_or(""),
                "description": h.get("description").and_then(|v| v.as_str()).unwrap_or(""),
                "author": h.get("author").and_then(|v| v.as_str()).unwrap_or(""),
                "downloads": h.get("downloads").and_then(|v| v.as_u64()).unwrap_or(0),
                "icon_url": h.get("icon_url").and_then(|v| v.as_str()).unwrap_or(""),
                "project_type": h.get("project_type").and_then(|v| v.as_str()).unwrap_or(project_type),
                "categories": cats,
                "versions": last_ver,
            })
        })
        .collect())
}

pub fn get_best_project_version(
    project_id_or_slug: &str,
    mc_version: &str,
    loader: &str,
    project_type: &str,
) -> Result<Value, String> {
    let url = format!("{MODRINTH_API}/project/{project_id_or_slug}/version");
    let agent = http_agent(15);
    let mut req = agent.get(&url);

    let gv_json = if !mc_version.is_empty() {
        Some(serde_json::to_string(&[mc_version]).unwrap())
    } else {
        None
    };
    let loaders_json = if project_type == "mod" && !loader.is_empty() && loader != "vanilla" {
        let mut loaders = vec![loader];
        if loader == "quilt" {
            loaders.push("fabric");
        }
        Some(serde_json::to_string(&loaders).unwrap())
    } else {
        None
    };

    if let Some(gv) = &gv_json {
        req = req.query("game_versions", gv);
    }
    if let Some(ld) = &loaders_json {
        req = req.query("loaders", ld);
    }

    let versions: Value = req
        .call()
        .map_err(|e| format!("Modrinth version API échouée : {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;

    versions
        .as_array()
        .and_then(|a| a.first().cloned())
        .ok_or_else(|| {
            format!(
                "Aucune version compatible trouvée pour MC {} ({})",
                if mc_version.is_empty() { "?" } else { mc_version },
                if loader.is_empty() { "tout" } else { loader }
            )
        })
}

pub fn install_project_to_instance(
    project_id: &str,
    instance_dir: &Path,
    mc_version: &str,
    loader: &str,
    project_type: &str,
    resolve_deps: bool,
    visited: &mut HashSet<String>,
) -> Result<Value, String> {
    if !visited.insert(project_id.to_string()) {
        return Ok(json!({"filename": "", "dependencies": []}));
    }

    let chosen = get_best_project_version(project_id, mc_version, loader, project_type)?;
    let files = chosen
        .get("files")
        .and_then(|v| v.as_array())
        .ok_or("Aucun fichier téléchargeable trouvé pour ce projet")?;
    let primary = files
        .iter()
        .find(|f| f.get("primary").and_then(|v| v.as_bool()).unwrap_or(false))
        .or_else(|| files.first())
        .ok_or("Aucun fichier téléchargeable trouvé pour ce projet")?;

    let filename = primary
        .get("filename")
        .and_then(|v| v.as_str())
        .ok_or("Nom de fichier Modrinth manquant")?;
    let file_url = primary
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or("URL Modrinth manquante")?;
    let sha1 = primary.pointer("/hashes/sha1").and_then(|v| v.as_str());

    let folder_name = match project_type {
        "resourcepack" => "resourcepacks",
        "shader" => "shaderpacks",
        _ => "mods",
    };
    let target_path = instance_dir.join(folder_name).join(filename);
    download_file(file_url, &target_path, sha1, 30)?;

    let security_scan = if project_type == "mod" {
        serde_json::to_value(scan_mod_jar(&target_path)).unwrap_or_else(|_| json!({"safe": true, "findings": []}))
    } else {
        json!({"safe": true, "findings": []})
    };

    let mut installed_deps: Vec<String> = Vec::new();
    if resolve_deps && project_type == "mod" {
        if let Some(deps) = chosen.get("dependencies").and_then(|v| v.as_array()) {
            for dep in deps {
                if dep.get("dependency_type").and_then(|v| v.as_str()) != Some("required") {
                    continue;
                }
                let Some(dep_pid) = dep.get("project_id").and_then(|v| v.as_str()) else {
                    continue;
                };
                if visited.contains(dep_pid) {
                    continue;
                }
                if let Ok(dep_res) = install_project_to_instance(
                    dep_pid,
                    instance_dir,
                    mc_version,
                    loader,
                    "mod",
                    true,
                    visited,
                ) {
                    if let Some(fname) = dep_res.get("filename").and_then(|v| v.as_str()) {
                        if !fname.is_empty() {
                            installed_deps.push(fname.to_string());
                        }
                    }
                }
            }
        }
    }

    Ok(json!({
        "filename": filename,
        "version_number": chosen.get("version_number").and_then(|v| v.as_str()).unwrap_or(""),
        "path": target_path.to_string_lossy(),
        "dependencies": installed_deps,
        "security_scan": security_scan,
    }))
}

pub fn install_fps_boost_pack(
    instance_dir: &Path,
    mc_version: &str,
    loader: &str,
    progress_cb: Option<ProgressCb<'_>>,
) -> Result<(Vec<String>, Vec<String>), String> {
    if loader == "vanilla" {
        return Err("Le Pack FPS Boost nécessite une instance Fabric ou Quilt.".to_string());
    }
    let mut installed = Vec::new();
    let mut skipped = Vec::new();
    let total = ULTRA_FPS_MODS.len();
    let mut visited = HashSet::new();

    for (idx, (slug, label)) in ULTRA_FPS_MODS.iter().enumerate() {
        if let Some(cb) = progress_cb {
            cb(
                &format!("Pack FPS Boost ({}/{total}) : {label}...", idx + 1),
                idx,
                total,
            );
        }
        match install_project_to_instance(
            slug,
            instance_dir,
            mc_version,
            loader,
            "mod",
            false,
            &mut visited,
        ) {
            Ok(res) if res.get("filename").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false) => {
                installed.push((*label).to_string());
            }
            _ => skipped.push((*label).to_string()),
        }
    }
    if let Some(cb) = progress_cb {
        cb(
            &format!("Pack FPS Boost terminé ({} mods installés)", installed.len()),
            total,
            total,
        );
    }
    Ok((installed, skipped))
}

pub fn lookup_files_by_sha1(hashes: &[String]) -> HashMap<String, Value> {
    if hashes.is_empty() {
        return HashMap::new();
    }
    let resp = http_agent(20)
        .post(&format!("{MODRINTH_API}/version_files"))
        .send_json(json!({
            "hashes": hashes,
            "algorithm": "sha1",
        }));
    let Ok(r) = resp else {
        return HashMap::new();
    };
    if r.status() != 200 {
        return HashMap::new();
    }
    r.into_json::<HashMap<String, Value>>().unwrap_or_default()
}

pub fn check_and_update_mods(
    instance_dir: &Path,
    mc_version: &str,
    loader: &str,
    progress_cb: Option<ProgressCb<'_>>,
) -> Result<Value, String> {
    let mods_dir = instance_dir.join("mods");
    if !mods_dir.exists() {
        return Ok(json!({"updated": [], "up_to_date": 0, "unmatched": 0}));
    }

    let mut jar_files: Vec<PathBuf> = fs::read_dir(&mods_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jar"))
        .collect();
    jar_files.sort();
    if jar_files.is_empty() {
        return Ok(json!({"updated": [], "up_to_date": 0, "unmatched": 0}));
    }

    if let Some(cb) = progress_cb {
        cb(
            &format!("Calcul SHA-1 de {} mod(s)...", jar_files.len()),
            0,
            jar_files.len(),
        );
    }

    let mut hash_to_jar: HashMap<String, PathBuf> = HashMap::new();
    for jar in &jar_files {
        if let Ok(h) = compute_file_sha1(jar) {
            hash_to_jar.insert(h, jar.clone());
        }
    }

    let mut loaders = vec![if !loader.is_empty() && loader != "vanilla" {
        loader
    } else {
        "fabric"
    }];
    if loader == "quilt" {
        loaders.push("fabric");
    }

    let hashes_list: Vec<String> = hash_to_jar.keys().cloned().collect();
    let updates_map: HashMap<String, Value> = http_agent(20)
        .post(&format!("{MODRINTH_API}/version_files/update"))
        .send_json(json!({
            "hashes": hashes_list,
            "algorithm": "sha1",
            "loaders": loaders,
            "game_versions": [mc_version],
        }))
        .map_err(|e| format!("Vérification Modrinth échouée : {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;

    let mut updated = Vec::new();
    let mut up_to_date = 0usize;
    let mut unmatched = 0usize;
    let mut to_download: Vec<(PathBuf, Value)> = Vec::new();

    for (old_sha1, jar_path) in &hash_to_jar {
        let Some(latest) = updates_map.get(old_sha1) else {
            unmatched += 1;
            continue;
        };
        let files = latest.get("files").and_then(|v| v.as_array());
        let primary = files.and_then(|arr| {
            arr.iter()
                .find(|f| f.get("primary").and_then(|v| v.as_bool()).unwrap_or(false))
                .or_else(|| arr.first())
        });
        let Some(primary) = primary else {
            unmatched += 1;
            continue;
        };
        let new_sha1 = primary
            .pointer("/hashes/sha1")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if new_sha1 == *old_sha1 {
            up_to_date += 1;
        } else {
            to_download.push((jar_path.clone(), primary.clone()));
        }
    }

    let total = to_download.len();
    for (idx, (old_jar, primary)) in to_download.into_iter().enumerate() {
        let Some(new_name) = primary.get("filename").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(url) = primary.get("url").and_then(|v| v.as_str()) else {
            continue;
        };
        if let Some(cb) = progress_cb {
            cb(
                &format!("Mise à jour ({}/{total}) : {new_name}", idx + 1),
                idx,
                total.max(1),
            );
        }
        let new_path = mods_dir.join(new_name);
        let sha1 = primary.pointer("/hashes/sha1").and_then(|v| v.as_str());
        download_file(url, &new_path, sha1, 30)?;
        if fs::canonicalize(&old_jar).ok() != fs::canonicalize(&new_path).ok() {
            let _ = fs::remove_file(&old_jar);
        }
        updated.push(json!({
            "old": old_jar.file_name().unwrap_or_default().to_string_lossy(),
            "new": new_name,
        }));
    }

    if let Some(cb) = progress_cb {
        cb(
            &format!("Mise à jour terminée ({} mis à jour)", updated.len()),
            total.max(1),
            total.max(1),
        );
    }

    Ok(json!({
        "updated": updated,
        "up_to_date": up_to_date,
        "unmatched": unmatched,
    }))
}
