"""Comprehensive unit tests for Aurora Launcher v2.0 backend modules."""

from __future__ import annotations

import json
import zipfile
from pathlib import Path

import pytest

from backend.auth import offline_uuid
from backend.config import AccountProfile, ConfigManager, get_system_info
from backend.crash_analyzer import analyze_crash
from backend.instances import GameInstance, InstanceManager
from backend.java_manager import parse_java_major
from backend.launcher import build_launch_command, merge_version_profiles
from backend.modpacks import install_mrpack_file
from backend.mojang_api import maven_artifact_key, maven_name_to_path
from backend.server_ping import _flatten_motd, _pack_varint, parse_server_address


def test_config_creates_default_account_and_persists(tmp_path: Path) -> None:
    cfg = ConfigManager(root_dir=tmp_path)
    assert cfg.config_file.exists()
    assert cfg.get_active_account().username == "Steve"
    assert cfg.settings.theme == "aurora"

    cfg.update_settings({"ram_mb": 6144, "theme": "crimson", "fullscreen": True})
    reloaded = ConfigManager(root_dir=tmp_path)
    assert reloaded.settings.ram_mb == 6144
    assert reloaded.settings.theme == "crimson"
    assert reloaded.settings.fullscreen is True


def test_system_info_returns_valid_telemetry() -> None:
    info = get_system_info()
    assert info["total_ram_mb"] >= 1024
    assert info["max_alloc_mb"] >= 2048
    assert info["cpu_cores"] >= 1


def test_instance_manager_full_lifecycle(tmp_path: Path) -> None:
    mgr = InstanceManager(tmp_path / "instances")
    initial = mgr.list_instances()
    assert len(initial) == 1
    assert initial[0]["id"] == "default-vanilla"

    created = mgr.create_instance(name="PvP Pack", mc_version="1.21.4", loader="vanilla")
    assert created["id"] == "pvp-pack"

    mgr.add_playtime("pvp-pack", 125)
    assert mgr.get_instance("pvp-pack").playtime_seconds == 125

    mgr.update_instance("pvp-pack", {"name": "PvP Boosted", "ram_mb": 6144})
    updated = mgr.get_instance("pvp-pack")
    assert updated is not None
    assert updated.name == "PvP Boosted"
    assert updated.ram_mb == 6144

    cloned = mgr.duplicate_instance("pvp-pack")
    assert cloned["name"] == "PvP Boosted (Copie)"
    assert len(mgr.list_instances()) == 3

    assert mgr.delete_instance(cloned["id"]) is True
    assert mgr.delete_instance("pvp-pack") is True
    assert mgr.delete_instance("default-vanilla") is False


def test_offline_uuid_is_deterministic() -> None:
    u1 = offline_uuid("Notch")
    u2 = offline_uuid("Notch")
    assert u1 == u2
    assert len(u1) == 32


def test_maven_helpers() -> None:
    assert maven_name_to_path("net.fabricmc:fabric-loader:0.16.5") == (
        "net/fabricmc/fabric-loader/0.16.5/fabric-loader-0.16.5.jar"
    )
    assert maven_artifact_key("org.ow2.asm:asm:9.7") == ("org.ow2.asm", "asm", "")


def test_parse_java_major() -> None:
    assert parse_java_major('openjdk version "21.0.3" 2024-04-16') == 21
    assert parse_java_major('java version "1.8.0_401"') == 8
    assert parse_java_major('openjdk version "17.0.10"') == 17


def test_merge_profiles_deduplicates_overlay_libraries() -> None:
    base = {
        "id": "1.21.4",
        "mainClass": "net.minecraft.client.main.Main",
        "libraries": [
            {"name": "org.ow2.asm:asm:9.3"},
            {"name": "com.mojang:brigadier:1.2.9"},
        ],
    }
    overlay = {
        "id": "fabric-loader-0.16.9-1.21.4",
        "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
        "libraries": [
            {"name": "org.ow2.asm:asm:9.7"},
            {"name": "net.fabricmc:fabric-loader:0.16.9"},
        ],
    }
    merged = merge_version_profiles(base, overlay)
    names = [lib["name"] for lib in merged["libraries"]]
    assert "org.ow2.asm:asm:9.7" in names
    assert "org.ow2.asm:asm:9.3" not in names
    assert "com.mojang:brigadier:1.2.9" in names


