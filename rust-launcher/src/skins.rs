//! Local Skin Wardrobe manager and official Mojang Profile Skins API uploader.

use crate::config::AccountProfile;
use crate::http_util::http_agent;
use crate::security::is_safe_filename;
use base64::Engine;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MOJANG_SKINS_URL: &str = "https://api.minecraftservices.com/minecraft/profile/skins";
const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinEntry {
    pub id: String,
    pub name: String,
    pub filename: String,
    #[serde(default = "default_variant")]
    pub variant: String,
    #[serde(default)]
    pub source_username: String,
}

fn default_variant() -> String {
    "classic".to_string()
}

pub fn read_png_dimensions(raw: &[u8]) -> Result<(u32, u32), String> {
    if raw.len() < 24 || &raw[0..8] != PNG_MAGIC || &raw[12..16] != b"IHDR" {
        return Err("Le fichier n'est pas une image PNG valide.".to_string());
    }
    let w = u32::from_be_bytes([raw[16], raw[17], raw[18], raw[19]]);
    let h = u32::from_be_bytes([raw[20], raw[21], raw[22], raw[23]]);
    Ok((w, h))
}

pub fn validate_minecraft_skin_png(raw: &[u8]) -> Result<(u32, u32), String> {
    let (w, h) = read_png_dimensions(raw)?;
    if !matches!((w, h), (64, 64) | (64, 32) | (128, 128)) {
        return Err(format!(
            "Dimensions invalides ({w}x{h}). Un skin Minecraft doit être en 64×64 ou 64×32 PNG."
        ));
    }
    Ok((w, h))
}

fn slug(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"[^a-zA-Z0-9_-]+").unwrap());
    let lower = text.trim().to_ascii_lowercase();
    let cleaned = re.replace_all(&lower, "-");
    let trimmed = cleaned.trim_matches('-');
    let out: String = trimmed.chars().take(32).collect();
    if out.is_empty() { "skin".to_string() } else { out }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub fn build_fallback_steve_png() -> Vec<u8> {
    let (w, h) = (64usize, 64usize);
    let mut pixels = vec![0u8; w * h * 4];
    let mut fill_rect = |x0: usize, y0: usize, rw: usize, rh: usize, rgba: [u8; 4]| {
        for y in y0..(y0 + rh) {
            for x in x0..(x0 + rw) {
                let idx = (y * w + x) * 4;
                pixels[idx..idx + 4].copy_from_slice(&rgba);
            }
        }
    };

    let skin = [198, 150, 114, 255];
    let hair = [59, 41, 28, 255];
    let shirt = [0, 168, 168, 255];
    let pants = [60, 68, 152, 255];
    let shoes = [95, 95, 95, 255];
    let white = [255, 255, 255, 255];
    let eye = [66, 48, 128, 255];

    fill_rect(0, 8, 32, 8, skin);
    fill_rect(8, 0, 16, 8, hair);
    fill_rect(8, 8, 8, 2, hair);
    fill_rect(16, 8, 16, 4, hair);
    fill_rect(0, 8, 8, 3, hair);
    fill_rect(9, 12, 1, 1, white);
    fill_rect(10, 12, 1, 1, eye);
    fill_rect(13, 12, 1, 1, eye);
    fill_rect(14, 12, 1, 1, white);
    fill_rect(11, 14, 2, 1, [140, 92, 68, 255]);

    fill_rect(16, 16, 24, 16, shirt);
    fill_rect(40, 16, 16, 16, skin);
    fill_rect(40, 16, 16, 8, shirt);
    fill_rect(32, 48, 16, 16, skin);
    fill_rect(32, 48, 16, 8, shirt);
    fill_rect(0, 16, 16, 16, pants);
    fill_rect(0, 29, 16, 3, shoes);
    fill_rect(16, 48, 16, 16, pants);
    fill_rect(16, 61, 16, 3, shoes);

    let mut rows = Vec::with_capacity(h * (1 + w * 4));
    for y in 0..h {
        rows.push(0);
        rows.extend_from_slice(&pixels[y * w * 4..(y + 1) * w * 4]);
    }
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    let _ = enc.write_all(&rows);
    let idat = enc.finish().unwrap_or_default();

    let chunk = |tag: &[u8; 4], data: &[u8]| -> Vec<u8> {
        let mut body = Vec::with_capacity(4 + data.len());
        body.extend_from_slice(tag);
        body.extend_from_slice(data);
        let mut out = Vec::with_capacity(12 + data.len());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
        out
    };

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);

    let mut png = Vec::new();
    png.extend_from_slice(PNG_MAGIC);
    png.extend_from_slice(&chunk(b"IHDR", &ihdr));
    png.extend_from_slice(&chunk(b"IDAT", &idat));
    png.extend_from_slice(&chunk(b"IEND", &[]));
    png
}

