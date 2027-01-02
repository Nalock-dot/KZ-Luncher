//! Configuration, directory management, and Windows hardware telemetry for KZ-Luncher.

use crate::security::{protect_secret, unprotect_secret};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn default_root_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join(".kz-luncher");
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        return PathBuf::from(home).join(".kz-luncher");
    }
    PathBuf::from(".kz-luncher")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedServer {
    pub name: String,
    pub address: String,
    #[serde(default)]
    pub favorite: bool,
}

pub fn default_servers() -> Vec<SavedServer> {
    vec![
        SavedServer {
            name: "Hypixel".to_string(),
            address: "mc.hypixel.net".to_string(),
            favorite: false,
        },
        SavedServer {
            name: "CubeCraft".to_string(),
            address: "play.cubecraft.net".to_string(),
            favorite: false,
        },
    ]
}

pub fn jvm_presets() -> HashMap<String, String> {
    let mut m = HashMap::new();
    m.insert(
        "g1gc".to_string(),
        "-XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M".to_string(),
    );
    m.insert(
        "aikar".to_string(),
        "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC -XX:+AlwaysPreTouch -XX:G1NewSizePercent=30 -XX:G1MaxNewSizePercent=40 -XX:G1HeapRegionSize=8M -XX:G1ReservePercent=20 -XX:InitiatingHeapOccupancyPercent=15".to_string(),
    );
    m.insert(
        "zgc".to_string(),
        "-XX:+UseZGC -XX:+ZGenerational".to_string(),
    );
    m
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub total_ram_mb: u64,
    pub avail_ram_mb: u64,
    pub max_alloc_mb: u64,
    pub recommended_ram_mb: u64,
    pub cpu_cores: usize,
    pub os: String,
}

pub fn get_system_info() -> SystemInfo {
    let mut total_mb: u64 = 8192;
    let mut avail_mb: u64 = 4096;

    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{
            GlobalMemoryStatusEx, MEMORYSTATUSEX,
        };
        let mut stat: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        stat.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut stat) } != 0 {
            total_mb = stat.ullTotalPhys / (1024 * 1024);
            avail_mb = stat.ullAvailPhys / (1024 * 1024);
        }
    }

    let usable = total_mb.saturating_sub(2048);
    let max_alloc_mb = ((usable / 512) * 512).clamp(2048, 32768);
    let recommended_mb = max_alloc_mb.min(if total_mb < 14000 { 4096 } else { 6144 });
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    SystemInfo {
        total_ram_mb: total_mb,
        avail_ram_mb: avail_mb,
        max_alloc_mb,
        recommended_ram_mb: recommended_mb,
        cpu_cores,
        os: if cfg!(windows) {
            "Windows 11".to_string()
        } else {
            std::env::consts::OS.to_string()
        },
    }
}

pub const DEFAULT_AZURE_CLIENT_ID: &str = "9737e4ec-8701-4e43-a106-f8601b39abd9";

fn default_ram_mb() -> u32 { 4096 }
fn default_jvm_args() -> String {
    "-XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M".to_string()
}
fn default_res_w() -> u32 { 1280 }
fn default_res_h() -> u32 { 720 }
fn default_theme() -> String { "aurora".to_string() }
fn default_true() -> bool { true }
fn default_lang() -> String { "fr".to_string() }
fn default_repo() -> String { "Nalock-dot/KZ-Luncher".to_string() }
fn default_inst_id() -> String { "default-vanilla".to_string() }
fn default_acc_id() -> String { "offline-player".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherSettings {
    pub ram_mb: u32,
    pub java_path: String,
    pub jvm_args: String,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub fullscreen: bool,
    pub theme: String,
    pub cozy_unlocked: bool,
    pub performance_mode: bool,
    pub companion_mod: bool,
    pub auto_jvm_tuning: bool,
    pub high_priority: bool,
    /// Fastest graphics card for Minecraft: "" until the player is asked, then "on" or "off".
    pub gpu_choice: String,
    pub native_window_frame: bool,
    pub discord_rpc: bool,
    pub discord_app_id: String,
    pub language: String,
    pub github_repo: String,
    pub minimize_on_launch: bool,
    pub close_on_launch: bool,
    pub auto_backup_worlds: bool,
    pub sync_global_options: bool,
    pub cosmetics_api_url: String,
    pub azure_client_id: String,
    pub active_instance_id: String,
    pub active_account_id: String,
    pub saved_servers: Vec<SavedServer>,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            ram_mb: default_ram_mb(),
            java_path: String::new(),
            jvm_args: default_jvm_args(),
            resolution_width: default_res_w(),
            resolution_height: default_res_h(),
            fullscreen: false,
            theme: default_theme(),
            cozy_unlocked: false,
            performance_mode: false,
            companion_mod: default_true(),
            auto_jvm_tuning: default_true(),
            high_priority: false,
            gpu_choice: String::new(),
            native_window_frame: false,
            discord_rpc: default_true(),
            discord_app_id: String::new(),
            language: default_lang(),
            github_repo: default_repo(),
            minimize_on_launch: false,
            close_on_launch: false,
            auto_backup_worlds: false,
            sync_global_options: false,
            cosmetics_api_url: String::new(),
            azure_client_id: DEFAULT_AZURE_CLIENT_ID.to_string(),
            active_instance_id: default_inst_id(),
            active_account_id: default_acc_id(),
            saved_servers: default_servers(),
        }
    }
}