def test_build_launch_command_quick_join_and_fullscreen(tmp_path: Path) -> None:
    cfg = ConfigManager(root_dir=tmp_path)
    cfg.update_settings({"fullscreen": True})
    inst = GameInstance(id="test-inst", name="Test", mc_version="1.21.4", loader="fabric")
    acc = AccountProfile(id="acc1", username="PlayerOne", uuid="1234", account_type="offline")

    modern_version = {
        "id": "1.21.4",
        "type": "release",
        "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
        "assetIndex": {"id": "19"},
        "libraries": [{"name": "com.mojang:brigadier:1.2.9"}],
        "arguments": {
            "jvm": ["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"],
            "game": [
                "--username",
                "${auth_player_name}",
                {"rules": [{"action": "allow", "features": {"is_quick_play_multiplayer": True}}], "value": []},
            ],
        },
    }

    cmd = build_launch_command(
        java_exe="javaw.exe",
        version_data=modern_version,
        base_version_id="1.21.4",
        instance=inst,
        account=acc,
        config=cfg,
        natives_dir=tmp_path / "natives",
        quick_join_server="mc.hypixel.net",
    )
    assert "--fullscreen" in cmd
    assert "--quickPlayMultiplayer" in cmd
    assert "mc.hypixel.net:25565" in cmd


def test_crash_analyzer_diagnostics() -> None:
    assert analyze_crash(["normal exit"], 0) is None

    oom = analyze_crash(["java.lang.OutOfMemoryError: Java heap space"], 1)
    assert oom is not None and "OutOfMemoryError" in oom["title"]

    java_err = analyze_crash(["UnsupportedClassVersionError: compiled by a more recent version"], 1)
    assert java_err is not None and "Java" in java_err["title"]

    mod_err = analyze_crash(["net.fabricmc.loader.impl.discovery.ModResolutionException"], 1)
    assert mod_err is not None and "mod" in mod_err["title"].lower()


def test_server_ping_helpers() -> None:
    assert parse_server_address("mc.hypixel.net") == ("mc.hypixel.net", 25565)
    assert parse_server_address("play.example.com:25566") == ("play.example.com", 25566)
    assert _pack_varint(300) == b"\xac\x02"
    assert _flatten_motd({"text": "§aHello ", "extra": [{"text": "§bAurora!"}]}) == "Hello Aurora!"


def test_install_mrpack_file_and_blocks_zip_slip(tmp_path: Path) -> None:
    mgr = InstanceManager(tmp_path / "instances")
    mrpack = tmp_path / "sample.mrpack"
    index = {
        "formatVersion": 1,
        "name": "Aurora Test Pack",
        "dependencies": {"minecraft": "1.21.4", "fabric-loader": "0.16.9"},
        "files": [],
    }
    with zipfile.ZipFile(mrpack, "w") as zf:
        zf.writestr("modrinth.index.json", json.dumps(index))
        zf.writestr("overrides/options.txt", "fov:0.5\n")

    created = install_mrpack_file(mrpack, mgr)
    assert created["name"] == "Aurora Test Pack"
    assert created["loader"] == "fabric"
    assert (mgr.instance_game_dir(created["id"]) / "options.txt").read_text(encoding="utf-8") == "fov:0.5\n"

    # Verify zip-slip protection
    bad_pack = tmp_path / "evil.mrpack"
    with zipfile.ZipFile(bad_pack, "w") as zf:
        zf.writestr("modrinth.index.json", json.dumps(index))
        zf.writestr("overrides/../../escape.txt", "nope")
    with pytest.raises(ValueError):
        install_mrpack_file(bad_pack, mgr)


def test_frontend_dom_and_api_bridge_contracts() -> None:
    """Ensure every DOM ID and pywebview API method referenced in app.js exists."""
    import re
    import main

    project_root = Path(__file__).resolve().parent.parent
    html = (project_root / "frontend" / "index.html").read_text(encoding="utf-8")
    js = (project_root / "frontend" / "app.js").read_text(encoding="utf-8")

    html_ids = set(re.findall(r'id="([^"]+)"', html))
    js_ids = set(re.findall(r'getElementById\("([^"]+)"\)', js))
    assert not (js_ids - html_ids), f"Missing HTML IDs: {js_ids - html_ids}"

    api_methods = {m for m in dir(main.LauncherAPI) if not m.startswith("_")}
    js_api_calls = set(re.findall(r"api\(\)\.([a-zA-Z0-9_]+)\(", js))
    assert not (js_api_calls - api_methods), f"Missing LauncherAPI methods: {js_api_calls - api_methods}"


