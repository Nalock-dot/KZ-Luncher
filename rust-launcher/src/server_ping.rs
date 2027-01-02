//! Pure-Rust Minecraft Server List Ping (SLP 1.7+) client for live server status.

use crate::config::SavedServer;
use regex::Regex;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

fn pack_varint(mut value: u32) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let part = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            out.push(part | 0x80);
        } else {
            out.push(part);
            return out;
        }
    }
}

fn read_varint<R: Read>(reader: &mut R) -> Result<u32, String> {
    let mut num_read = 0u32;
    let mut result = 0u32;
    loop {
        let mut b = [0u8; 1];
        reader.read_exact(&mut b).map_err(|e| e.to_string())?;
        let read = b[0];
        result |= ((read & 0x7F) as u32) << (7 * num_read);
        num_read += 1;
        if num_read > 5 {
            return Err("VarInt trop grand".to_string());
        }
        if (read & 0x80) == 0 {
            return Ok(result);
        }
    }
}

fn pack_string(text: &str) -> Vec<u8> {
    let raw = text.as_bytes();
    let mut out = pack_varint(raw.len() as u32);
    out.extend_from_slice(raw);
    out
}

pub fn flatten_motd(desc: &Value) -> String {
    fn collect(v: &Value, buf: &mut String) {
        match v {
            Value::String(s) => buf.push_str(s),
            Value::Object(map) => {
                if let Some(t) = map.get("text").and_then(|x| x.as_str()) {
                    buf.push_str(t);
                }
                if let Some(arr) = map.get("extra").and_then(|x| x.as_array()) {
                    for item in arr {
                        collect(item, buf);
                    }
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    collect(item, buf);
                }
            }
            _ => {}
        }
    }

    static COLOR_RE: OnceLock<Regex> = OnceLock::new();
    let re = COLOR_RE.get_or_init(|| Regex::new(r"(?i)§[0-9a-fk-or]").unwrap());
    let mut raw = String::new();
    collect(desc, &mut raw);
    let stripped = re.replace_all(&raw, "");
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn parse_server_address(address: &str) -> (String, u16) {
    let addr = address.trim();
    if let Some((host, port_str)) = addr.rsplit_once(':') {
        if let Ok(port) = port_str.trim().parse::<u16>() {
            return (host.trim().to_string(), port);
        }
        return (host.trim().to_string(), 25565);
    }
    (addr.to_string(), 25565)
}

/// Where a domain really hosts its server (SRV record), as Minecraft looks it up.
#[cfg(windows)]
fn resolve_srv(host: &str) -> Option<(String, u16)> {
    use windows_sys::Win32::NetworkManagement::Dns::{
        DnsFree, DnsFreeRecordList, DnsQuery_W, DNS_QUERY_STANDARD, DNS_RECORDW, DNS_TYPE_SRV,
    };
    let name: Vec<u16> = format!("_minecraft._tcp.{host}")
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut list: *mut DNS_RECORDW = std::ptr::null_mut();
    // SAFETY: `name` is null-terminated; the records are only read before DnsFree, and the SRV
    // part of the union only when the record says it is one.
    unsafe {
        let status = DnsQuery_W(
            name.as_ptr(),
            DNS_TYPE_SRV,
            DNS_QUERY_STANDARD,
            std::ptr::null_mut(),
            &mut list as *mut *mut DNS_RECORDW as *mut _,
            std::ptr::null_mut(),
        );
        if status != 0 {
            return None;
        }
        let mut found = None;
        let mut rec = list;
        while !rec.is_null() && found.is_none() {
            if (*rec).wType == DNS_TYPE_SRV {
                let srv = (*rec).Data.SRV;
                if !srv.pNameTarget.is_null() {
                    let len = (0..256).take_while(|&i| *srv.pNameTarget.add(i) != 0).count();
                    let target =
                        String::from_utf16_lossy(std::slice::from_raw_parts(srv.pNameTarget, len));
                    let target = target.trim_end_matches('.').to_string();
                    if !target.is_empty() {
                        found = Some((target, srv.wPort));
                    }
                }
            }
            rec = (*rec).pNext;
        }
        DnsFree(list as *const _, DnsFreeRecordList);
        found
    }
}

#[cfg(not(windows))]
fn resolve_srv(_host: &str) -> Option<(String, u16)> {
    None
}

/// Time of one round trip, with the protocol's own ping packet.
fn measure_latency(sock: &mut TcpStream) -> Option<i64> {
    let start = Instant::now();
    sock.write_all(&[0x09, 0x01, 0, 0, 0, 0, 0, 0, 0, 1]).ok()?;
    let mut pong = [0u8; 10];
    sock.read_exact(&mut pong).ok()?;
    (pong[1] == 0x01).then(|| start.elapsed().as_millis() as i64)
}

pub fn ping_server(address: &str, timeout_secs: f64) -> Value {
    let (host, port) = parse_server_address(address);
    let offline = |h: &str, p: u16| {
        json!({
            "address": address,
            "host": h,
            "port": p,
            "online": false,
            "players_online": 0,
            "players_max": 0,
            "latency_ms": -1,
            "version": "",
            "motd": "Hors-ligne",
            "favicon": "",
        })
    };
    if host.is_empty() {
        return offline(&host, port);
    }

    let timeout = Duration::from_secs_f64(timeout_secs.max(0.5));
    // Like Minecraft: an SRV record only counts for a domain on the default port.
    let (real_host, real_port) = if port == 25565 && host.parse::<std::net::IpAddr>().is_err() {
        resolve_srv(&host).unwrap_or_else(|| (host.clone(), port))
    } else {
        (host.clone(), port)
    };
    let Ok(addrs) = (real_host.as_str(), real_port).to_socket_addrs() else {
        return offline(&host, port);
    };

    // IPv4 first: a domain may also have an IPv6 address this connection cannot reach.
    let mut addrs: Vec<_> = addrs.collect();
    addrs.sort_by_key(|a| a.is_ipv6());
    let Some((mut sock, connect_ms)) = addrs.iter().take(2).find_map(|addr| {
        let start = Instant::now();
        let sock = TcpStream::connect_timeout(addr, timeout).ok()?;
        Some((sock, start.elapsed().as_millis() as i64))
    }) else {
        return offline(&host, port);
    };
    let _ = sock.set_nodelay(true);
    let _ = sock.set_read_timeout(Some(timeout));
    let _ = sock.set_write_timeout(Some(timeout));

    let mut handshake = vec![0x00u8];
    handshake.extend_from_slice(&pack_varint(767));
    handshake.extend_from_slice(&pack_string(&real_host));
    handshake.extend_from_slice(&real_port.to_be_bytes());
    handshake.extend_from_slice(&pack_varint(1));

    let mut pkt = pack_varint(handshake.len() as u32);
    pkt.extend_from_slice(&handshake);
    if sock.write_all(&pkt).is_err() || sock.write_all(&[0x01, 0x00]).is_err() {
        return offline(&host, port);
    }

    let Ok(_) = read_varint(&mut sock) else {
        return offline(&host, port);
    };
    let Ok(packet_id) = read_varint(&mut sock) else {
        return offline(&host, port);
    };
    if packet_id != 0x00 {
        return offline(&host, port);
    }
    let Ok(json_len) = read_varint(&mut sock) else {
        return offline(&host, port);
    };
    if json_len > 2 * 1024 * 1024 {
        return offline(&host, port);
    }
    let mut payload = vec![0u8; json_len as usize];
    if sock.read_exact(&mut payload).is_err() {
        return offline(&host, port);
    }
    let latency_ms = measure_latency(&mut sock).unwrap_or(connect_ms).max(1);
    let Ok(data) = serde_json::from_slice::<Value>(&payload) else {
        return offline(&host, port);
    };

    let players = data.get("players");
    let motd_raw = data.get("description").map(flatten_motd).unwrap_or_default();
    let motd = if motd_raw.is_empty() {
        host.clone()
    } else {
        motd_raw
    };

    json!({
        "address": address,
        "host": host,
        "port": port,
        "online": true,
        "players_online": players.and_then(|p| p.get("online")).and_then(|v| v.as_i64()).unwrap_or(0),
        "players_max": players.and_then(|p| p.get("max")).and_then(|v| v.as_i64()).unwrap_or(0),
        "latency_ms": latency_ms,
        "version": data.pointer("/version/name").and_then(|v| v.as_str()).unwrap_or(""),
        "motd": motd,
        "favicon": data
            .get("favicon")
            .and_then(|v| v.as_str())
            .filter(|f| f.starts_with("data:image/"))
            .unwrap_or(""),
    })
}

pub fn ping_servers_batch(servers: &[SavedServer]) -> Vec<Value> {
    if servers.is_empty() {
        return vec![];
    }
    let mut results: Vec<Option<Value>> = vec![None; servers.len()];
    std::thread::scope(|s| {
        let mut handles = Vec::new();
        for (idx, srv) in servers.iter().enumerate() {
            handles.push((
                idx,
                s.spawn(move || {
                    let mut res = ping_server(&srv.address, 2.5);
                    if let Some(obj) = res.as_object_mut() {
                        let name = if srv.name.is_empty() {
                            srv.address.clone()
                        } else {
                            srv.name.clone()
                        };
                        obj.insert("name".into(), Value::from(name));
                        obj.insert("favorite".into(), Value::from(srv.favorite));
                    }
                    res
                }),
            ));
        }
        for (idx, h) in handles {
            if let Ok(val) = h.join() {
                results[idx] = Some(val);
            }
        }
    });
    results.into_iter().flatten().collect()
}
