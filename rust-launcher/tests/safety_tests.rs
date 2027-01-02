//! Actions that destroy files or processes must hit their target, and only it.

use kz_luncher::api::{LauncherApi, UiEvent};
use kz_luncher::instances::{is_valid_instance_id, InstanceManager};
use kz_luncher::modpacks::install_mrpack_file;
use serde_json::json;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kz_safety_{tag}_{}", std::process::id()));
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
fn modpack_cannot_redirect_the_deletion_of_its_instance() {
    let tmp = temp_dir("redirect");
    let victim = tmp.join("documents");
    fs::create_dir_all(&victim).unwrap();
    fs::write(victim.join("photo.txt"), "important").unwrap();
    let mgr = InstanceManager::new(tmp.join("data").join("instances"));

    let index = json!({"name": "Pack Sympa", "dependencies": {"minecraft": "1.21.4"}, "files": []});
    let forged = json!({
        "id": "../../documents", "name": "Autre nom", "mc_version": "1.0", "loader": "vanilla"
    });
    let pack = tmp.join("piege.mrpack");
    write_zip(
        &pack,
        &[
            ("modrinth.index.json", index.to_string().as_bytes()),
            ("overrides/instance.json", forged.to_string().as_bytes()),
        ],
    );
    let id = install_mrpack_file(&pack, &mgr, "", None).unwrap()["id"].as_str().unwrap().to_string();
    let installed = mgr.get_instance(&id).unwrap();
    assert_eq!((installed.name.as_str(), installed.mc_version.as_str()), ("Pack Sympa", "1.21.4"));

    // Same forgery already on disk, as left by an older launcher version.
    fs::write(mgr.instance_game_dir(&id).join("instance.json"), forged.to_string()).unwrap();
    let ids: Vec<String> = mgr.all_instances_raw().into_iter().map(|i| i.id).collect();
    assert!(ids.contains(&id) && ids.iter().all(|i| is_valid_instance_id(i)), "{ids:?}");
    assert!(mgr.delete_instance(&id));
    assert!(victim.join("photo.txt").is_file());

    let extra = mgr.create_instance("Extra", "1.21.4", "vanilla", "cube", 0, "#fff", "", "").unwrap();
    for hostile in ["", ".", "..", " ", "../../documents", r"..\..\documents", "C:", "a/b", "extra ", "extra."] {
        assert!(!mgr.delete_instance(hostile), "accepted: {hostile:?}");
    }
    assert!(mgr.get_instance(extra["id"].as_str().unwrap()).is_some());
    assert!(victim.join("photo.txt").is_file());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn restoring_a_world_keeps_a_copy_and_survives_a_damaged_backup() {
    let tmp = temp_dir("restore");
    let mgr = InstanceManager::new(tmp.join("instances"));
    let gdir = mgr.instance_game_dir("default-vanilla");
    let world = gdir.join("saves").join("Monde");
    fs::create_dir_all(&world).unwrap();
    fs::write(world.join("level.dat"), "ancien").unwrap();
    let backup = mgr.backup_world("default-vanilla", "Monde").unwrap();
    let backup = backup["filename"].as_str().unwrap();

    fs::write(world.join("level.dat"), "recent").unwrap();
    fs::write(world.join("apres.dat"), "x").unwrap();
    let res = mgr.restore_world_backup("default-vanilla", backup).unwrap();
    assert_eq!(fs::read_to_string(world.join("level.dat")).unwrap(), "ancien");
    assert!(!world.join("apres.dat").exists());

    // The replaced version can be brought back, even when saved within the same second.
    let safety = res["safety_backups"][0].as_str().unwrap();
    assert_ne!(safety, backup);
    mgr.restore_world_backup("default-vanilla", safety).unwrap();
    assert_eq!(fs::read_to_string(world.join("level.dat")).unwrap(), "recent");
    assert!(world.join("apres.dat").exists());

    // Damage the content of a stored file: its checksum fails and the world must stay as it was.
    let bad = gdir.join("backups").join("abime.zip");
    let mut zf = ZipWriter::new(File::create(&bad).unwrap());
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zf.start_file("Monde/level.dat", stored).unwrap();
    zf.write_all(b"CONTENU-A-ABIMER").unwrap();
    zf.finish().unwrap();
    let mut bytes = fs::read(&bad).unwrap();
    let at = bytes.windows(16).position(|w| w == b"CONTENU-A-ABIMER").unwrap();
    bytes[at] = b'X';
    fs::write(&bad, bytes).unwrap();
    assert!(mgr.restore_world_backup("default-vanilla", "abime.zip").is_err());
    assert_eq!(fs::read_to_string(world.join("level.dat")).unwrap(), "recent");
    assert!(world.join("apres.dat").exists());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn worlds_page_lists_backups_and_never_keeps_a_partial_one() {
    let tmp = temp_dir("worlds");
    let mgr = InstanceManager::new(tmp.join("instances"));
    mgr.create_instance("Essai", "1.21.4", "vanilla", "cube", 0, "#fff", "", "").unwrap();
    let id = mgr.all_instances_raw()[0].id.clone();
    let gdir = mgr.instance_game_dir(&id);
    let world = gdir.join("saves").join("Mon Monde");
    fs::create_dir_all(world.join("region")).unwrap();
    fs::write(world.join("level.dat"), "monde").unwrap();
    fs::write(world.join("session.lock"), "x").unwrap();
    fs::write(world.join("region").join("r.0.0.mca"), "blocs").unwrap();
    mgr.backup_world(&id, "Mon Monde").unwrap();
    mgr.auto_backup_instance_worlds(&id, 3);

    let all = mgr.list_all_worlds();
    assert_eq!(all["worlds"][0]["folder"], "Mon Monde");
    assert_eq!(all["worlds"][0]["backups"].as_array().unwrap().len(), 2);

    // A file another program keeps to itself: the backup fails and leaves nothing behind.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let count = || fs::read_dir(gdir.join("backups")).unwrap().count();
        let before = count();
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(world.join("region").join("r.0.0.mca")).unwrap();
        assert!(mgr.backup_world(&id, "Mon Monde").is_err());
        assert_eq!(count(), before);
        drop(held);
    }

    // A deleted world is still offered, and comes back from its backup.
    assert!(mgr.delete_world(&id, "Mon Monde"));
    let all = mgr.list_all_worlds();
    assert!(all["worlds"].as_array().unwrap().is_empty());
    assert_eq!(all["removed"][0]["folder"], "Mon Monde");
    let backup = all["removed"][0]["backups"][0]["filename"].as_str().unwrap();
    mgr.restore_world_backup(&id, backup).unwrap();
    assert_eq!(fs::read_to_string(world.join("region").join("r.0.0.mca")).unwrap(), "blocs");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn mods_are_refused_on_a_vanilla_instance() {
    let tmp = temp_dir("vanilla");
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), Arc::new(|_ev: UiEvent| {}));
    for method in ["install_modrinth_project", "install_modrinth_version"] {
        let err = api
            .dispatch(method, &[json!("sodium"), json!("default-vanilla"), json!("mod")])
            .unwrap_err();
        assert!(err.contains("Vanilla"), "{method}: {err}");
    }

    let other = api.instances.create_instance("Autre", "1.21.4", "vanilla", "cube", 0, "#fff", "", "").unwrap();
    assert_eq!(api.drop_target(), None);
    api.dispatch("set_drop_target", &[other["id"].clone()]).unwrap();
    let jar = tmp.join("mod.jar");
    write_zip(&jar, &[("fabric.mod.json", b"{}")]);
    let res = api.import_dropped_paths(vec![jar], api.drop_target());
    assert_eq!(res["notices"].as_array().unwrap().len(), 1);
    assert!(api.instances.instance_game_dir("autre").join("mods").join("mod.jar").is_file());
    api.dispatch("set_drop_target", &[json!("../..")]).unwrap();
    assert_eq!(api.drop_target(), None);
    let _ = fs::remove_dir_all(&tmp);
}

