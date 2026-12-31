//! Security utilities: Windows DPAPI token encryption, URL allowlisting, JAR scanner & log redaction.

use base64::Engine;
use regex::bytes::RegexSet;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use url::Url;
use zip::ZipArchive;

pub const DPAPI_PREFIX: &str = "dpapi:";

pub const TRUSTED_DOWNLOAD_HOSTS: &[&str] = &[
    "piston-meta.mojang.com",
    "piston-data.mojang.com",
    "launchermeta.mojang.com",
    "launchercontent.mojang.com",
    "resources.download.minecraft.net",
    "libraries.minecraft.net",
    "maven.fabricmc.net",
    "meta.fabricmc.net",
    "maven.quiltmc.org",
    "meta.quiltmc.org",
    "maven.neoforged.net",
    "maven.minecraftforge.net",
    "files.minecraftforge.net",
    "cdn.modrinth.com",
    "api.modrinth.com",
    "api.adoptium.net",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "raw.githubusercontent.com",
    "github.com",
];

const JAR_SUSPICIOUS_RULES: &[(&str, &str)] = &[
    ("discord.com/api/webhooks", "Contient une URL de Webhook Discord"),
    ("discordapp.com/api/webhooks", "Contient une URL de Webhook Discord"),
    ("launcher_accounts.json", "Tente d'accéder à launcher_accounts.json"),
    ("feather/accounts.json", "Tente d'accéder aux comptes Feather"),
    ("lunarclient/settings/game/accounts.json", "Tente d'accéder aux comptes Lunar"),
    ("powershell.exe", "Contient une référence à powershell.exe"),
    ("cmd.exe /c", "Contient une commande cmd.exe /c"),
];

/// Largest description file (`fabric.mod.json`, `mods.toml`...) read from a mod.
pub const MAX_MOD_METADATA_BYTES: u64 = 4 * 1024 * 1024;
const MAX_SCANNED_ENTRY_BYTES: u64 = 32 * 1024 * 1024;
const MAX_SCANNED_JAR_BYTES: u64 = 1024 * 1024 * 1024;
const OVERSIZED_JAR: &str = "Contient des fichiers anormalement gros une fois décompressés";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JarScanResult {
    pub filename: String,
    pub safe: bool,
    pub findings: Vec<String>,
}

/// Encrypt a sensitive token with Windows DPAPI (CurrentUser) so it isn't stored in plain text.
pub fn protect_secret(plaintext: &str) -> String {
    if plaintext.is_empty() || plaintext == "0" || plaintext.starts_with(DPAPI_PREFIX) {
        return plaintext.to_string();
    }
    #[cfg(windows)]
    {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};

        let mut raw = plaintext.as_bytes().to_vec();
        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: raw.len() as u32,
            pbData: raw.as_mut_ptr(),
        };
        let mut out_blob = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };
        unsafe {
            let ok = CryptProtectData(
                &in_blob,
                null(),
                null(),
                null_mut(),
                null(),
                0,
                &mut out_blob,
            );
            if ok != 0 && !out_blob.pbData.is_null() {
                let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
                let b64 = base64::engine::general_purpose::STANDARD.encode(slice);
                LocalFree(out_blob.pbData as _);
                return format!("{DPAPI_PREFIX}{b64}");
            }
        }
    }
    plaintext.to_string()
}

/// Decrypt a DPAPI-protected token back into memory.
pub fn unprotect_secret(stored: &str) -> String {
    if stored.is_empty() || !stored.starts_with(DPAPI_PREFIX) {
        return stored.to_string();
    }
    #[cfg(windows)]
    {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};

        let b64 = &stored[DPAPI_PREFIX.len()..];
        let Ok(mut raw) = base64::engine::general_purpose::STANDARD.decode(b64) else {
            return String::new();
        };
        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: raw.len() as u32,
            pbData: raw.as_mut_ptr(),
        };
        let mut out_blob = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };
        unsafe {
            let ok = CryptUnprotectData(
                &in_blob,
                null_mut(),
                null(),
                null_mut(),
                null(),
                0,
                &mut out_blob,
            );
            if ok != 0 && !out_blob.pbData.is_null() {
                let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
                let out = String::from_utf8(slice.to_vec()).unwrap_or_default();
                LocalFree(out_blob.pbData as _);
                return out;
            }
        }
    }
    String::new()
}

