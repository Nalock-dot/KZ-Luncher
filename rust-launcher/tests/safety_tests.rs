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
