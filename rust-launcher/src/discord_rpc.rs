//! Pure-Rust Discord Rich Presence client over Windows Named Pipes (\\.\pipe\discord-ipc-0..9).

use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

struct InnerRpc {
    client_id: String,
    pipe: Option<File>,
    connected: bool,
}

#[derive(Clone)]
pub struct DiscordRPC {
    inner: Arc<Mutex<InnerRpc>>,
}

impl DiscordRPC {
    pub fn new(client_id: &str) -> Self {
        Self {
            inner: Arc::new(Mutex::new(InnerRpc {
                client_id: client_id.trim().to_string(),
                pipe: None,
                connected: false,
            })),
        }
    }

    pub fn set_client_id(&self, client_id: &str) {
        if let Ok(mut g) = self.inner.lock() {
            let clean = client_id.trim().to_string();
            if clean != g.client_id {
                g.pipe = None;
                g.connected = false;
                g.client_id = clean;
            }
        }
    }

    fn send_frame(pipe: &mut File, opcode: u32, payload: &Value) -> std::io::Result<()> {
        let data = serde_json::to_vec(payload).unwrap_or_default();
        let mut header = [0u8; 8];
        header[0..4].copy_from_slice(&opcode.to_le_bytes());
        header[4..8].copy_from_slice(&(data.len() as u32).to_le_bytes());
        pipe.write_all(&header)?;
        pipe.write_all(&data)?;
        pipe.flush()
    }

    fn read_frame(pipe: &mut File) -> Option<(u32, Value)> {
        let mut header = [0u8; 8];
        pipe.read_exact(&mut header).ok()?;
        let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        if len > 1_048_576 {
            return None;
        }
        let mut body = vec![0u8; len];
        pipe.read_exact(&mut body).ok()?;
        let val = serde_json::from_slice::<Value>(&body).unwrap_or_else(|_| json!({}));
        Some((opcode, val))
    }

    fn ensure_connected(g: &mut InnerRpc) -> bool {
        if g.client_id.is_empty() || !cfg!(windows) {
            return false;
        }
        if g.connected && g.pipe.is_some() {
            return true;
        }
        for i in 0..10 {
            let pipe_path = format!(r"\\.\pipe\discord-ipc-{i}");
            if let Ok(mut f) = OpenOptions::new().read(true).write(true).open(&pipe_path) {
                let handshake = json!({"v": 1, "client_id": g.client_id});
                if Self::send_frame(&mut f, 0, &handshake).is_ok() {
                    let _ = Self::read_frame(&mut f);
                    g.pipe = Some(f);
                    g.connected = true;
                    return true;
                }
            }
        }
        false
    }

    pub fn update_presence(&self, details: &str, state: &str, start_timestamp: Option<u64>) -> bool {
        let Ok(mut g) = self.inner.lock() else {
            return false;
        };
        if !Self::ensure_connected(&mut g) {
            return false;
        }
        let mut activity = json!({
            "details": details.chars().take(128).collect::<String>(),
            "assets": {
                "large_image": "kz_logo",
                "large_text": "KZ-Luncher",
            },
            "buttons": [
                {"label": "Rejoindre K4ZOKU", "url": "https://discord.com/invite/K4ZOKU"}
            ],
        });
        if !state.is_empty() {
            activity["state"] = Value::from(state.chars().take(128).collect::<String>());
        }
        if let Some(ts) = start_timestamp {
            activity["timestamps"] = json!({"start": ts});
        }
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "args": {"pid": std::process::id(), "activity": activity},
            "nonce": uuid::Uuid::new_v4().to_string(),
        });
        if let Some(pipe) = g.pipe.as_mut() {
            if Self::send_frame(pipe, 1, &payload).is_ok() {
                return true;
            }
        }
        g.pipe = None;
        g.connected = false;
        false
    }

    pub fn update_presence_async(&self, details: String, state: String, with_timer: bool) {
        let rpc = self.clone();
        let ts = if with_timer {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| d.as_secs())
        } else {
            None
        };
        std::thread::spawn(move || {
            rpc.update_presence(&details, &state, ts);
        });
    }

    pub fn clear_presence(&self) {
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if !g.connected {
            return;
        }
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "args": {"pid": std::process::id(), "activity": Value::Null},
            "nonce": uuid::Uuid::new_v4().to_string(),
        });
        if let Some(pipe) = g.pipe.as_mut() {
            if Self::send_frame(pipe, 1, &payload).is_err() {
                g.pipe = None;
                g.connected = false;
            }
        }
    }

    pub fn close(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.pipe = None;
            g.connected = false;
        }
    }
}