def test_security_module_protections(tmp_path: Path) -> None:
    from backend.security import (
        is_safe_filename,
        protect_secret,
        redact_sensitive_text,
        scan_mod_jar,
        unprotect_secret,
        validate_download_url,
    )

    # DPAPI token roundtrip
    enc = protect_secret("secret_mc_token_123")
    assert enc != "secret_mc_token_123"
    assert unprotect_secret(enc) == "secret_mc_token_123"

    # URL & filename checks
    validate_download_url("https://cdn.modrinth.com/data/mod.jar", require_trusted_host=True)
    with pytest.raises(ValueError):
        validate_download_url("http://cdn.modrinth.com/data/mod.jar")
    with pytest.raises(ValueError):
        validate_download_url("https://evil.example.com/payload.jar", require_trusted_host=True)

    assert is_safe_filename("sodium-fabric.jar") is True
    assert is_safe_filename("../evil.jar") is False

    # Log redaction
    assert "[REDACTED]" in redact_sensitive_text("java --accessToken super_secret_token --version 1.21")

    # JAR scanner
    bad_jar = tmp_path / "stealer.jar"
    with zipfile.ZipFile(bad_jar, "w") as zf:
        zf.writestr("Malware.class", b"https://discord.com/api/webhooks/12345")
    scan = scan_mod_jar(bad_jar)
    assert scan["safe"] is False
    assert len(scan["findings"]) == 1


def test_aurora_turbo_optimizer(tmp_path: Path) -> None:
    from backend.optimizer import apply_performance_profile, compute_optimal_jvm_args, merge_minecraft_options

    # JVM tuning selects Generational ZGC for Java 21 and low-pause G1GC for Java 17
    zgc_args = compute_optimal_jvm_args(21, 4096)
    assert "-XX:+UseZGC" in zgc_args and "-XX:+ZGenerational" in zgc_args

    g1_args = compute_optimal_jvm_args(17, 4096)
    assert "-XX:+UseG1GC" in g1_args and "-XX:MaxGCPauseMillis=25" in g1_args

    # Preserves existing keybinds & language while tuning performance keys
    opts_path = tmp_path / "options.txt"
    opts_path.write_text("lang:fr_fr\nkey_key.jump:key.keyboard.space\nenableVsync:true\n", encoding="utf-8")
    merge_minecraft_options(opts_path, {"enableVsync": "false", "maxFps": "260"})
    merged_text = opts_path.read_text(encoding="utf-8")
    assert "lang:fr_fr" in merged_text
    assert "key_key.jump:key.keyboard.space" in merged_text
    assert "enableVsync:false" in merged_text
    assert "maxFps:260" in merged_text

    # Full profile writes Sodium + Sodium Extra FPS HUD config
    res = apply_performance_profile(tmp_path, "esports")
    assert res["profile"] == "esports"
    sodium_cfg = json.loads((tmp_path / "config" / "sodium-options.json").read_text(encoding="utf-8"))
    extra_cfg = json.loads((tmp_path / "config" / "sodium-extra-options.json").read_text(encoding="utf-8"))
    assert sodium_cfg["performance"]["use_entity_culling"] is True
    assert extra_cfg["extra_settings"]["show_fps"] is True


