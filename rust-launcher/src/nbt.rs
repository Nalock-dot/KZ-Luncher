//! Pure-Rust Minecraft NBT (Named Binary Tag) reader/writer for singleplayer level.dat.

use crate::security::copy_limited;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

pub const TAG_END: u8 = 0;
pub const TAG_BYTE: u8 = 1;
pub const TAG_SHORT: u8 = 2;
pub const TAG_INT: u8 = 3;
pub const TAG_LONG: u8 = 4;
pub const TAG_FLOAT: u8 = 5;
pub const TAG_DOUBLE: u8 = 6;
pub const TAG_BYTE_ARRAY: u8 = 7;
pub const TAG_STRING: u8 = 8;
pub const TAG_LIST: u8 = 9;
pub const TAG_COMPOUND: u8 = 10;
pub const TAG_INT_ARRAY: u8 = 11;
pub const TAG_LONG_ARRAY: u8 = 12;

#[derive(Debug, Clone)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(u8, Vec<NbtTag>),
    Compound(Vec<(String, NbtTag)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl NbtTag {
    pub fn tag_type(&self) -> u8 {
        match self {
            NbtTag::Byte(_) => TAG_BYTE,
            NbtTag::Short(_) => TAG_SHORT,
            NbtTag::Int(_) => TAG_INT,
            NbtTag::Long(_) => TAG_LONG,
            NbtTag::Float(_) => TAG_FLOAT,
            NbtTag::Double(_) => TAG_DOUBLE,
            NbtTag::ByteArray(_) => TAG_BYTE_ARRAY,
            NbtTag::String(_) => TAG_STRING,
            NbtTag::List(_, _) => TAG_LIST,
            NbtTag::Compound(_) => TAG_COMPOUND,
            NbtTag::IntArray(_) => TAG_INT_ARRAY,
            NbtTag::LongArray(_) => TAG_LONG_ARRAY,
        }
    }

    pub fn as_compound(&self) -> Option<&[(String, NbtTag)]> {
        if let NbtTag::Compound(entries) = self {
            Some(entries)
        } else {
            None
        }
    }

    pub fn as_compound_mut(&mut self) -> Option<&mut Vec<(String, NbtTag)>> {
        if let NbtTag::Compound(entries) = self {
            Some(entries)
        } else {
            None
        }
    }
}

pub fn compound_get<'a>(entries: &'a [(String, NbtTag)], key: &str) -> Option<&'a NbtTag> {
    entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

pub fn compound_get_mut<'a>(
    entries: &'a mut [(String, NbtTag)],
    key: &str,
) -> Option<&'a mut NbtTag> {
    entries.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
}

pub fn compound_set(entries: &mut Vec<(String, NbtTag)>, key: &str, value: NbtTag) {
    if let Some((_, existing)) = entries.iter_mut().find(|(k, _)| k == key) {
        *existing = value;
    } else {
        entries.push((key.to_string(), value));
    }
}

