//! Regression tests: hostile modpacks, links, updates and profiles.

use kz_luncher::api::{LauncherApi, UiEvent};
use kz_luncher::instances::InstanceManager;
use kz_luncher::modpacks::install_mrpack_file;
use kz_luncher::security::{copy_limited, is_safe_filename, safe_relative_path, scan_mod_jar};
use kz_luncher::shell::web_url;
use kz_luncher::skins::{build_fallback_steve_png, SkinWardrobe};
use kz_luncher::updater::{
    expected_sha256, is_release_asset_url, is_valid_repo_slug, spawn_replace_script,
};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kz_security_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zf = ZipWriter::new(File::create(path).unwrap());
    for (name, data) in entries {
        zf.start_file(*name, SimpleFileOptions::default()).unwrap();
        zf.write_all(data).unwrap();
    }
    zf.finish().unwrap();
}

#[test]
fn paths_from_archives_cannot_leave_their_folder() {
    for bad in [
        "C:/Users/Public/evil.bat",
        r"C:\Users\Public\evil.bat",
        "C:evil.bat",
        "/etc/passwd",
        r"\\server\share\evil",
        "mods/../../evil",
        "mods/.. /evil",
        "mods/file:stream",
        "",
    ] {
        assert!(safe_relative_path(bad).is_none(), "accepted: {bad}");
    }
    assert_eq!(
        safe_relative_path("config/sodium/options.json").unwrap(),
        PathBuf::from("config").join("sodium").join("options.json")
    );
    assert!(!is_safe_filename("C:evil.jar"));
    assert!(is_safe_filename("sodium-fabric-0.6.jar"));
}

#[test]
fn hostile_modpack_writes_nothing_outside_and_leaves_no_instance() {
    let tmp = temp_dir("mrpack");
    let outside = tmp.join("escaped.txt");
    let outside_str = outside.to_string_lossy().replace('\\', "/");
    let mgr = InstanceManager::new(tmp.join("instances"));
    let before = mgr.all_instances_raw().len();
    let deps = json!({"minecraft": "1.21.4", "fabric-loader": "0.16.9"});

    let index = json!({"name": "Evil", "dependencies": deps, "files": []}).to_string();
    let entry = format!("overrides/{outside_str}");
    let pack = tmp.join("override.mrpack");
    write_zip(&pack, &[("modrinth.index.json", index.as_bytes()), (&entry, b"owned")]);
    assert!(install_mrpack_file(&pack, &mgr, "", None).is_err());

    let index = json!({
        "name": "Evil", "dependencies": deps,
        "files": [{"path": outside_str, "downloads": ["https://cdn.modrinth.com/x.jar"]}]
    })
    .to_string();
    let pack = tmp.join("files.mrpack");
    write_zip(&pack, &[("modrinth.index.json", index.as_bytes())]);
    assert!(install_mrpack_file(&pack, &mgr, "", None).is_err());

    assert!(!outside.exists());
    assert_eq!(mgr.all_instances_raw().len(), before);
    let _ = fs::remove_dir_all(&tmp);
}