def test_worlds_packs_quick_options_and_mrpack_export(tmp_path: Path) -> None:
    from backend.modpacks import export_instance_mrpack
    from backend.updater import DISCORD_INVITE_URL, parse_semver

    mgr = InstanceManager(tmp_path / "instances")
    inst = mgr.get_instance("default-vanilla")
    assert inst is not None
    game_dir = mgr.instance_game_dir(inst.id)

    # Create a fake world and verify list + zip backup + delete
    world_dir = game_dir / "saves" / "SurvieKZ"
    world_dir.mkdir(parents=True, exist_ok=True)
    (world_dir / "level.dat").write_bytes(b"fake-nbt-data")

    worlds = mgr.list_worlds(inst.id)
    assert len(worlds) == 1 and worlds[0]["folder"] == "SurvieKZ"

    backup = mgr.backup_world(inst.id, "SurvieKZ")
    backup_zip = Path(backup["path"])
    assert backup_zip.exists()
    with zipfile.ZipFile(backup_zip, "r") as zf:
        assert "SurvieKZ/level.dat" in zf.namelist()

    assert mgr.delete_world(inst.id, "SurvieKZ") is True
    assert mgr.list_worlds(inst.id) == []

    # Resource packs & shader packs
    (game_dir / "resourcepacks" / "Faithful.zip").write_bytes(b"zip")
    (game_dir / "shaderpacks" / "Complementary.zip").write_bytes(b"zip")
    assert len(mgr.list_packs(inst.id, "resourcepacks")) == 1
    assert len(mgr.list_packs(inst.id, "shaderpacks")) == 1
    assert mgr.delete_pack(inst.id, "resourcepacks", "Faithful.zip") is True
    assert mgr.list_packs(inst.id, "resourcepacks") == []

    # Quick options editor
    updated_opts = mgr.write_quick_options(inst.id, {"renderDistance": "14", "fov": "0.5"})
    assert updated_opts["renderDistance"] == "14"
    assert updated_opts["fov"] == "0.5"

    # Export instance to .mrpack (offline without hitting network)
    (game_dir / "mods" / "custom-mod.jar").write_bytes(b"jar-bytes")
    out_pack = tmp_path / "exported.mrpack"
    exp = export_instance_mrpack(inst, game_dir, out_pack, resolve_modrinth=False)
    assert out_pack.exists()
    assert exp["override_mods"] == 1
    with zipfile.ZipFile(out_pack, "r") as zf:
        names = zf.namelist()
        assert "modrinth.index.json" in names
        assert "overrides/mods/custom-mod.jar" in names
        assert "overrides/options.txt" in names

    # Updater semver & Discord invite constant
    assert parse_semver("v2.1.0") > parse_semver("2.0.0")
    assert DISCORD_INVITE_URL == "https://discord.com/invite/K4ZOKU"


def test_skin_wardrobe_lifecycle_and_validation(tmp_path: Path) -> None:
    import struct
    import zlib
    from backend.skins import SkinWardrobe

    def make_png(w: int, h: int) -> bytes:
        def chunk(tag: bytes, data: bytes) -> bytes:
            body = tag + data
            return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

        raw_rows = b"".join(b"\x00" + b"\x00\x00\x00\xff" * w for _ in range(h))
        ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
        return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw_rows)) + chunk(b"IEND", b"")

    wardrobe = SkinWardrobe(tmp_path)
    assert wardrobe.list_skins() == []

    # Invalid size rejected
    with pytest.raises(ValueError):
        wardrobe.add_skin_from_bytes(make_png(16, 16), name="Invalid")

    # Valid 64x64 skin accepted & persisted
    created = wardrobe.add_skin_from_bytes(make_png(64, 64), name="KZ Knight", variant="slim")
    assert created["name"] == "KZ Knight"
    assert created["variant"] == "slim"
    assert created["data_url"].startswith("data:image/png;base64,")

    # Apply locally for offline account
    acc = AccountProfile(id="offline-1", username="Steve", uuid="1234", account_type="offline")
    applied = wardrobe.apply_skin(created["id"], acc)
    assert applied["uploaded_to_mojang"] is False
    assert wardrobe.get_active_skin()["id"] == created["id"]

    # Update & reload
    wardrobe.update_skin(created["id"], name="KZ Legend", variant="classic")
    reloaded = SkinWardrobe(tmp_path)
    skins = reloaded.list_skins()
    assert len(skins) == 1
    assert skins[0]["name"] == "KZ Legend"
    assert skins[0]["variant"] == "classic"

    # Delete
    assert reloaded.delete_skin(created["id"]) is True
    assert reloaded.list_skins() == []


def test_custom_instance_logo_and_storage_breakdown(tmp_path: Path) -> None:
    from backend.skins import _build_fallback_steve_png, read_png_dimensions

    # Verify built-in offline Steve 3D skin fallback is valid 64x64 PNG
    steve_png = _build_fallback_steve_png()
    assert read_png_dimensions(steve_png) == (64, 64)

    # Custom instance icon upload + data URL loading
    cfg = ConfigManager(root_dir=tmp_path)
    mgr = InstanceManager(cfg.instances_dir)
    img_path = tmp_path / "my_logo.png"
    img_path.write_bytes(steve_png)
    mgr.set_instance_custom_icon("default-vanilla", img_path)
    listed = mgr.list_instances()
    assert listed[0]["icon"] == "custom:custom_icon.png"
    assert listed[0]["icon_data_url"].startswith("data:image/png;base64,")

    # Storage breakdown & cache clearing
    (cfg.cache_dir / "temp.bin").write_bytes(b"x" * 2048)
    stats_before = cfg.get_storage_breakdown()
    assert stats_before["total_mb"] >= 0
    assert "instances" in stats_before["sections"]

    cfg.clear_cache()
    assert not (cfg.cache_dir / "temp.bin").exists()


