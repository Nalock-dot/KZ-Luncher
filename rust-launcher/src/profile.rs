//! Local Discord-style user profile manager (custom avatar/banner images, status, tag, bio).

use crate::security::is_safe_filename;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const ALLOWED_IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif"];
const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;
const VALID_STATUSES: &[&str] = &["online", "idle", "dnd", "offline"];

fn mime_for_ext(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().trim_start_matches('.') {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/png",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileData {
    pub display_name: String,
    pub status: String,
    pub custom_status: String,
    pub guild_tag: String,
    pub bio: String,
    pub banner_color: String,
    pub avatar_file: String,
    pub banner_file: String,
}

impl Default for ProfileData {
    fn default() -> Self {
        Self {
            display_name: String::new(),
            status: "online".to_string(),
            custom_status: "/K4ZOKU".to_string(),
            guild_tag: "K4ZK".to_string(),
            bio: String::new(),
            banner_color: "#2b3144".to_string(),
            avatar_file: String::new(),
            banner_file: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UserProfileManager {
    pub profile_dir: PathBuf,
    pub meta_file: PathBuf,
    pub data: ProfileData,
}

impl UserProfileManager {
    pub fn new(root_dir: &Path) -> Self {
        let profile_dir = root_dir.join("profile");
        let _ = fs::create_dir_all(&profile_dir);
        let meta_file = profile_dir.join("profile.json");
        let mut mgr = Self {
            profile_dir,
            meta_file,
            data: ProfileData::default(),
        };
        mgr.load();
        mgr
    }

    pub fn load(&mut self) {
        let Ok(raw_text) = fs::read_to_string(&self.meta_file) else {
            return;
        };
        let Ok(saved) = serde_json::from_str::<Map<String, Value>>(&raw_text) else {
            return;
        };
        // The file can come from a shared `.kzprofile`: same checks as for typed values.
        self.apply(&saved);
        let image = |key: &str| {
            let name = saved.get(key).and_then(|v| v.as_str()).unwrap_or("");
            let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            let ok = is_safe_filename(name) && ALLOWED_IMAGE_EXTS.contains(&ext.as_str());
            if ok { name.to_string() } else { String::new() }
        };
        self.data.avatar_file = image("avatar_file");
        self.data.banner_file = image("banner_file");
    }

    pub fn save(&self) {
        let _ = fs::create_dir_all(&self.profile_dir);
        if let Ok(s) = serde_json::to_string_pretty(&self.data) {
            let _ = fs::write(&self.meta_file, s);
        }
    }

    fn read_image_data_url(&self, filename: &str) -> String {
        if filename.is_empty() {
            return String::new();
        }
        let Some(name) = Path::new(filename).file_name() else {
            return String::new();
        };
        let target = self.profile_dir.join(name);
        if !fs::metadata(&target).is_ok_and(|m| m.is_file() && m.len() <= MAX_IMAGE_BYTES) {
            return String::new();
        }
        let Ok(raw) = fs::read(&target) else {
            return String::new();
        };
        let ext = target.extension().and_then(|e| e.to_str()).unwrap_or("png");
        let mime = mime_for_ext(ext);
        let b64 = base64::engine::general_purpose::STANDARD.encode(raw);
        format!("data:{mime};base64,{b64}")
    }

    pub fn get_profile(&self) -> Value {
        json!({
            "display_name": self.data.display_name,
            "status": self.data.status,
            "custom_status": self.data.custom_status,
            "guild_tag": self.data.guild_tag,
            "bio": self.data.bio,
            "banner_color": self.data.banner_color,
            "avatar_file": self.data.avatar_file,
            "banner_file": self.data.banner_file,
            "avatar_data_url": self.read_image_data_url(&self.data.avatar_file),
            "banner_data_url": self.read_image_data_url(&self.data.banner_file),
        })
    }

    pub fn update_profile(&mut self, updates: &Map<String, Value>) -> Value {
        self.apply(updates);
        self.save();
        self.get_profile()
    }

    fn apply(&mut self, updates: &Map<String, Value>) {
        if let Some(v) = updates.get("display_name").and_then(|v| v.as_str()) {
            self.data.display_name = v.trim().chars().take(32).collect();
        }
        if let Some(v) = updates.get("custom_status").and_then(|v| v.as_str()) {
            self.data.custom_status = v.trim().chars().take(48).collect();
        }
        if let Some(v) = updates.get("guild_tag").and_then(|v| v.as_str()) {
            self.data.guild_tag = v.trim().chars().take(8).collect();
        }
        if let Some(v) = updates.get("bio").and_then(|v| v.as_str()) {
            self.data.bio = v.trim().chars().take(140).collect();
        }
        if let Some(v) = updates.get("banner_color").and_then(|v| v.as_str()) {
            let col = v.trim();
            if col.len() == 7 && col.starts_with('#') && col[1..].chars().all(|c| c.is_ascii_hexdigit()) {
                self.data.banner_color = col.to_ascii_lowercase();
            }
        }
        if let Some(v) = updates.get("status").and_then(|v| v.as_str()) {
            if VALID_STATUSES.contains(&v) {
                self.data.status = v.to_string();
            }
        }
    }

    pub fn set_image_from_file(&mut self, kind: &str, source_path: &Path) -> Result<Value, String> {
        if kind != "avatar" && kind != "banner" {
            return Err("Type d'image invalide.".to_string());
        }
        if !source_path.is_file() {
            return Err(format!("Fichier introuvable : {}", source_path.display()));
        }
        let ext = source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !ALLOWED_IMAGE_EXTS.contains(&ext.as_str()) {
            return Err("Format non supporté (PNG, JPG, WEBP ou GIF uniquement).".to_string());
        }
        let meta = fs::metadata(source_path).map_err(|e| e.to_string())?;
        if meta.len() > MAX_IMAGE_BYTES {
            return Err("Image trop lourde (max 8 MB).".to_string());
        }

        let old_name = if kind == "avatar" {
            self.data.avatar_file.clone()
        } else {
            self.data.banner_file.clone()
        };
        if !old_name.is_empty() {
            if let Some(n) = Path::new(&old_name).file_name() {
                let _ = fs::remove_file(self.profile_dir.join(n));
            }
        }

        let dest_name = format!("{kind}.{ext}");
        let dest_path = self.profile_dir.join(&dest_name);
        fs::copy(source_path, &dest_path).map_err(|e| e.to_string())?;
        if kind == "avatar" {
            self.data.avatar_file = dest_name;
        } else {
            self.data.banner_file = dest_name;
        }
        self.save();
        Ok(self.get_profile())
    }

    pub fn clear_image(&mut self, kind: &str) -> Result<Value, String> {
        if kind != "avatar" && kind != "banner" {
            return Err("Type d'image invalide.".to_string());
        }
        let old_name = if kind == "avatar" {
            std::mem::take(&mut self.data.avatar_file)
        } else {
            std::mem::take(&mut self.data.banner_file)
        };
        if !old_name.is_empty() {
            if let Some(n) = Path::new(&old_name).file_name() {
                let _ = fs::remove_file(self.profile_dir.join(n));
            }
        }
        self.save();
        Ok(self.get_profile())
    }
}
