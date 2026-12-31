//! Regression tests: hostile modpacks, links, updates and profiles.

use kz_luncher::api::{LauncherApi, UiEvent};
use kz_luncher::instances::InstanceManager;
use kz_luncher::modpacks::install_mrpack_file;
use kz_luncher::security::{is_safe_filename, safe_relative_path};
use kz_luncher::shell::web_url;
use kz_luncher::skins::{build_fallback_steve_png, SkinWardrobe};
use kz_luncher::updater::{expected_sha256, is_release_asset_url, is_valid_repo_slug};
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
