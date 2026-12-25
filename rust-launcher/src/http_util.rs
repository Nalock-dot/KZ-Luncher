//! Shared HTTP client helpers for KZ-Luncher (pure-Rust ureq + Windows native TLS Schannel).

use std::io::Read;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

pub const USER_AGENT: &str = "KZ-Luncher/2.0 (Rust; +https://github.com/Nalock-dot/KZ-Luncher)";

fn shared_tls_connector() -> Arc<native_tls::TlsConnector> {
    static CONNECTOR: OnceLock<Arc<native_tls::TlsConnector>> = OnceLock::new();
    CONNECTOR
        .get_or_init(|| {
            Arc::new(
                native_tls::TlsConnector::new()
                    .expect("Impossible d'initialiser Windows native-tls (Schannel)"),
            )
        })
        .clone()
}

pub fn http_agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .tls_connector(shared_tls_connector())
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent(USER_AGENT)
        .build()
}

pub fn get_json(url: &str, timeout_secs: u64) -> Result<serde_json::Value, String> {
    let agent = http_agent(timeout_secs);
    let resp = agent
        .get(url)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Erreur HTTP GET {url}: {e}"))?;
    resp.into_json::<serde_json::Value>()
        .map_err(|e| format!("JSON invalide ({url}): {e}"))
}

pub fn get_text(url: &str, timeout_secs: u64) -> Result<String, String> {
    let agent = http_agent(timeout_secs);
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("Erreur HTTP GET {url}: {e}"))?;
    resp.into_string()
        .map_err(|e| format!("Lecture texte impossible ({url}): {e}"))
}

pub fn get_bytes(url: &str, timeout_secs: u64) -> Result<Vec<u8>, String> {
    let agent = http_agent(timeout_secs);
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("Erreur HTTP GET {url}: {e}"))?;
    let mut buf = Vec::new();
    resp.into_reader()
        .take(256 * 1024 * 1024)
        .read_to_end(&mut buf)
        .map_err(|e| format!("Lecture binaire impossible ({url}): {e}"))?;
    Ok(buf)
}
