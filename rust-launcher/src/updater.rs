//! GitHub Releases auto-update checker for KZ-Luncher.

use crate::http_util::http_agent;
use serde_json::{json, Value};

pub const APP_VERSION: &str = "2.0.0";
pub const DISCORD_INVITE_URL: &str = "https://discord.com/invite/K4ZOKU";

pub fn parse_semver(version_str: &str) -> Vec<u32> {
    let clean = version_str
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('-')
        .next()
        .unwrap_or("");
    let parts: Vec<u32> = clean
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect();
    if parts.is_empty() {
        vec![0]
    } else {
        parts
    }
}

pub fn check_github_update(repo_slug: &str, current_version: &str) -> Value {
    let slug = repo_slug.trim().trim_matches('/');
    let base = || {
        json!({
            "current_version": current_version,
            "latest_version": current_version,
            "update_available": false,
            "release_url": "",
            "notes": "",
        })
    };
    if slug.is_empty() || !slug.contains('/') {
        return base();
    }

    let url = format!("https://api.github.com/repos/{slug}/releases/latest");
    let Ok(resp) = http_agent(8).get(&url).call() else {
        return base();
    };
    if resp.status() != 200 {
        return base();
    }
    let Ok(data) = resp.into_json::<Value>() else {
        return base();
    };
    let latest_tag = data
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if latest_tag.is_empty() {
        return base();
    }

    let is_newer = parse_semver(latest_tag) > parse_semver(current_version);
    let notes: String = data
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(400)
        .collect();
    json!({
        "current_version": current_version,
        "latest_version": latest_tag.trim_start_matches(['v', 'V']),
        "update_available": is_newer,
        "release_url": data.get("html_url").and_then(|v| v.as_str()).unwrap_or(""),
        "notes": notes,
    })
}