/// Enforce HTTPS and optionally verify the hostname against an official allowlist.
pub fn validate_download_url(raw_url: &str, require_trusted_host: bool) -> Result<(), String> {
    let parsed = Url::parse(raw_url)
        .map_err(|_| format!("URL non sécurisée refusée (HTTPS requis) : {raw_url}"))?;
    if !parsed.scheme().eq_ignore_ascii_case("https") {
        return Err(format!(
            "URL non sécurisée refusée (HTTPS requis) : {raw_url}"
        ));
    }
    if require_trusted_host {
        let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
        let trusted = TRUSTED_DOWNLOAD_HOSTS
            .iter()
            .any(|allowed| host == *allowed || host.ends_with(&format!(".{allowed}")));
        if !trusted {
            return Err(format!("Domaine de téléchargement non approuvé : {host}"));
        }
    }
    Ok(())
}

/// Ensure a filename contains no directory traversal, path separators or drive letter.
pub fn is_safe_filename(filename: &str) -> bool {
    if filename.is_empty() || filename == "." || filename == ".." {
        return false;
    }
    !filename.contains(['/', '\\', ':']) && !filename.contains("..")
}

/// Turn an untrusted archive or manifest path into a relative path that cannot leave the folder
/// it is joined to. Returns `None` for absolute paths, drive letters (`C:`), `..` segments and
/// segments Windows would silently rewrite (trailing dot or space).
pub fn safe_relative_path(raw: &str) -> Option<PathBuf> {
    let unified = raw.replace('\\', "/");
    if unified.starts_with('/') {
        return None;
    }
    let mut out = PathBuf::new();
    for part in unified.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part.contains(':') || part.ends_with('.') || part.ends_with(' ') {
            return None;
        }
        out.push(part);
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

/// Copy `src` and fail once it gives more than `max` bytes. A tiny archive can unpack to
/// hundreds of gigabytes, and the size it announces can be false.
pub fn copy_limited(src: impl Read, dst: &mut impl Write, max: u64) -> std::io::Result<u64> {
    let copied = std::io::copy(&mut src.take(max.saturating_add(1)), dst)?;
    if copied > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "contenu trop gros une fois décompressé",
        ));
    }
    Ok(copied)
}

/// Refuse an archive announcing more than `max` bytes, before anything is written.
pub fn check_unpacked_size(zf: &mut ZipArchive<File>, max: u64) -> Result<(), String> {
    let mut total = 0u64;
    for i in 0..zf.len() {
        let entry = zf.by_index(i).map_err(|e| e.to_string())?;
        total = total.saturating_add(entry.size());
    }
    if total > max {
        return Err(format!(
            "Archive refusée : trop grosse une fois décompressée ({} Mo, maximum {} Mo).",
            total / (1024 * 1024),
            max / (1024 * 1024)
        ));
    }
    Ok(())
}

/// Scan a mod .jar archive for common token-stealer / suspicious bytecode strings.
pub fn scan_mod_jar(jar_path: &Path) -> JarScanResult {
    let filename = jar_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    if !jar_path.exists() {
        return JarScanResult {
            filename,
            safe: true,
            findings: vec![],
        };
    }

    static RULES: OnceLock<RegexSet> = OnceLock::new();
    let rules = RULES.get_or_init(|| {
        RegexSet::new(JAR_SUSPICIOUS_RULES.iter().map(|(text, _)| regex::escape(text))).unwrap()
    });

    let mut findings: Vec<String> = Vec::new();
    let mut add = |reason: &str| {
        if !findings.iter().any(|f| f == reason) {
            findings.push(reason.to_string());
        }
    };
    let mut scanned = 0u64;
    match File::open(jar_path).and_then(|f| {
        ZipArchive::new(f).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }) {
        Ok(mut archive) => {
            for i in 0..archive.len() {
                let Ok(entry) = archive.by_index(i) else {
                    continue;
                };
                let name = entry.name().to_string();
                if !(name.ends_with(".class")
                    || name.ends_with(".json")
                    || name.ends_with(".properties"))
                {
                    continue;
                }
                let mut data = Vec::new();
                if entry.take(MAX_SCANNED_ENTRY_BYTES + 1).read_to_end(&mut data).is_err() {
                    continue;
                }
                for rule in rules.matches(&data) {
                    add(JAR_SUSPICIOUS_RULES[rule].1);
                }
                scanned += data.len() as u64;
                if data.len() as u64 > MAX_SCANNED_ENTRY_BYTES || scanned > MAX_SCANNED_JAR_BYTES {
                    add(OVERSIZED_JAR);
                    break;
                }
            }
        }
        Err(_) => {
            add("Archive JAR corrompue ou invalide");
        }
    }

    JarScanResult {
        filename,
        safe: findings.is_empty(),
        findings,
    }
}

/// Redact potential bearer/Minecraft tokens from log lines.
pub fn redact_sensitive_text(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(--accessToken\s+)\S+").unwrap());
    re.replace_all(text, "${1}[REDACTED]").into_owned()
}