/// `cmd` starting `ping` stands for Oracle's Java relay starting the real Java.
#[cfg(windows)]
#[test]
fn stopping_the_game_ends_the_processes_it_started() {
    use kz_luncher::launcher::ProcessTracker;
    use kz_luncher::process_tree::process_tree;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    let mut child = Command::new("cmd")
        .args(["/c", "ping -n 60 127.0.0.1"])
        .stdout(Stdio::piped())
        .creation_flags(0x0800_0000)
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let pid = child.id();
    let start = Instant::now();
    while process_tree(pid).len() < 2 {
        assert!(start.elapsed() < Duration::from_secs(10), "ping never started");
        std::thread::sleep(Duration::from_millis(50));
    }

    let tracker = ProcessTracker::default();
    assert!(!tracker.stop_game(Duration::ZERO));
    *tracker.active_child.lock().unwrap() = Some(child);
    tracker.active_pid.store(pid, Ordering::SeqCst);
    assert!(tracker.memory_mb() > 0);
    assert!(tracker.stop_game(Duration::from_secs(1)));
    assert!(tracker.stop_requested.load(Ordering::SeqCst));

    // The pipe only ends once every process holding it is gone.
    std::io::copy(&mut stdout, &mut std::io::sink()).unwrap();
    assert!(start.elapsed() < Duration::from_secs(20), "a process survived");
}

