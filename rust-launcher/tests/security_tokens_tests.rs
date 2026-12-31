//! The interface must never receive account tokens.

use kz_luncher::api::{LauncherApi, UiEvent};
use kz_luncher::config::AccountProfile;
use serde_json::json;
use std::sync::Arc;

fn around(text: &str, needle: &str) -> String {
    let at = text.find(needle).unwrap_or(0);
    text[at..].chars().take(80).collect()
}

#[test]
fn account_tokens_never_reach_the_interface() {
    let dir = std::env::temp_dir().join(format!("kz_security_tokens_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let api = LauncherApi::new(Some(dir.clone()), String::new(), Arc::new(|_: UiEvent| {}));
    api.config.lock().unwrap().accounts.push(AccountProfile {
        id: "ms-test".into(),
        username: "TestPlayer".into(),
        uuid: "0123456789abcdef0123456789abcdef".into(),
        account_type: "microsoft".into(),
        access_token: "SECRET-ACCESS".into(),
        refresh_token: "SECRET-REFRESH".into(),
        expires_at: 0.0,
    });

    for (method, args) in [
        ("select_account", vec![json!("ms-test")]),
        ("get_initial_state", vec![]),
        ("add_offline_account", vec![json!("Offline")]),
        ("remove_account", vec![json!("offline-player")]),
    ] {
        let reply = api.dispatch(method, &args).unwrap().to_string();
        assert!(!reply.contains("SECRET-"), "{method} leaks a token");
        for field in ["access_token", "refresh_token"] {
            assert!(!reply.contains(field), "{method} still sends {field}: {}", around(&reply, field));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
