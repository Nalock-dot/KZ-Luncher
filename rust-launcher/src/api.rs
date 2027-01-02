//! Full LauncherAPI dispatcher (all 88 JS-exposed methods + batched log streaming + events).

use crate::auth;
use crate::companion::{
    ensure_companion_mod, is_companion_installed, queue_live_world_commands, read_companion_cosmetics_back,
    sync_companion_state,
};
use crate::config::{get_system_info, jvm_presets, ConfigManager, LauncherSettings, SavedServer};
use crate::cosmetics::CosmeticsLocker;
use crate::discord_rpc::DiscordRPC;
use crate::instances::{fetch_fabric_profile, fetch_quilt_profile, InstanceManager};
use crate::java_manager::{detect_java_installations, install_temurin_jre};
use crate::launcher::{
    detect_mod_conflicts, fix_mod_conflicts, merge_version_profiles, prepare_and_spawn_minecraft,
    ProcessTracker,
};
use crate::modpacks::{export_instance_mrpack, install_modrinth_modpack, install_mrpack_file};
use crate::modrinth::{
    check_and_update_mods, get_project_details, install_fps_boost_pack, install_project_to_instance,
    install_specific_version, search_projects,
};
use crate::mojang::MojangClient;
use crate::nbt::is_world_locked;
use crate::news::{
    fetch_launcher_news, fetch_minecraft_news, fetch_patch_note_body,
    fetch_trending_mods_news, fetch_youtube_videos,
};
use crate::optimizer::{apply_performance_profile, performance_profiles_summary};
use crate::profile::{UserProfileManager, ALLOWED_IMAGE_EXTS};
use crate::security::{
    check_unpacked_size, copy_limited, is_safe_filename, redact_sensitive_text, scan_mod_jar, MAX_MOD_METADATA_BYTES,
};
use crate::server_ping::ping_servers_batch;
use crate::shell::{open_folder, open_url};
use crate::shortcuts::create_instance_desktop_shortcut;
use crate::skins::{fetch_player_skin_data_url, validate_minecraft_skin_png, SkinWardrobe};
use crate::updater::{
    check_github_update, download_and_apply_update, APP_VERSION, DISCORD_INVITE_URL,
};
use base64::Engine;
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zip::ZipArchive;

#[derive(Debug, Clone)]
pub enum UiEvent {
    EvalJs(String),
    Minimize,
    SetMaximized(bool),
    Close,
    DragWindow,
}

pub type EventSink = Arc<dyn Fn(UiEvent) + Send + Sync>;

/// Settings a `.kzprofile` may change. Java path, JVM arguments, update repository, account and
/// server endpoints stay whatever this PC already uses.
const PROFILE_IMPORT_KEYS: &[&str] = &[
    "ram_mb",
    "resolution_width",
    "resolution_height",
    "fullscreen",
    "theme",
    "cozy_unlocked",
    "performance_mode",
    "companion_mod",
    "auto_jvm_tuning",
    "high_priority",
    "native_window_frame",
    "discord_rpc",
    "language",
    "minimize_on_launch",
    "close_on_launch",
    "auto_backup_worlds",
    "sync_global_options",
    "saved_servers",
];

const MAX_PROFILE_ARCHIVE_BYTES: u64 = 256 * 1024 * 1024;

/// An address Minecraft can join: a domain or an IP, with an optional port.
fn clean_server_address(raw: &str) -> Result<String, String> {
    let addr = raw.trim();
    let bad = addr.is_empty()
        || addr.chars().any(|c| c.is_whitespace() || "/\\\"'<>".contains(c))
        || addr
            .rsplit_once(':')
            .is_some_and(|(host, port)| host.is_empty() || port.parse::<u16>().is_err());
    if bad {
        return Err("Adresse du serveur invalide. Exemple : play.monserveur.fr".to_string());
    }
    Ok(addr.to_string())
}

/// Files a `.kzprofile` may write in the launcher folder, besides its settings.
fn is_profile_file(name: &str) -> bool {
    if matches!(name, "cosmetics.json" | "global_options.txt") {
        return true;
    }
    let Some((folder, file)) = name.split_once('/') else {
        return false;
    };
    let ext = file.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    is_safe_filename(file)
        && match folder {
            "skins" => file == "wardrobe.json" || ext == "png",
            "profile" => file == "profile.json" || ALLOWED_IMAGE_EXTS.contains(&ext.as_str()),
            _ => false,
        }
}

/// Accounts as the interface sees them: the Microsoft and Minecraft tokens stay in the launcher.
fn public_account<T: serde::Serialize>(account: T) -> Value {
    let mut value = serde_json::to_value(account).unwrap_or_else(|_| json!({}));
    let entries = match &mut value {
        Value::Array(list) => list.iter_mut().collect(),
        other => vec![other],
    };
    for entry in entries {
        if let Value::Object(map) = entry {
            map.remove("access_token");
            map.remove("refresh_token");
        }
    }
    value
}

pub struct LauncherApi {
    pub config: Mutex<ConfigManager>,
    pub instances: InstanceManager,
    pub skins: Mutex<SkinWardrobe>,
    pub cosmetics: Mutex<CosmeticsLocker>,
    pub profile: Mutex<UserProfileManager>,
    pub mojang: MojangClient,
    pub tracker: Arc<ProcessTracker>,
    pub discord: DiscordRPC,
    pub launching: AtomicBool,
    pub game_running: AtomicBool,
    pub is_maximized: AtomicBool,
    pub auto_launch_instance: String,
    /// Instance shown on screen while files are dragged over the window, empty for the active one.
    drop_target: Mutex<String>,
    log_buffer: Mutex<Vec<String>>,
    log_flusher_running: AtomicBool,
    event_sink: EventSink,
}

fn arg_str(args: &[Value], idx: usize, default: &str) -> String {
    args.get(idx)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| default.to_string())
}

fn arg_bool(args: &[Value], idx: usize, default: bool) -> bool {
    args.get(idx).and_then(|v| v.as_bool()).unwrap_or(default)
}

fn arg_u32(args: &[Value], idx: usize, default: u32) -> u32 {
    args.get(idx)
        .and_then(|v| v.as_u64())
        .map(|n| n as u32)
        .unwrap_or(default)
}

fn arg_map(args: &[Value], idx: usize) -> Map<String, Value> {
    args.get(idx)
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default()
}

/// Mods do nothing without a loader: refuse them instead of installing a file for another loader.
fn require_mod_loader(loader: &str, project_type: &str) -> Result<(), String> {
    if loader == "vanilla" && project_type == "mod" {
        return Err("Cette instance est en Vanilla : passe-la en Fabric pour utiliser des mods.".to_string());
    }
    Ok(())
}

impl LauncherApi {
    pub fn new(
        root_dir: Option<PathBuf>,
        auto_launch_instance: String,
        event_sink: EventSink,
    ) -> Arc<Self> {
        let cfg = ConfigManager::new(root_dir);
        let instances = InstanceManager::new(cfg.instances_dir());
        let skins = SkinWardrobe::new(&cfg.root_dir);
        let cosmetics = CosmeticsLocker::new(&cfg.root_dir);
        let profile = UserProfileManager::new(&cfg.root_dir);
        let mojang = MojangClient::new(
            cfg.versions_dir(),
            cfg.libraries_dir(),
            cfg.assets_dir(),
            Some(cfg.cache_dir()),
        );
        let discord = DiscordRPC::new(&cfg.settings.discord_app_id);
        if cfg.settings.discord_rpc && !cfg.settings.discord_app_id.is_empty() {
            discord.update_presence_async(
                "Dans le menu".to_string(),
                format!("KZ-Luncher v{APP_VERSION}"),
                false,
            );
        }

        Arc::new(Self {
            config: Mutex::new(cfg),
            instances,
            skins: Mutex::new(skins),
            cosmetics: Mutex::new(cosmetics),
            profile: Mutex::new(profile),
            mojang,
            tracker: Arc::new(ProcessTracker::default()),
            discord,
            launching: AtomicBool::new(false),
            game_running: AtomicBool::new(false),
            is_maximized: AtomicBool::new(false),
            auto_launch_instance,
            drop_target: Mutex::new(String::new()),
            log_buffer: Mutex::new(Vec::new()),
            log_flusher_running: AtomicBool::new(false),
            event_sink,
        })
    }

    pub fn emit(&self, event_name: &str, payload: Value) {
        let ev_json = serde_json::to_string(event_name).unwrap_or_else(|_| "\"\"".into());
        let pl_json = serde_json::to_string(&payload).unwrap_or_else(|_| "null".into());
        let js = format!(
            "window.onBackendEvent && window.onBackendEvent({ev_json}, {pl_json});"
        );
        (self.event_sink)(UiEvent::EvalJs(js));
    }