fn fallback_steve_data_url() -> String {
    static FALLBACK: OnceLock<String> = OnceLock::new();
    FALLBACK
        .get_or_init(|| {
            let b64 = base64::engine::general_purpose::STANDARD.encode(build_fallback_steve_png());
            format!("data:image/png;base64,{b64}")
        })
        .clone()
}

pub fn fetch_player_skin_data_url(username: &str, cache_dir: Option<&Path>) -> String {
    let clean: String = username
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(16)
        .collect();
    let clean = if clean.is_empty() {
        "Steve".to_string()
    } else {
        clean
    };

    let cache_file = cache_dir.map(|d| d.join("skins").join(format!("{}.png", clean.to_ascii_lowercase())));
    // Players change skin: after a day, the saved picture is only used when the site does not answer.
    let saved = cache_file.as_ref().and_then(|cf| {
        let raw = fs::read(cf).ok()?;
        read_png_dimensions(&raw).ok()?;
        let recent = fs::metadata(cf)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|at| at.elapsed().ok())
            .is_some_and(|age| age < Duration::from_secs(24 * 3600));
        let b64 = base64::engine::general_purpose::STANDARD.encode(&raw);
        Some((format!("data:image/png;base64,{b64}"), recent))
    });
    if let Some((data_url, true)) = &saved {
        return data_url.clone();
    }

    let url = format!("https://mc-heads.net/skin/{clean}");
    if let Ok(resp) = http_agent(8).get(&url).call() {
        if resp.status() == 200 {
            let mut raw = Vec::new();
            if resp.into_reader().take(2 * 1024 * 1024).read_to_end(&mut raw).is_ok()
                && raw.len() >= 8
                && &raw[..8] == PNG_MAGIC
            {
                if let Some(cf) = &cache_file {
                    if let Some(p) = cf.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    let _ = fs::write(cf, &raw);
                }
                let b64 = base64::engine::general_purpose::STANDARD.encode(&raw);
                return format!("data:image/png;base64,{b64}");
            }
        }
    }
    saved.map(|(data_url, _)| data_url).unwrap_or_else(fallback_steve_data_url)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedWardrobe {
    #[serde(default)]
    active_skin_id: String,
    #[serde(default)]
    skins: Vec<SkinEntry>,
}

#[derive(Debug, Clone)]
pub struct SkinWardrobe {
    pub skins_dir: PathBuf,
    pub meta_file: PathBuf,
    pub entries: Vec<SkinEntry>,
    pub active_skin_id: String,
}

impl SkinWardrobe {
    pub fn new(root_dir: &Path) -> Self {
        let skins_dir = root_dir.join("skins");
        let _ = fs::create_dir_all(&skins_dir);
        let meta_file = skins_dir.join("wardrobe.json");
        let mut w = Self {
            skins_dir,
            meta_file,
            entries: Vec::new(),
            active_skin_id: String::new(),
        };
        w.load();
        w
    }