fn read_u8(cur: &mut Cursor<&[u8]>) -> Result<u8, String> {
    let mut b = [0u8; 1];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(b[0])
}
fn read_i8(cur: &mut Cursor<&[u8]>) -> Result<i8, String> { Ok(read_u8(cur)? as i8) }
fn read_u16(cur: &mut Cursor<&[u8]>) -> Result<u16, String> {
    let mut b = [0u8; 2];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(u16::from_be_bytes(b))
}
fn read_i16(cur: &mut Cursor<&[u8]>) -> Result<i16, String> {
    let mut b = [0u8; 2];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(i16::from_be_bytes(b))
}
fn read_i32(cur: &mut Cursor<&[u8]>) -> Result<i32, String> {
    let mut b = [0u8; 4];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(i32::from_be_bytes(b))
}
fn read_i64(cur: &mut Cursor<&[u8]>) -> Result<i64, String> {
    let mut b = [0u8; 8];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(i64::from_be_bytes(b))
}
fn read_f32(cur: &mut Cursor<&[u8]>) -> Result<f32, String> {
    let mut b = [0u8; 4];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(f32::from_be_bytes(b))
}
fn read_f64(cur: &mut Cursor<&[u8]>) -> Result<f64, String> {
    let mut b = [0u8; 8];
    cur.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(f64::from_be_bytes(b))
}
fn read_str(cur: &mut Cursor<&[u8]>) -> Result<String, String> {
    let len = read_u16(cur)? as usize;
    let mut buf = vec![0u8; len];
    cur.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn read_payload(cur: &mut Cursor<&[u8]>, tag_type: u8) -> Result<NbtTag, String> {
    match tag_type {
        TAG_BYTE => Ok(NbtTag::Byte(read_i8(cur)?)),
        TAG_SHORT => Ok(NbtTag::Short(read_i16(cur)?)),
        TAG_INT => Ok(NbtTag::Int(read_i32(cur)?)),
        TAG_LONG => Ok(NbtTag::Long(read_i64(cur)?)),
        TAG_FLOAT => Ok(NbtTag::Float(read_f32(cur)?)),
        TAG_DOUBLE => Ok(NbtTag::Double(read_f64(cur)?)),
        TAG_BYTE_ARRAY => {
            let n = read_i32(cur)?.max(0) as usize;
            let mut buf = vec![0u8; n];
            cur.read_exact(&mut buf).map_err(|e| e.to_string())?;
            Ok(NbtTag::ByteArray(buf))
        }
        TAG_STRING => Ok(NbtTag::String(read_str(cur)?)),
        TAG_LIST => {
            let elem_type = read_u8(cur)?;
            let n = read_i32(cur)?.max(0) as usize;
            let mut items = Vec::with_capacity(n.min(4096));
            for _ in 0..n {
                items.push(read_payload(cur, elem_type)?);
            }
            Ok(NbtTag::List(elem_type, items))
        }
        TAG_COMPOUND => {
            let mut out = Vec::new();
            while (cur.position() as usize) < cur.get_ref().len() {
                let t = read_u8(cur)?;
                if t == TAG_END {
                    break;
                }
                let name = read_str(cur)?;
                let payload = read_payload(cur, t)?;
                out.push((name, payload));
            }
            Ok(NbtTag::Compound(out))
        }
        TAG_INT_ARRAY => {
            let n = read_i32(cur)?.max(0) as usize;
            let mut out = Vec::with_capacity(n.min(4096));
            for _ in 0..n {
                out.push(read_i32(cur)?);
            }
            Ok(NbtTag::IntArray(out))
        }
        TAG_LONG_ARRAY => {
            let n = read_i32(cur)?.max(0) as usize;
            let mut out = Vec::with_capacity(n.min(4096));
            for _ in 0..n {
                out.push(read_i64(cur)?);
            }
            Ok(NbtTag::LongArray(out))
        }
        other => Err(format!("Tag NBT inconnu : {other}")),
    }
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    let raw = s.as_bytes();
    out.extend_from_slice(&(raw.len() as u16).to_be_bytes());
    out.extend_from_slice(raw);
}

fn write_payload(out: &mut Vec<u8>, tag: &NbtTag) {
    match tag {
        NbtTag::Byte(v) => out.push(*v as u8),
        NbtTag::Short(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Long(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Float(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Double(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::ByteArray(v) => {
            out.extend_from_slice(&(v.len() as i32).to_be_bytes());
            out.extend_from_slice(v);
        }
        NbtTag::String(s) => write_str(out, s),
        NbtTag::List(elem_type, items) => {
            out.push(*elem_type);
            out.extend_from_slice(&(items.len() as i32).to_be_bytes());
            for item in items {
                write_payload(out, item);
            }
        }
        NbtTag::Compound(entries) => {
            for (k, child) in entries {
                out.push(child.tag_type());
                write_str(out, k);
                write_payload(out, child);
            }
            out.push(TAG_END);
        }
        NbtTag::IntArray(vals) => {
            out.extend_from_slice(&(vals.len() as i32).to_be_bytes());
            for v in vals {
                out.extend_from_slice(&v.to_be_bytes());
            }
        }
        NbtTag::LongArray(vals) => {
            out.extend_from_slice(&(vals.len() as i32).to_be_bytes());
            for v in vals {
                out.extend_from_slice(&v.to_be_bytes());
            }
        }
    }
}

pub fn load_nbt_file(path: &Path) -> Result<(String, NbtTag), String> {
    let raw = fs::read(path).map_err(|e| format!("Lecture level.dat impossible : {e}"))?;
    let data = if raw.len() >= 2 && raw[0] == 0x1f && raw[1] == 0x8b {
        let mut out = Vec::new();
        copy_limited(GzDecoder::new(&raw[..]), &mut out, 64 * 1024 * 1024)
            .map_err(|e| format!("Décompression GZip NBT impossible : {e}"))?;
        out
    } else {
        raw
    };

    let mut cur = Cursor::new(data.as_slice());
    let root_type = read_u8(&mut cur)?;
    if root_type != TAG_COMPOUND {
        return Err("Fichier level.dat invalide (racine non Compound).".to_string());
    }
    let root_name = read_str(&mut cur)?;
    let root_tag = read_payload(&mut cur, TAG_COMPOUND)?;
    Ok((root_name, root_tag))
}

pub fn save_nbt_file(path: &Path, root_name: &str, root_tag: &NbtTag) -> Result<(), String> {
    let mut raw = Vec::new();
    raw.push(TAG_COMPOUND);
    write_str(&mut raw, root_name);
    write_payload(&mut raw, root_tag);

    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&raw).map_err(|e| e.to_string())?;
    let compressed = enc.finish().map_err(|e| e.to_string())?;
    fs::write(path, compressed).map_err(|e| format!("Écriture level.dat impossible : {e}"))
}

/// Return true if Minecraft currently holds an OS lock on session.lock.
pub fn is_world_locked(world_dir: &Path) -> bool {
    let lock_file = world_dir.join("session.lock");
    if !lock_file.exists() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            LockFileEx, UnlockFileEx, LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY,
        };
        use windows_sys::Win32::System::IO::OVERLAPPED;

        let Ok(file) = fs::OpenOptions::new().read(true).write(true).open(&lock_file) else {
            return true;
        };
        let handle = file.as_raw_handle();
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        let locked_ok = unsafe {
            LockFileEx(
                handle as _,
                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                0,
                1,
                0,
                &mut overlapped,
            )
        };
        if locked_ok == 0 {
            return true;
        }
        unsafe {
            UnlockFileEx(handle as _, 0, 1, 0, &mut overlapped);
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldCheatsState {
    pub world_name: String,
    pub world_locked: bool,
    pub allow_commands: bool,
    pub game_type: i32,
    pub day_time: i64,
    pub raining: bool,
    pub thundering: bool,
    pub keep_inventory: bool,
    pub mob_griefing: bool,
    pub daylight_cycle: bool,
    pub weather_cycle: bool,
    pub fire_tick: bool,
    pub has_player: bool,
    pub player_health: f64,
    pub player_food: i32,
    pub player_xp_level: i32,
}

fn nbt_bool(tag: Option<&NbtTag>, default: bool) -> bool {
    match tag {
        Some(NbtTag::Byte(v)) => *v != 0,
        Some(NbtTag::Int(v)) => *v != 0,
        Some(NbtTag::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => default,
    }
}

fn nbt_i32(tag: Option<&NbtTag>, default: i32) -> i32 {
    match tag {
        Some(NbtTag::Int(v)) => *v,
        Some(NbtTag::Byte(v)) => *v as i32,
        Some(NbtTag::Short(v)) => *v as i32,
        Some(NbtTag::Long(v)) => *v as i32,
        _ => default,
    }
}

fn nbt_i64(tag: Option<&NbtTag>, default: i64) -> i64 {
    match tag {
        Some(NbtTag::Long(v)) => *v,
        Some(NbtTag::Int(v)) => *v as i64,
        _ => default,
    }
}

fn nbt_f64(tag: Option<&NbtTag>, default: f64) -> f64 {
    match tag {
        Some(NbtTag::Float(v)) => (*v as f64 * 10.0).round() / 10.0,
        Some(NbtTag::Double(v)) => (*v * 10.0).round() / 10.0,
        _ => default,
    }
}

pub fn read_world_cheats(world_dir: &Path) -> Result<WorldCheatsState, String> {
    let level_dat = world_dir.join("level.dat");
    if !level_dat.exists() {
        return Err("level.dat introuvable dans ce monde.".to_string());
    }
    let (_, root) = load_nbt_file(&level_dat)?;
    let root_entries = root.as_compound().unwrap_or(&[]);
    let data = compound_get(root_entries, "Data")
        .and_then(|t| t.as_compound())
        .unwrap_or(root_entries);
    let rules = compound_get(data, "GameRules")
        .and_then(|t| t.as_compound())
        .unwrap_or(&[]);
    let player = compound_get(data, "Player").and_then(|t| t.as_compound());

    let world_name = match compound_get(data, "LevelName") {
        Some(NbtTag::String(s)) => s.clone(),
        _ => world_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("World")
            .to_string(),
    };

    let (has_player, player_health, player_food, player_xp_level) = if let Some(p) = player {
        (
            !p.is_empty(),
            nbt_f64(compound_get(p, "Health"), 20.0),
            nbt_i32(compound_get(p, "foodLevel"), 20),
            nbt_i32(compound_get(p, "XpLevel"), 0),
        )
    } else {
        (false, 20.0, 20, 0)
    };

    Ok(WorldCheatsState {
        world_name,
        world_locked: is_world_locked(world_dir),
        allow_commands: nbt_bool(compound_get(data, "allowCommands"), false),
        game_type: nbt_i32(compound_get(data, "GameType"), 0),
        day_time: nbt_i64(compound_get(data, "DayTime"), 1000),
        raining: nbt_bool(compound_get(data, "raining"), false),
        thundering: nbt_bool(compound_get(data, "thundering"), false),
        keep_inventory: nbt_bool(compound_get(rules, "keepInventory"), false),
        mob_griefing: nbt_bool(compound_get(rules, "mobGriefing"), true),
        daylight_cycle: nbt_bool(compound_get(rules, "doDaylightCycle"), true),
        weather_cycle: nbt_bool(compound_get(rules, "doWeatherCycle"), true),
        fire_tick: nbt_bool(compound_get(rules, "doFireTick"), true),
        has_player,
        player_health,
        player_food,
        player_xp_level,
    })
}

pub fn write_world_cheats(
    world_dir: &Path,
    updates: &Map<String, Value>,
) -> Result<WorldCheatsState, String> {
    let level_dat = world_dir.join("level.dat");
    if !level_dat.exists() {
        return Err("level.dat introuvable dans ce monde.".to_string());
    }
    if is_world_locked(world_dir) {
        return Err(
            "Ce monde est actuellement ouvert dans Minecraft ! Quitte d'abord le monde (retour au menu Solo) avant d'appliquer les commandes."
                .to_string(),
        );
    }

    let backup_path = world_dir.join("level.dat.bak");
    if !backup_path.exists() {
        let _ = fs::copy(&level_dat, &backup_path);
    }

    let (root_name, mut root) = load_nbt_file(&level_dat)?;
    let has_data_child = root
        .as_compound()
        .and_then(|e| compound_get(e, "Data"))
        .and_then(|t| t.as_compound())
        .is_some();

    let data: &mut Vec<(String, NbtTag)> = if has_data_child {
        compound_get_mut(root.as_compound_mut().unwrap(), "Data")
            .unwrap()
            .as_compound_mut()
            .unwrap()
    } else {
        root.as_compound_mut().unwrap()
    };

    if let Some(v) = updates.get("allow_commands") {
        let b = v.as_bool().unwrap_or(false);
        compound_set(data, "allowCommands", NbtTag::Byte(if b { 1 } else { 0 }));
    }

    if let Some(v) = updates.get("game_type").and_then(|x| x.as_i64()) {
        let gt = (v as i32).clamp(0, 3);
        compound_set(data, "GameType", NbtTag::Int(gt));
        if let Some(player) = compound_get_mut(data, "Player").and_then(|t| t.as_compound_mut()) {
            compound_set(player, "playerGameType", NbtTag::Int(gt));
            if let Some(ab) = compound_get_mut(player, "abilities").and_then(|t| t.as_compound_mut())
            {
                compound_set(ab, "mayfly", NbtTag::Byte(if gt == 1 || gt == 3 { 1 } else { 0 }));
                compound_set(ab, "instabuild", NbtTag::Byte(if gt == 1 { 1 } else { 0 }));
                compound_set(
                    ab,
                    "invulnerable",
                    NbtTag::Byte(if gt == 1 || gt == 3 { 1 } else { 0 }),
                );
                compound_set(ab, "mayBuild", NbtTag::Byte(if gt == 2 || gt == 3 { 0 } else { 1 }));
                if gt == 3 {
                    compound_set(ab, "flying", NbtTag::Byte(1));
                } else if gt == 0 || gt == 2 {
                    compound_set(ab, "flying", NbtTag::Byte(0));
                }
            }
        }
    }

    if let Some(v) = updates.get("day_time").and_then(|x| x.as_i64()) {
        compound_set(data, "DayTime", NbtTag::Long(v.max(0)));
    }

    if updates.get("clear_weather").and_then(|v| v.as_bool()).unwrap_or(false) {
        compound_set(data, "raining", NbtTag::Byte(0));
        compound_set(data, "thundering", NbtTag::Byte(0));
        compound_set(data, "rainTime", NbtTag::Int(120000));
        compound_set(data, "thunderTime", NbtTag::Int(120000));
        if compound_get(data, "clearWeatherTime").is_some() {
            compound_set(data, "clearWeatherTime", NbtTag::Int(120000));
        }
    }

    // GameRules
    if compound_get(data, "GameRules")
        .and_then(|t| t.as_compound())
        .is_none()
    {
        compound_set(data, "GameRules", NbtTag::Compound(Vec::new()));
    }
    if let Some(rules) = compound_get_mut(data, "GameRules").and_then(|t| t.as_compound_mut()) {
        let rule_map = [
            ("keep_inventory", "keepInventory"),
            ("mob_griefing", "mobGriefing"),
            ("daylight_cycle", "doDaylightCycle"),
            ("weather_cycle", "doWeatherCycle"),
            ("fire_tick", "doFireTick"),
        ];
        for (key, nbt_key) in rule_map {
            if let Some(v) = updates.get(key) {
                let s = if v.as_bool().unwrap_or(false) {
                    "true"
                } else {
                    "false"
                };
                compound_set(rules, nbt_key, NbtTag::String(s.to_string()));
            }
        }
    }

    // Singleplayer Player stats
    if let Some(player) = compound_get_mut(data, "Player").and_then(|t| t.as_compound_mut()) {
        if updates.get("heal_player").and_then(|v| v.as_bool()).unwrap_or(false) {
            compound_set(player, "Health", NbtTag::Float(20.0));
            compound_set(player, "foodLevel", NbtTag::Int(20));
            compound_set(player, "foodSaturationLevel", NbtTag::Float(5.0));
        }
        if let Some(delta) = updates.get("add_xp_levels").and_then(|v| v.as_i64()) {
            let cur = nbt_i32(compound_get(player, "XpLevel"), 0);
            compound_set(player, "XpLevel", NbtTag::Int((cur + delta as i32).max(0)));
        }
    }

    save_nbt_file(&level_dat, &root_name, &root)?;
    read_world_cheats(world_dir)
}
