//! Authentication manager: local/offline profiles and Microsoft OAuth2/Xbox/Minecraft flow.

use crate::config::{AccountProfile, ConfigManager};
use crate::http_util::http_agent;
use md5::{Digest, Md5};
use serde_json::{json, Value};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MS_DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const MS_TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBL_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Compute Minecraft-standard offline UUIDv3 for a username.
pub fn offline_uuid(username: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{username}").as_bytes());
    let mut bytes = hasher.finalize();
    bytes[6] = (bytes[6] & 0x0F) | 0x30;
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    hex::encode(bytes)
}

/// Minecraft names: 3 to 16 letters without accents, digits or `_`. Servers refuse the others.
pub fn is_valid_username(name: &str) -> bool {
    (3..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn add_offline_account(
    config: &mut ConfigManager,
    username: &str,
) -> Result<AccountProfile, String> {
    let clean = username.trim().to_string();
    if !is_valid_username(&clean) {
        return Err("Pseudo invalide : 3 à 16 caractères, lettres sans accent, chiffres ou _.".to_string());
    }
    let acc_id = format!("offline-{}", clean.to_ascii_lowercase());
    if let Some(existing) = config.accounts.iter().find(|a| a.id == acc_id).cloned() {
        config.settings.active_account_id = existing.id.clone();
        config.save();
        return Ok(existing);
    }

    let profile = AccountProfile {
        id: acc_id.clone(),
        username: clean.clone(),
        uuid: offline_uuid(&clean),
        account_type: "offline".to_string(),
        access_token: "0".to_string(),
        refresh_token: String::new(),
        expires_at: 0.0,
    };
    config.accounts.push(profile.clone());
    config.settings.active_account_id = acc_id;
    config.save();
    Ok(profile)
}

pub fn remove_account(config: &mut ConfigManager, account_id: &str) -> bool {
    if config.accounts.len() <= 1 {
        return false;
    }
    let before = config.accounts.len();
    config.accounts.retain(|a| a.id != account_id);
    if config.accounts.len() < before {
        if config.settings.active_account_id == account_id {
            config.settings.active_account_id = config.accounts[0].id.clone();
        }
        config.save();
        return true;
    }
    false
}

pub fn save_microsoft_account(config: &mut ConfigManager, account: AccountProfile) -> AccountProfile {
    config.accounts.retain(|a| a.id != account.id);
    config.accounts.push(account.clone());
    config.settings.active_account_id = account.id.clone();
    config.save();
    account
}

/// Automatically refresh Microsoft access token if close to expiration.
pub fn ensure_valid_account(config: &mut ConfigManager, account: &AccountProfile) -> AccountProfile {
    if account.account_type != "microsoft" {
        return account.clone();
    }
    if account.expires_at > now_secs() + 120.0 {
        return account.clone();
    }
    let client_id = config.settings.azure_client_id.trim().to_string();
    if client_id.is_empty() || account.refresh_token.is_empty() {
        return account.clone();
    }

    let resp = http_agent(15).post(MS_TOKEN_URL).send_form(&[
        ("grant_type", "refresh_token"),
        ("client_id", &client_id),
        ("refresh_token", &account.refresh_token),
        ("scope", "XboxLive.signin offline_access"),
    ]);

    if let Ok(r) = resp {
        if r.status() == 200 {
            if let Ok(data) = r.into_json::<Value>() {
                if let Some(access) = data.get("access_token").and_then(|v| v.as_str()) {
                    let refresh = data
                        .get("refresh_token")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&account.refresh_token);
                    if let Ok(refreshed) = exchange_ms_token_for_mc(access, refresh) {
                        return save_microsoft_account(config, refreshed);
                    }
                }
            }
        }
    }
    account.clone()
}

pub fn start_microsoft_device_flow(client_id: &str) -> Result<Value, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err(
            "Ajoute ton Azure App Client ID dans Paramètres → Microsoft OAuth2.".to_string(),
        );
    }
    let resp = http_agent(15)
        .post(MS_DEVICE_CODE_URL)
        .send_form(&[("client_id", cid), ("scope", "XboxLive.signin offline_access")])
        .map_err(|e| format!("Erreur Microsoft OAuth2 : {e}"))?;
    resp.into_json::<Value>()
        .map_err(|e| format!("Réponse OAuth2 invalide : {e}"))
}