    pub fn load(&mut self) {
        let Ok(raw_text) = fs::read_to_string(&self.meta_file) else {
            self.entries.clear();
            self.active_skin_id.clear();
            return;
        };
        if let Ok(parsed) = serde_json::from_str::<PersistedWardrobe>(&raw_text) {
            self.active_skin_id = parsed.active_skin_id;
            self.entries = parsed
                .skins
                .into_iter()
                // wardrobe.json can come from an imported profile: never follow a path out
                // of the skins folder.
                .filter(|e| is_safe_filename(&e.filename) && self.skins_dir.join(&e.filename).exists())
                .collect();
        }
    }

    pub fn save(&self) {
        let payload = PersistedWardrobe {
            active_skin_id: self.active_skin_id.clone(),
            skins: self.entries.clone(),
        };
        if let Ok(s) = serde_json::to_string_pretty(&payload) {
            let tmp = self.skins_dir.join("wardrobe.json.tmp");
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(&tmp, &self.meta_file);
            }
        }
    }

    fn entry_to_value(&self, entry: &SkinEntry) -> Value {
        let skin_path = self.skins_dir.join(&entry.filename);
        let data_url = fs::read(&skin_path)
            .map(|raw| {
                format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(raw)
                )
            })
            .unwrap_or_default();
        json!({
            "id": entry.id,
            "name": entry.name,
            "filename": entry.filename,
            "variant": entry.variant,
            "source_username": entry.source_username,
            "data_url": data_url,
            "active": entry.id == self.active_skin_id,
        })
    }

    pub fn list_skins(&self) -> Vec<Value> {
        self.entries.iter().map(|e| self.entry_to_value(e)).collect()
    }

    pub fn get_active_skin(&self) -> Option<Value> {
        self.entries
            .iter()
            .find(|e| e.id == self.active_skin_id)
            .map(|e| self.entry_to_value(e))
    }

    pub fn add_skin_from_bytes(
        &mut self,
        raw_png: &[u8],
        name: &str,
        variant: &str,
        source_username: &str,
    ) -> Result<Value, String> {
        validate_minecraft_skin_png(raw_png)?;
        let clean_variant = if variant == "slim" { "slim" } else { "classic" };
        let short_id = &uuid::Uuid::new_v4().simple().to_string()[..6];
        let skin_id = format!("{}-{short_id}", slug(name));
        let filename = format!("{skin_id}.png");
        fs::write(self.skins_dir.join(&filename), raw_png).map_err(|e| e.to_string())?;

        let entry = SkinEntry {
            id: skin_id,
            name: if name.trim().is_empty() {
                "Mon Skin".to_string()
            } else {
                name.trim().to_string()
            },
            filename,
            variant: clean_variant.to_string(),
            source_username: source_username.trim().to_string(),
        };
        let val = self.entry_to_value(&entry);
        self.entries.insert(0, entry);
        self.save();
        Ok(val)
    }

    pub fn add_skin_from_file(
        &mut self,
        src_path: &Path,
        name: &str,
        variant: &str,
    ) -> Result<Value, String> {
        if !src_path.exists() {
            return Err(format!("Fichier introuvable : {}", src_path.display()));
        }
        let raw = fs::read(src_path).map_err(|e| e.to_string())?;
        let display = if name.trim().is_empty() {
            src_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Mon Skin")
        } else {
            name
        };
        self.add_skin_from_bytes(&raw, display, variant, "")
    }

    pub fn import_skin_by_username(
        &mut self,
        username: &str,
        variant: &str,
    ) -> Result<Value, String> {
        let clean = username.trim();
        let valid = !clean.is_empty()
            && clean.len() <= 16
            && clean.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !valid {
            return Err("Pseudo Minecraft invalide (1 à 16 caractères alphanumériques).".to_string());
        }
        let url = format!("https://mc-heads.net/skin/{clean}");
        let resp = http_agent(15)
            .get(&url)
            .call()
            .map_err(|e| format!("Téléchargement du skin impossible : {e}"))?;
        let mut raw = Vec::new();
        resp.into_reader()
            .take(2 * 1024 * 1024)
            .read_to_end(&mut raw)
            .map_err(|e| e.to_string())?;
        self.add_skin_from_bytes(&raw, clean, variant, clean)
    }

    pub fn update_skin(
        &mut self,
        skin_id: &str,
        name: Option<&str>,
        variant: Option<&str>,
    ) -> Result<Value, String> {
        let Some(pos) = self.entries.iter().position(|e| e.id == skin_id) else {
            return Err("Skin introuvable dans la bibliothèque.".to_string());
        };
        if let Some(n) = name {
            if !n.trim().is_empty() {
                self.entries[pos].name = n.trim().chars().take(32).collect();
            }
        }
        if let Some(v) = variant {
            if v == "classic" || v == "slim" {
                self.entries[pos].variant = v.to_string();
            }
        }
        let val = self.entry_to_value(&self.entries[pos]);
        self.save();
        Ok(val)
    }

    pub fn delete_skin(&mut self, skin_id: &str) -> bool {
        let Some(pos) = self.entries.iter().position(|e| e.id == skin_id) else {
            return false;
        };
        let filename = self.entries[pos].filename.clone();
        if is_safe_filename(&filename) {
            let _ = fs::remove_file(self.skins_dir.join(&filename));
        }
        self.entries.remove(pos);
        if self.active_skin_id == skin_id {
            self.active_skin_id.clear();
        }
        self.save();
        true
    }

    pub fn apply_skin(&mut self, skin_id: &str, account: &AccountProfile) -> Result<Value, String> {
        let Some(entry) = self.entries.iter().find(|e| e.id == skin_id).cloned() else {
            return Err("Skin introuvable.".to_string());
        };
        let skin_path = self.skins_dir.join(&entry.filename);
        if !skin_path.exists() {
            return Err("Fichier PNG du skin introuvable.".to_string());
        }

        let mut uploaded_to_mojang = false;
        if account.account_type == "microsoft"
            && !account.access_token.is_empty()
            && account.access_token != "0"
        {
            let png_bytes = fs::read(&skin_path).map_err(|e| e.to_string())?;
            let boundary = format!("----KZLuncherSkin{}", uuid::Uuid::new_v4().simple());
            let mut body = Vec::new();
            let _ = write!(
                body,
                "--{boundary}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{}\r\n",
                entry.variant
            );
            let _ = write!(
                body,
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\nContent-Type: image/png\r\n\r\n",
                entry.filename
            );
            body.extend_from_slice(&png_bytes);
            let _ = write!(body, "\r\n--{boundary}--\r\n");

            let resp = http_agent(20)
                .post(MOJANG_SKINS_URL)
                .set("Authorization", &format!("Bearer {}", account.access_token))
                .set(
                    "Content-Type",
                    &format!("multipart/form-data; boundary={boundary}"),
                )
                .send_bytes(&body);

            match resp {
                Ok(r) if r.status() == 200 || r.status() == 204 => {
                    uploaded_to_mojang = true;
                }
                Ok(r) => {
                    let status = r.status();
                    let txt = r.into_string().unwrap_or_default();
                    return Err(format!(
                        "Erreur API Mojang ({status}) : {}",
                        txt.chars().take(160).collect::<String>()
                    ));
                }
                Err(ureq::Error::Status(status, r)) => {
                    let txt = r.into_string().unwrap_or_default();
                    return Err(format!(
                        "Erreur API Mojang ({status}) : {}",
                        txt.chars().take(160).collect::<String>()
                    ));
                }
                Err(e) => return Err(format!("Erreur upload skin Mojang : {e}")),
            }
        }

        // Only now: a skin refused by Mojang must not be shown as equipped.
        self.active_skin_id = entry.id.clone();
        self.save();

        Ok(json!({
            "skin": self.entry_to_value(&entry),
            "uploaded_to_mojang": uploaded_to_mojang,
            "account_type": account.account_type,
        }))
    }
}