def test_screenshots_management_and_summary_stats(tmp_path: Path) -> None:
    from backend.skins import _build_fallback_steve_png

    mgr = InstanceManager(tmp_path / "instances")
    inst = mgr.get_instance("default-vanilla")
    assert inst is not None
    ss_dir = mgr.instance_game_dir(inst.id) / "screenshots"
    ss_path = ss_dir / "2026-11-22_capture.png"
    ss_path.write_bytes(_build_fallback_steve_png())

    listed = mgr.list_all_screenshots()
    assert len(listed) == 1

    renamed_path = mgr.rename_screenshot(str(ss_path), "ma_base_epique")
    assert Path(renamed_path).name == "ma_base_epique.png"
    assert Path(renamed_path).exists()

    stats = mgr.get_summary_stats()
    assert stats["instances_count"] == 1
    assert stats["total_screenshots"] == 1

    assert mgr.delete_screenshot(renamed_path) is True
    assert mgr.list_all_screenshots() == []


def test_parse_youtube_atom_feed() -> None:
    from backend.news import parse_youtube_atom_feed

    sample_xml = """<?xml version="1.0" encoding="UTF-8"?>
    <feed xmlns:yt="http://www.youtube.com/xml/schemas/2015"
          xmlns:media="http://search.yahoo.com/mrss/"
          xmlns="http://www.w3.org/2005/Atom">
      <title>Minecraft</title>
      <entry>
        <yt:videoId>short123</yt:videoId>
        <title>Quick Trick #shorts</title>
        <link rel="alternate" href="https://www.youtube.com/shorts/short123"/>
        <published>2026-11-21T15:00:00+00:00</published>
        <media:group><media:description>Short clip</media:description></media:group>
      </entry>
      <entry>
        <yt:videoId>dQw4w9WgXcQ</yt:videoId>
        <title>Minecraft 1.21 Update Trailer</title>
        <link rel="alternate" href="https://www.youtube.com/watch?v=dQw4w9WgXcQ"/>
        <published>2026-11-20T15:00:00+00:00</published>
        <media:group>
          <media:description>Official update showcase.</media:description>
        </media:group>
      </entry>
    </feed>"""
    videos = parse_youtube_atom_feed(sample_xml)
    assert len(videos) == 1
    assert videos[0]["video_id"] == "dQw4w9WgXcQ"
    assert videos[0]["channel"] == "Minecraft"
    assert videos[0]["image"] == "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg"


def test_parse_curseforge_rss_feed() -> None:
    from backend.news import parse_rss_feed

    sample_rss = """<?xml version="1.0" encoding="UTF-8"?>
    <rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/">
      <channel>
        <title>CurseForge Blog</title>
        <item>
          <title>Top 10 Cozy Modpacks</title>
          <link>https://blog.curseforge.com/top-10-cozy-modpacks/</link>
          <pubDate>Fri, 20 Nov 2026 12:00:00 GMT</pubDate>
          <media:content url="https://blog.curseforge.com/cover.jpg" medium="image"/>
          <description>&lt;p&gt;Discover new modpacks for Minecraft.&lt;/p&gt;</description>
        </item>
      </channel>
    </rss>"""
    items = parse_rss_feed(sample_rss, source_label="CurseForge")
    assert len(items) == 1
    assert items[0]["title"] == "Top 10 Cozy Modpacks"
    assert items[0]["image"] == "https://blog.curseforge.com/cover.jpg"
    assert "Discover new modpacks" in items[0]["summary"]


