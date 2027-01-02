//! Multi-instance management, Fabric & Quilt loader integration, mods, worlds, packs & screenshots.

use crate::companion::is_companion_file;
use crate::config::get_system_info;
use crate::http_util::get_json;
use crate::nbt::{is_world_locked, read_world_cheats, write_world_cheats};
use crate::optimizer::merge_minecraft_options;
use crate::security::{
    check_unpacked_size, copy_limited, is_safe_filename, redact_sensitive_text, safe_relative_path,
    scan_mod_jar, JarScanResult, MAX_MOD_METADATA_BYTES,
};
use base64::Engine;
use chrono::{DateTime, Local};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const MAX_NAME_CHARS: usize = 64;
const MIN_RAM_MB: u64 = 1024;
const MAX_ICON_BYTES: u64 = 16 * 1024 * 1024;
const MIN_WORLD_BUDGET_BYTES: u64 = 4 * 1024 * 1024 * 1024;

pub const FABRIC_META_URL: &str = "https://meta.fabricmc.net/v2";
pub const QUILT_META_URL: &str = "https://meta.quiltmc.org/v3";
pub const NEOFORGE_VERSIONS_URL: &str =
    "https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/neoforge";
pub const NEOFORGE_MAVEN_URL: &str = "https://maven.neoforged.net/releases";
pub const FORGE_PROMOTIONS_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
pub const FORGE_MAVEN_URL: &str = "https://maven.minecraftforge.net";

fn default_loader() -> String { "vanilla".to_string() }
fn default_icon() -> String { "aurora".to_string() }
fn default_accent() -> String { "#38bdf8".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameInstance {
    pub id: String,
    pub name: String,
    pub mc_version: String,
    pub loader: String,
    pub loader_version: String,
    pub ram_mb: u32,
    pub icon: String,
    pub accent: String,
    pub last_played: String,
    pub playtime_seconds: u64,
    pub modpack_source: String,
    pub pinned: bool,
    pub group: String,
    /// Player's choice for the KZ-Client companion mod in this instance.
    pub kz_client: bool,
    /// Last FPS profile applied by KZ Turbo ("" when none).
    pub fps_profile: String,
}

impl Default for GameInstance {
    fn default() -> Self {
        Self {
            id: "default-vanilla".to_string(),
            name: "Survie Vanilla".to_string(),
            mc_version: "1.21.4".to_string(),
            loader: default_loader(),
            loader_version: String::new(),
            ram_mb: 0,
            icon: default_icon(),
            accent: default_accent(),
            last_played: String::new(),
            playtime_seconds: 0,
            modpack_source: String::new(),
            pinned: false,
            group: String::new(),
            kz_client: true,
            fps_profile: String::new(),
        }
    }
}

/// Zip a whole world. Any file that cannot be read fails the backup: a partial one is worse than none.
fn zip_world(world_dir: &Path, folder: &str, zip_path: &Path) -> Result<(), String> {
    let mut zf = ZipWriter::new(File::create(zip_path).map_err(|e| e.to_string())?);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for entry in WalkDir::new(world_dir) {
        let entry = entry.map_err(|e| e.to_string())?;
        // Minecraft recreates this lock file itself.
        if !entry.file_type().is_file() || entry.file_name() == "session.lock" {
            continue;
        }
        let rel = entry.path().strip_prefix(world_dir).map_err(|e| e.to_string())?;
        let arc = format!("{folder}/{}", rel.to_string_lossy().replace('\\', "/"));
        zf.start_file(arc, opts).map_err(|e| e.to_string())?;
        let bytes = fs::read(entry.path()).map_err(|e| format!("{} : {e}", rel.display()))?;
        zf.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    zf.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/// The world a backup belongs to: the top folder of its first file.
fn backup_world_folder(zip_path: &Path) -> Option<String> {
    let mut zf = ZipArchive::new(File::open(zip_path).ok()?).ok()?;
    for i in 0..zf.len() {
        let entry = zf.by_index(i).ok()?;
        if let Some(rel) = safe_relative_path(entry.name()) {
            if rel.components().count() >= 2 {
                return rel.iter().next()?.to_str().map(str::to_string);
            }
        }
    }
    None
}

pub fn slugify(name: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"[^a-zA-Z0-9_-]+").unwrap());
    let lower = name.trim().to_ascii_lowercase();
    let cleaned = re.replace_all(&lower, "-");
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "instance".to_string()
    } else {
        trimmed.to_string()
    }
}

fn extract_jar_icon(zf: &mut ZipArchive<File>, icon_ref: Option<&Value>) -> String {
    let mut candidates: Vec<String> = Vec::new();
    match icon_ref {
        Some(Value::String(s)) if !s.trim().is_empty() => {
            candidates.push(s.trim().trim_start_matches('/').to_string());
        }
        Some(Value::Object(map)) => {
            for pref in ["64", "128", "48", "32", "256"] {
                if let Some(Value::String(s)) = map.get(pref) {
                    candidates.push(s.trim().trim_start_matches('/').to_string());
                }
            }
            for v in map.values() {
                if let Value::String(s) = v {
                    candidates.push(s.trim().trim_start_matches('/').to_string());
                }
            }
        }
        _ => {}
    }

    for cand in candidates {
        if !cand.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        if let Ok(entry) = zf.by_name(&cand) {
            if entry.size() == 0 || entry.size() > 262_144 {
                continue;
            }
            let mut raw = Vec::new();
            if entry.take(262_144).read_to_end(&mut raw).is_ok() && !raw.is_empty() {
                return format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(raw)
                );
            }
        }
    }
    String::new()
}

fn format_authors(raw: Option<&Value>) -> String {
    match raw {
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { "—".into() } else { t.into() }
        }
        Some(Value::Object(map)) => {
            let names: Vec<String> = map
                .keys()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty())
                .take(2)
                .collect();
            if names.is_empty() { "—".into() } else { names.join(", ") }
        }
        Some(Value::Array(arr)) => {
            let mut names = Vec::new();
            for entry in arr {
                if let Some(s) = entry.as_str() {
                    if !s.trim().is_empty() {
                        names.push(s.trim().to_string());
                    }
                } else if let Some(s) = entry.get("name").and_then(|v| v.as_str()) {
                    if !s.trim().is_empty() {
                        names.push(s.trim().to_string());
                    }
                }
                if names.len() >= 2 {
                    break;
                }
            }
            if names.is_empty() { "—".into() } else { names.join(", ") }
        }
        _ => "—".into(),
    }
}