pub fn complete_microsoft_device_flow(
    client_id: &str,
    device_code: &str,
    mut interval_secs: u64,
) -> Result<AccountProfile, String> {
    let cid = client_id.trim();
    let deadline = now_secs() + 300.0;
    if interval_secs == 0 {
        interval_secs = 5;
    }

    while now_secs() < deadline {
        let res = http_agent(15).post(MS_TOKEN_URL).send_form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", cid),
            ("device_code", device_code),
        ]);

        let (status, data) = match res {
            Ok(r) => {
                let s = r.status();
                (s, r.into_json::<Value>().unwrap_or_else(|_| json!({})))
            }
            Err(ureq::Error::Status(s, r)) => {
                (s, r.into_json::<Value>().unwrap_or_else(|_| json!({})))
            }
            Err(e) => return Err(format!("Erreur réseau Microsoft OAuth : {e}")),
        };

        if status == 200 {
            if let Some(access) = data.get("access_token").and_then(|v| v.as_str()) {
                let refresh = data
                    .get("refresh_token")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                return exchange_ms_token_for_mc(access, refresh);
            }
        }

        let err = data.get("error").and_then(|v| v.as_str()).unwrap_or("");
        if err == "authorization_pending" {
            thread::sleep(Duration::from_secs(interval_secs));
            continue;
        }
        if err == "slow_down" {
            interval_secs += 2;
            thread::sleep(Duration::from_secs(interval_secs));
            continue;
        }
        let desc = data
            .get("error_description")
            .and_then(|v| v.as_str())
            .unwrap_or(err);
        return Err(format!("Erreur Microsoft OAuth: {desc}"));
    }

    Err("Délai expiré pour la connexion Microsoft.".to_string())
}

/// What the player reads when Minecraft refuses the login. Mojang answers 403 to apps that are
/// not on its allow list (https://aka.ms/AppRegInfo). The reason it gives is kept: it tells which case it is.
pub fn minecraft_login_error(status: u16, reason: &str) -> String {
    let detail = if reason.is_empty() { format!("code {status}") } else { format!("code {status} : {reason}") };
    if status == 403 {
        format!("Mojang refuse la connexion de KZ-Luncher pour le moment. Réessaie plus tard, et si ça continue, envoie ce message sur le Discord K4ZOKU. ({detail})")
    } else {
        format!("Minecraft a refusé la connexion. Réessaie dans quelques minutes. ({detail})")
    }
}

/// Clear message when `/minecraft/profile` rejects the signed-in Microsoft account.
/// Mojang returns 404 when the account does not own Minecraft: Java Edition (or has no profile yet).
pub fn minecraft_profile_error(status: u16, reason: &str) -> String {
    if status == 404 {
        "Ce compte Microsoft ne possède pas Minecraft : Java Edition (ou aucun profil Minecraft n'a encore été créé sur minecraft.net).".to_string()
    } else {
        let detail = if reason.is_empty() { format!("code {status}") } else { format!("code {status} : {reason}") };
        format!("Impossible de récupérer ton profil Minecraft. Réessaie dans quelques minutes. ({detail})")
    }
}

pub fn exchange_ms_token_for_mc(
    ms_access_token: &str,
    refresh_token: &str,
) -> Result<AccountProfile, String> {
    let agent = http_agent(15);

    let xbl: Value = agent
        .post(XBL_AUTH_URL)
        .send_json(json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={ms_access_token}"),
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT",
        }))
        .map_err(|e| format!("Erreur Xbox Live : {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;

    let xbl_token = xbl
        .get("Token")
        .and_then(|v| v.as_str())
        .ok_or("Token Xbox Live manquant")?;
    let uhs = xbl
        .pointer("/DisplayClaims/xui/0/uhs")
        .and_then(|v| v.as_str())
        .ok_or("UHS Xbox Live manquant")?;

    let xsts: Value = agent
        .post(XSTS_AUTH_URL)
        .send_json(json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [xbl_token],
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT",
        }))
        .map_err(|e| format!("Erreur XSTS : {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;

    let xsts_token = xsts
        .get("Token")
        .and_then(|v| v.as_str())
        .ok_or("Token XSTS manquant")?;

    let mc_auth: Value = agent
        .post(MC_LOGIN_URL)
        .send_json(json!({
            "identityToken": format!("XBL3.0 x={uhs};{xsts_token}"),
        }))
        .map_err(|e| match e {
            ureq::Error::Status(status, resp) => {
                let body = resp.into_json::<Value>().unwrap_or(Value::Null);
                minecraft_login_error(status, body.get("errorMessage").and_then(|v| v.as_str()).unwrap_or(""))
            }
            e => format!("Erreur connexion Minecraft Services : {e}"),
        })?
        .into_json()
        .map_err(|e| e.to_string())?;

    let mc_token = mc_auth
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or("Token Minecraft manquant")?;
    let expires_in = mc_auth
        .get("expires_in")
        .and_then(|v| v.as_f64())
        .unwrap_or(86400.0);

    let prof: Value = agent
        .get(MC_PROFILE_URL)
        .set("Authorization", &format!("Bearer {mc_token}"))
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(status, resp) => {
                let body = resp.into_json::<Value>().unwrap_or(Value::Null);
                let reason = body
                    .get("errorMessage")
                    .or_else(|| body.get("error"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                minecraft_profile_error(status, reason)
            }
            e => format!("Impossible de récupérer le profil Minecraft : {e}"),
        })?
        .into_json()
        .map_err(|e| e.to_string())?;

    let uuid = prof
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or("UUID profil Minecraft manquant")?;
    let name = prof
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or("Pseudo profil Minecraft manquant")?;

    Ok(AccountProfile {
        id: format!("ms-{uuid}"),
        username: name.to_string(),
        uuid: uuid.to_string(),
        account_type: "microsoft".to_string(),
        access_token: mc_token.to_string(),
        refresh_token: refresh_token.to_string(),
        expires_at: now_secs() + expires_in,
    })
}
