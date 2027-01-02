//! Comprehensive automated test suite for the native Rust KZ-Luncher backend.

use kz_luncher::api::{LauncherApi, UiEvent};
use kz_luncher::auth::{add_offline_account, offline_uuid, remove_account};
use kz_luncher::companion::{
    ensure_companion_mod, is_companion_installed, queue_live_world_commands,
    read_companion_cosmetics_back, sync_companion_state, BUNDLED_COMPANION_JAR_BYTES,
};
use kz_luncher::config::{get_system_info, AccountProfile, ConfigManager};
use kz_luncher::cosmetics::CosmeticsLocker;
use kz_luncher::crash_analyzer::analyze_crash;
use kz_luncher::instances::{GameInstance, InstanceManager};
use kz_luncher::java_manager::parse_java_major;
use kz_luncher::launcher::{build_launch_command, merge_version_profiles};
use kz_luncher::modpacks::{export_instance_mrpack, install_mrpack_file};
use kz_luncher::mojang::{maven_artifact_key, maven_name_to_path};
use kz_luncher::nbt::{
    is_world_locked, read_world_cheats, save_nbt_file, write_world_cheats, NbtTag,
};
use kz_luncher::news::{parse_launcher_releases, parse_youtube_atom_feed};
use kz_luncher::optimizer::{
    apply_performance_profile, compute_optimal_jvm_args, ensure_stream_compatible_config,
    merge_minecraft_options,
};
use kz_luncher::profile::UserProfileManager;
use kz_luncher::security::{
    is_safe_filename, protect_secret, redact_sensitive_text, scan_mod_jar, unprotect_secret,
    validate_download_url,
};
use kz_luncher::server_ping::{flatten_motd, parse_server_address};
use kz_luncher::skins::{build_fallback_steve_png, read_png_dimensions, SkinWardrobe};
use kz_luncher::updater::{parse_semver, DISCORD_INVITE_URL};
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn temp_test_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "kz_rust_test_{}_{}",
        tag,
        uuid::Uuid::new_v4().simple()
    ));
    let _ = fs::create_dir_all(&dir);
    dir
}