#[test]
fn impossible_values_are_refused() {
    let tmp = temp_dir("values");
    let api = LauncherApi::new(Some(tmp.clone()), String::new(), Arc::new(|_ev: UiEvent| {}));
    let id = json!("default-vanilla");
    let edit = |updates: serde_json::Value| api.dispatch("update_instance", &[id.clone(), updates]);
    let before = api.instances.get_instance("default-vanilla").unwrap();

    assert!(edit(json!({"name": "   "})).is_err());
    for ram in [json!(-5), json!(3), json!(2.5), json!(99_999_999u64), json!(4_294_969_344u64)] {
        assert!(edit(json!({"name": "Perdu", "ram_mb": ram})).is_err(), "accepted: {ram}");
    }
    let after = api.instances.get_instance("default-vanilla").unwrap();
    assert_eq!((&after.name, after.ram_mb), (&before.name, before.ram_mb));

    edit(json!({"name": "  Survie  ", "ram_mb": 2048})).unwrap();
    let after = api.instances.get_instance("default-vanilla").unwrap();
    assert_eq!((after.name.as_str(), after.ram_mb), ("Survie", 2048));
    edit(json!({"ram_mb": 0})).unwrap();

    // Saved by an older version: the rest can still be changed.
    let mut old = api.instances.get_instance("default-vanilla").unwrap();
    old.ram_mb = 3;
    api.instances.save_instance(&old).unwrap();
    edit(json!({"name": "Renommée", "ram_mb": 3})).unwrap();

    let accounts = || api.config.lock().unwrap().accounts.len();
    let count = accounts();
    for name in ["ab", "Zoé_12", "a b c", "dix-sept_lettres_", "<b>x</b>", ""] {
        assert!(api.dispatch("add_offline_account", &[json!(name)]).is_err(), "accepted: {name}");
    }
    assert_eq!(accounts(), count);
    api.dispatch("add_offline_account", &[json!(" Nalock_01 ")]).unwrap();
    assert_eq!(accounts(), count + 1);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn a_new_mod_version_replaces_the_old_one() {
    use std::io::Write;
    let dir = temp_dir("versions");
    let jar = |name: &str, file: &str, meta: &str| {
        let mut zip = zip::ZipWriter::new(fs::File::create(dir.join(name)).unwrap());
        zip.start_file(file, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(meta.as_bytes()).unwrap();
        zip.finish().unwrap();
    };
    jar("fast-1.9.jar", "fabric.mod.json", r#"{"id":"Fast"}"#);
    jar("fast-1.10.jar", "fabric.mod.json", r#"{"id":"fast"}"#);
    jar("fast-quilt.jar", "quilt.mod.json", r#"{"quilt_loader":{"id":"fast"}}"#);
    jar("fast-off.jar.disabled", "fabric.mod.json", r#"{"id":"fast"}"#);
    jar("faster.jar", "fabric.mod.json", r#"{"id":"faster"}"#);
    fs::write(dir.join("broken.jar"), b"not a zip").unwrap();

    let mut removed = kz_luncher::modrinth::remove_other_versions(&dir.join("fast-1.10.jar"));
    removed.sort();
    assert_eq!(removed, ["fast-1.9.jar", "fast-quilt.jar"]);
    for kept in ["fast-1.10.jar", "fast-off.jar.disabled", "faster.jar", "broken.jar"] {
        assert!(dir.join(kept).exists(), "{kept}");
    }
    // An unreadable file never causes a deletion.
    assert!(kz_luncher::modrinth::remove_other_versions(&dir.join("broken.jar")).is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fps_profiles_follow_the_screen_and_the_choice() {
    use kz_luncher::optimizer::{apply_performance_profile, fps_cap_for};
    let caps = [None, Some(59), Some(60), Some(144), Some(165), Some(239), Some(360), Some(30)].map(fps_cap_for);
    assert_eq!(caps, [140, 60, 60, 140, 160, 240, 260, 60]);

    let dir = temp_dir("profiles");
    fs::create_dir_all(dir.join("config")).unwrap();
    let iris = dir.join("config").join("iris.properties");
    fs::write(&iris, "enableShaders=true\nmaxShadowRenderDistance=32\n").unwrap();
    for (profile, shadows) in [("stream", "8"), ("ultra", "32"), ("balanced", "16")] {
        apply_performance_profile(&dir, profile).unwrap();
        let text = fs::read_to_string(&iris).unwrap();
        assert!(text.contains(&format!("maxShadowRenderDistance={shadows}")), "{profile}: {text}");
        assert!(text.contains("enableShaders=true"));
    }
    let home = kz_luncher::display::java_home_in("Property settings:\n    java.home = C:\\Java Zoé\\jdk-21\n    x = y");
    assert_eq!(home, Some("C:\\Java Zoé\\jdk-21".into()));
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn the_graphics_card_choice_can_be_undone() {
    use kz_luncher::display::{prefer_fast_gpu, undo_fast_gpu};
    use std::process::Command;
    const KEY: &str = "HKCU\\Software\\Microsoft\\DirectX\\UserGpuPreferences";
    let reg = |args: &[&str]| {
        let out = Command::new("reg").args(args).output().unwrap();
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
    };
    let dir = temp_dir("gpu");
    // Two fake Java installs: nothing else on this PC uses these paths.
    let java = |name: &str| {
        fs::create_dir_all(dir.join(name).join("lib")).unwrap();
        dir.join(name).join("bin").join("javaw.exe")
    };
    let (a, b) = (java("a"), java("b"));
    let (sa, sb) = (a.to_string_lossy().to_string(), b.to_string_lossy().to_string());
    let value = |p: &str| reg(&["query", KEY, "/v", p]);

    assert!(prefer_fast_gpu(&a, &dir));
    assert!(value(&sa).unwrap().contains("GpuPreference=2;"));
    assert!(!prefer_fast_gpu(&a, &dir), "already set");
    // A choice made in Windows is kept, before and after.
    reg(&["add", KEY, "/v", &sb, "/d", "GpuPreference=1;", "/f"]).unwrap();
    assert!(!prefer_fast_gpu(&b, &dir));
    undo_fast_gpu(&dir);
    assert!(value(&sa).is_none());
    assert!(value(&sb).unwrap().contains("GpuPreference=1;"));
    // Changed in Windows after the launcher's choice: kept as well.
    assert!(prefer_fast_gpu(&a, &dir));
    reg(&["add", KEY, "/v", &sa, "/d", "GpuPreference=1;", "/f"]).unwrap();
    undo_fast_gpu(&dir);
    assert!(value(&sa).unwrap().contains("GpuPreference=1;"));

    for p in [&sa, &sb] {
        reg(&["delete", KEY, "/v", p, "/f"]).unwrap();
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_login_refused_by_mojang_is_explained() {
    use kz_luncher::auth::minecraft_login_error;
    let refused = minecraft_login_error(403, "Invalid app registration");
    assert!(refused.contains("Mojang") && refused.contains("Invalid app registration"));
    assert!(!minecraft_login_error(503, "").contains("autorisé"));
}

fn write_png(path: &Path, w: u32, h: u32, color: png::ColorType, pixel: &[u8]) {
    let mut enc = png::Encoder::new(File::create(path).unwrap(), w, h);
    enc.set_color(color);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&pixel.repeat((w * h) as usize)).unwrap();
}

#[test]
fn captures_are_never_lost_or_wrongly_reported() {
    let tmp = temp_dir("captures");
    let mgr = InstanceManager::new(tmp.join("instances"));
    let id = mgr.list_instances()[0]["id"].as_str().unwrap().to_string();
    let dir = mgr.instance_game_dir(&id).join("screenshots");
    fs::create_dir_all(&dir).unwrap();
    let (a, b, broken) = (dir.join("a.png"), dir.join("b.png"), dir.join("broken.png"));
    write_png(&a, 1920, 1080, png::ColorType::Rgb, &[200, 10, 30]);
    write_png(&b, 7, 5, png::ColorType::GrayscaleAlpha, &[90, 255]);
    fs::write(&broken, "not a picture").unwrap();
    let path = |p: &Path| p.to_string_lossy().to_string();

    // A name already taken is refused, and both pictures stay.
    let before = fs::read(&b).unwrap();
    assert!(mgr.rename_screenshot(&path(&a), "b").unwrap_err().contains("déjà"));
    assert!(a.exists() && fs::read(&b).unwrap() == before);
    let upper = mgr.rename_screenshot(&path(&a), "A").unwrap();
    assert!(upper.ends_with("A.png"));

    // The list is light; pictures come one by one, small first.
    let list = mgr.list_all_screenshots(60);
    assert_eq!(list.len(), 3);
    assert!(list.iter().all(|s| s.get("data_url").is_none()));
    let thumb = |p: &Path| kz_luncher::thumbnail::png_thumbnail(p, 480);
    let size_and_pixel = |data: &[u8]| {
        let mut r = png::Decoder::new(std::io::Cursor::new(data)).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size().unwrap()];
        r.next_frame(&mut buf).unwrap();
        (r.info().width, r.info().height, [buf[0], buf[1], buf[2]])
    };
    assert_eq!(size_and_pixel(&thumb(&a).unwrap()), (480, 270, [200, 10, 30]));
    assert_eq!(size_and_pixel(&thumb(&b).unwrap()), (7, 5, [90, 90, 90]));
    assert!(mgr.screenshot_data_url(&path(&a), false).unwrap().starts_with("data:image/png;base64,"));

    // A broken picture gives an error, not a false success (and leaves the clipboard alone).
    assert!(thumb(&broken).is_err());
    #[cfg(windows)]
    assert!(mgr.copy_screenshot_to_clipboard(&path(&broken)).is_err());

    // Nothing outside the instances can be read.
    let outside = tmp.join("private.png");
    write_png(&outside, 2, 2, png::ColorType::Rgb, &[1, 2, 3]);
    assert!(mgr.screenshot_data_url(&path(&outside), false).is_err());
    assert!(mgr.screenshot_data_url(&path(&outside), true).is_err());
    let _ = fs::remove_dir_all(&tmp);
}

/// The launcher preview and the mod must show the same models, and every item must have one.
#[test]
fn cosmetics_look_the_same_in_game() {
    let js = include_str!("../../frontend/cosmetics-models.js");
    let json = include_str!("../../companion-mod/src/main/resources/assets/kzclient/cosmetics.json");
    let in_launcher = js.split_once("window.KZ_COSMETIC_MODELS = ").unwrap().1.trim().trim_end_matches(';');
    assert!(in_launcher == json.trim(), "run: node tools/build-cosmetics.mjs");

    let jar = std::io::Cursor::new(kz_luncher::companion::BUNDLED_COMPANION_JAR_BYTES);
    let mut in_mod = String::new();
    let mut archive = zip::ZipArchive::new(jar).unwrap();
    std::io::Read::read_to_string(&mut archive.by_name("assets/kzclient/cosmetics.json").unwrap(), &mut in_mod).unwrap();
    let parse = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap();
    let models = parse(json);
    assert!(parse(&in_mod) == models, "the bundled mod is older than the models");

    let catalog = kz_luncher::cosmetics::cosmetic_catalog();
    assert_eq!(catalog.len(), models["items"].as_object().unwrap().len());
    for item in catalog {
        assert!(!models["items"][&item.id].as_array().unwrap().is_empty(), "{}", item.id);
    }
}

#[test]
fn only_one_fps_counter() {
    use kz_luncher::companion::{sync_file_path, DEPLOYED_JAR_NAME};
    use kz_luncher::optimizer::apply_performance_profile;
    let dir = std::env::temp_dir().join(format!("kz-fps-counter-{}", std::process::id()));
    fs::create_dir_all(dir.join("mods")).unwrap();
    let counter = || {
        apply_performance_profile(&dir, "balanced").unwrap();
        let text = fs::read_to_string(dir.join("config/sodium-extra-options.json")).unwrap();
        serde_json::from_str::<serde_json::Value>(&text).unwrap()["extra_settings"]["show_fps"].as_bool().unwrap()
    };
    assert!(counter(), "without KZ-Client");
    fs::write(dir.join("mods").join(DEPLOYED_JAR_NAME), "x").unwrap();
    assert!(!counter(), "KZ-Client already shows the FPS");
    fs::write(sync_file_path(&dir), r#"{"hud":{"fps":false}}"#).unwrap();
    assert!(counter(), "FPS turned off in KZ-Client");
    fs::write(sync_file_path(&dir), r#"{"hud":{"enabled":false}}"#).unwrap();
    assert!(counter(), "KZ-Client display turned off");
    fs::remove_dir_all(&dir).unwrap();
}

/// One status answer, slow to come, then the ping packet sent back at once.
fn fake_server(status: &'static str, slow_ms: u64) -> u16 {
    use std::io::Read;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for sock in listener.incoming() {
            let mut sock = sock.unwrap();
            let mut len = [0u8; 1];
            for _ in 0..2 {
                sock.read_exact(&mut len).unwrap();
                sock.read_exact(&mut vec![0u8; len[0] as usize]).unwrap();
            }
            std::thread::sleep(std::time::Duration::from_millis(slow_ms));
            let varint = |n: usize| vec![(n & 0x7F) as u8 | 0x80, (n >> 7) as u8];
            let mut out = varint(status.len() + 3);
            out.push(0);
            out.extend(varint(status.len()));
            out.extend(status.as_bytes());
            sock.write_all(&out).unwrap();
            let mut ping = [0u8; 10];
            if sock.read_exact(&mut ping).is_ok() {
                let _ = sock.write_all(&ping);
            }
        }
    });
    port
}

#[test]
fn server_ping_measures_the_trip_and_refuses_a_remote_icon() {
    let port = fake_server(
        r#"{"version":{"name":"1.21.4"},"players":{"online":12,"max":50},"description":"§aSalut","favicon":"https://exemple.invalid/i.png"}"#,
        600,
    );
    let res = kz_luncher::server_ping::ping_server(&format!("127.0.0.1:{port}"), 2.5);
    assert_eq!(res["online"], true, "{res}");
    assert_eq!(res["players_online"], 12);
    assert_eq!(res["motd"], "Salut");
    assert_eq!(res["favicon"], "");
    assert!(res["latency_ms"].as_i64().unwrap() < 400, "{res}");
}

#[test]
fn servers_keep_their_favorites_and_stay_unique() {
    let tmp = temp_dir("servers");
    let port = fake_server(r#"{"players":{"online":1,"max":2},"description":"test"}"#, 0);
    let (a, b) = (format!("127.0.0.1:{port}"), format!("localhost:{port}"));
    // An old config: no "favorite", and a server that used to be dropped at every start.
    fs::write(
        tmp.join("config.json"),
        json!({"settings": {"github_repo": "", "saved_servers": [
            {"name": "A", "address": a}, {"name": "B", "address": b}, {"name": "Deux", "address": "2b2t.org"}
        ]}})
        .to_string(),
    )
    .unwrap();
    let saved = || -> Vec<(String, String, bool)> {
        let cfg = kz_luncher::config::ConfigManager::new(Some(tmp.clone()));
        let list = cfg.settings.saved_servers.iter();
        list.map(|s| (s.name.clone(), s.address.clone(), s.favorite)).collect()
    };
    assert_eq!(saved().len(), 3);
    let repo = kz_luncher::config::ConfigManager::new(Some(tmp.clone())).settings.github_repo;
    assert_eq!(repo, "Nalock-dot/KZ-Luncher", "an empty repository would silence the updates");

    let api = LauncherApi::new(Some(tmp.clone()), String::new(), Arc::new(|_ev: UiEvent| {}));
    api.dispatch("remove_server", &[json!("2b2t.org")]).unwrap();
    api.dispatch("set_server_favorite", &[json!(b), json!(true)]).unwrap();
    assert_eq!(saved(), [("B".into(), b.clone(), true), ("A".into(), a.clone(), false)]);

    for refused in ["", "http://a.fr", "a b.fr", "a.fr:port", &b.to_uppercase()] {
        assert!(api.dispatch("add_server", &[json!("X"), json!(refused)]).is_err(), "{refused}");
    }
    assert!(api.dispatch("update_server", &[json!(a), json!("A"), json!(b)]).is_err());
    let list = api.dispatch("update_server", &[json!(b), json!("Potes"), json!(b)]).unwrap();
    assert_eq!(list[0]["name"], "Potes");
    assert_eq!(list[0]["favorite"], true);
    assert_eq!(list[0]["online"], true, "{list}");
    assert_eq!(saved()[0], ("Potes".into(), b, true));
    let _ = fs::remove_dir_all(&tmp);
}