pub fn inspect_mod_jar(jar_path: &Path) -> Value {
    let fname = jar_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    let stem = fname
        .strip_suffix(".jar.disabled")
        .or_else(|| fname.strip_suffix(".jar"))
        .unwrap_or(&fname);
    let fallback_name = {
        let replaced = stem.replace(['_', '-'], " ");
        let collapsed: Vec<&str> = replaced.split_whitespace().collect();
        if collapsed.is_empty() { fname.clone() } else { collapsed.join(" ") }
    };

    let size_kb = fs::metadata(jar_path)
        .map(|m| (m.len() / 1024).max(1))
        .unwrap_or(1);

    let mut display_name = fallback_name.clone();
    let mut version = String::new();
    let mut author = "—".to_string();
    let mut description = String::new();
    let mut environment = "both".to_string();
    let mut icon_data_url = String::new();

    if let Ok(file) = File::open(jar_path) {
        if let Ok(mut zf) = ZipArchive::new(file) {
            let names: HashSet<String> = (0..zf.len())
                .filter_map(|i| zf.by_index(i).ok().map(|f| f.name().to_string()))
                .collect();

            if names.contains("fabric.mod.json") {
                let mut buf = String::new();
                let read_ok = zf
                    .by_name("fabric.mod.json")
                    .ok()
                    .and_then(|f| f.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut buf).ok())
                    .is_some();
                if read_ok {
                    if let Ok(raw) = serde_json::from_str::<Value>(&buf) {
                        if let Some(n) = raw.get("name").and_then(|v| v.as_str()) {
                            if !n.trim().is_empty() {
                                display_name = n.trim().to_string();
                            }
                        }
                        if let Some(v) = raw.get("version").and_then(|v| v.as_str()) {
                            version = v.trim().to_string();
                        }
                        author = format_authors(raw.get("authors"));
                        if let Some(d) = raw.get("description").and_then(|v| v.as_str()) {
                            let clean: Vec<&str> = d.split_whitespace().collect();
                            description = clean.join(" ").chars().take(180).collect();
                        }
                        let env = raw
                            .get("environment")
                            .and_then(|v| v.as_str())
                            .unwrap_or("*")
                            .trim()
                            .to_ascii_lowercase();
                        environment = if env == "client" || env == "server" {
                            env
                        } else {
                            "both".to_string()
                        };
                        icon_data_url = extract_jar_icon(&mut zf, raw.get("icon"));
                    }
                }
            } else if names.contains("quilt.mod.json") {
                let mut buf = String::new();
                let read_ok = zf
                    .by_name("quilt.mod.json")
                    .ok()
                    .and_then(|f| f.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut buf).ok())
                    .is_some();
                if read_ok {
                    if let Ok(raw) = serde_json::from_str::<Value>(&buf) {
                        let ql = raw.get("quilt_loader");
                        let md = ql.and_then(|q| q.get("metadata"));
                        if let Some(n) = md.and_then(|m| m.get("name")).and_then(|v| v.as_str()) {
                            if !n.trim().is_empty() {
                                display_name = n.trim().to_string();
                            }
                        }
                        if let Some(v) = ql.and_then(|q| q.get("version")).and_then(|v| v.as_str()) {
                            version = v.trim().to_string();
                        }
                        author = format_authors(md.and_then(|m| m.get("contributors")));
                        if let Some(d) = md.and_then(|m| m.get("description")).and_then(|v| v.as_str()) {
                            let clean: Vec<&str> = d.split_whitespace().collect();
                            description = clean.join(" ").chars().take(180).collect();
                        }
                        icon_data_url = extract_jar_icon(&mut zf, md.and_then(|m| m.get("icon")));
                    }
                }
            } else {
                let toml_name = ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"]
                    .iter()
                    .find(|c| names.contains(**c))
                    .copied();
                if let Some(tname) = toml_name {
                    let mut text = String::new();
                    if let Ok(f) = zf.by_name(tname) {
                        let _ = f.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut text);
                    }
                    let re_name = Regex::new(r#"displayName\s*=\s*"([^"]+)""#).unwrap();
                    let re_ver = Regex::new(r#"version\s*=\s*"([^"]+)""#).unwrap();
                    let re_auth = Regex::new(r#"authors\s*=\s*"([^"]+)""#).unwrap();
                    let re_logo = Regex::new(r#"logoFile\s*=\s*"([^"]+)""#).unwrap();
                    if let Some(c) = re_name.captures(&text) {
                        display_name = c[1].trim().to_string();
                    }
                    if let Some(c) = re_ver.captures(&text) {
                        if !c[1].contains("${") {
                            version = c[1].trim().to_string();
                        }
                    }
                    if let Some(c) = re_auth.captures(&text) {
                        author = c[1].trim().to_string();
                    }
                    if let Some(c) = re_logo.captures(&text) {
                        let logo_val = Value::String(c[1].to_string());
                        icon_data_url = extract_jar_icon(&mut zf, Some(&logo_val));
                    }
                }
            }
        }
    }

    json!({
        "filename": fname,
        "enabled": fname.ends_with(".jar"),
        "size_kb": size_kb,
        "display_name": display_name,
        "version": version,
        "author": author,
        "description": description,
        "environment": environment,
        "icon_data_url": icon_data_url,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in WalkDir::new(src).into_iter().flatten() {
        let rel = entry.path().strip_prefix(src).map_err(|e| e.to_string())?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            fs::copy(entry.path(), &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct InstanceManager {
    pub instances_dir: PathBuf,
}

impl InstanceManager {
    pub fn new(instances_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&instances_dir);
        let mgr = Self { instances_dir };
        mgr.ensure_default_instance();
        mgr
    }

    fn instance_meta_path(&self, instance_id: &str) -> PathBuf {
        self.instance_game_dir(instance_id).join("instance.json")
    }

    /// Folder of an instance. An id that is not a plain folder name maps to a folder that never
    /// exists, so no caller can be led outside `instances/`.
    pub fn instance_game_dir(&self, instance_id: &str) -> PathBuf {
        if is_valid_instance_id(instance_id) {
            self.instances_dir.join(instance_id)
        } else {
            self.instances_dir.join("_identifiant-invalide")
        }
    }

    /// Read `instance.json`. The id always comes from the folder name: the file itself can be
    /// supplied by a modpack.
    fn read_instance(&self, folder: &str) -> Option<GameInstance> {
        if !is_valid_instance_id(folder) {
            return None;
        }
        let txt = fs::read_to_string(self.instance_meta_path(folder)).ok()?;
        let mut inst = serde_json::from_str::<GameInstance>(&txt).ok()?;
        inst.id = folder.to_string();
        Some(inst)
    }

    fn ensure_default_instance(&self) {
        let has_any = fs::read_dir(&self.instances_dir)
            .ok()
            .map(|rd| {
                rd.flatten()
                    .any(|e| e.path().join("instance.json").is_file())
            })
            .unwrap_or(false);
        if !has_any {
            let _ = self.save_instance(&GameInstance::default());
        }
    }

    fn unique_id(&self, name: &str) -> String {
        let base_id = slugify(name);
        let mut candidate = base_id.clone();
        let mut counter = 2usize;
        while self.instance_meta_path(&candidate).exists() {
            candidate = format!("{base_id}-{counter}");
            counter += 1;
        }
        candidate
    }

    pub fn all_instances_raw(&self) -> Vec<GameInstance> {
        let mut dirs: Vec<PathBuf> = fs::read_dir(&self.instances_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("instance.json").is_file())
            .collect();
        dirs.sort();
        dirs.into_iter()
            .filter_map(|d| self.read_instance(d.file_name()?.to_str()?))
            .collect()
    }

    fn load_custom_icon_data_url(&self, game_dir: &Path, icon_value: &str) -> String {
        let Some(filename) = icon_value.strip_prefix("custom:") else {
            return String::new();
        };
        if !is_safe_filename(filename) {
            return String::new();
        }
        let path = game_dir.join(filename);
        if fs::metadata(&path).map_or(true, |m| m.len() > MAX_ICON_BYTES) {
            return String::new();
        }
        let Ok(raw) = fs::read(&path) else {
            return String::new();
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        let mime = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            _ => "image/png",
        };
        format!(
            "data:{mime};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(raw)
        )
    }

    pub fn list_instances(&self) -> Vec<Value> {
        let mut out = Vec::new();
        for inst in self.all_instances_raw() {
            let game_dir = self.instance_game_dir(&inst.id);
            let mods_count = fs::read_dir(game_dir.join("mods"))
                .ok()
                .map(|rd| {
                    rd.flatten()
                        .filter(|e| {
                            e.file_name()
                                .to_string_lossy()
                                .to_ascii_lowercase()
                                .ends_with(".jar")
                        })
                        .count()
                })
                .unwrap_or(0);
            let rp_count = fs::read_dir(game_dir.join("resourcepacks"))
                .ok()
                .map(|rd| rd.flatten().count())
                .unwrap_or(0);
            let sh_count = fs::read_dir(game_dir.join("shaderpacks"))
                .ok()
                .map(|rd| rd.flatten().count())
                .unwrap_or(0);

            if let Ok(mut val) = serde_json::to_value(&inst) {
                if let Some(obj) = val.as_object_mut() {
                    obj.insert("mods_count".into(), Value::from(mods_count));
                    obj.insert("resourcepacks_count".into(), Value::from(rp_count));
                    obj.insert("shaders_count".into(), Value::from(sh_count));
                    obj.insert(
                        "icon_data_url".into(),
                        Value::from(self.load_custom_icon_data_url(&game_dir, &inst.icon)),
                    );
                }
                out.push(val);
            }
        }
        out
    }

    pub fn get_instance(&self, instance_id: &str) -> Option<GameInstance> {
        self.read_instance(instance_id)
    }

    pub fn save_instance(&self, inst: &GameInstance) -> Result<GameInstance, String> {
        if !is_valid_instance_id(&inst.id) {
            return Err(format!("Identifiant d'instance invalide : {}", inst.id));
        }
        let game_dir = self.instance_game_dir(&inst.id);
        for sub in ["mods", "resourcepacks", "shaderpacks", "screenshots", "saves"] {
            let _ = fs::create_dir_all(game_dir.join(sub));
        }
        let meta_path = self.instance_meta_path(&inst.id);
        let tmp = game_dir.join("instance.json.tmp");
        let s = serde_json::to_string_pretty(inst).map_err(|e| e.to_string())?;
        fs::write(&tmp, s).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &meta_path).map_err(|e| e.to_string())?;
        Ok(inst.clone())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_instance(
        &self,
        name: &str,
        mc_version: &str,
        loader: &str,
        icon: &str,
        ram_mb: u32,
        accent: &str,
        loader_version: &str,
        modpack_source: &str,
    ) -> Result<Value, String> {
        let candidate = self.unique_id(name);
        let resolved_loader_version = if !loader_version.is_empty() {
            loader_version.to_string()
        } else if loader == "fabric" {
            get_latest_fabric_loader(mc_version)?
        } else if loader == "quilt" {
            get_latest_quilt_loader(mc_version)?
        } else if loader == "neoforge" {
            get_latest_neoforge_loader(mc_version)?
        } else if loader == "forge" {
            get_latest_forge_loader(mc_version)?
        } else {
            String::new()
        };

        let inst = GameInstance {
            id: candidate.clone(),
            name: if name.trim().is_empty() {
                candidate
            } else {
                name.trim().chars().take(MAX_NAME_CHARS).collect()
            },
            mc_version: mc_version.to_string(),
            loader: loader.to_string(),
            loader_version: resolved_loader_version,
            ram_mb,
            icon: icon.to_string(),
            accent: accent.to_string(),
            last_played: String::new(),
            playtime_seconds: 0,
            modpack_source: modpack_source.to_string(),
            pinned: false,
            group: String::new(),
            kz_client: true,
            fps_profile: String::new(),
        };
        self.save_instance(&inst)?;
        let mut val = serde_json::to_value(&inst).unwrap_or_else(|_| json!({}));
        if let Some(obj) = val.as_object_mut() {
            obj.insert("mods_count".into(), Value::from(0));
            obj.insert("icon_data_url".into(), Value::from(""));
        }
        Ok(val)
    }

    pub fn update_instance(
        &self,
        instance_id: &str,
        updates: &Map<String, Value>,
    ) -> Result<Value, String> {
        let Some(mut inst) = self.get_instance(instance_id) else {
            return Err(format!("Instance introuvable : {instance_id}"));
        };
        if let Some(v) = updates.get("name").and_then(|v| v.as_str()) {
            let clean = v.trim();
            if clean.is_empty() {
                return Err("Donne un nom à l'instance.".to_string());
            }
            inst.name = clean.chars().take(MAX_NAME_CHARS).collect();
        }
        // A value saved by an older version does not block the other changes.
        if let Some(v) = updates.get("ram_mb").filter(|v| v.as_u64() != Some(inst.ram_mb.into())) {
            let max = get_system_info().max_alloc_mb;
            inst.ram_mb = v
                .as_u64()
                .filter(|mb| *mb == 0 || (MIN_RAM_MB..=max).contains(mb))
                .ok_or_else(|| {
                    format!("Mémoire impossible : mets 0 (réglage global) ou entre {MIN_RAM_MB} et {max} MB.")
                })? as u32;
        }
        if let Some(v) = updates.get("accent").and_then(|v| v.as_str()) {
            inst.accent = v.to_string();
        }
        if let Some(v) = updates.get("icon").and_then(|v| v.as_str()) {
            inst.icon = v.to_string();
        }
        if let Some(v) = updates.get("pinned").and_then(|v| v.as_bool()) {
            inst.pinned = v;
        }
        if let Some(v) = updates.get("group").and_then(|v| v.as_str()) {
            inst.group = v.trim().chars().take(24).collect();
        }
        if let Some(v) = updates.get("kz_client").and_then(|v| v.as_bool()) {
            inst.kz_client = v;
        }
        let mut loader_or_ver_changed = false;
        if let Some(v) = updates.get("mc_version").and_then(|v| v.as_str()) {
            let clean = v.trim();
            if !clean.is_empty() && clean != inst.mc_version {
                inst.mc_version = clean.to_string();
                loader_or_ver_changed = true;
            }
        }
        if let Some(v) = updates.get("loader").and_then(|v| v.as_str()) {
            let clean = v.trim().to_ascii_lowercase();
            if matches!(clean.as_str(), "vanilla" | "fabric" | "quilt" | "neoforge" | "forge")
                && clean != inst.loader
            {
                inst.loader = clean;
                loader_or_ver_changed = true;
            }
        }
        if loader_or_ver_changed {
            inst.loader_version = match inst.loader.as_str() {
                "fabric" => get_latest_fabric_loader(&inst.mc_version)?,
                "quilt" => get_latest_quilt_loader(&inst.mc_version)?,
                "neoforge" => get_latest_neoforge_loader(&inst.mc_version)?,
                "forge" => get_latest_forge_loader(&inst.mc_version)?,
                _ => String::new(),
            };
        }
        self.save_instance(&inst)?;
        Ok(serde_json::to_value(&inst).unwrap_or_else(|_| json!({})))
    }

    /// Copy options.txt (keybinds, FOV, sensitivity) and servers.dat from one instance to another.
    pub fn copy_instance_keybinds(
        &self,
        source_id: &str,
        target_id: &str,
    ) -> Result<Value, String> {
        if source_id == target_id {
            return Err("L'instance source et cible sont identiques.".to_string());
        }
        let src_dir = self.instance_game_dir(source_id);
        let dst_dir = self.instance_game_dir(target_id);
        if !src_dir.is_dir() || !dst_dir.is_dir() {
            return Err("Instance introuvable.".to_string());
        }
        let mut copied = Vec::new();
        for fname in ["options.txt", "servers.dat"] {
            let src = src_dir.join(fname);
            if src.is_file() {
                fs::copy(&src, dst_dir.join(fname)).map_err(|e| e.to_string())?;
                copied.push(fname);
            }
        }
        if copied.is_empty() {
            return Err("Aucun fichier options.txt ou servers.dat trouvé dans l'instance source.".to_string());
        }
        Ok(json!({ "copied": copied }))
    }

    /// Import an external Minecraft instance folder (Prism / MultiMC / Modrinth App / CurseForge / .minecraft).
    pub fn import_external_instance_dir(&self, src_dir: &Path) -> Result<Value, String> {
        if !src_dir.is_dir() {
            return Err("Dossier d'instance invalide.".to_string());
        }
        let mut name = src_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Instance Importée")
            .to_string();
        let mut mc_version = "1.21.4".to_string();
        let mut loader = "vanilla".to_string();
        let mut loader_version = String::new();

        // 1. Prism / MultiMC metadata (instance.cfg + mmc-pack.json)
        let cfg_path = src_dir.join("instance.cfg");
        if let Ok(txt) = fs::read_to_string(&cfg_path) {
            for line in txt.lines() {
                if let Some(val) = line.strip_prefix("name=") {
                    if !val.trim().is_empty() {
                        name = val.trim().to_string();
                    }
                }
            }
        }
        let mmc_path = src_dir.join("mmc-pack.json");
        if let Ok(txt) = fs::read_to_string(&mmc_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                if let Some(comps) = v.get("components").and_then(|c| c.as_array()) {
                    for comp in comps {
                        let uid = comp.get("uid").and_then(|s| s.as_str()).unwrap_or("");
                        let ver = comp.get("version").and_then(|s| s.as_str()).unwrap_or("");
                        if uid == "net.minecraft" && !ver.is_empty() {
                            mc_version = ver.to_string();
                        } else if uid == "net.fabricmc.fabric-loader" && !ver.is_empty() {
                            loader = "fabric".to_string();
                            loader_version = ver.to_string();
                        } else if uid == "org.quiltmc.quilt-loader" && !ver.is_empty() {
                            loader = "quilt".to_string();
                            loader_version = ver.to_string();
                        } else if uid == "net.neoforged" && !ver.is_empty() {
                            loader = "neoforge".to_string();
                            loader_version = ver.to_string();
                        } else if uid == "net.minecraftforge" && !ver.is_empty() {
                            loader = "forge".to_string();
                            loader_version = ver.to_string();
                        }
                    }
                }
            }
        }

        // 2. Modrinth App metadata (profile.json)
        let mr_path = src_dir.join("profile.json");
        if let Ok(txt) = fs::read_to_string(&mr_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                if let Some(n) = v.get("name").and_then(|s| s.as_str()) {
                    if !n.trim().is_empty() {
                        name = n.trim().to_string();
                    }
                }
                if let Some(gv) = v.get("game_version").and_then(|s| s.as_str()) {
                    mc_version = gv.to_string();
                }
                if let Some(ld) = v.get("loader").and_then(|s| s.as_str()) {
                    if matches!(ld, "fabric" | "quilt" | "vanilla") {
                        loader = ld.to_string();
                    }
                }
                if let Some(lv) = v.get("loader_version").and_then(|s| s.as_str()) {
                    loader_version = lv.to_string();
                }
            }
        }

        // 3. CurseForge metadata (minecraftinstance.json)
        let cf_path = src_dir.join("minecraftinstance.json");
        if let Ok(txt) = fs::read_to_string(&cf_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                if let Some(n) = v.get("name").and_then(|s| s.as_str()) {
                    if !n.trim().is_empty() {
                        name = n.trim().to_string();
                    }
                }
                if let Some(gv) = v.get("gameVersion").and_then(|s| s.as_str()) {
                    mc_version = gv.to_string();
                }
                if let Some(ml) = v.pointer("/baseModLoader/name").and_then(|s| s.as_str()) {
                    let low = ml.to_ascii_lowercase();
                    if low.contains("fabric") {
                        loader = "fabric".to_string();
                    } else if low.contains("quilt") {
                        loader = "quilt".to_string();
                    }
                }
            }
        }

        // Locate actual game directory (Prism uses .minecraft or minecraft subdirectory)
        let game_src = if src_dir.join(".minecraft").is_dir() {
            src_dir.join(".minecraft")
        } else if src_dir.join("minecraft").is_dir() {
            src_dir.join("minecraft")
        } else {
            src_dir.to_path_buf()
        };

        // Fallback: if mods/ contains fabric jars and loader is still vanilla, switch to fabric
        if loader == "vanilla" && game_src.join("mods").is_dir() {
            if let Ok(rd) = fs::read_dir(game_src.join("mods")) {
                if rd.flatten().any(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .ends_with(".jar")
                }) {
                    loader = "fabric".to_string();
                }
            }
        }

        let created = self.create_instance(
            &name,
            &mc_version,
            &loader,
            "cube",
            0,
            "#3b82f6",
            &loader_version,
            "external-import",
        )?;
        let new_id = created
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or("ID instance manquant")?;
        let dst_dir = self.instance_game_dir(new_id);

        for sub in [
            "mods",
            "saves",
            "resourcepacks",
            "shaderpacks",
            "datapacks",
            "config",
            "screenshots",
        ] {
            let s = game_src.join(sub);
            if s.is_dir() {
                let _ = copy_dir_recursive(&s, &dst_dir.join(sub));
            }
        }
        for file in ["options.txt", "servers.dat"] {
            let s = game_src.join(file);
            if s.is_file() {
                let _ = fs::copy(&s, dst_dir.join(file));
            }
        }

        Ok(created)
    }

    pub fn set_instance_custom_icon(
        &self,
        instance_id: &str,
        image_path: &Path,
    ) -> Result<Value, String> {
        let Some(mut inst) = self.get_instance(instance_id) else {
            return Err(format!("Instance introuvable : {instance_id}"));
        };
        if !image_path.exists() {
            return Err(format!("Image introuvable : {}", image_path.display()));
        }
        let ext = image_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
            return Err("Format non supporté (utilise PNG, JPG ou WEBP).".to_string());
        }
        let game_dir = self.instance_game_dir(instance_id);
        if let Ok(rd) = fs::read_dir(&game_dir) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with("custom_icon.") {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
        let dest_name = format!("custom_icon.{ext}");
        fs::copy(image_path, game_dir.join(&dest_name)).map_err(|e| e.to_string())?;
        inst.icon = format!("custom:{dest_name}");
        self.save_instance(&inst)?;
        Ok(serde_json::to_value(&inst).unwrap_or_else(|_| json!({})))
    }

    pub fn duplicate_instance(&self, instance_id: &str) -> Result<Value, String> {
        let Some(src) = self.get_instance(instance_id) else {
            return Err(format!("Instance introuvable : {instance_id}"));
        };
        let new_name = format!("{} (Copie)", src.name);
        let new_id = self.unique_id(&new_name);
        copy_dir_recursive(&self.instance_game_dir(instance_id), &self.instance_game_dir(&new_id))?;
        let cloned = GameInstance {
            id: new_id,
            name: new_name,
            mc_version: src.mc_version,
            loader: src.loader,
            loader_version: src.loader_version,
            ram_mb: src.ram_mb,
            icon: src.icon,
            accent: src.accent,
            last_played: String::new(),
            playtime_seconds: 0,
            modpack_source: src.modpack_source,
            pinned: false,
            group: src.group,
            kz_client: src.kz_client,
            fps_profile: src.fps_profile.clone(),
        };
        self.save_instance(&cloned)?;
        Ok(serde_json::to_value(&cloned).unwrap_or_else(|_| json!({})))
    }

    pub fn add_playtime(&self, instance_id: &str, elapsed_seconds: u64) {
        if elapsed_seconds == 0 {
            return;
        }
        if let Some(mut inst) = self.get_instance(instance_id) {
            inst.playtime_seconds += elapsed_seconds;
            let _ = self.save_instance(&inst);
        }
    }

    pub fn upgrade_to_fabric(&self, instance_id: &str) -> Result<GameInstance, String> {
        let Some(mut inst) = self.get_instance(instance_id) else {
            return Err(format!("Instance introuvable : {instance_id}"));
        };
        if inst.loader == "vanilla" {
            inst.loader = "fabric".to_string();
            inst.loader_version = get_latest_fabric_loader(&inst.mc_version)?;
            self.save_instance(&inst)?;
        }
        Ok(inst)
    }

    pub fn delete_instance(&self, instance_id: &str) -> bool {
        if self.all_instances_raw().len() <= 1 {
            return false;
        }
        if self.get_instance(instance_id).is_none() {
            return false;
        }
        fs::remove_dir_all(self.instance_game_dir(instance_id)).is_ok()
    }

    pub fn list_installed_mods(&self, instance_id: &str) -> Vec<Value> {
        let mods_dir = self.instance_game_dir(instance_id).join("mods");
        let Ok(rd) = fs::read_dir(&mods_dir) else {
            return vec![];
        };
        let mut paths: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                n.ends_with(".jar") || n.ends_with(".jar.disabled")
            })
            .collect();
        paths.sort_by(|a, b| {
            let na = a.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            let nb = b.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            na.cmp(&nb)
        });
        paths.iter().map(|p| inspect_mod_jar(p)).collect()
    }

    pub fn toggle_mod(&self, instance_id: &str, filename: &str) -> bool {
        if !is_safe_filename(filename) {
            return false;
        }
        let mods_dir = self.instance_game_dir(instance_id).join("mods");
        let src = mods_dir.join(filename);
        if !src.exists() {
            return false;
        }
        let (dst, enabled) = if let Some(stripped) = filename.strip_suffix(".disabled") {
            (mods_dir.join(stripped), true)
        } else {
            (mods_dir.join(format!("{filename}.disabled")), false)
        };
        let done = fs::rename(src, dst).is_ok();
        if done && is_companion_file(filename) {
            self.remember_kz_client(instance_id, enabled);
        }
        done
    }

    /// KZ-Client is put back at launch, so changing it from the mod list must change the choice.
    fn remember_kz_client(&self, instance_id: &str, enabled: bool) {
        if let Some(mut inst) = self.get_instance(instance_id) {
            inst.kz_client = enabled;
            let _ = self.save_instance(&inst);
        }
    }

    pub fn delete_mod(&self, instance_id: &str, filename: &str) -> bool {
        if !is_safe_filename(filename) {
            return false;
        }
        let target = self.instance_game_dir(instance_id).join("mods").join(filename);
        let done = target.exists() && fs::remove_file(target).is_ok();
        if done && is_companion_file(filename) {
            self.remember_kz_client(instance_id, false);
        }
        done
    }

    pub fn scan_instance_mods(&self, instance_id: &str) -> Vec<JarScanResult> {
        let mods_dir = self.instance_game_dir(instance_id).join("mods");
        let Ok(rd) = fs::read_dir(&mods_dir) else {
            return vec![];
        };
        let mut jars: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("jar"))
            .collect();
        jars.sort();
        jars.iter().map(|p| scan_mod_jar(p)).collect()
    }

    // --- Worlds ---
    pub fn list_worlds(&self, instance_id: &str) -> Vec<Value> {
        let saves_dir = self.instance_game_dir(instance_id).join("saves");
        let Ok(rd) = fs::read_dir(&saves_dir) else {
            return vec![];
        };
        let mut dirs: Vec<(u64, PathBuf)> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .map(|p| {
                let mtime = fs::metadata(&p)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                (mtime, p)
            })
            .collect();
        dirs.sort_by(|a, b| b.0.cmp(&a.0));

        dirs.into_iter()
            .map(|(mtime_secs, entry)| {
                let total_bytes: u64 = WalkDir::new(&entry)
                    .into_iter()
                    .flatten()
                    .filter(|e| e.file_type().is_file())
                    .filter_map(|e| e.metadata().ok().map(|m| m.len()))
                    .sum();
                let dt: DateTime<Local> = DateTime::<Local>::from(UNIX_EPOCH + std::time::Duration::from_secs(mtime_secs));
                let size_mb = ((total_bytes as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0;
                json!({
                    "folder": entry.file_name().unwrap_or_default().to_string_lossy(),
                    "size_mb": size_mb,
                    "last_modified": dt.format("%d/%m/%Y %H:%M").to_string(),
                    "modified": mtime_secs,
                    "path": entry.to_string_lossy(),
                })
            })
            .collect()
    }

    pub fn backup_world(&self, instance_id: &str, world_folder: &str) -> Result<Value, String> {
        if !is_safe_filename(world_folder) {
            return Err("Nom de monde invalide.".to_string());
        }
        let game_dir = self.instance_game_dir(instance_id);
        let world_dir = game_dir.join("saves").join(world_folder);
        if !world_dir.is_dir() {
            return Err(format!("Monde introuvable : {world_folder}"));
        }
        let backups_dir = game_dir.join("backups");
        fs::create_dir_all(&backups_dir).map_err(|e| e.to_string())?;
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let mut zip_name = format!("{world_folder}_{stamp}.zip");
        let mut counter = 2usize;
        while backups_dir.join(&zip_name).exists() {
            zip_name = format!("{world_folder}_{stamp}_{counter}.zip");
            counter += 1;
        }
        let zip_path = backups_dir.join(&zip_name);
        if is_world_locked(&world_dir) {
            return Err(format!("Le monde « {world_folder} » est ouvert dans Minecraft. Quitte-le avant de le sauvegarder."));
        }
        if let Err(e) = zip_world(&world_dir, world_folder, &zip_path) {
            let _ = fs::remove_file(&zip_path);
            return Err(format!("Sauvegarde annulée, le monde n'a pas pu être lu en entier : {e}"));
        }
        let size_mb = fs::metadata(&zip_path)
            .map(|m| ((m.len() as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0)
            .unwrap_or(0.0);
        Ok(json!({
            "filename": zip_name,
            "path": zip_path.to_string_lossy(),
            "size_mb": size_mb,
        }))
    }

    /// Every world of every instance with its backups, and the backups whose world is gone.
    pub fn list_all_worlds(&self) -> Value {
        let mut worlds: Vec<Value> = Vec::new();
        let mut removed: Vec<Value> = Vec::new();
        for inst in self.all_instances_raw() {
            let saves_dir = self.instance_game_dir(&inst.id).join("saves");
            let backups_dir = self.instance_game_dir(&inst.id).join("backups");
            let mut by_world: HashMap<String, Vec<Value>> = HashMap::new();
            for backup in self.list_world_backups(&inst.id) {
                let name = backup["filename"].as_str().unwrap_or_default();
                if let Some(folder) = backup_world_folder(&backups_dir.join(name)) {
                    by_world.entry(folder).or_default().push(backup);
                }
            }
            for mut world in self.list_worlds(&inst.id) {
                let folder = world["folder"].as_str().unwrap_or_default().to_string();
                let dir = saves_dir.join(&folder);
                let state = read_world_cheats(&dir).ok();
                let icon = fs::metadata(dir.join("icon.png"))
                    .ok()
                    .filter(|m| m.len() <= 256 * 1024)
                    .and_then(|_| fs::read(dir.join("icon.png")).ok())
                    .map(|b| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)));
                world["instance_id"] = json!(inst.id);
                world["instance_name"] = json!(inst.name);
                world["mc_version"] = json!(inst.mc_version);
                world["name"] = json!(state.as_ref().map(|s| s.world_name.clone()).unwrap_or_else(|| folder.clone()));
                world["game_type"] = json!(state.as_ref().map(|s| s.game_type));
                world["locked"] = json!(is_world_locked(&dir));
                world["icon"] = json!(icon);
                world["backups"] = Value::Array(by_world.remove(&folder).unwrap_or_default());
                worlds.push(world);
            }
            for (folder, backups) in by_world {
                removed.push(json!({
                    "instance_id": inst.id, "instance_name": inst.name, "mc_version": inst.mc_version,
                    "folder": folder, "backups": backups,
                }));
            }
        }
        worlds.sort_by_key(|w| std::cmp::Reverse(w["modified"].as_u64().unwrap_or(0)));
        removed.sort_by(|a, b| a["folder"].as_str().cmp(&b["folder"].as_str()));
        json!({ "worlds": worlds, "removed": removed })
    }

    pub fn delete_world(&self, instance_id: &str, world_folder: &str) -> bool {
        if !is_safe_filename(world_folder) {
            return false;
        }
        let world_dir = self.instance_game_dir(instance_id).join("saves").join(world_folder);
        world_dir.is_dir() && !is_world_locked(&world_dir) && fs::remove_dir_all(world_dir).is_ok()
    }

    pub fn get_world_cheats(&self, instance_id: &str, world_folder: &str) -> Result<Value, String> {
        if !is_safe_filename(world_folder) {
            return Err("Nom de monde invalide.".to_string());
        }
        let world_dir = self.instance_game_dir(instance_id).join("saves").join(world_folder);
        if !world_dir.exists() {
            return Err(format!("Monde introuvable : {world_folder}"));
        }
        let state = read_world_cheats(&world_dir)?;
        Ok(serde_json::to_value(state).unwrap_or_else(|_| json!({})))
    }

    pub fn save_world_cheats(
        &self,
        instance_id: &str,
        world_folder: &str,
        updates: &Map<String, Value>,
    ) -> Result<Value, String> {
        if !is_safe_filename(world_folder) {
            return Err("Nom de monde invalide.".to_string());
        }
        let world_dir = self.instance_game_dir(instance_id).join("saves").join(world_folder);
        if !world_dir.exists() {
            return Err(format!("Monde introuvable : {world_folder}"));
        }
        let state = write_world_cheats(&world_dir, updates)?;
        Ok(serde_json::to_value(state).unwrap_or_else(|_| json!({})))
    }

    fn pack_folder_name(kind: &str) -> &'static str {
        match kind {
            "shaderpacks" => "shaderpacks",
            "datapacks" => "datapacks",
            _ => "resourcepacks",
        }
    }

    pub fn list_packs(&self, instance_id: &str, kind: &str) -> Vec<Value> {
        let packs_dir = self
            .instance_game_dir(instance_id)
            .join(Self::pack_folder_name(kind));
        let Ok(rd) = fs::read_dir(&packs_dir) else {
            return vec![];
        };
        let mut entries: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                !p.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(".")
                    .starts_with('.')
            })
            .collect();
        entries.sort();
        entries
            .into_iter()
            .map(|entry| {
                let is_dir = entry.is_dir();
                let size_bytes: u64 = if !is_dir {
                    fs::metadata(&entry).map(|m| m.len()).unwrap_or(0)
                } else {
                    WalkDir::new(&entry)
                        .into_iter()
                        .flatten()
                        .filter(|e| e.file_type().is_file())
                        .filter_map(|e| e.metadata().ok().map(|m| m.len()))
                        .sum()
                };
                json!({
                    "filename": entry.file_name().unwrap_or_default().to_string_lossy(),
                    "is_dir": is_dir,
                    "size_kb": (size_bytes / 1024).max(1),
                })
            })
            .collect()
    }

    pub fn delete_pack(&self, instance_id: &str, kind: &str, filename: &str) -> bool {
        if !is_safe_filename(filename) {
            return false;
        }
        let target = self
            .instance_game_dir(instance_id)
            .join(Self::pack_folder_name(kind))
            .join(filename);
        if !target.exists() {
            return false;
        }
        if target.is_dir() {
            fs::remove_dir_all(target).is_ok()
        } else {
            fs::remove_file(target).is_ok()
        }
    }

    pub fn get_instance_overview(&self, instance_id: &str) -> Result<Value, String> {
        let Some(inst) = self.get_instance(instance_id) else {
            return Err(format!("Instance introuvable : {instance_id}"));
        };
        let game_dir = self.instance_game_dir(instance_id);
        let mods_dir = game_dir.join("mods");
        let mut mods_all = 0usize;
        let mut mods_enabled = 0usize;
        if let Ok(rd) = fs::read_dir(&mods_dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".jar") {
                    mods_all += 1;
                    mods_enabled += 1;
                } else if n.ends_with(".jar.disabled") {
                    mods_all += 1;
                }
            }
        }
        let rp_count = self.list_packs(instance_id, "resourcepacks").len();
        let sh_count = self.list_packs(instance_id, "shaderpacks").len();
        let dp_count = self.list_packs(instance_id, "datapacks").len();
        let worlds_count = fs::read_dir(game_dir.join("saves"))
            .ok()
            .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).count())
            .unwrap_or(0);
        let ss_count = fs::read_dir(game_dir.join("screenshots"))
            .ok()
            .map(|rd| {
                rd.flatten()
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s.eq_ignore_ascii_case("png"))
                            .unwrap_or(false)
                    })
                    .count()
            })
            .unwrap_or(0);
        let total_bytes: u64 = WalkDir::new(&game_dir)
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum();
        let disk_mb = ((total_bytes as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
        Ok(json!({
            "id": inst.id,
            "mods_count": mods_all,
            "mods_enabled_count": mods_enabled,
            "datapacks_count": dp_count,
            "resourcepacks_count": rp_count,
            "shaders_count": sh_count,
            "worlds_count": worlds_count,
            "screenshots_count": ss_count,
            "total_content_count": mods_all + dp_count + rp_count + sh_count + worlds_count,
            "disk_mb": disk_mb,
        }))
    }

    pub fn read_instance_latest_log(&self, instance_id: &str, max_lines: usize) -> Value {
        let log_file = self.instance_game_dir(instance_id).join("logs").join("latest.log");
        if !log_file.exists() {
            return json!({
                "exists": false,
                "path": log_file.to_string_lossy(),
                "lines": [],
                "updated_at": "",
            });
        }
        match fs::read_to_string(&log_file) {
            Ok(raw) => {
                let all_lines: Vec<&str> = raw.lines().collect();
                let start = all_lines.len().saturating_sub(max_lines);
                let tail: Vec<String> = all_lines[start..]
                    .iter()
                    .map(|l| redact_sensitive_text(l))
                    .collect();
                let updated = fs::metadata(&log_file)
                    .and_then(|m| m.modified())
                    .ok()
                    .map(|st| DateTime::<Local>::from(st).format("%d/%m/%Y %H:%M").to_string())
                    .unwrap_or_default();
                json!({
                    "exists": true,
                    "path": log_file.to_string_lossy(),
                    "lines": tail,
                    "total_lines": all_lines.len(),
                    "updated_at": updated,
                })
            }
            Err(_) => json!({
                "exists": false,
                "path": log_file.to_string_lossy(),
                "lines": [],
                "updated_at": "",
            }),
        }
    }

    /// Captures of these instances, newest first. The pictures are asked one by one, when shown.
    fn list_screenshots_of(&self, instances: &[GameInstance], limit: usize) -> Vec<Value> {
        let mut items: Vec<(f64, Value)> = Vec::new();
        for inst in instances {
            let ss_dir = self.instance_game_dir(&inst.id).join("screenshots");
            let Ok(rd) = fs::read_dir(&ss_dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("png")) != Some(true) {
                    continue;
                }
                let Ok(md) = fs::metadata(&p) else { continue };
                let mtime = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0);
                items.push((
                    mtime,
                    json!({
                        "instance_id": inst.id,
                        "instance_name": inst.name,
                        "filename": e.file_name().to_string_lossy(),
                        "path": p.to_string_lossy(),
                        "size_kb": (md.len() / 1024).max(1),
                        "mtime": mtime,
                    }),
                ));
            }
        }
        items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        items.into_iter().take(limit).map(|(_, v)| v).collect()
    }

    pub fn list_instance_screenshots(&self, instance_id: &str, limit: usize) -> Vec<Value> {
        self.get_instance(instance_id)
            .map(|inst| self.list_screenshots_of(&[inst], limit))
            .unwrap_or_default()
    }

    pub fn list_all_screenshots(&self, limit: usize) -> Vec<Value> {
        self.list_screenshots_of(&self.all_instances_raw(), limit)
    }

    /// One capture as a data URL, in full size or as a small picture for the gallery.
    pub fn screenshot_data_url(&self, file_path: &str, small: bool) -> Result<String, String> {
        let target = self.resolve_screenshot_path(file_path)?;
        let raw = if small {
            crate::thumbnail::png_thumbnail(&target, 480)?
        } else {
            fs::read(&target).map_err(|e| e.to_string())?
        };
        Ok(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(raw)
        ))
    }

    fn resolve_screenshot_path(&self, file_path: &str) -> Result<PathBuf, String> {
        let target = fs::canonicalize(file_path).map_err(|_| "Chemin de capture non autorisé.".to_string())?;
        let root = fs::canonicalize(&self.instances_dir).map_err(|_| "Chemin de capture non autorisé.".to_string())?;
        let is_png = target
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("png"))
            .unwrap_or(false);
        if !target.starts_with(&root) || !is_png {
            return Err("Chemin de capture non autorisé.".to_string());
        }
        Ok(target)
    }

    pub fn delete_screenshot(&self, file_path: &str) -> Result<bool, String> {
        let target = self.resolve_screenshot_path(file_path)?;
        if target.exists() {
            fs::remove_file(target).map_err(|e| e.to_string())?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn rename_screenshot(&self, file_path: &str, new_name: &str) -> Result<String, String> {
        let target = self.resolve_screenshot_path(file_path)?;
        if !target.exists() {
            return Err("Capture introuvable.".to_string());
        }
        let mut cleaned: String = new_name
            .trim()
            .chars()
            .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
            .collect();
        if cleaned.is_empty() {
            return Err("Nom invalide.".to_string());
        }
        if !cleaned.to_ascii_lowercase().ends_with(".png") {
            cleaned.push_str(".png");
        }
        let dest = target.parent().unwrap().join(&cleaned);
        // Windows would silently replace the other capture. Changing only the case stays possible.
        if dest.exists() && fs::canonicalize(&dest).ok().as_deref() != Some(target.as_path()) {
            return Err(format!("Une capture s'appelle déjà « {cleaned} ». Choisis un autre nom."));
        }
        fs::rename(&target, &dest).map_err(|e| e.to_string())?;
        Ok(dest.to_string_lossy().to_string())
    }

    pub fn copy_screenshot_to_clipboard(&self, file_path: &str) -> Result<bool, String> {
        #[cfg(not(windows))]
        {
            let _ = file_path;
            return Ok(false);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let target = self.resolve_screenshot_path(file_path)?;
            let raw_str = target.to_string_lossy();
            let clean_path = raw_str.strip_prefix(r"\\?\").unwrap_or(&raw_str);
            // The path travels as an environment variable, never as script text.
            let ps = "$ErrorActionPreference = 'Stop'; Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $img = [System.Drawing.Image]::FromFile($env:KZ_SHOT); [System.Windows.Forms.Clipboard]::SetImage($img); $img.Dispose()";
            let status = Command::new("powershell")
                .args(["-NoProfile", "-STA", "-Command", ps])
                .env("KZ_SHOT", clean_path)
                .creation_flags(0x0800_0000)
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("L'image est abîmée ou le presse-papiers est occupé.".to_string());
            }
            Ok(true)
        }
    }

    pub fn read_quick_options(&self, instance_id: &str) -> HashMap<String, String> {
        let mut defaults: HashMap<String, String> = [
            ("fov", "0.0"),
            ("renderDistance", "12"),
            ("simulationDistance", "8"),
            ("maxFps", "144"),
            ("enableVsync", "false"),
            ("lang", "fr_fr"),
            ("mouseSensitivity", "0.5"),
            ("autoJump", "false"),
            ("rawMouseInput", "true"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();

        let opts_file = self.instance_game_dir(instance_id).join("options.txt");
        if let Ok(raw) = fs::read_to_string(opts_file) {
            for line in raw.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    if defaults.contains_key(k) {
                        defaults.insert(k.to_string(), v.trim().to_string());
                    }
                }
            }
        }
        defaults
    }

    pub fn write_quick_options(
        &self,
        instance_id: &str,
        updates: &Map<String, Value>,
    ) -> HashMap<String, String> {
        let allowed = [
            "fov",
            "renderDistance",
            "simulationDistance",
            "maxFps",
            "enableVsync",
            "lang",
            "mouseSensitivity",
            "autoJump",
            "rawMouseInput",
        ];
        let mut clean = HashMap::new();
        for (k, v) in updates {
            if allowed.contains(&k.as_str()) {
                let s = match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                clean.insert(k.clone(), s);
            }
        }
        merge_minecraft_options(&self.instance_game_dir(instance_id).join("options.txt"), &clean);
        self.read_quick_options(instance_id)
    }

    pub fn get_summary_stats(&self) -> Value {
        let instances = self.list_instances();
        let total_playtime: u64 = instances
            .iter()
            .filter_map(|i| i.get("playtime_seconds").and_then(|v| v.as_u64()))
            .sum();
        let total_mods: u64 = instances
            .iter()
            .filter_map(|i| i.get("mods_count").and_then(|v| v.as_u64()))
            .sum();

        let mut total_worlds = 0usize;
        let mut total_screenshots = 0usize;
        let mut total_backups = 0usize;
        for i in &instances {
            let Some(id) = i.get("id").and_then(|v| v.as_str()) else { continue };
            let gdir = self.instance_game_dir(id);
            if let Ok(rd) = fs::read_dir(gdir.join("saves")) {
                total_worlds += rd.flatten().filter(|e| e.path().is_dir()).count();
            }
            if let Ok(rd) = fs::read_dir(gdir.join("screenshots")) {
                total_screenshots += rd
                    .flatten()
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s.eq_ignore_ascii_case("png"))
                            .unwrap_or(false)
                    })
                    .count();
            }
            if let Ok(rd) = fs::read_dir(gdir.join("backups")) {
                total_backups += rd
                    .flatten()
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s.eq_ignore_ascii_case("zip"))
                            .unwrap_or(false)
                    })
                    .count();
            }
        }

        let mut sorted = instances.clone();
        sorted.sort_by(|a, b| {
            let pa = a.get("playtime_seconds").and_then(|v| v.as_u64()).unwrap_or(0);
            let pb = b.get("playtime_seconds").and_then(|v| v.as_u64()).unwrap_or(0);
            pb.cmp(&pa)
        });
        let top_instances: Vec<Value> = sorted
            .into_iter()
            .take(5)
            .map(|i| {
                json!({
                    "id": i.get("id").cloned().unwrap_or(json!("")),
                    "name": i.get("name").cloned().unwrap_or(json!("")),
                    "mc_version": i.get("mc_version").cloned().unwrap_or(json!("")),
                    "loader": i.get("loader").cloned().unwrap_or(json!("vanilla")),
                    "playtime_seconds": i.get("playtime_seconds").cloned().unwrap_or(json!(0)),
                    "mods_count": i.get("mods_count").cloned().unwrap_or(json!(0)),
                })
            })
            .collect();

        json!({
            "instances_count": instances.len(),
            "total_playtime_seconds": total_playtime,
            "total_mods": total_mods,
            "total_worlds": total_worlds,
            "total_screenshots": total_screenshots,
            "total_backups": total_backups,
            "top_instances": top_instances,
        })
    }

    /// Auto-backup all singleplayer worlds in an instance before launch, keeping at most `max_per_world` auto-backups.
    pub fn auto_backup_instance_worlds(&self, instance_id: &str, max_per_world: usize) -> Vec<String> {
        let gdir = self.instance_game_dir(instance_id);
        let saves_dir = gdir.join("saves");
        let backups_dir = gdir.join("backups");
        let Ok(rd) = fs::read_dir(&saves_dir) else {
            return vec![];
        };
        let _ = fs::create_dir_all(&backups_dir);
        let ts = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let mut notes = Vec::new();

        for entry in rd.flatten() {
            let world_path = entry.path();
            if !world_path.is_dir() || !world_path.join("level.dat").is_file() {
                continue;
            }
            let world_name = entry.file_name().to_string_lossy().to_string();
            let safe_world = slugify(&world_name);
            let zip_name = format!("auto_{safe_world}_{ts}.zip");
            let zip_path = backups_dir.join(&zip_name);

            // A partial backup is dropped, and the older ones are then kept.
            if let Err(e) = zip_world(&world_path, &world_name, &zip_path) {
                let _ = fs::remove_file(&zip_path);
                notes.push(format!("Backup auto impossible pour « {world_name} » : {e}"));
            } else {
                notes.push(format!("Backup auto créé : {zip_name}"));
                // Rotate old auto-backups for this world
                let prefix = format!("auto_{safe_world}_");
                let mut existing: Vec<PathBuf> = fs::read_dir(&backups_dir)
                    .ok()
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name()
                            .and_then(|s| s.to_str())
                            .map(|s| s.starts_with(&prefix) && s.ends_with(".zip"))
                            .unwrap_or(false)
                    })
                    .collect();
                existing.sort();
                while existing.len() > max_per_world.max(1) {
                    if let Some(oldest) = existing.first().cloned() {
                        let _ = fs::remove_file(oldest);
                        existing.remove(0);
                    } else {
                        break;
                    }
                }
            }
        }
        notes
    }

    pub fn list_world_backups(&self, instance_id: &str) -> Vec<Value> {
        let backups_dir = self.instance_game_dir(instance_id).join("backups");
        let Ok(rd) = fs::read_dir(&backups_dir) else {
            return vec![];
        };
        let mut items: Vec<(f64, Value)> = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("zip")) != Some(true) {
                continue;
            }
            let Ok(md) = fs::metadata(&p) else { continue };
            let mtime = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let date_str = md
                .modified()
                .ok()
                .map(|st| DateTime::<Local>::from(st).format("%d/%m/%Y %H:%M").to_string())
                .unwrap_or_default();
            items.push((
                mtime,
                json!({
                    "filename": e.file_name().to_string_lossy(),
                    "size_mb": ((md.len() as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0,
                    "date": date_str,
                }),
            ));
        }
        items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        items.into_iter().map(|(_, v)| v).collect()
    }

    /// Replace a world with its backup. The current world is first saved as a new backup, and put
    /// back in place if the restoration fails.
    pub fn restore_world_backup(&self, instance_id: &str, backup_filename: &str) -> Result<Value, String> {
        if !is_safe_filename(backup_filename) || !backup_filename.to_ascii_lowercase().ends_with(".zip") {
            return Err("Nom de sauvegarde invalide.".to_string());
        }
        let gdir = self.instance_game_dir(instance_id);
        let zip_path = gdir.join("backups").join(backup_filename);
        if !zip_path.is_file() {
            return Err("Fichier de sauvegarde introuvable.".to_string());
        }
        let saves_dir = gdir.join("saves");
        let _ = fs::create_dir_all(&saves_dir);

        let file = File::open(&zip_path).map_err(|e| e.to_string())?;
        // World files are already compressed: a real backup never grows a hundredfold.
        let archive_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mut remaining = archive_size.saturating_mul(100).max(MIN_WORLD_BUDGET_BYTES);
        let mut zf = ZipArchive::new(file).map_err(|e| format!("Archive ZIP invalide : {e}"))?;
        check_unpacked_size(&mut zf, remaining)?;

        // Worlds contained in the backup: top-level folders holding at least one file.
        let mut worlds: Vec<String> = Vec::new();
        for i in 0..zf.len() {
            let entry = zf.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel) = safe_relative_path(entry.name()) else {
                continue;
            };
            if rel.components().count() < 2 {
                continue;
            }
            if let Some(world) = rel.iter().next().and_then(|s| s.to_str()) {
                if !worlds.iter().any(|w| w.eq_ignore_ascii_case(world)) {
                    worlds.push(world.to_string());
                }
            }
        }
        if worlds.is_empty() {
            return Err("Cette sauvegarde ne contient aucun monde.".to_string());
        }
        for world in &worlds {
            if is_world_locked(&saves_dir.join(world)) {
                return Err(format!("Le monde « {world} » est ouvert dans Minecraft. Ferme le jeu avant de le restaurer."));
            }
        }

        let mut set_aside: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut safety_backups: Vec<String> = Vec::new();
        let result = (|| -> Result<usize, String> {
            for world in &worlds {
                let current = saves_dir.join(world);
                if !current.is_dir() {
                    continue;
                }
                let saved = self.backup_world(instance_id, world)?;
                safety_backups.push(saved["filename"].as_str().unwrap_or_default().to_string());
                let aside = gdir.join("backups").join(format!(".remplace_{world}"));
                let _ = fs::remove_dir_all(&aside);
                fs::rename(&current, &aside)
                    .map_err(|e| format!("Le monde « {world} » est utilisé par un autre programme : {e}"))?;
                set_aside.push((current, aside));
            }
            let mut restored = 0usize;
            for i in 0..zf.len() {
                let entry = zf.by_index(i).map_err(|e| e.to_string())?;
                let name = entry.name().to_string();
                let Some(rel) = safe_relative_path(&name) else {
                    continue;
                };
                let target = saves_dir.join(rel);
                if name.ends_with('/') {
                    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
                    continue;
                }
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let mut dst = File::create(&target).map_err(|e| e.to_string())?;
                remaining -= copy_limited(entry, &mut dst, remaining)
                    .map_err(|e| format!("Sauvegarde abîmée ({name}) : {e}"))?;
                restored += 1;
            }
            Ok(restored)
        })();

        match result {
            Ok(restored_files) => {
                for (_, aside) in &set_aside {
                    let _ = fs::remove_dir_all(aside);
                }
                Ok(json!({
                    "restored_files": restored_files,
                    "backup": backup_filename,
                    "safety_backups": safety_backups,
                }))
            }
            Err(e) => {
                for (current, aside) in &set_aside {
                    let _ = fs::remove_dir_all(current);
                    let _ = fs::rename(aside, current);
                }
                Err(e)
            }
        }
    }
}