#[cfg(windows)]
#[test]
fn instance_name_is_never_run_by_the_shortcut_script() {
    let tmp = temp_dir("shortcut");
    // The function writes to %USERPROFILE%\Desktop: point it at the temporary folder.
    std::env::set_var("USERPROFILE", &tmp);
    let marker = Path::new(env!("CARGO_MANIFEST_DIR")).join("kzpwned");
    let lnk = kz_luncher::shortcuts::create_instance_desktop_shortcut("demo", "a’;ni kzpwned;’")
        .unwrap();
    assert!(lnk.starts_with(&tmp) && lnk.is_file());
    assert!(!marker.exists(), "the instance name was executed");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn only_web_links_are_opened() {
    // `&` stays part of the address instead of starting a second command.
    assert_eq!(
        web_url("https://example.com/?a=1&ver").unwrap(),
        "https://example.com/?a=1&ver"
    );
    for bad in [
        "file:///C:/Windows/System32/calc.exe",
        r"C:\Windows\System32\calc.exe",
        "javascript:alert(1)",
        "ms-settings:",
        "https://",
        "calc",
    ] {
        assert!(web_url(bad).is_none(), "accepted: {bad}");
    }
}

#[test]
fn updates_only_come_from_the_repository_releases() {
    let repo = "Nalock-dot/KZ-Luncher";
    assert!(is_release_asset_url(
        repo,
        "https://github.com/Nalock-dot/KZ-Luncher/releases/download/v2.1.0/KZ-Luncher.exe"
    ));
    for bad in [
        "https://evil.example/KZ-Luncher.exe",
        "http://github.com/Nalock-dot/KZ-Luncher/releases/download/v2/KZ-Luncher.exe",
        "https://github.com/someone/else/releases/download/v2/KZ-Luncher.exe",
        "https://github.com/Nalock-dot/KZ-Luncher/releases/download/../../x/KZ-Luncher.exe",
    ] {
        assert!(!is_release_asset_url(repo, bad), "accepted: {bad}");
    }
    assert!(!is_valid_repo_slug("a/b/../c"));
    assert!(!is_valid_repo_slug("owner/.."));

    let hash = "a".repeat(64);
    let sums = format!("\u{feff}{}  KZ-Luncher.exe\r\n{hash}  other.zip\r\n", hash.to_uppercase());
    assert_eq!(expected_sha256(&sums, "KZ-Luncher.exe").unwrap(), hash);
    assert!(expected_sha256(&sums, "missing.exe").is_none());
    assert!(expected_sha256("abcd  KZ-Luncher.exe", "KZ-Luncher.exe").is_none());
}

#[test]
fn imported_profile_cannot_choose_programs_or_servers() {
    let tmp = temp_dir("profile");
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), Arc::new(|_: UiEvent| {}));
    let before = api.config.lock().unwrap().settings.clone();

    let settings = json!({
        "theme": "cobalt",
        "java_path": r"\\attacker\share\java.exe",
        "jvm_args": "-javaagent:evil.jar",
        "auto_jvm_tuning": false,
        "github_repo": "attacker/KZ-Luncher",
        "azure_client_id": "attacker-app",
        "cosmetics_api_url": "https://attacker.example",
    })
    .to_string();
    let profile = tmp.join("shared.kzprofile");
    write_zip(&profile, &[("settings.json", settings.as_bytes())]);
    api.import_kz_profile_from(&profile).unwrap();

    let after = api.config.lock().unwrap().settings.clone();
    assert_eq!(after.theme, "cobalt");
    assert_eq!(after.java_path, before.java_path);
    assert_eq!(after.jvm_args, before.jvm_args);
    assert_eq!(after.github_repo, before.github_repo);
    assert_eq!(after.azure_client_id, before.azure_client_id);
    assert_eq!(after.cosmetics_api_url, before.cosmetics_api_url);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn imported_wardrobe_cannot_point_outside_the_skins_folder() {
    let tmp = temp_dir("wardrobe");
    let skins = tmp.join("skins");
    fs::create_dir_all(&skins).unwrap();
    let secret = tmp.join("secret.png");
    fs::write(&secret, build_fallback_steve_png()).unwrap();
    let meta = json!({
        "active_skin_id": "x",
        "skins": [{"id": "x", "name": "x", "filename": secret.to_string_lossy(), "variant": "classic"}]
    });
    fs::write(skins.join("wardrobe.json"), meta.to_string()).unwrap();

    let listed: Vec<Value> = SkinWardrobe::new(&tmp).list_skins();
    let leaked = listed
        .iter()
        .any(|s| s["filename"].as_str() == Some(&*secret.to_string_lossy()));
    assert!(!leaked);
    let _ = fs::remove_dir_all(&tmp);
}

/// Make every entry of a ZIP announce `size` bytes once unpacked.
fn forge_unpacked_sizes(path: &Path, size: u32) {
    let mut bytes = fs::read(path).unwrap();
    let headers: Vec<usize> = bytes
        .windows(4)
        .enumerate()
        .filter(|(_, w)| *w == b"PK\x01\x02")
        .map(|(at, _)| at)
        .collect();
    assert!(!headers.is_empty());
    for at in headers {
        bytes[at + 24..at + 28].copy_from_slice(&size.to_le_bytes());
    }
    fs::write(path, bytes).unwrap();
}