    pub fn queue_log(self: &Arc<Self>, line: String) {
        let safe = redact_sensitive_text(&line);
        if let Ok(mut buf) = self.log_buffer.lock() {
            buf.push(safe);
        }
        if !self.log_flusher_running.swap(true, Ordering::SeqCst) {
            let api = Arc::clone(self);
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(250));
                let batch = {
                    let Ok(mut buf) = api.log_buffer.lock() else {
                        api.log_flusher_running.store(false, Ordering::SeqCst);
                        return;
                    };
                    if buf.is_empty() {
                        api.log_flusher_running.store(false, Ordering::SeqCst);
                        return;
                    }
                    std::mem::take(&mut *buf)
                };
                api.emit("logs_batch", json!({ "lines": batch }));
            });
        }
    }

    fn sync_companion_all(&self) {
        let cfg = self.config.lock().unwrap().clone();
        if !cfg.settings.companion_mod {
            return;
        }
        let cos = self.cosmetics.lock().unwrap().clone();
        let prof = self.profile.lock().unwrap().clone();
        for inst in self.instances.all_instances_raw() {
            if inst.kz_client && (inst.loader == "fabric" || inst.loader == "quilt") {
                let gdir = self.instances.instance_game_dir(&inst.id);
                if gdir.exists() {
                    sync_companion_state(&gdir, &cfg, &cos, &prof);
                }
            }
        }
    }

    pub fn get_storage_info(&self) -> Value {
        let cfg = self.config.lock().unwrap();
        let mut storage = cfg.get_storage_breakdown();
        let rdir = cfg.runtimes_dir();
        drop(cfg);
        let stats = self.instances.get_summary_stats();
        let java_count = detect_java_installations(Some(&rdir)).len();
        if let Some(obj) = storage.as_object_mut() {
            obj.insert("stats".into(), stats);
            obj.insert("java_count".into(), Value::from(java_count));
        }
        storage
    }

    pub fn dispatch(self: &Arc<Self>, method: &str, args: &[Value]) -> Result<Value, String> {
        match method {
            // --- Window controls ---
            "minimize_window" => {
                (self.event_sink)(UiEvent::Minimize);
                Ok(Value::Null)
            }
            "toggle_maximize" => {
                let next = !self.is_maximized.load(Ordering::SeqCst);
                self.is_maximized.store(next, Ordering::SeqCst);
                (self.event_sink)(UiEvent::SetMaximized(next));
                Ok(json!({ "maximized": next }))
            }
            "close_window" => {
                self.discord.close();
                (self.event_sink)(UiEvent::Close);
                Ok(Value::Null)
            }
            "__drag_window" => {
                (self.event_sink)(UiEvent::DragWindow);
                Ok(Value::Null)
            }

            // --- State, Telemetry & Settings ---
            "get_initial_state" => {
                let cfg = self.config.lock().unwrap();
                let settings = serde_json::to_value(&cfg.settings).unwrap_or(json!({}));
                let accounts = public_account(&cfg.accounts);
                let active_account = public_account(cfg.get_active_account());
                let root_dir = cfg.root_dir.to_string_lossy().to_string();
                let config_warning = cfg.load_warning.clone();
                drop(cfg);

                let skins_g = self.skins.lock().unwrap();
                let skins_list = skins_g.list_skins();
                let active_skin = skins_g.get_active_skin();
                drop(skins_g);

                let cosmetics_state = self.cosmetics.lock().unwrap().get_state();
                let profile_state = self.profile.lock().unwrap().get_profile();

                Ok(json!({
                    "app_version": APP_VERSION,
                    "discord_invite": DISCORD_INVITE_URL,
                    "settings": settings,
                    "accounts": accounts,
                    "active_account": active_account,
                    "instances": self.instances.list_instances(),
                    "skins": skins_list,
                    "active_skin": active_skin,
                    "cosmetics": cosmetics_state,
                    "profile": profile_state,
                    "system_info": get_system_info(),
                    "jvm_presets": jvm_presets(),
                    "perf_profiles": performance_profiles_summary(),
                    "root_dir": root_dir,
                    "config_warning": config_warning,
                    "is_launching": self.launching.load(Ordering::Relaxed),
                    "is_game_running": self.game_running.load(Ordering::Relaxed),
                    "auto_launch_instance": self.auto_launch_instance,
                }))
            }
            "update_settings" => {
                let updates = arg_map(args, 0);
                let (updated, root) = {
                    let mut cfg = self.config.lock().unwrap();
                    (cfg.update_settings(&updates), cfg.root_dir.clone())
                };
                if updated.gpu_choice != "on" {
                    crate::display::undo_fast_gpu(&root);
                }
                self.sync_companion_all();
                self.discord.set_client_id(&updated.discord_app_id);
                if updated.discord_rpc && !updated.discord_app_id.is_empty() {
                    self.discord.update_presence_async(
                        "Dans le menu".to_string(),
                        format!("KZ-Luncher v{APP_VERSION}"),
                        false,
                    );
                } else {
                    self.discord.clear_presence();
                }
                Ok(serde_json::to_value(&updated).unwrap_or(json!({})))
            }
            "open_folder" => {
                let subpath = arg_str(args, 0, "");
                let root = self.config.lock().unwrap().root_dir.clone();
                let target = if subpath.is_empty() {
                    root
                } else {
                    root.join(&subpath)
                };
                let _ = fs::create_dir_all(&target);
                open_folder(&target);
                Ok(Value::Null)
            }
            "open_file_location" => {
                let file_path = arg_str(args, 0, "");
                let p = Path::new(&file_path);
                let target = if p.is_file() {
                    p.parent().unwrap_or(p)
                } else {
                    p
                };
                open_folder(target);
                Ok(Value::Null)
            }
            "open_external_url" => {
                open_url(&arg_str(args, 0, ""));
                Ok(Value::Null)
            }
            "open_discord_invite" => {
                open_url(DISCORD_INVITE_URL);
                Ok(Value::Null)
            }
            "check_launcher_update" => {
                let repo = self.config.lock().unwrap().settings.github_repo.clone();
                Ok(check_github_update(&repo, APP_VERSION))
            }
            "get_storage_info" => Ok(self.get_storage_info()),
            "clear_launcher_cache" => {
                self.config.lock().unwrap().clear_cache();
                Ok(self.get_storage_info())
            }
            "redeem_secret_code" => {
                let clean = arg_str(args, 0, "").trim().to_ascii_uppercase();
                if clean == "MONA" {
                    let mut m = Map::new();
                    m.insert("cozy_unlocked".into(), Value::Bool(true));
                    m.insert("theme".into(), Value::from("cozy"));
                    self.config.lock().unwrap().update_settings(&m);
                    self.sync_companion_all();
                    Ok(json!({
                        "unlocked": true,
                        "theme": "cozy",
                        "message": "Code MONA validé — Thème secret Cozy Pastel activé !"
                    }))
                } else {
                    Ok(json!({
                        "unlocked": false,
                        "message": "Code secret incorrect."
                    }))
                }
            }
            "get_game_stats" => {
                let running = self.game_running.load(Ordering::Relaxed);
                let memory_mb = if running { self.tracker.memory_mb() } else { 0 };
                Ok(json!({ "running": running, "memory_mb": memory_mb }))
            }
            "browse_java_dialog" => {
                let picked = rfd::FileDialog::new()
                    .add_filter("Exécutable Java", &["exe"])
                    .pick_file();
                Ok(Value::from(
                    picked
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default(),
                ))
            }

            // --- News & Servers ---
            "get_news" => {
                let cache = self.config.lock().unwrap().cache_dir();
                Ok(Value::Array(fetch_minecraft_news(Some(&cache), 8)))
            }
            "get_patch_note_body" => {
                let content_path = arg_str(args, 0, "");
                let cache = self.config.lock().unwrap().cache_dir();
                Ok(Value::from(fetch_patch_note_body(&content_path, Some(&cache))))
            }
            "get_trending_mods_news" => {
                let cache = self.config.lock().unwrap().cache_dir();
                Ok(Value::Array(fetch_trending_mods_news(Some(&cache), 8)))
            }
            "get_youtube_videos" => {
                let cache = self.config.lock().unwrap().cache_dir();
                Ok(Value::Array(fetch_youtube_videos(Some(&cache), 6)))
            }
            "get_launcher_news" => {
                let (repo, cache) = {
                    let cfg = self.config.lock().unwrap();
                    (cfg.settings.github_repo.clone(), cfg.cache_dir())
                };
                Ok(json!({
                    "current": APP_VERSION,
                    "items": fetch_launcher_news(&repo, Some(&cache), 2),
                }))
            }
            "ping_servers" => {
                let servers = self.config.lock().unwrap().settings.saved_servers.clone();
                Ok(Value::Array(ping_servers_batch(&servers)))
            }
            "add_server" => {
                let name_in = arg_str(args, 0, "");
                let addr_in = arg_str(args, 1, "");
                let clean_addr = clean_server_address(&addr_in)?;
                let clean_name = if name_in.trim().is_empty() {
                    clean_addr.clone()
                } else {
                    name_in.trim().to_string()
                };
                let servers = {
                    let mut cfg = self.config.lock().unwrap();
                    if cfg
                        .settings
                        .saved_servers
                        .iter()
                        .any(|s| s.address.eq_ignore_ascii_case(&clean_addr))
                    {
                        return Err("Ce serveur est déjà dans ta liste.".to_string());
                    }
                    cfg.settings.saved_servers.push(SavedServer {
                        name: clean_name,
                        address: clean_addr,
                        favorite: false,
                    });
                    cfg.save();
                    cfg.settings.saved_servers.clone()
                };
                self.sync_companion_all();
                Ok(Value::Array(ping_servers_batch(&servers)))
            }
            "update_server" => {
                let old = arg_str(args, 0, "");
                let name = arg_str(args, 1, "").trim().to_string();
                let address = clean_server_address(&arg_str(args, 2, ""))?;
                let servers = {
                    let mut cfg = self.config.lock().unwrap();
                    let list = &mut cfg.settings.saved_servers;
                    if list
                        .iter()
                        .any(|s| s.address != old && s.address.eq_ignore_ascii_case(&address))
                    {
                        return Err("Ce serveur est déjà dans ta liste.".to_string());
                    }
                    let Some(srv) = list.iter_mut().find(|s| s.address == old) else {
                        return Err("Serveur introuvable.".to_string());
                    };
                    srv.name = if name.is_empty() { address.clone() } else { name };
                    srv.address = address;
                    cfg.save();
                    cfg.settings.saved_servers.clone()
                };
                self.sync_companion_all();
                Ok(Value::Array(ping_servers_batch(&servers)))
            }
            // Favorites come first, here and in the game menu, which offers the first server.
            "set_server_favorite" => {
                let addr = arg_str(args, 0, "");
                let favorite = arg_bool(args, 1, true);
                let servers = {
                    let mut cfg = self.config.lock().unwrap();
                    let list = &mut cfg.settings.saved_servers;
                    let Some(srv) = list.iter_mut().find(|s| s.address == addr) else {
                        return Err("Serveur introuvable.".to_string());
                    };
                    srv.favorite = favorite;
                    list.sort_by_key(|s| !s.favorite);
                    cfg.save();
                    cfg.settings.saved_servers.clone()
                };
                self.sync_companion_all();
                Ok(json!(servers))
            }
            "remove_server" => {
                let addr = arg_str(args, 0, "");
                let servers = {
                    let mut cfg = self.config.lock().unwrap();
                    cfg.settings.saved_servers.retain(|s| s.address != addr);
                    cfg.save();
                    cfg.settings.saved_servers.clone()
                };
                self.sync_companion_all();
                Ok(Value::Array(ping_servers_batch(&servers)))
            }

            // --- Versions & Java ---
            "get_mc_versions" => {
                let include_snapshots = arg_bool(args, 0, false);
                let mut list = self.mojang.list_versions(include_snapshots)?;
                list.truncate(70);
                Ok(Value::Array(list))
            }
            "detect_java" => {
                let rdir = self.config.lock().unwrap().runtimes_dir();
                let found = detect_java_installations(Some(&rdir));
                Ok(serde_json::to_value(found).unwrap_or(json!([])))
            }
            "install_java" => {
                let major = arg_u32(args, 0, 21);
                let api = Arc::clone(self);
                std::thread::spawn(move || {
                    let rdir = api.config.lock().unwrap().runtimes_dir();
                    let cb = |msg: &str, cur: usize, tot: usize| {
                        api.emit(
                            "progress",
                            json!({"message": msg, "current": cur, "total": tot}),
                        );
                    };
                    match install_temurin_jre(major, &rdir, Some(&cb)) {
                        Ok(path) => {
                            let mut m = Map::new();
                            m.insert("java_path".into(), Value::from(path.clone()));
                            api.config.lock().unwrap().update_settings(&m);
                            api.emit("java_installed", json!({"major": major, "path": path}));
                        }
                        Err(e) => api.emit("error", json!({"message": e})),
                    }
                });
                Ok(json!({ "started": true }))
            }

            // --- Instances ---
            "list_instances" => Ok(Value::Array(self.instances.list_instances())),
            "create_instance" => {
                let name = arg_str(args, 0, "Nouvelle Instance");
                let mc_version = arg_str(args, 1, "1.21.4");
                let loader = arg_str(args, 2, "vanilla");
                let icon = arg_str(args, 3, "aurora");
                let accent = arg_str(args, 4, "#22c55e");
                let kz_client = args.get(5).and_then(|v| v.as_bool()).unwrap_or(true);
                let created = self.instances.create_instance(
                    &name,
                    &mc_version,
                    &loader,
                    &icon,
                    0,
                    &accent,
                    "",
                    "",
                )?;
                if let Some(id) = created.get("id").and_then(|v| v.as_str()) {
                    if !kz_client {
                        let mut choice = Map::new();
                        choice.insert("kz_client".into(), Value::Bool(false));
                        self.instances.update_instance(id, &choice)?;
                    }
                    let mut m = Map::new();
                    m.insert("active_instance_id".into(), Value::from(id));
                    self.config.lock().unwrap().update_settings(&m);
                }
                Ok(created)
            }
            "update_instance" => {
                let instance_id = arg_str(args, 0, "");
                let updates = arg_map(args, 1);
                self.instances.update_instance(&instance_id, &updates)?;
                if updates.contains_key("kz_client") {
                    // Show the change in the mod list now; launching applies it again anyway.
                    if let Some(inst) = self.instances.get_instance(&instance_id) {
                        let enabled = inst.kz_client && self.config.lock().unwrap().settings.companion_mod;
                        let gdir = self.instances.instance_game_dir(&inst.id);
                        ensure_companion_mod(&gdir, &inst.loader, &inst.mc_version, enabled);
                    }
                    self.sync_companion_all();
                }
                Ok(Value::Array(self.instances.list_instances()))
            }
            "set_instance_icon_dialog" => {
                let instance_id = arg_str(args, 0, "");
                let Some(picked) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                    .pick_file()
                else {
                    return Ok(json!({ "updated": false }));
                };
                self.instances
                    .set_instance_custom_icon(&instance_id, &picked)?;
                Ok(json!({
                    "updated": true,
                    "instances": self.instances.list_instances(),
                }))
            }
            "duplicate_instance" => {
                let instance_id = arg_str(args, 0, "");
                let cloned = self.instances.duplicate_instance(&instance_id)?;
                if let Some(id) = cloned.get("id").and_then(|v| v.as_str()) {
                    let mut m = Map::new();
                    m.insert("active_instance_id".into(), Value::from(id));
                    self.config.lock().unwrap().update_settings(&m);
                }
                Ok(Value::Array(self.instances.list_instances()))
            }
            "copy_instance_keybinds" => {
                let source_id = arg_str(args, 0, "");
                let target_id = arg_str(args, 1, "");
                self.instances.copy_instance_keybinds(&source_id, &target_id)
            }
            "import_external_instance_dialog" => {
                let Some(folder) = rfd::FileDialog::new()
                    .set_title("Choisir un dossier d'instance (Prism / Modrinth / CurseForge / .minecraft)")
                    .pick_folder()
                else {
                    return Ok(json!({ "imported": false }));
                };
                let created = self.instances.import_external_instance_dir(&folder)?;
                if let Some(id) = created.get("id").and_then(|v| v.as_str()) {
                    let mut m = Map::new();
                    m.insert("active_instance_id".into(), Value::from(id));
                    self.config.lock().unwrap().update_settings(&m);
                }
                Ok(json!({
                    "imported": true,
                    "instance": created,
                    "instances": self.instances.list_instances(),
                }))
            }
            "delete_instance" => {
                let instance_id = arg_str(args, 0, "");
                if !self.instances.delete_instance(&instance_id) {
                    return Err("Suppression impossible : ferme Minecraft et les fichiers ouverts de cette instance, puis réessaie.".to_string());
                }
                let list = self.instances.list_instances();
                let mut cfg = self.config.lock().unwrap();
                if cfg.settings.active_instance_id == instance_id {
                    if let Some(first_id) = list
                        .first()
                        .and_then(|v| v.get("id"))
                        .and_then(|v| v.as_str())
                    {
                        cfg.settings.active_instance_id = first_id.to_string();
                        cfg.save();
                    }
                }
                Ok(Value::Array(list))
            }
            "select_instance" => {
                let instance_id = arg_str(args, 0, "");
                let mut m = Map::new();
                m.insert("active_instance_id".into(), Value::from(instance_id.clone()));
                self.config.lock().unwrap().update_settings(&m);
                Ok(json!({ "active_instance_id": instance_id }))
            }
            "create_desktop_shortcut" => {
                let instance_id = arg_str(args, 0, "");
                let inst = self
                    .instances
                    .get_instance(&instance_id)
                    .ok_or("Instance introuvable")?;
                let lnk = create_instance_desktop_shortcut(&inst.id, &inst.name)?;
                let name = lnk
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                Ok(json!({ "path": lnk.to_string_lossy(), "name": name }))
            }
            "get_instance_overview" => {
                let instance_id = arg_str(args, 0, "");
                self.instances.get_instance_overview(&instance_id)
            }
            "read_instance_latest_log" => {
                let instance_id = arg_str(args, 0, "");
                Ok(self.instances.read_instance_latest_log(&instance_id, 350))
            }

            // --- Mods ---
            "set_drop_target" => {
                *self.drop_target.lock().unwrap() = arg_str(args, 0, "");
                Ok(Value::Null)
            }
            "list_instance_mods" => {
                let instance_id = arg_str(args, 0, "");
                Ok(Value::Array(self.instances.list_installed_mods(&instance_id)))
            }
            "toggle_mod" => {
                let instance_id = arg_str(args, 0, "");
                let filename = arg_str(args, 1, "");
                self.instances.toggle_mod(&instance_id, &filename);
                Ok(Value::Array(self.instances.list_installed_mods(&instance_id)))
            }
            "delete_mod" => {
                let instance_id = arg_str(args, 0, "");
                let filename = arg_str(args, 1, "");
                self.instances.delete_mod(&instance_id, &filename);
                Ok(Value::Array(self.instances.list_installed_mods(&instance_id)))
            }
            "scan_instance_mods" => {
                let instance_id = arg_str(args, 0, "");
                let res = self.instances.scan_instance_mods(&instance_id);
                Ok(serde_json::to_value(res).unwrap_or(json!([])))
            }
            "update_instance_mods" => {
                let instance_id = arg_str(args, 0, "");
                let inst = self
                    .instances
                    .get_instance(&instance_id)
                    .ok_or("Instance introuvable")?;
                let api = Arc::clone(self);
                std::thread::spawn(move || {
                    let gdir = api.instances.instance_game_dir(&instance_id);
                    let cb = |msg: &str, cur: usize, tot: usize| {
                        api.emit(
                            "progress",
                            json!({"message": msg, "current": cur, "total": tot}),
                        );
                    };
                    match check_and_update_mods(&gdir, &inst.mc_version, &inst.loader, Some(&cb)) {
                        Ok(res) => {
                            api.emit(
                                "mods_updated",
                                json!({
                                    "instance_id": instance_id,
                                    "updated": res.get("updated").cloned().unwrap_or(json!([])),
                                    "up_to_date": res.get("up_to_date").cloned().unwrap_or(json!(0)),
                                    "unmatched": res.get("unmatched").cloned().unwrap_or(json!(0)),
                                    "instances": api.instances.list_instances(),
                                }),
                            );
                        }
                        Err(e) => api.emit("error", json!({"message": e})),
                    }
                });
                Ok(json!({ "started": true }))
            }

            // --- Worlds, Packs, Options & Screenshots ---
            "list_worlds" => {
                let instance_id = arg_str(args, 0, "");
                Ok(Value::Array(self.instances.list_worlds(&instance_id)))
            }
            "list_all_worlds" => Ok(self.instances.list_all_worlds()),
            "backup_world" => {
                let instance_id = arg_str(args, 0, "");
                let world_folder = arg_str(args, 1, "");
                self.instances.backup_world(&instance_id, &world_folder)
            }
            "delete_world" => {
                let instance_id = arg_str(args, 0, "");
                let world_folder = arg_str(args, 1, "");
                if !self.instances.delete_world(&instance_id, &world_folder) {
                    return Err("Suppression impossible : ce monde est peut-être ouvert dans Minecraft.".to_string());
                }
                Ok(Value::Array(self.instances.list_worlds(&instance_id)))
            }
            "get_world_cheats" => {
                let instance_id = arg_str(args, 0, "");
                let world_folder = arg_str(args, 1, "");
                let mut data = self.instances.get_world_cheats(&instance_id, &world_folder)?;
                let gdir = self.instances.instance_game_dir(&instance_id);
                let locked = data
                    .get("world_locked")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if let Some(obj) = data.as_object_mut() {
                    obj.insert(
                        "companion_live".into(),
                        Value::Bool(is_companion_installed(&gdir) && locked),
                    );
                }
                Ok(data)
            }
            "save_world_cheats" => {
                let instance_id = arg_str(args, 0, "");
                let world_folder = arg_str(args, 1, "");
                let updates = arg_map(args, 2);
                let gdir = self.instances.instance_game_dir(&instance_id);
                let world_dir = gdir.join("saves").join(&world_folder);
                if world_dir.exists() && is_world_locked(&world_dir) && is_companion_installed(&gdir)
                {
                    let queued = queue_live_world_commands(&gdir, &updates);
                    let mut cur = self.instances.get_world_cheats(&instance_id, &world_folder)?;
                    if let Some(obj) = cur.as_object_mut() {
                        obj.insert("companion_live".into(), Value::Bool(true));
                        obj.insert("queued_live".into(), Value::Bool(true));
                        obj.insert("queued_actions".into(), json!(queued));
                    }
                    return Ok(cur);
                }
                let mut res =
                    self.instances
                        .save_world_cheats(&instance_id, &world_folder, &updates)?;
                if let Some(obj) = res.as_object_mut() {
                    obj.insert("companion_live".into(), Value::Bool(false));
                }
                Ok(res)
            }
            "list_packs" => {
                let instance_id = arg_str(args, 0, "");
                let kind = arg_str(args, 1, "resourcepacks");
                Ok(Value::Array(self.instances.list_packs(&instance_id, &kind)))
            }
            "delete_pack" => {
                let instance_id = arg_str(args, 0, "");
                let kind = arg_str(args, 1, "resourcepacks");
                let filename = arg_str(args, 2, "");
                self.instances.delete_pack(&instance_id, &kind, &filename);
                Ok(Value::Array(self.instances.list_packs(&instance_id, &kind)))
            }
            "get_quick_options" => {
                let instance_id = arg_str(args, 0, "");
                Ok(serde_json::to_value(self.instances.read_quick_options(&instance_id))
                    .unwrap_or(json!({})))
            }
            "save_quick_options" => {
                let instance_id = arg_str(args, 0, "");
                let updates = arg_map(args, 1);
                Ok(serde_json::to_value(
                    self.instances.write_quick_options(&instance_id, &updates),
                )
                .unwrap_or(json!({})))
            }
            "list_instance_screenshots" => {
                let instance_id = arg_str(args, 0, "");
                Ok(Value::Array(
                    self.instances.list_instance_screenshots(&instance_id, 60),
                ))
            }
            "list_screenshots" => Ok(Value::Array(self.instances.list_all_screenshots(60))),
            "get_screenshot" => {
                let small = args.get(1).and_then(|v| v.as_bool()).unwrap_or(false);
                self.instances.screenshot_data_url(&arg_str(args, 0, ""), small).map(Value::from)
            }
            "delete_screenshot" => {
                let fp = arg_str(args, 0, "");
                self.instances.delete_screenshot(&fp)?;
                Ok(Value::Array(self.instances.list_all_screenshots(60)))
            }
            "rename_screenshot" => {
                let fp = arg_str(args, 0, "");
                let new_name = arg_str(args, 1, "");
                self.instances.rename_screenshot(&fp, &new_name)?;
                Ok(Value::Array(self.instances.list_all_screenshots(60)))
            }
            "copy_screenshot_clipboard" => {
                let fp = arg_str(args, 0, "");
                let ok = self.instances.copy_screenshot_to_clipboard(&fp)?;
                Ok(json!({ "copied": ok }))
            }

            // --- Skins ---
            "list_skins" => Ok(Value::Array(self.skins.lock().unwrap().list_skins())),
            "get_player_skin_data_url" => {
                let username = arg_str(args, 0, "Steve");
                let cache = self.config.lock().unwrap().cache_dir();
                Ok(Value::from(fetch_player_skin_data_url(&username, Some(&cache))))
            }
            "import_skin_dialog" => {
                let name = arg_str(args, 0, "");
                let variant = arg_str(args, 1, "classic");
                let Some(picked) = rfd::FileDialog::new()
                    .add_filter("Skin Minecraft PNG", &["png"])
                    .pick_file()
                else {
                    return Ok(json!({ "imported": false }));
                };
                let mut skins = self.skins.lock().unwrap();
                let entry = skins.add_skin_from_file(&picked, &name, &variant)?;
                Ok(json!({
                    "imported": true,
                    "skin": entry,
                    "skins": skins.list_skins(),
                }))
            }
            "import_skin_username" => {
                let username = arg_str(args, 0, "");
                let variant = arg_str(args, 1, "classic");
                let mut skins = self.skins.lock().unwrap();
                let entry = skins.import_skin_by_username(&username, &variant)?;
                Ok(json!({
                    "skin": entry,
                    "skins": skins.list_skins(),
                }))
            }
            "update_skin" => {
                let skin_id = arg_str(args, 0, "");
                let name = arg_str(args, 1, "");
                let variant = arg_str(args, 2, "");
                let mut skins = self.skins.lock().unwrap();
                skins.update_skin(
                    &skin_id,
                    if name.is_empty() { None } else { Some(&name) },
                    if variant.is_empty() { None } else { Some(&variant) },
                )?;
                Ok(Value::Array(skins.list_skins()))
            }
            "delete_skin" => {
                let skin_id = arg_str(args, 0, "");
                let mut skins = self.skins.lock().unwrap();
                skins.delete_skin(&skin_id);
                Ok(json!({
                    "skins": skins.list_skins(),
                    "active_skin": skins.get_active_skin(),
                }))
            }
            "apply_skin" => {
                let skin_id = arg_str(args, 0, "");
                let account = {
                    let mut cfg = self.config.lock().unwrap();
                    let active = cfg.get_active_account();
                    auth::ensure_valid_account(&mut cfg, &active)
                };
                let mut skins = self.skins.lock().unwrap();
                let mut res = skins.apply_skin(&skin_id, &account)?;
                if let Some(obj) = res.as_object_mut() {
                    obj.insert("skins".into(), Value::Array(skins.list_skins()));
                }
                Ok(res)
            }
            "save_composited_skin" => {
                let data_url = arg_str(args, 0, "");
                let name = arg_str(args, 1, "Skin K4ZOKU");
                let variant = arg_str(args, 2, "classic");
                let apply_now = arg_bool(args, 3, true);
                let Some(b64) = data_url.strip_prefix("data:image/png;base64,") else {
                    return Err("Format PNG base64 invalide.".to_string());
                };
                let raw = base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .map_err(|_| "Données PNG base64 invalides.".to_string())?;
                let (entry, skins_list, uploaded) = {
                    let account = if apply_now {
                        let mut cfg = self.config.lock().unwrap();
                        let active = cfg.get_active_account();
                        Some(auth::ensure_valid_account(&mut cfg, &active))
                    } else {
                        None
                    };
                    let mut skins = self.skins.lock().unwrap();
                    let entry = skins.add_skin_from_bytes(&raw, &name, &variant, "")?;
                    let mut uploaded = false;
                    if let Some(acc) = account {
                        if let Some(id) = entry.get("id").and_then(|v| v.as_str()) {
                            let applied = skins.apply_skin(id, &acc)?;
                            uploaded = applied
                                .get("uploaded_to_mojang")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                        }
                    }
                    (entry, skins.list_skins(), uploaded)
                };
                Ok(json!({
                    "skin": entry,
                    "skins": skins_list,
                    "uploaded_to_mojang": uploaded,
                }))
            }

            // --- Cosmetics ---
            "get_cosmetics" => Ok(self.cosmetics.lock().unwrap().get_state()),
            "equip_cosmetic" => {
                let item_id = arg_str(args, 0, "");
                let res = self.cosmetics.lock().unwrap().equip(&item_id)?;
                self.sync_companion_all();
                Ok(res)
            }
            "unequip_cosmetic_slot" => {
                let slot = arg_str(args, 0, "");
                let res = self.cosmetics.lock().unwrap().unequip_slot(&slot);
                self.sync_companion_all();
                Ok(res)
            }
            "clear_cosmetics" => {
                let res = self.cosmetics.lock().unwrap().clear_all();
                self.sync_companion_all();
                Ok(res)
            }
            "set_cosmetics_color" => {
                let hex = arg_str(args, 0, "#22c55e");
                let res = self.cosmetics.lock().unwrap().set_color(&hex);
                self.sync_companion_all();
                Ok(res)
            }
            "save_cosmetics_preset" => {
                let name = arg_str(args, 0, "");
                Ok(self.cosmetics.lock().unwrap().save_preset(&name))
            }
            "apply_cosmetics_preset" => {
                let preset_id = arg_str(args, 0, "");
                let res = self.cosmetics.lock().unwrap().apply_preset(&preset_id)?;
                self.sync_companion_all();
                Ok(res)
            }
            "delete_cosmetics_preset" => {
                let preset_id = arg_str(args, 0, "");
                Ok(self.cosmetics.lock().unwrap().delete_preset(&preset_id))
            }

            // --- Local Discord-style Profile ---
            "get_user_profile" => Ok(self.profile.lock().unwrap().get_profile()),
            "update_user_profile" => {
                let updates = arg_map(args, 0);
                let res = self.profile.lock().unwrap().update_profile(&updates);
                self.sync_companion_all();
                Ok(res)
            }
            "pick_profile_image_dialog" => {
                let kind = arg_str(args, 0, "avatar");
                let Some(picked) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
                    .pick_file()
                else {
                    return Ok(json!({ "updated": false }));
                };
                let prof = self
                    .profile
                    .lock()
                    .unwrap()
                    .set_image_from_file(&kind, &picked)?;
                Ok(json!({ "updated": true, "profile": prof }))
            }
            "clear_profile_image" => {
                let kind = arg_str(args, 0, "avatar");
                self.profile.lock().unwrap().clear_image(&kind)
            }

            // --- Modrinth, Turbo Optimizer & Modpacks ---
            "search_modrinth" => {
                let query = arg_str(args, 0, "");
                let project_type = arg_str(args, 1, "mod");
                let mc_version = arg_str(args, 2, "");
                let loader = arg_str(args, 3, "");
                let category = arg_str(args, 4, "");
                let sort_by = arg_str(args, 5, "");
                let hits = search_projects(
                    &query,
                    &project_type,
                    &mc_version,
                    &loader,
                    20,
                    &category,
                    &sort_by,
                )?;
                Ok(Value::Array(hits))
            }
            "install_modrinth_project" => {
                let project_id = arg_str(args, 0, "");
                let instance_id = arg_str(args, 1, "");
                let project_type = arg_str(args, 2, "mod");
                let inst = self
                    .instances
                    .get_instance(&instance_id)
                    .ok_or("Instance introuvable")?;
                require_mod_loader(&inst.loader, &project_type)?;
                let gdir = self.instances.instance_game_dir(&instance_id);
                let mut visited = HashSet::new();
                install_project_to_instance(
                    &project_id,
                    &gdir,
                    &inst.mc_version,
                    &inst.loader,
                    &project_type,
                    true,
                    &mut visited,
                )
            }
            "get_modrinth_project_details" => {
                let project_id = arg_str(args, 0, "");
                let mc_version = arg_str(args, 1, "");
                let loader = arg_str(args, 2, "");
                let project_type = arg_str(args, 3, "mod");
                get_project_details(&project_id, &mc_version, &loader, &project_type)
            }
            "install_modrinth_version" => {
                let version_id = arg_str(args, 0, "");
                let instance_id = arg_str(args, 1, "");
                let project_type = arg_str(args, 2, "mod");
                let inst = self
                    .instances
                    .get_instance(&instance_id)
                    .ok_or("Instance introuvable")?;
                require_mod_loader(&inst.loader, &project_type)?;
                let gdir = self.instances.instance_game_dir(&instance_id);
                install_specific_version(
                    &version_id,
                    &gdir,
                    &inst.mc_version,
                    &inst.loader,
                    &project_type,
                )
            }
            "get_installed_mod_identifiers" => {
                let instance_id = arg_str(args, 0, "");
                Ok(Value::Array(
                    self.collect_installed_identifiers(&instance_id)
                        .into_iter()
                        .map(Value::from)
                        .collect(),
                ))
            }
            "verify_instance_files" => {
                let instance_id = arg_str(args, 0, "");
                self.start_verify_instance(instance_id)
            }
            "import_dropped_files" => {
                let paths: Vec<PathBuf> = args
                    .first()
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(PathBuf::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let inst_id = arg_str(args, 1, "");
                Ok(self.import_dropped_paths(paths, if inst_id.is_empty() { None } else { Some(inst_id) }))
            }
            "install_fps_boost" => {
                let instance_id = arg_str(args, 0, "");
                self.start_optimize_instance(instance_id, "balanced".to_string(), true)
            }
            "optimize_instance" => {
                let instance_id = arg_str(args, 0, "");
                let profile = arg_str(args, 1, "balanced");
                let install_mods = arg_bool(args, 2, true);
                self.start_optimize_instance(instance_id, profile, install_mods)
            }
            "install_modpack_from_modrinth" => {
                let project_id = arg_str(args, 0, "");
                let title = arg_str(args, 1, "Modpack");
                let api = Arc::clone(self);
                std::thread::spawn(move || {
                    let cache_dir = api.config.lock().unwrap().cache_dir();
                    let cb = |msg: &str, cur: usize, tot: usize| {
                        api.emit(
                            "progress",
                            json!({"message": msg, "current": cur, "total": tot}),
                        );
                    };
                    match install_modrinth_modpack(
                        &project_id,
                        &title,
                        &api.instances,
                        &cache_dir,
                        Some(&cb),
                    ) {
                        Ok(created) => {
                            if let Some(id) = created.get("id").and_then(|v| v.as_str()) {
                                let mut m = Map::new();
                                m.insert("active_instance_id".into(), Value::from(id));
                                api.config.lock().unwrap().update_settings(&m);
                            }
                            api.emit(
                                "modpack_installed",
                                json!({
                                    "instance": created,
                                    "instances": api.instances.list_instances(),
                                }),
                            );
                        }
                        Err(e) => api.emit("error", json!({"message": e})),
                    }
                });
                Ok(json!({ "started": true }))
            }
            "import_mrpack_dialog" => {
                let Some(picked) = rfd::FileDialog::new()
                    .add_filter("Modpack Modrinth", &["mrpack"])
                    .pick_file()
                else {
                    return Ok(json!({ "started": false }));
                };
                let api = Arc::clone(self);
                std::thread::spawn(move || {
                    let cb = |msg: &str, cur: usize, tot: usize| {
                        api.emit(
                            "progress",
                            json!({"message": msg, "current": cur, "total": tot}),
                        );
                    };
                    match install_mrpack_file(&picked, &api.instances, "", Some(&cb)) {
                        Ok(created) => {
                            if let Some(id) = created.get("id").and_then(|v| v.as_str()) {
                                let mut m = Map::new();
                                m.insert("active_instance_id".into(), Value::from(id));
                                api.config.lock().unwrap().update_settings(&m);
                            }
                            api.emit(
                                "modpack_installed",
                                json!({
                                    "instance": created,
                                    "instances": api.instances.list_instances(),
                                }),
                            );
                        }
                        Err(e) => api.emit("error", json!({"message": e})),
                    }
                });
                Ok(json!({ "started": true }))
            }
            "export_instance_mrpack_dialog" => {
                let instance_id = arg_str(args, 0, "");
                let Some(inst) = self.instances.get_instance(&instance_id) else {
                    return Ok(json!({ "exported": false }));
                };
                let Some(mut dest) = rfd::FileDialog::new()
                    .set_file_name(format!("{}.mrpack", inst.id))
                    .add_filter("Modpack Modrinth", &["mrpack"])
                    .save_file()
                else {
                    return Ok(json!({ "exported": false }));
                };
                if dest
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| !s.eq_ignore_ascii_case("mrpack"))
                    .unwrap_or(true)
                {
                    dest.set_extension("mrpack");
                }
                let gdir = self.instances.instance_game_dir(&instance_id);
                let mut out = export_instance_mrpack(&inst, &gdir, &dest, true)?;
                if let Some(obj) = out.as_object_mut() {
                    obj.insert("exported".into(), Value::Bool(true));
                }
                Ok(out)
            }

            // --- Accounts ---
            "add_offline_account" => {
                let username = arg_str(args, 0, "Steve");
                let mut cfg = self.config.lock().unwrap();
                let acc = auth::add_offline_account(&mut cfg, &username)?;
                Ok(json!({
                    "active_account": public_account(acc),
                    "accounts": public_account(&cfg.accounts),
                }))
            }
            "select_account" => {
                let account_id = arg_str(args, 0, "");
                let mut cfg = self.config.lock().unwrap();
                let mut m = Map::new();
                m.insert("active_account_id".into(), Value::from(account_id));
                cfg.update_settings(&m);
                Ok(json!({ "active_account": public_account(cfg.get_active_account()) }))
            }
            "remove_account" => {
                let account_id = arg_str(args, 0, "");
                let mut cfg = self.config.lock().unwrap();
                auth::remove_account(&mut cfg, &account_id);
                Ok(json!({
                    "active_account": public_account(cfg.get_active_account()),
                    "accounts": public_account(&cfg.accounts),
                }))
            }
            "start_microsoft_login" => {
                let raw_cid = self
                    .config
                    .lock()
                    .unwrap()
                    .settings
                    .azure_client_id
                    .clone();
                let client_id = if raw_cid.trim().is_empty() {
                    crate::config::DEFAULT_AZURE_CLIENT_ID.to_string()
                } else {
                    raw_cid
                };
                let flow = auth::start_microsoft_device_flow(&client_id)?;
                let device_code = flow
                    .get("device_code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let interval = flow.get("interval").and_then(|v| v.as_u64()).unwrap_or(5);
                let user_code = flow
                    .get("user_code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let verification_uri = flow
                    .get("verification_uri")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let api = Arc::clone(self);
                std::thread::spawn(move || {
                    match auth::complete_microsoft_device_flow(&client_id, &device_code, interval) {
                        Ok(acc) => {
                            let (active, accounts) = {
                                let mut cfg = api.config.lock().unwrap();
                                let saved = auth::save_microsoft_account(&mut cfg, acc);
                                (saved, cfg.accounts.clone())
                            };
                            api.emit(
                                "ms_login_success",
                                json!({
                                    "active_account": public_account(active),
                                    "accounts": public_account(accounts),
                                }),
                            );
                        }
                        Err(e) => api.emit("ms_login_error", json!({ "message": e })),
                    }
                });

                Ok(json!({
                    "user_code": user_code,
                    "verification_uri": verification_uri,
                }))
            }

            // --- Launch & Stop ---
            "launch_game" => {
                let instance_id = arg_str(args, 0, "");
                let quick_join_server = arg_str(args, 1, "");
                let quick_play_world = arg_str(args, 2, "");
                self.start_launch_game(instance_id, quick_join_server, quick_play_world)
            }
            "list_world_backups" => {
                let instance_id = arg_str(args, 0, "");
                Ok(Value::Array(self.instances.list_world_backups(&instance_id)))
            }
            "restore_world_backup" => {
                let instance_id = arg_str(args, 0, "");
                let backup_filename = arg_str(args, 1, "");
                self.instances
                    .restore_world_backup(&instance_id, &backup_filename)
            }
            "apply_github_update" => {
                let repo = self.config.lock().unwrap().settings.github_repo.clone();
                // A repository other than the official one needs a native confirmation, which
                // the web interface cannot click by itself.
                if !repo.eq_ignore_ascii_case(&LauncherSettings::default().github_repo)
                    && rfd::MessageDialog::new()
                        .set_title("KZ-Luncher — source de mise à jour")
                        .set_description(format!(
                            "La mise à jour vient d'un dépôt non officiel :\ngithub.com/{repo}\n\nInstaller quand même ?"
                        ))
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        != rfd::MessageDialogResult::Yes
                {
                    return Err("Mise à jour annulée.".to_string());
                }
                let res = download_and_apply_update(&repo)?;
                self.discord.close();
                (self.event_sink)(UiEvent::Close);
                Ok(res)
            }
            "get_k4zoku_modpacks" => {
                let repo = self.config.lock().unwrap().settings.github_repo.clone();
                let url = format!("https://raw.githubusercontent.com/{repo}/main/k4zoku-modpacks.json");
                let remote = crate::http_util::get_json(&url, 6).ok();
                if let Some(val) = remote.filter(|v| v.is_array()) {
                    Ok(val)
                } else {
                    Ok(json!([
                        {
                            "project_id": "1KVo5zza",
                            "slug": "fabulously-optimized",
                            "title": "K4ZOKU FPS Ultra (Fabulously Optimized)",
                            "tag": "FPS + Shaders",
                            "mc_version": "1.21.4",
                            "loader": "fabric",
                            "description": "Le pack de base K4ZOKU : Sodium, Lithium, Iris Shaders et zéro lag."
                        },
                        {
                            "project_id": "BYfVnHa7",
                            "slug": "simply-optimized",
                            "title": "K4ZOKU PvP Compétitif",
                            "tag": "PvP Pur",
                            "mc_version": "1.21.4",
                            "loader": "fabric",
                            "description": "Ultra léger, démarrage instantané, optimisé pour le PvP et le stream Discord."
                        },
                        {
                            "project_id": "1u6JkU5h",
                            "slug": "adrenaline",
                            "title": "K4ZOKU Adrenaline",
                            "tag": "Max FPS",
                            "mc_version": "1.21.4",
                            "loader": "fabric",
                            "description": "Focus 100% performances brutes pour les petites configurations."
                        }
                    ]))
                }
            }
            "check_instance_conflicts" => {
                let instance_id = arg_str(args, 0, "");
                let gdir = self.instances.instance_game_dir(&instance_id);
                Ok(Value::Array(detect_mod_conflicts(&gdir)))
            }
            "fix_instance_conflicts" => {
                let instance_id = arg_str(args, 0, "");
                let gdir = self.instances.instance_game_dir(&instance_id);
                Ok(fix_mod_conflicts(&gdir))
            }
            "get_k4zoku_announcement" => {
                let repo = self.config.lock().unwrap().settings.github_repo.clone();
                let url = format!("https://raw.githubusercontent.com/{repo}/main/k4zoku-announcement.json");
                let remote = crate::http_util::get_json(&url, 5).ok();
                if let Some(val) = remote.filter(|v| v.is_object()) {
                    Ok(val)
                } else {
                    // Offline: an announcement written in the program would end up out of date.
                    Ok(json!({ "active": false }))
                }
            }
            "export_kz_profile" => {
                let Some(dest) = rfd::FileDialog::new()
                    .set_file_name("mon-profil.kzprofile")
                    .add_filter("Profil KZ-Luncher", &["kzprofile"])
                    .save_file()
                else {
                    return Ok(json!({ "cancelled": true }));
                };
                self.export_kz_profile_to(&dest)
            }
            "import_kz_profile" => {
                let Some(src) = rfd::FileDialog::new()
                    .add_filter("Profil KZ-Luncher", &["kzprofile"])
                    .pick_file()
                else {
                    return Ok(json!({ "cancelled": true }));
                };
                self.import_kz_profile_from(&src)
            }
            "stop_game" => {
                let stopped = self.tracker.stop_game(std::time::Duration::from_secs(10));
                Ok(json!({ "stopped": stopped }))
            }

            other => Err(format!("Méthode API inconnue : {other}")),
        }
    }

    fn start_optimize_instance(
        self: &Arc<Self>,
        instance_id: String,
        profile: String,
        install_mods: bool,
    ) -> Result<Value, String> {
        if self.instances.get_instance(&instance_id).is_none() {
            return Err("Instance introuvable".to_string());
        }
        let api = Arc::clone(self);
        std::thread::spawn(move || {
            let res = (|| -> Result<Value, String> {
                let mut current = api
                    .instances
                    .get_instance(&instance_id)
                    .ok_or("Instance introuvable")?;
                let mut upgraded = false;
                if install_mods && current.loader == "vanilla" {
                    api.emit(
                        "progress",
                        json!({
                            "message": format!("Conversion vers Fabric ({})...", current.mc_version),
                            "current": 1,
                            "total": 14,
                        }),
                    );
                    current = api.instances.upgrade_to_fabric(&instance_id)?;
                    upgraded = true;
                }

                let mut installed_mods = Vec::new();
                let mut skipped_mods = Vec::new();
                let gdir = api.instances.instance_game_dir(&instance_id);
                if install_mods && current.loader != "vanilla" {
                    let cb = |msg: &str, cur: usize, tot: usize| {
                        api.emit(
                            "progress",
                            json!({"message": msg, "current": cur, "total": tot + 1}),
                        );
                    };
                    let (ins, sk) = install_fps_boost_pack(
                        &gdir,
                        &current.mc_version,
                        &current.loader,
                        Some(&cb),
                    )?;
                    installed_mods = ins;
                    skipped_mods = sk;
                }

                api.emit(
                    "progress",
                    json!({
                        "message": "Optimisation options.txt, Sodium & compteur FPS...",
                        "current": 98,
                        "total": 100,
                    }),
                );
                // Same as at launch, so that the profile knows whether KZ-Client shows the FPS.
                let _ = ensure_companion_mod(&gdir, &current.loader, &current.mc_version, current.kz_client);
                let prof_res = apply_performance_profile(&gdir, &profile)?;
                if let Some(mut inst) = api.instances.get_instance(&instance_id) {
                    inst.fps_profile = profile.clone();
                    api.instances.save_instance(&inst)?;
                }
                let mut m = Map::new();
                m.insert("auto_jvm_tuning".into(), Value::Bool(true));
                let updated_settings = api.config.lock().unwrap().update_settings(&m);

                Ok(json!({
                    "instance_id": instance_id,
                    "upgraded_to_fabric": upgraded,
                    "profile": prof_res.get("label").cloned().unwrap_or(json!("")),
                    "installed": installed_mods,
                    "skipped": skipped_mods,
                    "instances": api.instances.list_instances(),
                    "settings": updated_settings,
                }))
            })();

            match res {
                Ok(payload) => api.emit("fps_boost_done", payload),
                Err(e) => api.emit("error", json!({ "message": e })),
            }
        });
        Ok(json!({ "started": true }))
    }

    fn start_launch_game(
        self: &Arc<Self>,
        instance_id: String,
        quick_join_server: String,
        quick_play_world: String,
    ) -> Result<Value, String> {
        if self.launching.load(Ordering::SeqCst) || self.game_running.load(Ordering::SeqCst) {
            return Ok(json!({
                "started": false,
                "message": "Minecraft est déjà en cours de lancement ou ouvert.",
            }));
        }
        self.launching.store(true, Ordering::SeqCst);
        let api = Arc::clone(self);

        std::thread::spawn(move || {
            let (cfg_snapshot, account) = {
                let mut cfg = api.config.lock().unwrap();
                let active = cfg.get_active_account();
                let valid = auth::ensure_valid_account(&mut cfg, &active);
                (cfg.clone(), valid)
            };
            let cos_snapshot = api.cosmetics.lock().unwrap().clone();
            let prof_snapshot = api.profile.lock().unwrap().clone();
            let inst_opt = api.instances.get_instance(&instance_id);

            let api_prog = Arc::clone(&api);
            let prog_cb = move |msg: &str, cur: usize, tot: usize| {
                api_prog.emit(
                    "progress",
                    json!({"message": msg, "current": cur, "total": tot}),
                );
            };
            let api_log = Arc::clone(&api);
            let log_cb: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |line: String| {
                api_log.queue_log(line);
            });
            let api_exit = Arc::clone(&api);
            let exit_cb: Arc<dyn Fn(i32, Option<Value>) + Send + Sync> =
                Arc::new(move |code: i32, diagnosis: Option<Value>| {
                    api_exit.launching.store(false, Ordering::SeqCst);
                    api_exit.game_running.store(false, Ordering::SeqCst);
                    {
                        let mut cos = api_exit.cosmetics.lock().unwrap();
                        for inst in api_exit.instances.all_instances_raw() {
                            if inst.loader == "fabric" || inst.loader == "quilt" {
                                read_companion_cosmetics_back(
                                    &api_exit.instances.instance_game_dir(&inst.id),
                                    &mut cos,
                                );
                            }
                        }
                    }
                    let cfg = api_exit.config.lock().unwrap();
                    if cfg.settings.discord_rpc && !cfg.settings.discord_app_id.is_empty() {
                        api_exit.discord.update_presence_async(
                            "Dans le menu".to_string(),
                            format!("KZ-Luncher v{APP_VERSION}"),
                            false,
                        );
                    }
                    drop(cfg);
                    let cos_state = api_exit.cosmetics.lock().unwrap().get_state();
                    api_exit.emit(
                        "game_exited",
                        json!({
                            "code": code,
                            "diagnosis": diagnosis,
                            "instances": api_exit.instances.list_instances(),
                            "cosmetics": cos_state,
                        }),
                    );
                });

            let spawn_res = prepare_and_spawn_minecraft(
                &instance_id,
                &quick_join_server,
                &quick_play_world,
                &cfg_snapshot,
                &api.instances,
                &account,
                &cos_snapshot,
                &prof_snapshot,
                &api.mojang,
                Arc::clone(&api.tracker),
                &prog_cb,
                log_cb,
                exit_cb,
            );

            match spawn_res {
                Ok(()) => {
                    api.launching.store(false, Ordering::SeqCst);
                    api.game_running.store(true, Ordering::SeqCst);
                    api.emit(
                        "game_started",
                        json!({
                            "instance_id": instance_id,
                            "server": quick_join_server,
                        }),
                    );
                    if let Some(inst) = inst_opt {
                        if cfg_snapshot.settings.discord_rpc
                            && !cfg_snapshot.settings.discord_app_id.is_empty()
                        {
                            let srv = if quick_join_server.is_empty() {
                                String::new()
                            } else {
                                format!(" · {quick_join_server}")
                            };
                            api.discord.update_presence_async(
                                format!("Joue : {}", inst.name),
                                format!("MC {} ({}){srv}", inst.mc_version, inst.loader),
                                true,
                            );
                        }
                    }
                    if cfg_snapshot.settings.minimize_on_launch {
                        (api.event_sink)(UiEvent::Minimize);
                    }
                }
                Err(e) => {
                    api.launching.store(false, Ordering::SeqCst);
                    api.game_running.store(false, Ordering::SeqCst);
                    api.emit("launch_error", json!({ "message": e }));
                }
            }
        });

        Ok(json!({ "started": true }))
    }

    /// Collect lowercase identifiers (filenames, normalized tokens, fabric.mod.json IDs) installed
    /// in an instance so Modrinth search cards can display an accurate "Installé ✓" badge.
    pub fn collect_installed_identifiers(&self, instance_id: &str) -> Vec<String> {
        let gdir = self.instances.instance_game_dir(instance_id);
        let mut ids: HashSet<String> = HashSet::new();
        for sub in ["mods", "resourcepacks", "shaderpacks"] {
            let dir = gdir.join(sub);
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if name.ends_with(".disabled") || name.starts_with('.') {
                    continue;
                }
                ids.insert(name.clone());
                let stem = name
                    .strip_suffix(".jar")
                    .or_else(|| name.strip_suffix(".zip"))
                    .unwrap_or(&name);
                ids.insert(stem.to_string());
                if let Some(prefix) = stem.split(['-', '_', '+']).next() {
                    if prefix.len() >= 3 {
                        ids.insert(prefix.to_string());
                    }
                }
                if sub == "mods" && name.ends_with(".jar") {
                    if let Ok(file) = File::open(&p) {
                        if let Ok(mut zf) = ZipArchive::new(file) {
                            if let Ok(f) = zf.by_name("fabric.mod.json") {
                                let mut buf = String::new();
                                if f.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut buf).is_ok() {
                                    if let Ok(v) = serde_json::from_str::<Value>(&buf) {
                                        if let Some(id) = v.get("id").and_then(|s| s.as_str()) {
                                            let low = id.to_ascii_lowercase();
                                            ids.insert(low.replace('_', "-"));
                                            ids.insert(low);
                                        }
                                        if let Some(n) = v.get("name").and_then(|s| s.as_str()) {
                                            ids.insert(n.to_ascii_lowercase());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        ids.into_iter().collect()
    }

    /// Background SHA-1 integrity verification & repair of an instance's Minecraft + loader files.
    fn start_verify_instance(self: &Arc<Self>, instance_id: String) -> Result<Value, String> {
        let Some(inst) = self.instances.get_instance(&instance_id) else {
            return Err("Instance introuvable".to_string());
        };
        let api = Arc::clone(self);
        std::thread::spawn(move || {
            let res = (|| -> Result<(), String> {
                let cb = |msg: &str, cur: usize, tot: usize| {
                    api.emit(
                        "progress",
                        json!({"message": msg, "current": cur, "total": tot}),
                    );
                };
                cb("Vérification du manifeste Mojang...", 0, 1);
                let base = api.mojang.get_version_json(&inst.mc_version)?;
                let version_data = if inst.loader == "fabric" && !inst.loader_version.is_empty() {
                    let f = fetch_fabric_profile(&inst.mc_version, &inst.loader_version)?;
                    merge_version_profiles(&base, &f)
                } else if inst.loader == "quilt" && !inst.loader_version.is_empty() {
                    let q = fetch_quilt_profile(&inst.mc_version, &inst.loader_version)?;
                    merge_version_profiles(&base, &q)
                } else {
                    base
                };
                api.mojang
                    .ensure_version_files(&version_data, Some(&inst.mc_version), Some(&cb), 16)?;
                Ok(())
            })();
            match res {
                Ok(()) => api.emit(
                    "verify_done",
                    json!({
                        "instance_id": inst.id,
                        "instance_name": inst.name,
                        "ok": true,
                    }),
                ),
                Err(e) => api.emit("error", json!({ "message": e })),
            }
        });
        Ok(json!({ "started": true }))
    }

    /// Classify and import files dropped directly onto the KZ-Luncher window (.mrpack, .jar, .zip, .png).
    /// Instance that files dropped on the window go to, `None` for the active one.
    pub fn drop_target(&self) -> Option<String> {
        let id = self.drop_target.lock().unwrap().clone();
        self.instances.get_instance(&id).map(|inst| inst.id)
    }

    pub fn import_dropped_paths(
        self: &Arc<Self>,
        paths: Vec<PathBuf>,
        target_instance_id: Option<String>,
    ) -> Value {
        let active_id = target_instance_id.unwrap_or_else(|| {
            self.config
                .lock()
                .unwrap()
                .settings
                .active_instance_id
                .clone()
        });
        let gdir = self.instances.instance_game_dir(&active_id);
        let vanilla_target = self
            .instances
            .get_instance(&active_id)
            .filter(|inst| inst.loader == "vanilla")
            .map(|inst| inst.name);
        let mut notices: Vec<String> = Vec::new();
        let mut imported: Vec<Value> = Vec::new();
        let mut errors: Vec<String> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();

        for path in paths {
            if !path.is_file() {
                continue;
            }
            let fname = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();

            match ext.as_str() {
                "mrpack" => {
                    let api = Arc::clone(self);
                    let path_owned = path.clone();
                    std::thread::spawn(move || {
                        let cb = |msg: &str, cur: usize, tot: usize| {
                            api.emit(
                                "progress",
                                json!({"message": msg, "current": cur, "total": tot}),
                            );
                        };
                        match install_mrpack_file(&path_owned, &api.instances, "", Some(&cb)) {
                            Ok(created) => {
                                if let Some(id) = created.get("id").and_then(|v| v.as_str()) {
                                    let mut m = Map::new();
                                    m.insert("active_instance_id".into(), Value::from(id));
                                    api.config.lock().unwrap().update_settings(&m);
                                }
                                api.emit(
                                    "modpack_installed",
                                    json!({
                                        "instance": created,
                                        "instances": api.instances.list_instances(),
                                    }),
                                );
                            }
                            Err(e) => api.emit("error", json!({ "message": e })),
                        }
                    });
                    imported.push(json!({"kind": "modpack", "filename": fname}));
                }
                "jar" => {
                    let dest_dir = gdir.join("mods");
                    let _ = fs::create_dir_all(&dest_dir);
                    let dest = dest_dir.join(&fname);
                    match fs::copy(&path, &dest) {
                        Ok(_) => {
                            let scan = scan_mod_jar(&dest);
                            if !scan.safe {
                                warnings.push(format!(
                                    "{fname} : {}",
                                    scan.findings.first().cloned().unwrap_or_default()
                                ));
                            }
                            if let Some(name) = &vanilla_target {
                                notices.push(format!(
                                    "« {name} » est en Vanilla : {fname} ne fonctionnera pas tant que l'instance n'est pas passée en Fabric (Modifier & Logo)."
                                ));
                            }
                            imported.push(json!({"kind": "mod", "filename": fname}));
                        }
                        Err(e) => errors.push(format!("{fname} : {e}")),
                    }
                }
                "zip" => {
                    // Inspect ZIP to auto-route Shader Pack vs Resource Pack
                    let mut is_shader = false;
                    let mut is_datapack = false;
                    if let Ok(f) = File::open(&path) {
                        if let Ok(mut zf) = ZipArchive::new(f) {
                            for i in 0..zf.len().min(60) {
                                if let Ok(entry) = zf.by_index(i) {
                                    let n = entry.name().to_ascii_lowercase();
                                    if n.contains("shaders/") || n.ends_with(".fsh") || n.ends_with(".vsh") {
                                        is_shader = true;
                                        break;
                                    }
                                    if n.starts_with("data/") {
                                        is_datapack = true;
                                    }
                                }
                            }
                        }
                    }
                    let (folder, kind) = if is_shader {
                        ("shaderpacks", "shader")
                    } else if is_datapack {
                        ("datapacks", "datapack")
                    } else {
                        ("resourcepacks", "resourcepack")
                    };
                    let dest_dir = gdir.join(folder);
                    let _ = fs::create_dir_all(&dest_dir);
                    match fs::copy(&path, dest_dir.join(&fname)) {
                        Ok(_) => imported.push(json!({"kind": kind, "filename": fname})),
                        Err(e) => errors.push(format!("{fname} : {e}")),
                    }
                }
                "png" => {
                    if let Ok(raw) = fs::read(&path) {
                        if validate_minecraft_skin_png(&raw).is_ok() {
                            let stem = path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("Skin");
                            match self
                                .skins
                                .lock()
                                .unwrap()
                                .add_skin_from_bytes(&raw, stem, "classic", "")
                            {
                                Ok(_) => imported.push(json!({"kind": "skin", "filename": fname})),
                                Err(e) => errors.push(format!("{fname} : {e}")),
                            }
                        } else {
                            errors.push(format!("{fname} : PNG non-skin (doit être 64×64 ou 64×32)"));
                        }
                    }
                }
                "kzprofile" => match self.import_kz_profile_from(&path) {
                    Ok(_) => imported.push(json!({"kind": "profile", "filename": fname})),
                    Err(e) => errors.push(format!("{fname} : {e}")),
                },
                _ => {
                    errors.push(format!("{fname} : format non pris en charge"));
                }
            }
        }

        let payload = json!({
            "instance_id": active_id,
            "imported": imported,
            "warnings": warnings,
            "notices": notices,
            "errors": errors,
            "instances": self.instances.list_instances(),
            "skins": self.skins.lock().unwrap().list_skins(),
        });
        self.emit("files_dropped", payload.clone());
        payload
    }

    /// Export settings, cosmetics, profile, and local skins into a portable `.kzprofile` ZIP.
    pub fn export_kz_profile_to(&self, dest: &Path) -> Result<Value, String> {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::{CompressionMethod, ZipWriter};

        let root_dir = self.config.lock().unwrap().root_dir.clone();
        let settings = self.config.lock().unwrap().settings.clone();
        let file = File::create(dest).map_err(|e| e.to_string())?;
        let mut zf = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let mut count = 0usize;
        if let Ok(s) = serde_json::to_string_pretty(&settings) {
            if zf.start_file("settings.json", opts).is_ok() && zf.write_all(s.as_bytes()).is_ok() {
                count += 1;
            }
        }
        for rel in ["cosmetics.json", "global_options.txt"] {
            let p = root_dir.join(rel);
            if p.is_file() {
                if let Ok(raw) = fs::read(&p) {
                    if zf.start_file(rel, opts).is_ok() && zf.write_all(&raw).is_ok() {
                        count += 1;
                    }
                }
            }
        }
        for folder in ["skins", "profile"] {
            for e in walkdir::WalkDir::new(root_dir.join(folder)).into_iter().flatten() {
                if e.file_type().is_file() {
                    if let Ok(rel) = e.path().strip_prefix(&root_dir) {
                        let arc = rel.to_string_lossy().replace('\\', "/");
                        if !is_profile_file(&arc) {
                            continue;
                        }
                        if let Ok(raw) = fs::read(e.path()) {
                            if zf.start_file(arc, opts).is_ok() && zf.write_all(&raw).is_ok() {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        zf.finish().map_err(|e| e.to_string())?;
        Ok(json!({ "path": dest.to_string_lossy(), "files": count }))
    }

    /// Import settings, cosmetics, profile, and local skins from a `.kzprofile` ZIP.
    pub fn import_kz_profile_from(&self, src: &Path) -> Result<Value, String> {
        let root_dir = self.config.lock().unwrap().root_dir.clone();
        let file = File::open(src).map_err(|e| e.to_string())?;
        let mut zf = ZipArchive::new(file).map_err(|e| format!("Archive .kzprofile invalide : {e}"))?;
        check_unpacked_size(&mut zf, MAX_PROFILE_ARCHIVE_BYTES)?;
        let mut remaining = MAX_PROFILE_ARCHIVE_BYTES;
        let mut restored = 0usize;

        for i in 0..zf.len() {
            let entry = zf.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().to_string();
            if name == "settings.json" {
                let mut txt = String::new();
                if entry.take(MAX_MOD_METADATA_BYTES).read_to_string(&mut txt).is_ok() {
                    if let Ok(mut map) = serde_json::from_str::<Map<String, Value>>(&txt) {
                        // A profile can come from someone else: only take preferences, never
                        // what decides which program runs or where the launcher connects.
                        map.retain(|key, _| PROFILE_IMPORT_KEYS.contains(&key.as_str()));
                        self.config.lock().unwrap().update_settings(&map);
                        restored += 1;
                    }
                }
            } else if is_profile_file(&name) {
                let target = root_dir.join(&name);
                if let Some(p) = target.parent() {
                    let _ = fs::create_dir_all(p);
                }
                if let Ok(mut dst) = File::create(&target) {
                    remaining -= copy_limited(entry, &mut dst, remaining)
                        .map_err(|e| format!("Profil abîmé ({name}) : {e}"))?;
                    restored += 1;
                }
            }
        }

        // Reload in-memory managers from disk
        *self.skins.lock().unwrap() = SkinWardrobe::new(&root_dir);
        *self.cosmetics.lock().unwrap() = CosmeticsLocker::new(&root_dir);
        *self.profile.lock().unwrap() = UserProfileManager::new(&root_dir);
        self.sync_companion_all();

        Ok(json!({ "restored": restored }))
    }
}