/// True when an id is a plain folder name that Windows keeps as written.
pub fn is_valid_instance_id(id: &str) -> bool {
    is_safe_filename(id) && !id.ends_with(['.', ' '])
}

pub fn get_latest_fabric_loader(mc_version: &str) -> Result<String, String> {
    let url = format!("{FABRIC_META_URL}/versions/loader/{mc_version}");
    let entries = get_json(&url, 12)?;
    let arr = entries
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or_else(|| format!("Fabric n'est pas disponible pour Minecraft {mc_version}"))?;
    for entry in arr {
        if entry
            .get("loader")
            .and_then(|l| l.get("stable"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            if let Some(ver) = entry
                .get("loader")
                .and_then(|l| l.get("version"))
                .and_then(|v| v.as_str())
            {
                return Ok(ver.to_string());
            }
        }
    }
    arr[0]
        .get("loader")
        .and_then(|l| l.get("version"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("Fabric introuvable pour {mc_version}"))
}

pub fn fetch_fabric_profile(mc_version: &str, loader_version: &str) -> Result<Value, String> {
    let url = format!("{FABRIC_META_URL}/versions/loader/{mc_version}/{loader_version}/profile/json");
    get_json(&url, 15)
}

pub fn get_latest_quilt_loader(mc_version: &str) -> Result<String, String> {
    let url = format!("{QUILT_META_URL}/versions/loader/{mc_version}");
    let entries = get_json(&url, 12)?;
    let arr = entries
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or_else(|| format!("Quilt n'est pas disponible pour Minecraft {mc_version}"))?;
    for entry in arr {
        if let Some(ver) = entry
            .get("loader")
            .and_then(|l| l.get("version"))
            .and_then(|v| v.as_str())
        {
            if !ver.contains("beta") && !ver.contains("alpha") {
                return Ok(ver.to_string());
            }
        }
    }
    arr[0]
        .get("loader")
        .and_then(|l| l.get("version"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("Quilt introuvable pour {mc_version}"))
}

pub fn fetch_quilt_profile(mc_version: &str, loader_version: &str) -> Result<Value, String> {
    let url = format!("{QUILT_META_URL}/versions/loader/{mc_version}/{loader_version}/profile/json");
    get_json(&url, 15)
}

/// Resolve the latest NeoForge version for a given MC version (e.g. 1.21.4 -> 21.4.x).
pub fn get_latest_neoforge_loader(mc_version: &str) -> Result<String, String> {
    let parts: Vec<&str> = mc_version.trim().split('.').collect();
    if parts.len() < 2 || parts[0] != "1" {
        return Err(format!("NeoForge non supporté pour Minecraft {mc_version}"));
    }
    let minor = parts[1];
    let patch = parts.get(2).copied().unwrap_or("0");
    let prefix = format!("{minor}.{patch}.");

    let data = get_json(NEOFORGE_VERSIONS_URL, 15)?;
    let versions = data
        .get("versions")
        .and_then(|v| v.as_array())
        .ok_or("Réponse NeoForge invalide")?;

    let matching: Vec<&str> = versions
        .iter()
        .filter_map(|v| v.as_str())
        .filter(|v| v.starts_with(&prefix))
        .collect();

    if matching.is_empty() {
        return Err(format!(
            "NeoForge n'est pas disponible pour Minecraft {mc_version}"
        ));
    }
    // Prefer latest non-beta, else latest matching
    if let Some(stable) = matching.iter().rev().find(|v| !v.contains("beta")) {
        return Ok((*stable).to_string());
    }
    Ok((*matching.last().unwrap()).to_string())
}

/// Resolve the recommended or latest Forge version for a given MC version.
pub fn get_latest_forge_loader(mc_version: &str) -> Result<String, String> {
    let data = get_json(FORGE_PROMOTIONS_URL, 15)?;
    let promos = data
        .get("promos")
        .and_then(|v| v.as_object())
        .ok_or("Réponse Forge promotions invalide")?;
    let rec_key = format!("{mc_version}-recommended");
    let lat_key = format!("{mc_version}-latest");
    if let Some(v) = promos
        .get(&rec_key)
        .or_else(|| promos.get(&lat_key))
        .and_then(|v| v.as_str())
    {
        return Ok(v.to_string());
    }
    Err(format!(
        "Forge n'est pas disponible pour Minecraft {mc_version}"
    ))
}

fn ensure_launcher_profiles_stub(root_dir: &Path) {
    let p = root_dir.join("launcher_profiles.json");
    if !p.exists() {
        let _ = fs::write(&p, r#"{"profiles":{}}"#);
    }
}

fn run_headless_modloader_installer(
    java_exe: &str,
    installer_jar: &Path,
    root_dir: &Path,
    label: &str,
) -> Result<(), String> {
    ensure_launcher_profiles_stub(root_dir);
    let mut cmd = Command::new(java_exe);
    cmd.arg("-jar")
        .arg(installer_jar)
        .arg("--installClient")
        .arg(root_dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Échec du lancement de l'installeur {label} : {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let snippet: String = format!("{stderr}\n{stdout}")
            .chars()
            .take(350)
            .collect();
        return Err(format!("Installation {label} échouée : {snippet}"));
    }
    Ok(())
}

/// Ensure NeoForge is installed into `root_dir` and return its version JSON overlay.
pub fn ensure_neoforge_profile(
    root_dir: &Path,
    cache_dir: &Path,
    java_exe: &str,
    loader_version: &str,
) -> Result<Value, String> {
    let profile_id = format!("neoforge-{loader_version}");
    let json_path = root_dir
        .join("versions")
        .join(&profile_id)
        .join(format!("{profile_id}.json"));
    if !json_path.is_file() {
        let url = format!(
            "{NEOFORGE_MAVEN_URL}/net/neoforged/neoforge/{loader_version}/neoforge-{loader_version}-installer.jar"
        );
        let installer_path = cache_dir
            .join("installers")
            .join(format!("neoforge-{loader_version}-installer.jar"));
        crate::mojang::download_file(&url, &installer_path, None, 60)?;
        run_headless_modloader_installer(java_exe, &installer_path, root_dir, "NeoForge")?;
    }
    let raw = fs::read_to_string(&json_path)
        .map_err(|e| format!("Profil NeoForge introuvable après installation : {e}"))?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

/// Ensure Forge is installed into `root_dir` and return its version JSON overlay.
pub fn ensure_forge_profile(
    root_dir: &Path,
    cache_dir: &Path,
    java_exe: &str,
    mc_version: &str,
    loader_version: &str,
) -> Result<Value, String> {
    let profile_id = format!("{mc_version}-forge-{loader_version}");
    let json_path = root_dir
        .join("versions")
        .join(&profile_id)
        .join(format!("{profile_id}.json"));
    if !json_path.is_file() {
        let full = format!("{mc_version}-{loader_version}");
        let url = format!(
            "{FORGE_MAVEN_URL}/net/minecraftforge/forge/{full}/forge-{full}-installer.jar"
        );
        let installer_path = cache_dir
            .join("installers")
            .join(format!("forge-{full}-installer.jar"));
        crate::mojang::download_file(&url, &installer_path, None, 60)?;
        run_headless_modloader_installer(java_exe, &installer_path, root_dir, "Forge")?;
    }
    let raw = fs::read_to_string(&json_path)
        .map_err(|e| format!("Profil Forge introuvable après installation : {e}"))?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

/// Sync shared global Minecraft options (keybinds, FOV, sensitivity, sound, lang) to an instance.
pub fn sync_global_options_to_instance(root_dir: &Path, game_dir: &Path) {
    let global_file = root_dir.join("global_options.txt");
    if !global_file.is_file() {
        return;
    }
    let Ok(raw) = fs::read_to_string(&global_file) else {
        return;
    };
    let mut map = HashMap::new();
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            if key.starts_with("key_")
                || key.starts_with("soundCategory_")
                || matches!(
                    key,
                    "fov" | "mouseSensitivity" | "lang" | "autoJump" | "rawMouseInput"
                        | "invertYMouse" | "toggleSprint" | "toggleCrouch"
                )
            {
                map.insert(key.to_string(), v.trim().to_string());
            }
        }
    }
    if !map.is_empty() {
        merge_minecraft_options(&game_dir.join("options.txt"), &map);
    }
}

/// Save an instance's keybinds/FOV/sensitivity/sound/lang back into global_options.txt.
pub fn save_instance_options_to_global(root_dir: &Path, game_dir: &Path) {
    let inst_file = game_dir.join("options.txt");
    if !inst_file.is_file() {
        return;
    }
    let Ok(raw) = fs::read_to_string(&inst_file) else {
        return;
    };
    let mut map = HashMap::new();
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            if key.starts_with("key_")
                || key.starts_with("soundCategory_")
                || matches!(
                    key,
                    "fov" | "mouseSensitivity" | "lang" | "autoJump" | "rawMouseInput"
                        | "invertYMouse" | "toggleSprint" | "toggleCrouch"
                )
            {
                map.insert(key.to_string(), v.trim().to_string());
            }
        }
    }
    if !map.is_empty() {
        merge_minecraft_options(&root_dir.join("global_options.txt"), &map);
    }
}