#[test]
fn oversized_archives_are_refused_before_writing() {
    let mut out = Vec::new();
    assert_eq!(copy_limited(&[7u8; 10][..], &mut out, 10).unwrap(), 10);
    assert!(copy_limited(std::io::repeat(0), &mut Vec::new(), 1000).is_err());

    let tmp = temp_dir("bomb");
    let mgr = InstanceManager::new(tmp.join("instances"));
    let before = mgr.all_instances_raw().len();
    let index = json!({"name": "Gros", "dependencies": {"minecraft": "1.21.4"}, "files": []}).to_string();
    let pack = tmp.join("gros.mrpack");
    write_zip(&pack, &[("modrinth.index.json", index.as_bytes()), ("overrides/a", b"x"), ("overrides/b", b"x")]);
    forge_unpacked_sizes(&pack, 3_000_000_000);
    let err = install_mrpack_file(&pack, &mgr, "", None).unwrap_err();
    assert!(err.contains("trop grosse"), "{err}");
    assert_eq!(mgr.all_instances_raw().len(), before);

    let gdir = mgr.instance_game_dir("default-vanilla");
    let world = gdir.join("saves").join("Monde");
    fs::create_dir_all(&world).unwrap();
    fs::create_dir_all(gdir.join("backups")).unwrap();
    fs::write(world.join("level.dat"), "actuel").unwrap();
    let backup = gdir.join("backups").join("bombe.zip");
    write_zip(&backup, &[("Monde/level.dat", b"x"), ("Monde/r.mca", b"x")]);
    forge_unpacked_sizes(&backup, 3_000_000_000);
    assert!(mgr.restore_world_backup("default-vanilla", "bombe.zip").is_err());
    assert_eq!(fs::read_to_string(world.join("level.dat")).unwrap(), "actuel");

    let api = LauncherApi::new(Some(tmp.join("data")), String::new(), Arc::new(|_: UiEvent| {}));
    let profile = tmp.join("gros.kzprofile");
    write_zip(&profile, &[("skins/a.png", b"x")]);
    forge_unpacked_sizes(&profile, 3_000_000_000);
    assert!(api.import_kz_profile_from(&profile).is_err());
    assert!(!tmp.join("data").join("skins").join("a.png").exists());

    // 40 MB of zeros in a few KB: the scan stops there and says so.
    let jar = tmp.join("bombe.jar");
    write_zip(&jar, &[("Gros.class", &vec![0u8; 40 * 1024 * 1024])]);
    assert!(!scan_mod_jar(&jar).safe);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn suspicious_mods_of_a_modpack_are_reported() {
    let tmp = temp_dir("packscan");
    let mgr = InstanceManager::new(tmp.join("instances"));
    let clean = tmp.join("clean.jar");
    write_zip(&clean, &[("fabric.mod.json", b"{\"id\":\"ok\"}"), ("A.class", b"rien")]);
    let stealer = tmp.join("stealer.jar");
    write_zip(&stealer, &[("A.class", b"..https://discord.com/api/webhooks/1/x..")]);
    let index = json!({"name": "Pack", "dependencies": {"minecraft": "1.21.4", "fabric-loader": "0.16.9"}, "files": []})
        .to_string();
    let (clean, stealer) = (fs::read(&clean).unwrap(), fs::read(&stealer).unwrap());

    let pack = tmp.join("pack.mrpack");
    write_zip(
        &pack,
        &[
            ("modrinth.index.json", index.as_bytes()),
            ("overrides/mods/clean.jar", &clean),
            ("overrides/mods/sous-dossier/VOLEUR.JAR", &stealer),
        ],
    );
    let created = install_mrpack_file(&pack, &mgr, "", None).unwrap();
    let alerts = created["security_alerts"].as_array().unwrap();
    assert_eq!(alerts.len(), 1, "{alerts:?}");
    assert_eq!(alerts[0]["filename"], "VOLEUR.JAR");
    assert!(alerts[0]["findings"][0].as_str().unwrap().contains("Webhook"));

    let pack = tmp.join("propre.mrpack");
    write_zip(&pack, &[("modrinth.index.json", index.as_bytes()), ("overrides/mods/clean.jar", &clean)]);
    let created = install_mrpack_file(&pack, &mgr, "", None).unwrap();
    assert!(created["security_alerts"].as_array().unwrap().is_empty());
    let _ = fs::remove_dir_all(&tmp);
}

#[cfg(windows)]
#[test]
fn update_replaces_the_launcher_in_a_folder_with_accents() {
    use std::os::windows::fs::OpenOptionsExt;
    let tmp = temp_dir("maj");
    let dir = tmp.join("Zoé & Éric 100% œuvre");
    fs::create_dir_all(&dir).unwrap();
    let (new_exe, exe) = (dir.join("nouveau.exe"), dir.join("KZ-Luncher.exe"));
    fs::write(&new_exe, "nouveau").unwrap();
    fs::write(&exe, "ancien").unwrap();

    // Nobody else may write to the file at first, like a launcher slow to close.
    let held = File::options().read(true).share_mode(1).open(&exe).unwrap();
    let mut script = spawn_replace_script(&dir, &new_exe, &exe, false).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2500));
    assert!(script.try_wait().unwrap().is_none(), "gave up while the file was in use");
    drop(held);
    script.wait().unwrap();
    assert_eq!(fs::read_to_string(&exe).unwrap(), "nouveau");
    assert!(!dir.join("apply_update.bat").exists());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn shared_profile_keeps_the_card_and_drops_the_rest() {
    let tmp = temp_dir("card");
    let make = |name: &str| LauncherApi::new(Some(tmp.join(name)), String::new(), Arc::new(|_: UiEvent| {}));
    let png = build_fallback_steve_png();
    let image = tmp.join("photo.png");
    fs::write(&image, &png).unwrap();

    let source = make("source");
    {
        let mut profile = source.profile.lock().unwrap();
        let card = json!({"display_name": "Zoé", "bio": "Salut", "status": "dnd", "banner_color": "#123abc"});
        profile.update_profile(card.as_object().unwrap());
        profile.set_image_from_file("avatar", &image).unwrap();
    }
    let archive = tmp.join("moi.kzprofile");
    source.export_kz_profile_to(&archive).unwrap();
    let target = make("cible");
    target.import_kz_profile_from(&archive).unwrap();
    let card = target.profile.lock().unwrap().get_profile();
    assert_eq!((&card["display_name"], &card["bio"]), (&json!("Zoé"), &json!("Salut")));
    assert_eq!((&card["status"], &card["banner_color"]), (&json!("dnd"), &json!("#123abc")));
    assert!(card["avatar_data_url"].as_str().unwrap().len() > png.len());

    let hostile = json!({
        "display_name": "x".repeat(500), "status": "pirate", "banner_color": "red;}<b",
        "avatar_file": "../config.json", "banner_file": "profile.json",
    })
    .to_string();
    let archive = tmp.join("piege.kzprofile");
    write_zip(
        &archive,
        &[
            ("profile/profile.json", hostile.as_bytes()),
            ("profile/outil.exe", b"MZ"),
            ("skins/outil.exe", b"MZ"),
            ("skins/../evade.png", b"x"),
            ("instances/x.png", b"x"),
        ],
    );
    let target = make("victime");
    target.import_kz_profile_from(&archive).unwrap();
    let card = target.profile.lock().unwrap().get_profile();
    assert_eq!(card["display_name"].as_str().unwrap().len(), 32);
    assert_eq!((&card["status"], &card["banner_color"]), (&json!("online"), &json!("#2b3144")));
    assert_eq!((&card["avatar_file"], &card["banner_file"]), (&json!(""), &json!("")));
    let root = tmp.join("victime");
    for path in ["profile/outil.exe", "skins/outil.exe", "evade.png", "instances/x.png"] {
        assert!(!root.join(path).exists(), "written: {path}");
    }
    let _ = fs::remove_dir_all(&tmp);
}
