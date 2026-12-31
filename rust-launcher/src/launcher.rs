//! Minecraft process builder, natives extractor, quick-join support, and game lifecycle manager.

use crate::companion::{ensure_companion_mod, is_companion_file, sync_companion_state};
use crate::config::{AccountProfile, ConfigManager};
use crate::cosmetics::CosmeticsLocker;
use crate::crash_analyzer::analyze_crash;
use crate::instances::{
    ensure_forge_profile, ensure_neoforge_profile, fetch_fabric_profile, fetch_quilt_profile,
    save_instance_options_to_global, sync_global_options_to_instance, GameInstance, InstanceManager,
};
use crate::java_manager::{install_temurin_jre, probe_java_executable, select_best_java};
use crate::modrinth::install_project_to_instance;
use crate::mojang::{
    check_rules, get_os_arch, get_os_name, maven_artifact_key, maven_name_to_path, MojangClient,
    ProgressCb,
};
use crate::optimizer::{compute_optimal_jvm_args, ensure_stream_compatible_config};
use crate::security::MAX_MOD_METADATA_BYTES;
use crate::process_tree::{process_tree, request_close, terminate};
use crate::profile::UserProfileManager;
use crate::server_ping::parse_server_address;
use chrono::Utc;
use serde_json::{json, Value};
use std::collections::{HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use zip::ZipArchive;

/// Split a shell-style JVM argument string preserving quoted tokens.
fn split_args(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut quote_char = '"';

    for ch in raw.chars() {
        if in_quotes {
            if ch == quote_char {
                in_quotes = false;
            } else {
                cur.push(ch);
            }
        } else if ch == '"' || ch == '\'' {
            in_quotes = true;
            quote_char = ch;
        } else if ch.is_whitespace() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn merge_version_profiles(base: &Value, overlay: &Value) -> Value {
    let mut merged = base.clone();
    let Some(obj) = merged.as_object_mut() else {
        return merged;
    };

    if let Some(id) = overlay.get("id") {
        obj.insert("id".into(), id.clone());
    }
    if let Some(mc) = overlay.get("mainClass") {
        obj.insert("mainClass".into(), mc.clone());
    }

    let mut combined_libs: Vec<Value> = Vec::new();
    let mut seen_keys: HashSet<(String, String, String)> = HashSet::new();

    let overlay_libs = overlay
        .get("libraries")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let base_libs = base
        .get("libraries")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    for lib in overlay_libs.into_iter().chain(base_libs.into_iter()) {
        if let Some(name) = lib.get("name").and_then(|v| v.as_str()) {
            if lib.get("natives").is_some() {
                combined_libs.push(lib);
                continue;
            }
            let key = maven_artifact_key(name);
            if !seen_keys.insert(key) {
                continue;
            }
        }
        combined_libs.push(lib);
    }
    obj.insert("libraries".into(), Value::Array(combined_libs));

    if let Some(ov_args) = overlay.get("arguments").and_then(|v| v.as_object()) {
        let mut jvm = base
            .pointer("/arguments/jvm")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if let Some(ov_jvm) = ov_args.get("jvm").and_then(|v| v.as_array()) {
            jvm.extend(ov_jvm.iter().cloned());
        }
        let mut game = base
            .pointer("/arguments/game")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if let Some(ov_game) = ov_args.get("game").and_then(|v| v.as_array()) {
            game.extend(ov_game.iter().cloned());
        }
        obj.insert("arguments".into(), json!({ "jvm": jvm, "game": game }));
    }

    merged
}

pub fn extract_natives(
    version_data: &Value,
    libraries_dir: &Path,
    natives_dir: &Path,
) -> Result<(), String> {
    fs::create_dir_all(natives_dir).map_err(|e| e.to_string())?;
    let os_name = get_os_name();
    let arch_bits = if get_os_arch() == "x64" { "64" } else { "32" };

    let Some(libs) = version_data.get("libraries").and_then(|v| v.as_array()) else {
        return Ok(());
    };
    for lib in libs {
        let rules = lib.get("rules").and_then(|v| v.as_array()).map(|a| a.as_slice());
        if !check_rules(rules) {
            continue;
        }
        let Some(nat_template) = lib
            .get("natives")
            .and_then(|n| n.get(os_name))
            .and_then(|v| v.as_str())
        else {
            continue;
        };
        let native_key = nat_template.replace("${arch}", arch_bits);
        let Some(rel_path) = lib
            .pointer(&format!("/downloads/classifiers/{native_key}/path"))
            .and_then(|v| v.as_str())
        else {
            continue;
        };
        let jar_path = libraries_dir.join(rel_path);
        let Ok(file) = File::open(&jar_path) else {
            continue;
        };
        let Ok(mut zf) = ZipArchive::new(file) else {
            continue;
        };
        for i in 0..zf.len() {
            let Ok(mut entry) = zf.by_index(i) else {
                continue;
            };
            let name = entry.name().to_string();
            if name.starts_with("META-INF/") || name.ends_with('/') {
                continue;
            }
            let Some(fname) = Path::new(&name).file_name() else {
                continue;
            };
            let target = natives_dir.join(fname);
            if target.exists() {
                continue;
            }
            if let Ok(mut dst) = File::create(&target) {
                let _ = std::io::copy(&mut entry, &mut dst);
            }
        }
    }
    Ok(())
}

pub fn build_classpath(
    version_data: &Value,
    base_version_id: &str,
    versions_dir: &Path,
    libraries_dir: &Path,
) -> String {
    let mut entries: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if let Some(libs) = version_data.get("libraries").and_then(|v| v.as_array()) {
        for lib in libs {
            let rules = lib.get("rules").and_then(|v| v.as_array()).map(|a| a.as_slice());
            if !check_rules(rules) {
                continue;
            }
            let p = if let Some(art_path) = lib
                .pointer("/downloads/artifact/path")
                .and_then(|v| v.as_str())
            {
                libraries_dir.join(art_path).to_string_lossy().to_string()
            } else if let Some(name) = lib.get("name").and_then(|v| v.as_str()) {
                libraries_dir
                    .join(maven_name_to_path(name))
                    .to_string_lossy()
                    .to_string()
            } else {
                continue;
            };
            if seen.insert(p.clone()) {
                entries.push(p);
            }
        }
    }

    let client_jar = versions_dir
        .join(base_version_id)
        .join(format!("{base_version_id}.jar"))
        .to_string_lossy()
        .to_string();
    if seen.insert(client_jar.clone()) {
        entries.push(client_jar);
    }

    let sep = if cfg!(windows) { ";" } else { ":" };
    entries.join(sep)
}

fn supports_quick_play(version_data: &Value) -> bool {
    let Some(game_args) = version_data.pointer("/arguments/game").and_then(|v| v.as_array()) else {
        return false;
    };
    for item in game_args {
        if item
            .pointer("/rules/0/features/is_quick_play_multiplayer")
            .is_some()
        {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
pub fn build_launch_command(
    java_exe: &str,
    version_data: &Value,
    base_version_id: &str,
    instance: &GameInstance,
    account: &AccountProfile,
    config: &ConfigManager,
    natives_dir: &Path,
    quick_join_server: &str,
    quick_play_world: &str,
    java_major: u32,
) -> Vec<String> {
    let game_dir = config.instances_dir().join(&instance.id);
    let ram_mb = if instance.ram_mb > 0 {
        instance.ram_mb
    } else {
        config.settings.ram_mb
    };
    let classpath = build_classpath(
        version_data,
        base_version_id,
        &config.versions_dir(),
        &config.libraries_dir(),
    );

    let version_name = version_data
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or(base_version_id);
    let asset_index_id = version_data
        .pointer("/assetIndex/id")
        .and_then(|v| v.as_str())
        .unwrap_or(base_version_id);
    let version_type_raw = version_data
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("release");
    let access_token = if account.access_token.is_empty() {
        "0"
    } else {
        account.access_token.as_str()
    };
    let user_type = if account.account_type == "microsoft" {
        "msa"
    } else {
        "legacy"
    };

    let placeholders: [(&str, String); 15] = [
        ("${auth_player_name}", account.username.clone()),
        ("${version_name}", version_name.to_string()),
        ("${game_directory}", game_dir.to_string_lossy().to_string()),
        ("${assets_root}", config.assets_dir().to_string_lossy().to_string()),
        ("${assets_index_name}", asset_index_id.to_string()),
        ("${auth_uuid}", account.uuid.clone()),
        ("${auth_access_token}", access_token.to_string()),
        ("${clientid}", "kz-luncher".to_string()),
        ("${auth_xuid}", "0".to_string()),
        ("${user_type}", user_type.to_string()),
        ("${version_type}", format!("KZ-Luncher/{version_type_raw}")),
        ("${natives_directory}", natives_dir.to_string_lossy().to_string()),
        ("${launcher_name}", "KZ-Luncher".to_string()),
        ("${launcher_version}", env!("CARGO_PKG_VERSION").to_string()),
        ("${classpath}", classpath.clone()),
    ];

    let substitute = |token: &str| -> String {
        let mut s = token.to_string();
        for (k, v) in &placeholders {
            if s.contains(k) {
                s = s.replace(k, v);
            }
        }
        s
    };

    let xms_mb = if ram_mb <= 4096 {
        ram_mb
    } else {
        ram_mb.min(2048)
    };
    let mut cmd = vec![
        java_exe.to_string(),
        format!("-Xmx{ram_mb}M"),
        format!("-Xms{xms_mb}M"),
    ];
    if config.settings.auto_jvm_tuning {
        cmd.extend(compute_optimal_jvm_args(java_major, ram_mb));
    } else if !config.settings.jvm_args.trim().is_empty() {
        cmd.extend(split_args(&config.settings.jvm_args));
    }

    if let Some(arguments) = version_data.get("arguments").and_then(|v| v.as_object()) {
        if let Some(jvm_args) = arguments.get("jvm").and_then(|v| v.as_array()) {
            for item in jvm_args {
                if let Some(s) = item.as_str() {
                    cmd.push(substitute(s));
                } else if item.is_object() {
                    let rules = item.get("rules").and_then(|v| v.as_array()).map(|a| a.as_slice());
                    if check_rules(rules) {
                        match item.get("value") {
                            Some(Value::String(s)) => cmd.push(substitute(s)),
                            Some(Value::Array(arr)) => {
                                for v in arr {
                                    if let Some(s) = v.as_str() {
                                        cmd.push(substitute(s));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    } else {
        cmd.push(format!("-Djava.library.path={}", natives_dir.display()));
        cmd.push("-cp".to_string());
        cmd.push(classpath);
    }

    let main_class = version_data
        .get("mainClass")
        .and_then(|v| v.as_str())
        .unwrap_or("net.minecraft.client.main.Main");
    cmd.push(main_class.to_string());

    if let Some(arguments) = version_data.get("arguments").and_then(|v| v.as_object()) {
        if let Some(game_args) = arguments.get("game").and_then(|v| v.as_array()) {
            for item in game_args {
                if let Some(s) = item.as_str() {
                    cmd.push(substitute(s));
                } else if item.is_object() {
                    let rules = item.get("rules").and_then(|v| v.as_array()).map(|a| a.as_slice());
                    if check_rules(rules) {
                        match item.get("value") {
                            Some(Value::String(s)) => cmd.push(substitute(s)),
                            Some(Value::Array(arr)) => {
                                for v in arr {
                                    if let Some(s) = v.as_str() {
                                        cmd.push(substitute(s));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    } else if let Some(legacy_args) = version_data
        .get("minecraftArguments")
        .and_then(|v| v.as_str())
    {
        for token in split_args(legacy_args) {
            cmd.push(substitute(&token));
        }
    }

    if config.settings.fullscreen {
        cmd.push("--fullscreen".to_string());
    } else {
        cmd.push("--width".to_string());
        cmd.push(config.settings.resolution_width.to_string());
        cmd.push("--height".to_string());
        cmd.push(config.settings.resolution_height.to_string());
    }

    if !quick_join_server.trim().is_empty() {
        let (host, port) = parse_server_address(quick_join_server);
        if supports_quick_play(version_data) {
            cmd.push("--quickPlayMultiplayer".to_string());
            cmd.push(format!("{host}:{port}"));
        } else {
            cmd.push("--server".to_string());
            cmd.push(host);
            cmd.push("--port".to_string());
            cmd.push(port.to_string());
        }
    } else if !quick_play_world.trim().is_empty() {
        cmd.push("--quickPlaySingleplayer".to_string());
        cmd.push(quick_play_world.trim().to_string());
    }

    cmd
}

pub fn get_process_memory_mb(pid: u32) -> u64 {
    if pid == 0 {
        return 0;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };

        const PROCESS_VM_READ: u32 = 0x0010;
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
            if handle.is_null() {
                return 0;
            }
            let mut counters: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            let ok = GetProcessMemoryInfo(handle, &mut counters, counters.cb);
            CloseHandle(handle);
            if ok != 0 {
                return (counters.WorkingSetSize as u64) / (1024 * 1024);
            }
        }
    }
    0
}

#[derive(Default)]
pub struct ProcessTracker {
    pub active_pid: AtomicU32,
    pub active_child: Mutex<Option<Child>>,
    /// Set when the player asked to stop the game: its exit is then not a crash.
    pub stop_requested: AtomicBool,
}

impl ProcessTracker {
    /// Close Minecraft's window so the world gets saved, then end whatever is still running after
    /// `grace`. Java can run in a child of the process the launcher started.
    pub fn stop_game(&self, grace: Duration) -> bool {
        let pid = self.active_pid.load(Ordering::SeqCst);
        if pid == 0 {
            return false;
        }
        self.stop_requested.store(true, Ordering::SeqCst);

        if request_close(&process_tree(pid)) {
            let deadline = Instant::now() + grace;
            while Instant::now() < deadline {
                if self.active_pid.load(Ordering::SeqCst) != pid {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }

        // Holding the child keeps its pid from being reused while the tree is listed.
        let Ok(mut guard) = self.active_child.lock() else {
            return false;
        };
        let Some(child) = guard.as_mut() else {
            return self.active_pid.load(Ordering::SeqCst) != pid;
        };
        let children: Vec<u32> = process_tree(pid).into_iter().filter(|p| *p != pid).collect();
        let children_ended = children.iter().fold(true, |ok, p| terminate(*p) && ok);
        let root_ended = child.kill().is_ok();
        children_ended && root_ended
    }

    pub fn memory_mb(&self) -> u64 {
        let pid = self.active_pid.load(Ordering::Relaxed);
        if pid == 0 {
            return 0;
        }
        process_tree(pid)
            .into_iter()
            .map(get_process_memory_mb)
            .max()
            .unwrap_or(0)
    }
}

/// Pre-flight check on Fabric/Quilt instances: inspect every enabled JAR's fabric.mod.json
/// in milliseconds and auto-install Fabric API if a mod requires it and it's missing.
pub fn preflight_fabric_dependencies(
    game_dir: &Path,
    mc_version: &str,
    loader: &str,
) -> Vec<String> {
    if loader != "fabric" && loader != "quilt" {
        return vec![];
    }
    let mods_dir = game_dir.join("mods");
    let Ok(rd) = fs::read_dir(&mods_dir) else {
        return vec![];
    };

    let mut installed_ids: HashSet<String> = HashSet::new();
    let mut needs_fabric_api = false;

    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if !p.is_file() || !name.ends_with(".jar") {
            continue;
        }
        if name.contains("fabric-api") || name.contains("qfapi") || name.contains("qsl") {
            installed_ids.insert("fabric-api".to_string());
        }
        // KZ-Client starts without Fabric API, but Minecraft then does not find its textures.
        if is_companion_file(&name) {
            needs_fabric_api = true;
        }
        let Ok(file) = File::open(&p) else { continue };
        let Ok(mut zf) = ZipArchive::new(file) else { continue };
        let Ok(f) = zf.by_name("fabric.mod.json") else { continue };
        let mut buf = String::new();
        if f.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut buf).is_err() {
            continue;
        }
        let Ok(meta) = serde_json::from_str::<Value>(&buf) else { continue };
        if let Some(id) = meta.get("id").and_then(|v| v.as_str()) {
            installed_ids.insert(id.to_ascii_lowercase());
        }
        if let Some(provides) = meta.get("provides").and_then(|v| v.as_array()) {
            for pr in provides {
                if let Some(s) = pr.as_str() {
                    installed_ids.insert(s.to_ascii_lowercase());
                }
            }
        }
        if let Some(deps) = meta.get("depends").and_then(|v| v.as_object()) {
            if deps.contains_key("fabric-api")
                || deps.contains_key("fabric")
                || deps.keys().any(|k| k.starts_with("fabric-"))
            {
                needs_fabric_api = true;
            }
        }
    }

    let has_fabric_api = installed_ids.contains("fabric-api")
        || installed_ids.contains("fabric")
        || installed_ids.contains("quilted_fabric_api");

    let mut notes = Vec::new();
    if needs_fabric_api && !has_fabric_api {
        let slug = if loader == "quilt" { "qsl" } else { "fabric-api" };
        let mut visited = HashSet::new();
        match install_project_to_instance(slug, game_dir, mc_version, loader, "mod", false, &mut visited) {
            Ok(res) => {
                let fname = res.get("filename").and_then(|v| v.as_str()).unwrap_or(slug);
                notes.push(format!(
                    "Dépendance manquante détectée → {fname} installé automatiquement !"
                ));
            }
            Err(_) => {
                notes.push("Attention : un mod exige Fabric API (installe-le depuis l'onglet Modrinth).".to_string());
            }
        }
    }
    notes
}

/// Detect duplicate mod IDs and known incompatible mod pairs inside an instance's `mods/` folder.
pub fn detect_mod_conflicts(game_dir: &Path) -> Vec<Value> {
    let mods_dir = game_dir.join("mods");
    let Ok(rd) = fs::read_dir(&mods_dir) else {
        return vec![];
    };

    let mut by_id: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    let mut filenames: Vec<String> = Vec::new();

    for entry in rd.flatten() {
        let p = entry.path();
        let fname = entry.file_name().to_string_lossy().to_string();
        if !p.is_file() || !fname.to_ascii_lowercase().ends_with(".jar") {
            continue;
        }
        filenames.push(fname.clone());
        let mut mod_id = String::new();
        if let Ok(file) = File::open(&p) {
            if let Ok(mut zf) = ZipArchive::new(file) {
                if let Ok(f) = zf.by_name("fabric.mod.json") {
                    let mut buf = String::new();
                    if f.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut buf).is_ok() {
                        if let Ok(v) = serde_json::from_str::<Value>(&buf) {
                            if let Some(id) = v.get("id").and_then(|s| s.as_str()) {
                                mod_id = id.to_ascii_lowercase();
                            }
                        }
                    }
                }
            }
        }
        if !mod_id.is_empty() {
            by_id.entry(mod_id).or_default().push(fname);
        }
    }

    let mut conflicts: Vec<Value> = Vec::new();
    for (id, mut files) in by_id {
        if files.len() > 1 {
            files.sort();
            let disable_targets: Vec<String> = files[..files.len() - 1].to_vec();
            conflicts.push(json!({
                "kind": "duplicate",
                "title": format!("Doublon détecté : {id}"),
                "detail": format!("Plusieurs versions installées : {}", files.join(", ")),
                "files_to_disable": disable_targets,
            }));
        }
    }

    let find_matching = |needle: &str| -> Option<String> {
        filenames
            .iter()
            .find(|f| f.to_ascii_lowercase().contains(needle))
            .cloned()
    };

    let pairs = [
        ("optifine", "sodium", "OptiFine est incompatible avec Sodium (risque de crash immédiat)."),
        ("optifine", "iris", "OptiFine est incompatible avec Iris Shaders."),
        ("rubidium", "sodium", "Rubidium et Sodium ne peuvent pas être utilisés ensemble."),
        ("embeddium", "sodium", "Embeddium et Sodium sont redondants et incompatibles."),
        ("canary", "lithium", "Canary et Lithium modifient les mêmes mécaniques (incompatibles)."),
    ];
    for (a, b, reason) in pairs {
        if let (Some(fa), Some(fb)) = (find_matching(a), find_matching(b)) {
            conflicts.push(json!({
                "kind": "incompatible",
                "title": format!("Conflit : {fa} ↔ {fb}"),
                "detail": reason,
                "files_to_disable": [fa],
            }));
        }
    }

    conflicts
}

/// Automatically disable conflicting/duplicate JAR files by renaming them to `.jar.disabled`.
pub fn fix_mod_conflicts(game_dir: &Path) -> Value {
    let conflicts = detect_mod_conflicts(game_dir);
    let mods_dir = game_dir.join("mods");
    let mut disabled = Vec::new();
    for c in &conflicts {
        if let Some(arr) = c.get("files_to_disable").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(fname) = item.as_str() {
                    let src = mods_dir.join(fname);
                    let dst = mods_dir.join(format!("{fname}.disabled"));
                    if src.is_file() && fs::rename(&src, &dst).is_ok() {
                        disabled.push(fname.to_string());
                    }
                }
            }
        }
    }
    json!({
        "disabled": disabled,
        "remaining": detect_mod_conflicts(game_dir).len(),
    })
}

#[allow(clippy::too_many_arguments)]
pub fn prepare_and_spawn_minecraft(
    instance_id: &str,
    quick_join_server: &str,
    quick_play_world: &str,
    config: &ConfigManager,
    instances: &InstanceManager,
    account: &AccountProfile,
    cosmetics: &CosmeticsLocker,
    profile: &UserProfileManager,
    mojang: &MojangClient,
    tracker: Arc<ProcessTracker>,
    progress_cb: ProgressCb<'_>,
    log_cb: Arc<dyn Fn(String) + Send + Sync>,
    exit_cb: Arc<dyn Fn(i32, Option<Value>) + Send + Sync>,
) -> Result<(), String> {
    let mut instance = instances
        .get_instance(instance_id)
        .ok_or_else(|| format!("Instance introuvable : {instance_id}"))?;

    let base_version = mojang.get_version_json(&instance.mc_version)?;

    let required_java = base_version
        .pointer("/javaVersion/majorVersion")
        .and_then(|v| v.as_u64())
        .unwrap_or(17) as u32;
    let java_exe = match select_best_java(
        required_java,
        &config.runtimes_dir(),
        &config.settings.java_path,
    ) {
        Some(p) => p,
        None => install_temurin_jre(required_java, &config.runtimes_dir(), Some(progress_cb))?,
    };

    let version_data = if instance.loader == "fabric" && !instance.loader_version.is_empty() {
        progress_cb(
            &format!("Chargement du profil Fabric {}...", instance.loader_version),
            0,
            1,
        );
        let fabric_json = fetch_fabric_profile(&instance.mc_version, &instance.loader_version)?;
        merge_version_profiles(&base_version, &fabric_json)
    } else if instance.loader == "quilt" && !instance.loader_version.is_empty() {
        progress_cb(
            &format!("Chargement du profil Quilt {}...", instance.loader_version),
            0,
            1,
        );
        let quilt_json = fetch_quilt_profile(&instance.mc_version, &instance.loader_version)?;
        merge_version_profiles(&base_version, &quilt_json)
    } else if instance.loader == "neoforge" && !instance.loader_version.is_empty() {
        progress_cb(
            &format!("Installation/Chargement de NeoForge {}...", instance.loader_version),
            0,
            1,
        );
        let nf_json = ensure_neoforge_profile(
            &config.root_dir,
            &config.cache_dir(),
            &java_exe,
            &instance.loader_version,
        )?;
        merge_version_profiles(&base_version, &nf_json)
    } else if instance.loader == "forge" && !instance.loader_version.is_empty() {
        progress_cb(
            &format!("Installation/Chargement de Forge {}...", instance.loader_version),
            0,
            1,
        );
        let forge_json = ensure_forge_profile(
            &config.root_dir,
            &config.cache_dir(),
            &java_exe,
            &instance.mc_version,
            &instance.loader_version,
        )?;
        merge_version_profiles(&base_version, &forge_json)
    } else {
        base_version.clone()
    };

    mojang.ensure_version_files(
        &version_data,
        Some(&instance.mc_version),
        Some(progress_cb),
        16,
    )?;

    let natives_dir = config.versions_dir().join(&instance.mc_version).join("natives");
    progress_cb("Extraction des librairies natives...", 98, 100);
    extract_natives(&version_data, &config.libraries_dir(), &natives_dir)?;

    instance.last_played = Utc::now().to_rfc3339();
    let _ = instances.save_instance(&instance);

    let actual_java_major = probe_java_executable(Path::new(&java_exe))
        .map(|i| i.major)
        .unwrap_or(required_java);

    let cmd_args = build_launch_command(
        &java_exe,
        &version_data,
        &instance.mc_version,
        &instance,
        account,
        config,
        &natives_dir,
        quick_join_server,
        quick_play_world,
        actual_java_major,
    );

    progress_cb("Lancement de Minecraft...", 100, 100);
    let extra = if !quick_join_server.trim().is_empty() {
        format!(" → serveur {quick_join_server}")
    } else if !quick_play_world.trim().is_empty() {
        format!(" → monde {quick_play_world}")
    } else {
        String::new()
    };
    log_cb(format!(
        "[KZ-Luncher] Lancement de {} ({} / {}){extra}",
        instance.name, instance.mc_version, instance.loader
    ));
    let gc_mode = if config.settings.auto_jvm_tuning && actual_java_major >= 21 {
        "ZGC Générationnel"
    } else if config.settings.auto_jvm_tuning {
        "G1GC Basse Latence"
    } else {
        "JVM Personnalisée"
    };
    let prio = if config.settings.high_priority {
        " + Priorité Haute"
    } else {
        ""
    };
    log_cb(format!("[KZ Turbo] Java {actual_java_major} · {gc_mode}{prio}"));

    let game_dir = instances.instance_game_dir(&instance.id);
    if config.settings.auto_backup_worlds {
        for bnote in instances.auto_backup_instance_worlds(&instance.id, 3) {
            log_cb(format!("[KZ Backup] {bnote}"));
        }
    }
    if config.settings.sync_global_options {
        sync_global_options_to_instance(&config.root_dir, &game_dir);
        log_cb("[KZ Options] Options globales synchronisées vers l'instance.".to_string());
    }
    // Before the dependency check, which has to see KZ-Client.
    let companion_enabled = config.settings.companion_mod && instance.kz_client;
    if let Some(comp_note) = ensure_companion_mod(
        &game_dir,
        &instance.loader,
        &instance.mc_version,
        companion_enabled,
    ) {
        log_cb(format!("[KZ Client] {comp_note}"));
    }
    for pre_note in preflight_fabric_dependencies(&game_dir, &instance.mc_version, &instance.loader) {
        log_cb(format!("[KZ Pre-Flight] {pre_note}"));
    }
    for conflict in detect_mod_conflicts(&game_dir) {
        let title = conflict.get("title").and_then(|v| v.as_str()).unwrap_or("Conflit");
        let detail = conflict.get("detail").and_then(|v| v.as_str()).unwrap_or("");
        log_cb(format!("[KZ Conflit] {title} — {detail}"));
    }
    for fix_note in ensure_stream_compatible_config(&game_dir) {
        log_cb(format!("[KZ Stream-Fix] {fix_note}"));
    }

    if companion_enabled && (instance.loader == "fabric" || instance.loader == "quilt") {
        sync_companion_state(&game_dir, config, cosmetics, profile);
    }

    let mut command = Command::new(&cmd_args[0]);
    command
        .args(&cmd_args[1..])
        .current_dir(&game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut flags = 0x0800_0000u32; // CREATE_NO_WINDOW
        if config.settings.high_priority {
            flags |= 0x0000_8000u32; // ABOVE_NORMAL_PRIORITY_CLASS
        }
        command.creation_flags(flags);
    }

    let mut child = command
        .spawn()
        .map_err(|e| format!("Impossible de démarrer Java : {e}"))?;
    let pid = child.id();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    tracker.stop_requested.store(false, Ordering::SeqCst);
    if let Ok(mut g) = tracker.active_child.lock() {
        *g = Some(child);
    }
    tracker.active_pid.store(pid, Ordering::SeqCst);

    let inst_id_owned = instance.id.clone();
    let instances_clone = instances.clone();
    let sync_global_on_exit = config.settings.sync_global_options;
    let root_dir_owned = config.root_dir.clone();
    let game_dir_owned = game_dir.clone();
    let started = Instant::now();

    std::thread::spawn(move || {
        let recent_logs: Arc<Mutex<VecDeque<String>>> =
            Arc::new(Mutex::new(VecDeque::with_capacity(400)));

        let stderr_handle = stderr.map(|err_pipe| {
            let log_cb_err = Arc::clone(&log_cb);
            let logs_err = Arc::clone(&recent_logs);
            std::thread::spawn(move || {
                let reader = BufReader::new(err_pipe);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut q) = logs_err.lock() {
                        if q.len() >= 400 {
                            q.pop_front();
                        }
                        q.push_back(line.clone());
                    }
                    log_cb_err(line);
                }
            })
        });

        if let Some(out_pipe) = stdout {
            let reader = BufReader::new(out_pipe);
            for line in reader.lines().map_while(Result::ok) {
                if let Ok(mut q) = recent_logs.lock() {
                    if q.len() >= 400 {
                        q.pop_front();
                    }
                    q.push_back(line.clone());
                }
                log_cb(line);
            }
        }

        if let Some(h) = stderr_handle {
            let _ = h.join();
        }

        let exit_code = tracker
            .active_child
            .lock()
            .ok()
            .and_then(|mut g| g.take())
            .and_then(|mut c| c.wait().ok())
            .and_then(|s| s.code())
            .unwrap_or(-1);
        tracker.active_pid.store(0, Ordering::SeqCst);

        let elapsed = started.elapsed().as_secs();
        instances_clone.add_playtime(&inst_id_owned, elapsed);
        if sync_global_on_exit {
            save_instance_options_to_global(&root_dir_owned, &game_dir_owned);
        }
        let logs_vec: Vec<String> = recent_logs
            .lock()
            .map(|q| q.iter().cloned().collect())
            .unwrap_or_default();
        let diagnosis = if tracker.stop_requested.load(Ordering::SeqCst) {
            None
        } else {
            analyze_crash(&logs_vec, exit_code)
        };
        log_cb(format!(
            "[KZ-Luncher] Processus terminé (code {exit_code}, durée {elapsed}s)"
        ));
        exit_cb(exit_code, diagnosis);
    });

    Ok(())
}