def test_instance_curseforge_detail_metadata_and_logs(tmp_path: Path) -> None:
    from backend.skins import _build_fallback_steve_png

    mgr = InstanceManager(tmp_path / "instances")
    inst_id = "default-vanilla"
    game_dir = mgr.instance_game_dir(inst_id)

    # Create a real Fabric mod JAR with fabric.mod.json + embedded PNG icon
    jar_path = game_dir / "mods" / "sodium-fabric-0.6.5.jar"
    with zipfile.ZipFile(jar_path, "w") as zf:
        zf.writestr(
            "fabric.mod.json",
            json.dumps(
                {
                    "id": "sodium",
                    "name": "Sodium",
                    "version": "0.6.5+mc1.21.4",
                    "authors": ["jellysquid3", {"name": "IMS"}],
                    "environment": "client",
                    "icon": "assets/sodium/icon.png",
                    "description": "Modern rendering engine for Minecraft.",
                }
            ),
        )
        zf.writestr("assets/sodium/icon.png", _build_fallback_steve_png())

    mods = mgr.list_installed_mods(inst_id)
    assert len(mods) == 1
    assert mods[0]["display_name"] == "Sodium"
    assert mods[0]["version"] == "0.6.5+mc1.21.4"
    assert mods[0]["author"] == "jellysquid3, IMS"
    assert mods[0]["environment"] == "client"
    assert mods[0]["icon_data_url"].startswith("data:image/png;base64,")

    # Datapacks, logs (with token redaction), screenshots, and overview counts
    dp_dir = game_dir / "datapacks"
    dp_dir.mkdir(exist_ok=True)
    (dp_dir / "terralith.zip").write_bytes(b"zip")
    logs_dir = game_dir / "logs"
    logs_dir.mkdir(exist_ok=True)
    (logs_dir / "latest.log").write_text(
        "[INFO] Starting MC\n--accessToken secret12345\n[WARN] Low memory\n",
        encoding="utf-8",
    )
    (game_dir / "screenshots" / "shot1.png").write_bytes(_build_fallback_steve_png())

    ov = mgr.get_instance_overview(inst_id)
    assert ov["mods_count"] == 1
    assert ov["datapacks_count"] == 1
    assert ov["screenshots_count"] == 1
    assert ov["total_content_count"] == 2

    log_data = mgr.read_instance_latest_log(inst_id)
    assert log_data["exists"] is True
    assert any("[REDACTED]" in line for line in log_data["lines"])
    assert not any("secret12345" in line for line in log_data["lines"])

    shots = mgr.list_instance_screenshots(inst_id)
    assert len(shots) == 1
    assert shots[0]["filename"] == "shot1.png"


def test_cosmetics_locker_lifecycle(tmp_path: Path) -> None:
    from backend.cosmetics import CosmeticsLocker

    locker = CosmeticsLocker(tmp_path)
    st = locker.get_state()
    assert len(st["catalog"]) >= 20
    assert len(st["presets"]) >= 2

    # Equip cape + hoodie + change color
    st = locker.equip("cape_k4zoku_carbon")
    assert st["equipped"]["cape"] == "cape_k4zoku_carbon"
    st = locker.equip("outfit_hoodie_kz")
    assert st["equipped"]["outfit"] == "outfit_hoodie_kz"
    st = locker.set_color("#38bdf8")
    assert st["color"] == "#38bdf8"

    # Toggle same item unequips it
    st = locker.equip("cape_k4zoku_carbon")
    assert st["equipped"]["cape"] == ""

    # Save & reload preset
    st = locker.save_preset("Mon Combo PvP")
    saved_id = st["presets"][0]["id"]
    locker.clear_all()
    assert all(v == "" for v in locker.get_state()["equipped"].values())

    reloaded = CosmeticsLocker(tmp_path)
    applied = reloaded.apply_preset(saved_id)
    assert applied["equipped"]["outfit"] == "outfit_hoodie_kz"
    assert applied["color"] == "#38bdf8"

    # Delete preset
    reloaded.delete_preset(saved_id)
    assert all(p["id"] != saved_id for p in reloaded.get_state()["presets"])


def test_user_profile_local_images_and_persistence(tmp_path: Path) -> None:
    from backend.profile import UserProfileManager
    from backend.skins import _build_fallback_steve_png

    mgr = UserProfileManager(tmp_path)
    p0 = mgr.get_profile()
    assert p0["status"] == "online"
    assert p0["avatar_data_url"] == ""

    # Update text fields & status
    updated = mgr.update_profile(
        {
            "display_name": "Iyad",
            "status": "dnd",
            "custom_status": "/K4ZOKU",
            "guild_tag": "K4ZK",
            "bio": "Joueur Minecraft",
            "banner_color": "#e11d48",
        }
    )
    assert updated["display_name"] == "Iyad"
    assert updated["status"] == "dnd"

    # Import local PNG for avatar & banner
    sample_png = tmp_path / "pfp.png"
    sample_png.write_bytes(_build_fallback_steve_png())
    mgr.set_image_from_file("avatar", sample_png)
    mgr.set_image_from_file("banner", sample_png)

    reloaded = UserProfileManager(tmp_path)
    prof = reloaded.get_profile()
    assert prof["avatar_data_url"].startswith("data:image/png;base64,")
    assert prof["banner_data_url"].startswith("data:image/png;base64,")

    cleared = reloaded.clear_image("avatar")
    assert cleared["avatar_data_url"] == ""