fn default_account_type() -> String { "offline".to_string() }
fn default_access_token() -> String { "0".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountProfile {
    pub id: String,
    pub username: String,
    pub uuid: String,
    #[serde(default = "default_account_type")]
    pub account_type: String,
    #[serde(default = "default_access_token")]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_at: f64,
}

impl AccountProfile {
    pub fn default_steve() -> Self {
        Self {
            id: "offline-player".to_string(),
            username: "Steve".to_string(),
            uuid: "8667ba71b85a4004af54457a9734eed7".to_string(),
            account_type: "offline".to_string(),
            access_token: "0".to_string(),
            refresh_token: String::new(),
            expires_at: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedConfig {
    #[serde(default)]
    settings: LauncherSettings,
    #[serde(default)]
    accounts: Vec<AccountProfile>,
}

/// Parse `config.json`, accepting the UTF-8 BOM some editors add.
fn parse_config(bytes: &[u8]) -> Option<PersistedConfig> {
    serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)).ok()
}

#[derive(Debug, Clone)]
pub struct ConfigManager {
    pub root_dir: PathBuf,
    pub settings: LauncherSettings,
    pub accounts: Vec<AccountProfile>,
    /// What to tell the user when `config.json` could not be loaded as is.
    pub load_warning: Option<String>,
    /// Set when the file on disk must not be overwritten (it could not be read or copied).
    save_blocked: bool,
}

impl ConfigManager {
    pub fn new(root_dir: Option<PathBuf>) -> Self {
        let root = root_dir.unwrap_or_else(default_root_dir);
        let mut mgr = Self {
            root_dir: root,
            settings: LauncherSettings::default(),
            accounts: Vec::new(),
            load_warning: None,
            save_blocked: false,
        };
        mgr.ensure_directories();
        mgr.load();
        mgr
    }

    pub fn versions_dir(&self) -> PathBuf { self.root_dir.join("versions") }
    pub fn libraries_dir(&self) -> PathBuf { self.root_dir.join("libraries") }
    pub fn assets_dir(&self) -> PathBuf { self.root_dir.join("assets") }
    pub fn runtimes_dir(&self) -> PathBuf { self.root_dir.join("runtimes") }
    pub fn instances_dir(&self) -> PathBuf { self.root_dir.join("instances") }
    pub fn cache_dir(&self) -> PathBuf { self.root_dir.join("cache") }
    pub fn config_file(&self) -> PathBuf { self.root_dir.join("config.json") }

    pub fn ensure_directories(&self) {
        let dirs = [
            self.root_dir.clone(),
            self.versions_dir(),
            self.libraries_dir(),
            self.assets_dir(),
            self.assets_dir().join("indexes"),
            self.assets_dir().join("objects"),
            self.runtimes_dir(),
            self.instances_dir(),
            self.cache_dir(),
        ];
        for d in dirs {
            let _ = fs::create_dir_all(d);
        }
    }

    pub fn load(&mut self) {
        let cfg = self.config_file();
        if !cfg.exists() {
            self.accounts = vec![AccountProfile::default_steve()];
            self.save();
            return;
        }
        let Ok(bytes) = fs::read(&cfg) else {
            self.keep_file_untouched();
            return;
        };
        let mut recovered = false;
        let mut parsed = match parse_config(&bytes) {
            Some(parsed) => parsed,
            None => {
                // Damaged file: put a copy aside before anything can overwrite it.
                let Some(kept) = self.copy_damaged_file() else {
                    self.keep_file_untouched();
                    return;
                };
                recovered = true;
                let backup = fs::read(self.backup_file()).ok().and_then(|b| parse_config(&b));
                let outcome = if backup.is_some() {
                    "La dernière sauvegarde a été restaurée"
                } else {
                    "Aucune sauvegarde : les réglages par défaut sont utilisés"
                };
                self.load_warning = Some(format!(
                    "config.json était abîmé. {outcome}. Le fichier d'origine est conservé : {kept}"
                ));
                backup.unwrap_or_default()
            }
        };

        let legacy_addrs = [
            "play.mccisland.net",
            "eu.minemen.club",
            "play.wynncraft.com",
            "2b2t.org",
        ];
        // Only the complete old default list is removed: one of them alone was added by the player.
        if legacy_addrs
            .iter()
            .all(|a| parsed.settings.saved_servers.iter().any(|s| s.address == *a))
        {
            parsed
                .settings
                .saved_servers
                .retain(|s| !legacy_addrs.contains(&s.address.as_str()));
            if parsed.settings.saved_servers.is_empty() {
                parsed.settings.saved_servers = default_servers();
            }
        }

        // Without it, the launcher could neither announce its updates nor show its news.
        if parsed.settings.github_repo.trim().is_empty() {
            parsed.settings.github_repo = default_repo();
        }

        if parsed.settings.azure_client_id.trim().is_empty() {
            parsed.settings.azure_client_id = DEFAULT_AZURE_CLIENT_ID.to_string();
        }

        self.settings = parsed.settings;
        self.accounts = parsed
            .accounts
            .into_iter()
            .map(|mut a| {
                a.access_token = unprotect_secret(&a.access_token);
                a.refresh_token = unprotect_secret(&a.refresh_token);
                a
            })
            .collect();

        if self.accounts.is_empty() {
            self.accounts.push(AccountProfile::default_steve());
        }
        if recovered {
            self.save();
        }
    }

    pub fn backup_file(&self) -> PathBuf { self.root_dir.join("config.json.bak") }

    fn copy_damaged_file(&self) -> Option<String> {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S%.3f");
        let name = format!("config.damaged-{stamp}.json");
        fs::copy(self.config_file(), self.root_dir.join(&name)).ok()?;
        Some(name)
    }

    fn keep_file_untouched(&mut self) {
        self.save_blocked = true;
        self.accounts = vec![AccountProfile::default_steve()];
        self.load_warning = Some(
            "config.json est illisible pour le moment. Rien ne sera enregistré pendant cette session : redémarre le launcher."
                .to_string(),
        );
    }

    pub fn save(&self) {
        if self.save_blocked {
            return;
        }
        let serialized_accounts: Vec<AccountProfile> = self
            .accounts
            .iter()
            .map(|a| {
                let mut cloned = a.clone();
                cloned.access_token = protect_secret(&cloned.access_token);
                cloned.refresh_token = protect_secret(&cloned.refresh_token);
                cloned
            })
            .collect();

        let payload = PersistedConfig {
            settings: self.settings.clone(),
            accounts: serialized_accounts,
        };
        if let Ok(json_str) = serde_json::to_string_pretty(&payload) {
            let tmp = self.root_dir.join("config.json.tmp");
            if fs::write(&tmp, json_str).is_ok() && fs::rename(&tmp, self.config_file()).is_ok() {
                // Copy of the version just written (not the previous one, so a removed account
                // does not linger in it): load() falls back to it.
                let _ = fs::copy(self.config_file(), self.backup_file());
            }
        }
    }

    pub fn get_active_account(&self) -> AccountProfile {
        self.accounts
            .iter()
            .find(|a| a.id == self.settings.active_account_id)
            .cloned()
            .unwrap_or_else(|| {
                self.accounts
                    .first()
                    .cloned()
                    .unwrap_or_else(AccountProfile::default_steve)
            })
    }

    pub fn update_settings(&mut self, updates: &Map<String, Value>) -> LauncherSettings {
        if let Ok(mut current_val) = serde_json::to_value(&self.settings) {
            if let Some(obj) = current_val.as_object_mut() {
                for (k, v) in updates {
                    if obj.contains_key(k) {
                        obj.insert(k.clone(), v.clone());
                    }
                }
            }
            if let Ok(merged) = serde_json::from_value::<LauncherSettings>(current_val) {
                self.settings = merged;
            }
        }
        self.save();
        self.settings.clone()
    }

    pub fn get_storage_breakdown(&self) -> Value {
        fn dir_stats(p: &Path) -> (u64, u64) {
            if !p.exists() {
                return (0, 0);
            }
            let mut total_b = 0u64;
            let mut count = 0u64;
            for entry in WalkDir::new(p).into_iter().flatten() {
                if entry.file_type().is_file() {
                    if let Ok(md) = entry.metadata() {
                        total_b += md.len();
                        count += 1;
                    }
                }
            }
            (total_b, count)
        }

        let pairs = [
            ("instances", self.instances_dir()),
            ("versions", self.versions_dir()),
            ("libraries", self.libraries_dir()),
            ("assets", self.assets_dir()),
            ("runtimes", self.runtimes_dir()),
            ("skins", self.root_dir.join("skins")),
            ("cache", self.cache_dir()),
        ];

        let mut sections = Map::new();
        let mut file_counts = Map::new();
        let mut total_bytes = 0u64;
        let mut total_files = 0u64;

        for (key, path) in pairs {
            let (b, c) = dir_stats(&path);
            total_bytes += b;
            total_files += c;
            let mb = ((b as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0;
            sections.insert(key.to_string(), Value::from(mb));
            file_counts.insert(key.to_string(), Value::from(c));
        }

        let total_mb = ((total_bytes as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0;
        serde_json::json!({
            "root_dir": self.root_dir.to_string_lossy().to_string(),
            "total_mb": total_mb,
            "total_files": total_files,
            "sections": sections,
            "file_counts": file_counts,
        })
    }

    pub fn clear_cache(&self) -> Value {
        let cache = self.cache_dir();
        if cache.exists() {
            let _ = fs::remove_dir_all(&cache);
        }
        let _ = fs::create_dir_all(&cache);
        self.get_storage_breakdown()
    }
}