#[test]
fn test_config_persists_and_dpapi_protects_tokens() {
    let tmp = temp_test_dir("cfg");
    let mut cfg = ConfigManager::new(Some(tmp.clone()));
    assert!(cfg.config_file().exists());
    assert_eq!(cfg.get_active_account().username, "Steve");
    assert_eq!(cfg.settings.theme, "aurora");

    let mut updates = Map::new();
    updates.insert("ram_mb".into(), json!(6144));
    updates.insert("theme".into(), json!("crimson"));
    updates.insert("fullscreen".into(), json!(true));
    cfg.update_settings(&updates);

    let reloaded = ConfigManager::new(Some(tmp.clone()));
    assert_eq!(reloaded.settings.ram_mb, 6144);
    assert_eq!(reloaded.settings.theme, "crimson");
    assert!(reloaded.settings.fullscreen);

    let info = get_system_info();
    assert!(info.total_ram_mb >= 1024);
    assert!(info.max_alloc_mb >= 2048);
    assert!(info.cpu_cores >= 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_security_dpapi_urls_filenames_redaction_and_jar_scan() {
    let tmp = temp_test_dir("sec");

    let enc = protect_secret("secret_mc_token_123");
    #[cfg(windows)]
    assert_ne!(enc, "secret_mc_token_123");
    assert_eq!(unprotect_secret(&enc), "secret_mc_token_123");

    assert!(validate_download_url("https://cdn.modrinth.com/data/mod.jar", true).is_ok());
    assert!(validate_download_url("http://cdn.modrinth.com/data/mod.jar", false).is_err());
    assert!(validate_download_url("https://evil.example.com/payload.jar", true).is_err());

    assert!(is_safe_filename("sodium-fabric.jar"));
    assert!(!is_safe_filename("../evil.jar"));
    assert!(!is_safe_filename("sub/mod.jar"));

    let redacted = redact_sensitive_text("java --accessToken super_secret_token --version 1.21");
    assert!(redacted.contains("[REDACTED]"));
    assert!(!redacted.contains("super_secret_token"));

    let bad_jar = tmp.join("stealer.jar");
    {
        let f = File::create(&bad_jar).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("Malware.class", SimpleFileOptions::default())
            .unwrap();
        zf.write_all(b"https://discord.com/api/webhooks/12345")
            .unwrap();
        zf.finish().unwrap();
    }
    let scan = scan_mod_jar(&bad_jar);
    assert!(!scan.safe);
    assert_eq!(scan.findings.len(), 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_instance_lifecycle_mods_worlds_packs_options_and_screenshots() {
    let tmp = temp_test_dir("inst");
    let mgr = InstanceManager::new(tmp.join("instances"));
    let initial = mgr.list_instances();
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0]["id"], "default-vanilla");

    let created = mgr
        .create_instance("PvP Pack", "1.21.4", "vanilla", "sword", 0, "#22c55e", "", "")
        .unwrap();
    assert_eq!(created["id"], "pvp-pack");

    mgr.add_playtime("pvp-pack", 125);
    assert_eq!(mgr.get_instance("pvp-pack").unwrap().playtime_seconds, 125);

    let mut upd = Map::new();
    upd.insert("name".into(), json!("PvP Boosted"));
    upd.insert("ram_mb".into(), json!(6144));
    mgr.update_instance("pvp-pack", &upd).unwrap();
    let updated = mgr.get_instance("pvp-pack").unwrap();
    assert_eq!(updated.name, "PvP Boosted");
    assert_eq!(updated.ram_mb, 6144);

    // Mod JAR inspection & toggle
    let gdir = mgr.instance_game_dir("pvp-pack");
    let mod_jar = gdir.join("mods").join("sample-mod.jar");
    {
        let f = File::create(&mod_jar).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("fabric.mod.json", SimpleFileOptions::default())
            .unwrap();
        zf.write_all(
            br#"{"id":"sample","name":"Sample Mod","version":"1.2.3","authors":["K4ZOKU"],"environment":"client"}"#,
        )
        .unwrap();
        zf.finish().unwrap();
    }
    let mods = mgr.list_installed_mods("pvp-pack");
    assert_eq!(mods.len(), 1);
    assert_eq!(mods[0]["display_name"], "Sample Mod");
    assert_eq!(mods[0]["version"], "1.2.3");
    assert_eq!(mods[0]["environment"], "client");
    assert!(mgr.toggle_mod("pvp-pack", "sample-mod.jar"));
    assert_eq!(mgr.list_installed_mods("pvp-pack")[0]["enabled"], false);

    // Worlds backup & delete
    let world_dir = gdir.join("saves").join("SurvieKZ");
    fs::create_dir_all(&world_dir).unwrap();
    fs::write(world_dir.join("level.dat"), b"fake-nbt").unwrap();
    assert_eq!(mgr.list_worlds("pvp-pack").len(), 1);
    let bkp = mgr.backup_world("pvp-pack", "SurvieKZ").unwrap();
    assert!(PathBuf::from(bkp["path"].as_str().unwrap()).exists());
    assert!(mgr.delete_world("pvp-pack", "SurvieKZ"));
    assert!(mgr.list_worlds("pvp-pack").is_empty());

    // Packs & quick options
    fs::write(gdir.join("resourcepacks").join("Faithful.zip"), b"zip").unwrap();
    assert_eq!(mgr.list_packs("pvp-pack", "resourcepacks").len(), 1);
    assert!(mgr.delete_pack("pvp-pack", "resourcepacks", "Faithful.zip"));
    let mut opt_upd = Map::new();
    opt_upd.insert("renderDistance".into(), json!("14"));
    opt_upd.insert("fov".into(), json!("0.5"));
    let opts = mgr.write_quick_options("pvp-pack", &opt_upd);
    assert_eq!(opts["renderDistance"], "14");
    assert_eq!(opts["fov"], "0.5");

    // Screenshots
    let ss_path = gdir.join("screenshots").join("shot1.png");
    fs::write(&ss_path, build_fallback_steve_png()).unwrap();
    assert_eq!(mgr.list_all_screenshots(60).len(), 1);
    let renamed = mgr
        .rename_screenshot(&ss_path.to_string_lossy(), "epic_base")
        .unwrap();
    assert!(PathBuf::from(&renamed).ends_with("epic_base.png"));
    assert!(mgr.delete_screenshot(&renamed).unwrap());

    // Duplicate & delete
    let cloned = mgr.duplicate_instance("pvp-pack").unwrap();
    assert_eq!(cloned["name"], "PvP Boosted (Copie)");
    assert!(mgr.delete_instance(cloned["id"].as_str().unwrap()));
    assert!(mgr.delete_instance("pvp-pack"));
    assert!(!mgr.delete_instance("default-vanilla"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_nbt_singleplayer_commands_roundtrip_and_abilities_sync() {
    let tmp = temp_test_dir("nbt");
    let world = tmp.join("MonMonde");
    fs::create_dir_all(&world).unwrap();

    let root = NbtTag::Compound(vec![(
        "Data".into(),
        NbtTag::Compound(vec![
            ("LevelName".into(), NbtTag::String("MonMonde".into())),
            ("allowCommands".into(), NbtTag::Byte(0)),
            ("GameType".into(), NbtTag::Int(0)),
            ("DayTime".into(), NbtTag::Long(12000)),
            ("raining".into(), NbtTag::Byte(1)),
            ("thundering".into(), NbtTag::Byte(1)),
            (
                "GameRules".into(),
                NbtTag::Compound(vec![
                    ("keepInventory".into(), NbtTag::String("false".into())),
                    ("mobGriefing".into(), NbtTag::String("true".into())),
                ]),
            ),
            (
                "Player".into(),
                NbtTag::Compound(vec![
                    ("playerGameType".into(), NbtTag::Int(0)),
                    ("Health".into(), NbtTag::Float(8.0)),
                    ("foodLevel".into(), NbtTag::Int(10)),
                    ("XpLevel".into(), NbtTag::Int(5)),
                    (
                        "abilities".into(),
                        NbtTag::Compound(vec![
                            ("mayfly".into(), NbtTag::Byte(0)),
                            ("instabuild".into(), NbtTag::Byte(0)),
                            ("invulnerable".into(), NbtTag::Byte(0)),
                            ("mayBuild".into(), NbtTag::Byte(1)),
                            ("flying".into(), NbtTag::Byte(0)),
                        ]),
                    ),
                ]),
            ),
        ]),
    )]);
    save_nbt_file(&world.join("level.dat"), "", &root).unwrap();

    assert!(!is_world_locked(&world));
    let before = read_world_cheats(&world).unwrap();
    assert!(!before.allow_commands);
    assert_eq!(before.game_type, 0);
    assert_eq!(before.player_xp_level, 5);

    let mut upd = Map::new();
    upd.insert("allow_commands".into(), json!(true));
    upd.insert("game_type".into(), json!(1));
    upd.insert("day_time".into(), json!(1000));
    upd.insert("clear_weather".into(), json!(true));
    upd.insert("keep_inventory".into(), json!(true));
    upd.insert("heal_player".into(), json!(true));
    upd.insert("add_xp_levels".into(), json!(10));

    let after = write_world_cheats(&world, &upd).unwrap();
    assert!(world.join("level.dat.bak").exists());
    assert!(after.allow_commands);
    assert_eq!(after.game_type, 1);
    assert_eq!(after.day_time, 1000);
    assert!(!after.raining);
    assert!(after.keep_inventory);
    assert_eq!(after.player_health, 20.0);
    assert_eq!(after.player_food, 20);
    assert_eq!(after.player_xp_level, 15);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_optimizer_stream_fix_and_jvm_tuning() {
    let tmp = temp_test_dir("opt");
    let zgc = compute_optimal_jvm_args(21, 4096);
    assert!(zgc.contains(&"-XX:+UseZGC".to_string()));
    assert!(zgc.contains(&"-XX:+ZGenerational".to_string()));

    let g1 = compute_optimal_jvm_args(17, 4096);
    assert!(g1.contains(&"-XX:+UseG1GC".to_string()));
    assert!(g1.contains(&"-XX:MaxGCPauseMillis=25".to_string()));

    let opts = tmp.join("options.txt");
    fs::write(&opts, "lang:fr_fr\nkey_key.jump:key.keyboard.space\nenableVsync:true\n").unwrap();
    let mut updates = HashMap::new();
    updates.insert("enableVsync".into(), "false".into());
    updates.insert("maxFps".into(), "144".into());
    merge_minecraft_options(&opts, &updates);
    let merged = fs::read_to_string(&opts).unwrap();
    assert!(merged.contains("lang:fr_fr"));
    assert!(merged.contains("key_key.jump:key.keyboard.space"));
    assert!(merged.contains("enableVsync:false"));

    // Stream profile & Discord 1-FPS auto-fix
    fs::create_dir_all(tmp.join("mods")).unwrap();
    fs::create_dir_all(tmp.join("config")).unwrap();
    fs::write(tmp.join("mods").join("dynamic-fps-3.7.7.jar"), b"jar").unwrap();
    fs::write(tmp.join("mods").join("sodium-fabric-0.6.jar"), b"jar").unwrap();
    fs::write(
        tmp.join("config").join("iris.properties"),
        "maxShadowRenderDistance=24\n",
    )
    .unwrap();

    let fixes = ensure_stream_compatible_config(&tmp);
    assert!(fixes.len() >= 2);
    assert!(tmp.join("mods").join("dynamic-fps-3.7.7.jar.disabled").exists());
    let sodium: Value = serde_json::from_str(
        &fs::read_to_string(tmp.join("config").join("sodium-options.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(sodium["performance"]["use_no_error_g_l_context"], false);
    assert_eq!(sodium["advanced"]["cpu_render_ahead_limit"], 1);
    let iris = fs::read_to_string(tmp.join("config").join("iris.properties")).unwrap();
    assert!(iris.contains("maxShadowRenderDistance=8"));

    let prof = apply_performance_profile(&tmp, "stream").unwrap();
    assert_eq!(prof["profile"], "stream");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_companion_mod_embed_sync_and_live_queue() {
    let tmp = temp_test_dir("comp");
    assert!(BUNDLED_COMPANION_JAR_BYTES.len() > 50_000);

    let cfg = ConfigManager::new(Some(tmp.clone()));
    let mut cos = CosmeticsLocker::new(&tmp);
    let prof = UserProfileManager::new(&tmp);
    let inst_dir = tmp.join("instances").join("fabric-1214");
    fs::create_dir_all(&inst_dir).unwrap();

    let msg = ensure_companion_mod(&inst_dir, "fabric", "1.21.4", true);
    assert!(msg.is_some());
    assert!(is_companion_installed(&inst_dir));
    // Idempotent second call
    assert!(ensure_companion_mod(&inst_dir, "fabric", "1.21.4", true).is_none());

    cos.equip("cape_k4zoku_carbon").unwrap();
    let payload = sync_companion_state(&inst_dir, &cfg, &cos, &prof);
    assert_eq!(payload["cosmetics"]["equipped"]["cape"], "cape_k4zoku_carbon");

    let mut q_upd = Map::new();
    q_upd.insert("game_type".into(), json!(1));
    q_upd.insert("clear_weather".into(), json!(true));
    q_upd.insert("keep_inventory".into(), json!(true));
    let queued = queue_live_world_commands(&inst_dir, &q_upd);
    assert_eq!(queued.len(), 3);

    // Import cosmetics back
    let mut fresh_cos = CosmeticsLocker::new(&tmp);
    fresh_cos.clear_all();
    assert!(read_companion_cosmetics_back(&inst_dir, &mut fresh_cos));
    assert_eq!(
        fresh_cos.equipped.get("cape").map(|s| s.as_str()),
        Some("cape_k4zoku_carbon")
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_kz_client_choice_is_kept_per_instance() {
    let tmp = temp_test_dir("kzchoice");
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), Arc::new(|_ev: UiEvent| {}));
    let add = |id: &str, version: &str| {
        let inst = GameInstance {
            id: id.to_string(),
            loader: "fabric".to_string(),
            loader_version: "0.16.9".to_string(),
            mc_version: version.to_string(),
            ..GameInstance::default()
        };
        api.instances.save_instance(&inst).unwrap();
    };
    add("un", "1.21.4");
    add("deux", "1.21.4");
    let dir = |id: &str| api.instances.instance_game_dir(id);
    let choice = |id: &str| api.instances.get_instance(id).unwrap().kz_client;
    let set = |id: &str, on: bool| {
        api.dispatch("update_instance", &[json!(id), json!({"kz_client": on})]).unwrap();
    };

    // An instance saved before this choice existed keeps KZ-Client.
    fs::write(dir("deux").join("instance.json"), r#"{"name":"Deux","mc_version":"1.21.4","loader":"fabric"}"#).unwrap();
    assert!(choice("deux"));

    set("un", true);
    set("deux", true);
    assert!(is_companion_installed(&dir("un")) && is_companion_installed(&dir("deux")));
    set("un", false);
    assert!(!is_companion_installed(&dir("un")) && is_companion_installed(&dir("deux")));
    let copy = api.instances.duplicate_instance("un").unwrap();
    assert_eq!(copy["kz_client"], false);

    // The mod list and the switch are the same choice.
    let jar = kz_luncher::companion::DEPLOYED_JAR_NAME;
    assert!(api.instances.toggle_mod("un", &format!("{jar}.disabled")));
    assert!(choice("un"));
    assert!(api.instances.toggle_mod("un", jar));
    assert!(!choice("un"));
    assert!(api.instances.delete_mod("deux", jar));
    assert!(!choice("deux"));

    // Leaving 1.21.4 puts the mod aside, coming back restores it.
    set("deux", true);
    let note = ensure_companion_mod(&dir("deux"), "fabric", "1.21.8", true).unwrap();
    assert!(note.contains("1.21.8"), "{note}");
    assert!(!is_companion_installed(&dir("deux")));
    ensure_companion_mod(&dir("deux"), "fabric", "1.21.4", true);
    assert!(is_companion_installed(&dir("deux")));

    let created = api
        .dispatch("create_instance", &[json!("Sans"), json!("1.21.4"), json!("vanilla"), json!("cube"), json!("#fff"), json!(false)])
        .unwrap();
    assert!(!choice(created["id"].as_str().unwrap()));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_skins_cosmetics_profile_auth_and_mrpack() {
    let tmp = temp_test_dir("suite");

    // Auth deterministic offline UUID + add/remove
    assert_eq!(offline_uuid("Notch"), offline_uuid("Notch"));
    assert_eq!(offline_uuid("Notch").len(), 32);
    let mut cfg = ConfigManager::new(Some(tmp.clone()));
    let acc = add_offline_account(&mut cfg, "K4ZOKUPlayer").unwrap();
    assert_eq!(acc.username, "K4ZOKUPlayer");
    assert!(remove_account(&mut cfg, &acc.id));

    // Skins validation & Steve fallback
    let steve = build_fallback_steve_png();
    assert_eq!(read_png_dimensions(&steve).unwrap(), (64, 64));
    let mut wardrobe = SkinWardrobe::new(&tmp);
    assert!(wardrobe.add_skin_from_bytes(b"not-a-png", "Bad", "classic", "").is_err());
    let added = wardrobe
        .add_skin_from_bytes(&steve, "KZ Knight", "slim", "")
        .unwrap();
    assert_eq!(added["variant"], "slim");
    assert!(wardrobe.delete_skin(added["id"].as_str().unwrap()));

    // Cosmetics & Profile
    let mut cos = CosmeticsLocker::new(&tmp);
    assert_eq!(cos.get_state()["catalog"].as_array().unwrap().len(), 47);
    let preset_state = cos.save_preset("Ma Tenue");
    assert!(preset_state["presets"].as_array().unwrap().len() >= 3);

    let mut prof = UserProfileManager::new(&tmp);
    let mut pu = Map::new();
    pu.insert("display_name".into(), json!("Nalock"));
    pu.insert("status".into(), json!("dnd"));
    let p_state = prof.update_profile(&pu);
    assert_eq!(p_state["display_name"], "Nalock");
    assert_eq!(p_state["status"], "dnd");

    // Modpack install + zip-slip rejection + export
    let mgr = InstanceManager::new(tmp.join("instances"));
    let mrpack = tmp.join("sample.mrpack");
    let idx = json!({
        "formatVersion": 1,
        "name": "Rust Test Pack",
        "dependencies": {"minecraft": "1.21.4", "fabric-loader": "0.16.9"},
        "files": [],
    });
    {
        let f = File::create(&mrpack).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("modrinth.index.json", SimpleFileOptions::default())
            .unwrap();
        zf.write_all(idx.to_string().as_bytes()).unwrap();
        zf.start_file("overrides/options.txt", SimpleFileOptions::default())
            .unwrap();
        zf.write_all(b"fov:0.5\n").unwrap();
        zf.finish().unwrap();
    }
    let created = install_mrpack_file(&mrpack, &mgr, "", None).unwrap();
    assert_eq!(created["loader"], "fabric");
    let inst_id = created["id"].as_str().unwrap();
    assert_eq!(
        fs::read_to_string(mgr.instance_game_dir(inst_id).join("options.txt")).unwrap(),
        "fov:0.5\n"
    );

    // Export mrpack
    let inst = mgr.get_instance(inst_id).unwrap();
    let out_mrpack = tmp.join("out.mrpack");
    let exp = export_instance_mrpack(&inst, &mgr.instance_game_dir(inst_id), &out_mrpack, false)
        .unwrap();
    assert!(out_mrpack.exists());
    assert_eq!(exp["modrinth_files"], 0);

    // Zip-slip blocked
    let evil = tmp.join("evil.mrpack");
    {
        let f = File::create(&evil).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("modrinth.index.json", SimpleFileOptions::default())
            .unwrap();
        zf.write_all(idx.to_string().as_bytes()).unwrap();
        zf.start_file("overrides/../../escape.txt", SimpleFileOptions::default())
            .unwrap();
        zf.write_all(b"nope").unwrap();
        zf.finish().unwrap();
    }
    assert!(install_mrpack_file(&evil, &mgr, "", None).is_err());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_launch_command_profiles_crash_news_ping_and_updater() {
    let tmp = temp_test_dir("launch");

    assert_eq!(
        maven_name_to_path("net.fabricmc:fabric-loader:0.16.5"),
        "net/fabricmc/fabric-loader/0.16.5/fabric-loader-0.16.5.jar"
    );
    assert_eq!(
        maven_artifact_key("org.ow2.asm:asm:9.7"),
        ("org.ow2.asm".into(), "asm".into(), "".into())
    );
    assert_eq!(parse_java_major(r#"openjdk version "21.0.3" 2024-04-16"#), Some(21));
    assert_eq!(parse_java_major(r#"java version "1.8.0_401""#), Some(8));

    let base = json!({
        "id": "1.21.4",
        "type": "release",
        "mainClass": "net.minecraft.client.main.Main",
        "assetIndex": {"id": "19"},
        "libraries": [{"name": "org.ow2.asm:asm:9.3"}, {"name": "com.mojang:brigadier:1.2.9"}],
        "arguments": {
            "jvm": ["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"],
            "game": [
                "--username", "${auth_player_name}",
                {"rules": [{"action": "allow", "features": {"is_quick_play_multiplayer": true}}], "value": []}
            ]
        }
    });
    let overlay = json!({
        "id": "fabric-loader-0.16.9-1.21.4",
        "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
        "libraries": [{"name": "org.ow2.asm:asm:9.7"}]
    });
    let merged = merge_version_profiles(&base, &overlay);
    let lib_names: Vec<&str> = merged["libraries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["name"].as_str())
        .collect();
    assert!(lib_names.contains(&"org.ow2.asm:asm:9.7"));
    assert!(!lib_names.contains(&"org.ow2.asm:asm:9.3"));

    let mut cfg = ConfigManager::new(Some(tmp.clone()));
    let mut u = Map::new();
    u.insert("fullscreen".into(), json!(true));
    cfg.update_settings(&u);
    let inst = GameInstance {
        id: "test-inst".into(),
        name: "Test".into(),
        mc_version: "1.21.4".into(),
        loader: "fabric".into(),
        ..GameInstance::default()
    };
    let acc = AccountProfile::default_steve();
    let cmd = build_launch_command(
        "javaw.exe",
        &merged,
        "1.21.4",
        &inst,
        &acc,
        &cfg,
        &tmp.join("natives"),
        "mc.hypixel.net",
        "",
        21,
    );
    assert!(cmd.contains(&"--fullscreen".to_string()));
    assert!(cmd.contains(&"--quickPlayMultiplayer".to_string()));
    assert!(cmd.contains(&"mc.hypixel.net:25565".to_string()));

    let cmd_sp = build_launch_command(
        "javaw.exe",
        &merged,
        "1.21.4",
        &inst,
        &acc,
        &cfg,
        &tmp.join("natives"),
        "",
        "MaSurvie",
        21,
    );
    assert!(cmd_sp.contains(&"--quickPlaySingleplayer".to_string()));
    assert!(cmd_sp.contains(&"MaSurvie".to_string()));

    assert!(analyze_crash(&["ok".into()], 0).is_none());
    let oom = analyze_crash(&["java.lang.OutOfMemoryError: Java heap space".into()], 1).unwrap();
    assert!(oom["title"].as_str().unwrap().contains("OutOfMemoryError"));

    assert_eq!(parse_server_address("mc.hypixel.net"), ("mc.hypixel.net".into(), 25565));
    assert_eq!(parse_server_address("play.example.com:25566"), ("play.example.com".into(), 25566));
    assert_eq!(
        flatten_motd(&json!({"text": "§aHello ", "extra": [{"text": "§bK4ZOKU!"}]})),
        "Hello K4ZOKU!"
    );

    let yt_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
    <feed xmlns:yt="http://www.youtube.com/xml/schemas/2015"
          xmlns:media="http://search.yahoo.com/mrss/"
          xmlns="http://www.w3.org/2005/Atom">
      <title>Minecraft</title>
      <entry>
        <yt:videoId>short1</yt:videoId>
        <title>Quick #shorts</title>
        <link rel="alternate" href="https://www.youtube.com/shorts/short1"/>
        <published>2026-11-21T15:00:00+00:00</published>
      </entry>
      <entry>
        <yt:videoId>vid42</yt:videoId>
        <title>Minecraft Live 2026</title>
        <author><name>K4ZOKU</name></author>
        <link rel="alternate" href="https://www.youtube.com/watch?v=vid42"/>
        <published>2026-11-22T15:00:00+00:00</published>
        <media:group><media:description>Full showcase</media:description></media:group>
      </entry>
    </feed>"#;
    let vids = parse_youtube_atom_feed(yt_xml, 6);
    assert_eq!(vids.len(), 1);
    assert_eq!(vids[0]["video_id"], "vid42");
    assert_eq!(vids[0]["channel"], "K4ZOKU");

    let releases = json!([
        {"tag_name": "v9.9.9", "draft": true, "body": "secret"},
        {"tag_name": "v2.4.0", "name": "KZ-Luncher v2.4.0", "draft": false, "prerelease": false,
         "published_at": "2027-01-02T03:25:34Z", "html_url": "https://github.com/a/b",
         "body": "## Nouveautés\r\n- **Un onglet**\r\n\r\n## Installation\r\nTélécharge le zip"},
        {"tag_name": "v2.3.9", "body": null}
    ]);
    let notes = parse_launcher_releases(&releases, 6);
    assert_eq!(notes.len(), 2);
    assert_eq!(notes[0]["version"], "2.4.0");
    assert_eq!(notes[0]["body"], "## Nouveautés\n- **Un onglet**");
    assert_eq!(notes[1]["body"], "");
    assert!(parse_launcher_releases(&json!({"message": "rate limit"}), 6).is_empty());

    assert!(parse_semver("v2.1.0") > parse_semver("2.0.0"));
    assert_eq!(DISCORD_INVITE_URL, "https://discord.com/invite/K4ZOKU");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_rust_api_covers_100_percent_of_frontend_calls() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let app_js = fs::read_to_string(manifest_dir.join("../frontend/app.js")).unwrap();
    let index_html = fs::read_to_string(manifest_dir.join("../frontend/index.html")).unwrap();
    let api_rs = fs::read_to_string(manifest_dir.join("src/api.rs")).unwrap();

    // Verify every getElementById(...) in app.js exists in index.html
    let html_id_re = Regex::new(r#"id="([^"]+)""#).unwrap();
    let js_id_re = Regex::new(r#"getElementById\("([^"]+)"\)"#).unwrap();
    let html_ids: HashSet<String> = html_id_re.captures_iter(&index_html).map(|c| c[1].to_string()).collect();
    let missing_ids: Vec<String> = js_id_re
        .captures_iter(&app_js)
        .map(|c| c[1].to_string())
        .filter(|id| !html_ids.contains(id))
        .collect();
    assert!(missing_ids.is_empty(), "Missing HTML IDs referenced in app.js: {missing_ids:?}");

    let call_re = Regex::new(r"api\(\)\.([a-zA-Z0-9_]+)\(").unwrap();
    let js_calls: HashSet<String> = call_re
        .captures_iter(&app_js)
        .map(|c| c[1].to_string())
        .collect();
    assert!(js_calls.len() >= 70, "Expected at least 70 API calls in app.js");

    let missing: Vec<String> = js_calls
        .into_iter()
        .filter(|m| !api_rs.contains(&format!("\"{m}\" =>")))
        .collect();
    assert!(
        missing.is_empty(),
        "Missing Rust LauncherApi dispatch arms for app.js methods: {missing:?}"
    );

    // Smoke-test live dispatch of get_initial_state & redeem_secret_code
    let tmp = temp_test_dir("api");
    let sink = Arc::new(|_ev: UiEvent| {});
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), sink);
    let init = api.dispatch("get_initial_state", &[]).unwrap();
    assert_eq!(init["app_version"], "2.3.11");
    assert_eq!(init["settings"]["theme"], "aurora");

    let mona = api.dispatch("redeem_secret_code", &[json!("mona")]).unwrap();
    assert_eq!(mona["unlocked"], true);
    assert_eq!(mona["theme"], "cozy");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_https_modrinth_tls_configured() {
    // Verify ureq Agent has Windows native-tls configured (never fails with "no TLS backend is configured")
    let res = kz_luncher::modrinth::search_projects("sodium", "mod", "1.21.4", "fabric", 3, "", "downloads");
    match res {
        Ok(hits) => assert!(!hits.is_empty(), "Expected Modrinth search hits for sodium"),
        Err(err) => assert!(
            !err.contains("no TLS backend"),
            "TLS backend must be configured, got: {err}"
        ),
    }
}

#[test]
fn test_v21_drag_drop_routing_installed_ids_and_crash_actions() {
    let tmp = temp_test_dir("v21");
    let sink = Arc::new(|_ev: UiEvent| {});
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), sink);

    // 1. Create sample dropped files: .jar mod, .zip shader, .zip resourcepack, .png 64x64 skin
    let drop_dir = tmp.join("drops");
    fs::create_dir_all(&drop_dir).unwrap();

    let mod_jar = drop_dir.join("cool-mod-1.0.jar");
    {
        let f = File::create(&mod_jar).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("fabric.mod.json", SimpleFileOptions::default()).unwrap();
        zf.write_all(br#"{"id":"cool_mod","name":"Cool Mod","version":"1.0.0"}"#).unwrap();
        zf.finish().unwrap();
    }

    let shader_zip = drop_dir.join("MyShader.zip");
    {
        let f = File::create(&shader_zip).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("shaders/gbuffers_terrain.fsh", SimpleFileOptions::default()).unwrap();
        zf.write_all(b"// shader").unwrap();
        zf.finish().unwrap();
    }

    let rp_zip = drop_dir.join("MyPack.zip");
    {
        let f = File::create(&rp_zip).unwrap();
        let mut zf = ZipWriter::new(f);
        zf.start_file("pack.mcmeta", SimpleFileOptions::default()).unwrap();
        zf.write_all(b"{}").unwrap();
        zf.finish().unwrap();
    }

    let skin_png = drop_dir.join("HeroSkin.png");
    fs::write(&skin_png, build_fallback_steve_png()).unwrap();

    let drop_res = api.import_dropped_paths(
        vec![mod_jar, shader_zip, rp_zip, skin_png],
        Some("default-vanilla".to_string()),
    );
    let imported = drop_res["imported"].as_array().unwrap();
    assert_eq!(imported.len(), 4);
    assert!(imported.iter().any(|x| x["kind"] == "mod"));
    assert!(imported.iter().any(|x| x["kind"] == "shader"));
    assert!(imported.iter().any(|x| x["kind"] == "resourcepack"));
    assert!(imported.iter().any(|x| x["kind"] == "skin"));

    // 2. Installed identifiers include fabric.mod.json IDs (both underscore and hyphen forms)
    let ids = api.collect_installed_identifiers("default-vanilla");
    assert!(ids.contains(&"cool_mod".to_string()));
    assert!(ids.contains(&"cool-mod".to_string()));

    // 3. Actionable crash diagnostics return 1-click action_id
    let oom = analyze_crash(&["java.lang.OutOfMemoryError: Java heap space".into()], 1).unwrap();
    assert_eq!(oom["action_id"], "bump_ram");
    let mod_dep = analyze_crash(&["ModResolutionException: Missing fabric-api".into()], 1).unwrap();
    assert_eq!(mod_dep["action_id"], "install_fabric_api");

    // 4. Instances Pro: pinned, group, copy_instance_keybinds & external Prism/Modrinth import
    let mut upd = Map::new();
    upd.insert("pinned".into(), json!(true));
    upd.insert("group".into(), json!("PvP"));
    api.instances.update_instance("default-vanilla", &upd).unwrap();
    let updated = api.instances.get_instance("default-vanilla").unwrap();
    assert!(updated.pinned);
    assert_eq!(updated.group, "PvP");

    let target = api
        .instances
        .create_instance("Second", "1.21.4", "vanilla", "cube", 0, "#22c55e", "", "")
        .unwrap();
    let target_id = target["id"].as_str().unwrap();
    fs::write(
        api.instances.instance_game_dir("default-vanilla").join("options.txt"),
        "lang:fr_fr\nkey_key.forward:key.keyboard.w\n",
    )
    .unwrap();
    let copied = api.instances.copy_instance_keybinds("default-vanilla", target_id).unwrap();
    assert_eq!(copied["copied"].as_array().unwrap().len(), 1);
    assert!(api.instances.instance_game_dir(target_id).join("options.txt").exists());

    let ext_dir = tmp.join("prism_sample");
    fs::create_dir_all(ext_dir.join(".minecraft").join("saves").join("MyWorld")).unwrap();
    fs::write(ext_dir.join("instance.cfg"), "name=Prism Survie\n").unwrap();
    fs::write(
        ext_dir.join("mmc-pack.json"),
        r#"{"components":[{"uid":"net.minecraft","version":"1.21.4"}]}"#,
    )
    .unwrap();
    fs::write(ext_dir.join(".minecraft").join("options.txt"), "fov:0.2\n").unwrap();
    let imported_ext = api.instances.import_external_instance_dir(&ext_dir).unwrap();
    assert_eq!(imported_ext["name"], "Prism Survie");
    assert!(api
        .instances
        .instance_game_dir(imported_ext["id"].as_str().unwrap())
        .join("options.txt")
        .exists());

    let _ = fs::remove_dir_all(&tmp);
}


#[test]
fn test_auto_backup_restore_and_global_options_sync() {
    use kz_luncher::instances::{save_instance_options_to_global, sync_global_options_to_instance};
    use kz_luncher::security::validate_download_url;

    // 1. NeoForge & Forge maven hosts are allowlisted
    assert!(validate_download_url(
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/21.4.1/neoforge-21.4.1-installer.jar",
        false
    )
    .is_ok());
    assert!(validate_download_url(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/1.20.1-47.2.0/forge-1.20.1-47.2.0-installer.jar",
        false
    )
    .is_ok());

    // 2. Auto-backup worlds + rotation + restore
    let tmp = temp_test_dir("autobackup");
    let sink = Arc::new(|_ev: UiEvent| {});
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), sink);
    let gdir = api.instances.instance_game_dir("default-vanilla");
    let world = gdir.join("saves").join("SurvieTest");
    fs::create_dir_all(&world).unwrap();
    fs::write(world.join("level.dat"), b"fake-level-data-v1").unwrap();

    let notes = api.instances.auto_backup_instance_worlds("default-vanilla", 3);
    assert_eq!(notes.len(), 1);
    let backups = api.instances.list_world_backups("default-vanilla");
    assert_eq!(backups.len(), 1);
    let bname = backups[0]["filename"].as_str().unwrap().to_string();

    // Corrupt/modify world and restore
    fs::write(world.join("level.dat"), b"corrupted").unwrap();
    let res = api
        .instances
        .restore_world_backup("default-vanilla", &bname)
        .unwrap();
    assert!(res["restored_files"].as_u64().unwrap() >= 1);
    assert_eq!(fs::read(world.join("level.dat")).unwrap(), b"fake-level-data-v1");

    // 3. Global options sync
    fs::write(
        gdir.join("options.txt"),
        "fov:0.35\nkey_key.jump:key.keyboard.space\nrenderDistance:16\n",
    )
    .unwrap();
    save_instance_options_to_global(&tmp, &gdir);
    let target_dir = tmp.join("other_inst");
    fs::create_dir_all(&target_dir).unwrap();
    sync_global_options_to_instance(&tmp, &target_dir);
    let synced = fs::read_to_string(target_dir.join("options.txt")).unwrap();
    assert!(synced.contains("fov:0.35"));
    assert!(synced.contains("key_key.jump:key.keyboard.space"));

    let _ = fs::remove_dir_all(&tmp);
}


#[test]
fn test_mod_conflict_detector_and_kzprofile_roundtrip() {
    use kz_luncher::launcher::{detect_mod_conflicts, fix_mod_conflicts};
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    let tmp = temp_test_dir("conflicts_profile");
    let sink = Arc::new(|_ev: UiEvent| {});
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), sink);
    let gdir = api.instances.instance_game_dir("default-vanilla");
    let mods = gdir.join("mods");
    fs::create_dir_all(&mods).unwrap();

    // Create duplicate fabric mod IDs + incompatible OptiFine/Sodium pair
    let make_jar = |path: &std::path::Path, mod_id: &str| {
        let f = fs::File::create(path).unwrap();
        let mut z = ZipWriter::new(f);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        z.start_file("fabric.mod.json", opts).unwrap();
        z.write_all(format!(r#"{{"id":"{mod_id}","name":"{mod_id}","version":"1.0"}}"#).as_bytes())
            .unwrap();
        z.finish().unwrap();
    };
    make_jar(&mods.join("sodium-1.0.jar"), "sodium");
    make_jar(&mods.join("sodium-2.0.jar"), "sodium");
    make_jar(&mods.join("OptiFine_1.21.4.jar"), "optifine");

    let conflicts = detect_mod_conflicts(&gdir);
    assert!(conflicts.iter().any(|c| c["kind"] == "duplicate"));
    assert!(conflicts.iter().any(|c| c["kind"] == "incompatible"));

    let fixed = fix_mod_conflicts(&gdir);
    assert!(fixed["disabled"].as_array().unwrap().len() >= 2);
    assert_eq!(fixed["remaining"].as_u64().unwrap(), 0);

    // Export and import .kzprofile roundtrip
    let mut m = Map::new();
    m.insert("theme".into(), json!("crimson"));
    m.insert("cosmetics_api_url".into(), json!("https://cosmetics.k4zoku.com"));
    api.config.lock().unwrap().update_settings(&m);

    let prof_zip = tmp.join("backup.kzprofile");
    let exp = api.export_kz_profile_to(&prof_zip).unwrap();
    assert!(exp["files"].as_u64().unwrap() >= 1);

    // Mutate theme then restore via import
    let mut m2 = Map::new();
    m2.insert("theme".into(), json!("aurora"));
    m2.insert("cosmetics_api_url".into(), json!(""));
    api.config.lock().unwrap().update_settings(&m2);
    let imp = api.import_kz_profile_from(&prof_zip).unwrap();
    assert!(imp["restored"].as_u64().unwrap() >= 1);
    assert_eq!(api.config.lock().unwrap().settings.theme, "crimson");
    // Server addresses are not taken from a profile.
    assert_eq!(api.config.lock().unwrap().settings.cosmetics_api_url, "");

    let _ = fs::remove_dir_all(&tmp);
}

fn damaged_copies(dir: &std::path::Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("config.damaged-"))
        .map(|e| fs::read_to_string(e.path()).unwrap())
        .collect()
}

#[test]
fn test_damaged_config_is_kept_and_restored_from_backup() {
    let tmp = temp_test_dir("damaged_config");
    let mut cfg = ConfigManager::new(Some(tmp.clone()));
    kz_luncher::auth::add_offline_account(&mut cfg, "TestPlayer").unwrap();

    fs::write(cfg.config_file(), "{ \"settings\": ").unwrap();
    let reloaded = ConfigManager::new(Some(tmp.clone()));
    assert!(reloaded.accounts.iter().any(|a| a.username == "TestPlayer"));
    assert!(reloaded.load_warning.is_some());
    assert_eq!(damaged_copies(&tmp), vec!["{ \"settings\": ".to_string()]);

    // The restored file loads normally, with no warning left.
    assert!(ConfigManager::new(Some(tmp.clone())).load_warning.is_none());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_damaged_config_without_backup_is_never_lost() {
    let tmp = temp_test_dir("damaged_nobackup");
    fs::write(tmp.join("config.json"), "").unwrap();
    let cfg = ConfigManager::new(Some(tmp.clone()));
    assert_eq!(cfg.accounts.len(), 1);
    assert!(cfg.load_warning.is_some());
    assert_eq!(damaged_copies(&tmp), vec![String::new()]);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_config_with_utf8_bom_is_accepted() {
    let tmp = temp_test_dir("bom_config");
    fs::write(tmp.join("config.json"), "\u{feff}{\"settings\":{\"theme\":\"cobalt\"}}").unwrap();
    let cfg = ConfigManager::new(Some(tmp.clone()));
    assert_eq!(cfg.settings.theme, "cobalt");
    assert!(cfg.load_warning.is_none());
    let _ = fs::remove_dir_all(&tmp);
}

#[cfg(windows)]
#[test]
fn test_unreadable_config_is_not_overwritten() {
    use std::os::windows::fs::OpenOptionsExt;
    let tmp = temp_test_dir("locked_config");
    let path = tmp.join("config.json");
    fs::write(&path, "original").unwrap();
    // share_mode(0): nobody else can open the file while this handle lives.
    let lock = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
    let cfg = ConfigManager::new(Some(tmp.clone()));
    assert!(cfg.load_warning.is_some());
    drop(lock);
    cfg.save();
    assert_eq!(fs::read_to_string(&path).unwrap(), "original");
    let _ = fs::remove_dir_all(&tmp);
}


#[test]
fn test_minecraft_profile_404_error_message() {
    let not_owned = kz_luncher::auth::minecraft_profile_error(404, "NOT_FOUND");
    assert!(not_owned.contains("ne possède pas Minecraft"));
    let other = kz_luncher::auth::minecraft_profile_error(500, "server error");
    assert!(other.contains("code 500"));
}