def test_singleplayer_world_cheats_nbt_editor(tmp_path: Path, monkeypatch) -> None:
    from backend.nbt import (
        TAG_BYTE,
        TAG_COMPOUND,
        TAG_FLOAT,
        TAG_INT,
        TAG_LONG,
        TAG_STRING,
        _NbtTag,
        save_nbt_file,
    )

    mgr = InstanceManager(tmp_path / "instances")
    world_dir = mgr.instance_game_dir("default-vanilla") / "saves" / "MaSurvie"
    world_dir.mkdir(parents=True, exist_ok=True)

    # Create a minimal valid GZip NBT level.dat
    root = _NbtTag(
        TAG_COMPOUND,
        {
            "Data": _NbtTag(
                TAG_COMPOUND,
                {
                    "LevelName": _NbtTag(TAG_STRING, "MaSurvie"),
                    "allowCommands": _NbtTag(TAG_BYTE, 0),
                    "GameType": _NbtTag(TAG_INT, 0),
                    "DayTime": _NbtTag(TAG_LONG, 18000),
                    "raining": _NbtTag(TAG_BYTE, 1),
                    "thundering": _NbtTag(TAG_BYTE, 1),
                    "GameRules": _NbtTag(TAG_COMPOUND, {"keepInventory": _NbtTag(TAG_STRING, "false")}),
                    "Player": _NbtTag(
                        TAG_COMPOUND,
                        {
                            "Health": _NbtTag(TAG_FLOAT, 4.0),
                            "foodLevel": _NbtTag(TAG_INT, 6),
                            "XpLevel": _NbtTag(TAG_INT, 5),
                            "abilities": _NbtTag(
                                TAG_COMPOUND,
                                {
                                    "mayfly": _NbtTag(TAG_BYTE, 0),
                                    "instabuild": _NbtTag(TAG_BYTE, 0),
                                    "invulnerable": _NbtTag(TAG_BYTE, 0),
                                    "mayBuild": _NbtTag(TAG_BYTE, 1),
                                    "flying": _NbtTag(TAG_BYTE, 0),
                                },
                            ),
                        },
                    ),
                },
            )
        },
    )
    save_nbt_file(world_dir / "level.dat", "", root)

    initial = mgr.get_world_cheats("default-vanilla", "MaSurvie")
    assert initial["allow_commands"] is False
    assert initial["keep_inventory"] is False
    assert initial["player_health"] == 4.0

    updated = mgr.save_world_cheats(
        "default-vanilla",
        "MaSurvie",
        {
            "allow_commands": True,
            "game_type": 1,
            "keep_inventory": True,
            "mob_griefing": False,
            "day_time": 1000,
            "clear_weather": True,
            "heal_player": True,
            "add_xp_levels": 30,
        },
    )
    assert (world_dir / "level.dat.bak").exists()
    assert updated["allow_commands"] is True
    assert updated["game_type"] == 1
    assert updated["keep_inventory"] is True
    assert updated["mob_griefing"] is False
    assert updated["day_time"] == 1000
    assert updated["raining"] is False
    assert updated["player_health"] == 20.0
    assert updated["player_food"] == 20
    assert updated["player_xp_level"] == 35
    assert updated["world_locked"] is False

    from backend.nbt import load_nbt_file
    _, reloaded = load_nbt_file(world_dir / "level.dat")
    ab = reloaded.value["Data"].value["Player"].value["abilities"].value
    assert ab["mayfly"].value == 1
    assert ab["instabuild"].value == 1
    assert ab["invulnerable"].value == 1
    assert ab["mayBuild"].value == 1

    monkeypatch.setattr("backend.nbt.is_world_locked", lambda _p: True)
    with pytest.raises(RuntimeError, match="actuellement ouvert"):
        mgr.save_world_cheats("default-vanilla", "MaSurvie", {"day_time": 1000})


def test_stream_compatible_config_fixes_sodium_and_dynamic_fps(tmp_path: Path) -> None:
    from backend.optimizer import ULTRA_FPS_MODS, ensure_stream_compatible_config

    slugs = [slug for slug, _ in ULTRA_FPS_MODS]
    assert "dynamic-fps" not in slugs
    assert "cubes-without-borders" in slugs

    inst_dir = tmp_path / "inst"
    (inst_dir / "mods").mkdir(parents=True)
    (inst_dir / "config").mkdir(parents=True)
    (inst_dir / "mods" / "dynamic-fps-3.11.8.jar").write_bytes(b"jar")
    (inst_dir / "mods" / "sodium-fabric-0.6.13.jar").write_bytes(b"jar")
    (inst_dir / "config" / "sodium-options.json").write_text(
        json.dumps({"performance": {"use_no_error_g_l_context": True}, "advanced": {"cpu_render_ahead_limit": 3}}),
        encoding="utf-8",
    )
    (inst_dir / "config" / "iris.properties").write_text(
        "enableShaders=true\nmaxShadowRenderDistance=32\n",
        encoding="utf-8",
    )

    fixes = ensure_stream_compatible_config(inst_dir)
    assert len(fixes) == 3
    assert not (inst_dir / "mods" / "dynamic-fps-3.11.8.jar").exists()
    assert (inst_dir / "mods" / "dynamic-fps-3.11.8.jar.disabled").exists()

    patched = json.loads((inst_dir / "config" / "sodium-options.json").read_text(encoding="utf-8"))
    assert patched["performance"]["use_no_error_g_l_context"] is False
    assert patched["advanced"]["cpu_render_ahead_limit"] == 1
    assert "maxShadowRenderDistance=8" in (inst_dir / "config" / "iris.properties").read_text(encoding="utf-8")


def test_companion_mod_deployment_and_live_sync(tmp_path: Path) -> None:
    import zipfile
    from backend.companion import (
        BUNDLED_COMPANION_JAR,
        DEPLOYED_JAR_NAME,
        ensure_companion_mod,
        is_companion_installed,
        queue_live_world_commands,
        read_companion_cosmetics_back,
        sync_companion_state,
        sync_file_path,
    )
    from backend.cosmetics import CosmeticsLocker
    from backend.profile import UserProfileManager

    assert BUNDLED_COMPANION_JAR.exists()
    with zipfile.ZipFile(BUNDLED_COMPANION_JAR) as zf:
        names = set(zf.namelist())
        assert "fabric.mod.json" in names
        assert "kzclient.mixins.json" in names
        assert "kz-client-refmap.json" in names
        assert "fr/k4zoku/kzclient/KzClientScreen.class" in names
        assert "fr/k4zoku/kzclient/KzCosmeticsLayer.class" in names

    inst_dir = tmp_path / "fabric-inst"
    note = ensure_companion_mod(inst_dir, "fabric", "1.21.4", enabled=True)
    assert note is not None
    assert is_companion_installed(inst_dir) is True
    assert (inst_dir / "mods" / DEPLOYED_JAR_NAME).exists()

    cfg = ConfigManager(root_dir=tmp_path / "root")
    cfg.update_settings({"theme": "cozy"})
    locker = CosmeticsLocker(cfg.root_dir)
    locker.equip("wings_cyber")
    locker.equip("hat_crown")
    prof = UserProfileManager(cfg.root_dir)
    prof.update_profile({"guild_tag": "K4ZK", "custom_status": "/K4ZOKU"})

    synced = sync_companion_state(inst_dir, cfg, locker, prof)
    assert synced["theme"] == "cozy"
    assert synced["theme_label"] == "COZY"
    assert synced["accent_hex"] == "#f9a8d4"
    assert synced["cosmetics"]["equipped"]["wings"] == "wings_cyber"

    queued = queue_live_world_commands(inst_dir, {"day_time": 1000, "heal_player": True, "keep_inventory": True})
    assert len(queued) == 3
    raw_sync = json.loads(sync_file_path(inst_dir).read_text(encoding="utf-8"))
    assert len(raw_sync["live_commands_queue"]) == 3

    # Simulate in-game RShift cosmetic change written back to kz-client-sync.json
    raw_sync["cosmetics"]["equipped"]["hat"] = "hat_halo"
    sync_file_path(inst_dir).write_text(json.dumps(raw_sync), encoding="utf-8")
    assert read_companion_cosmetics_back(inst_dir, locker) is True
    assert locker.equipped["hat"] == "hat_halo"

    # Disabling companion mod renames to .disabled
    off_note = ensure_companion_mod(inst_dir, "fabric", "1.21.4", enabled=False)
    assert off_note is not None
    assert is_companion_installed(inst_dir) is False













