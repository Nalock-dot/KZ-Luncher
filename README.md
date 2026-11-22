# KZ-Luncher v2.0

<p align="center">
  <img src="frontend/assets/icon.png" alt="KZ-Luncher Icon" width="96" /><br/>
  <strong>A fast, matte, open-source Minecraft Launcher built with Python &amp; WebView2.</strong><br/>
  <a href="https://discord.com/invite/K4ZOKU">Join the K4ZOKU Discord</a>
</p>

---

## Highlights

- **KZ Turbo (Ultra-Fluid FPS Engine)** — 1-click optimization suite installing *Fabric API, Sodium, Lithium, FerriteCore, ImmediatelyFast, Entity Culling, ModernFix, Dynamic FPS, BadOptimizations, Sodium Extra* (built-in FPS HUD), *Reese's Sodium Options*, and *Iris Shaders*, plus tuned `options.txt` / Sodium profiles, **Generational ZGC** on Java 21+, and **Windows High CPU Priority**.
- **Unified Instance Manager** — Manage **Mods** (toggle, delete, **1-click Modrinth SHA-1 auto-updater**, heuristic security scanner), **Worlds** (view saves & **1-click `.zip` backups**), **Resource Packs & Shaders**, and a live **`options.txt` Quick Editor** per instance.
- **Full `.mrpack` Import & Export** — Install Modrinth Modpacks in 1 click, import local `.mrpack` archives, or **export your own instance as a shareable `.mrpack`**.
- **Desktop Shortcuts & Direct Launch** — Create Windows `.lnk` shortcuts per instance (`main.py --launch <id>`).
- **Live Game Telemetry & Discord RPC** — Real-time Minecraft RAM usage (`WorkingSet`) in the titlebar, pure-Python Windows Named Pipe Discord Rich Presence, and quick **Discord K4ZOKU** community link.
- **Quick-Join Featured Servers (Live SLP Ping)** — Pure-Python Minecraft Server List Ping protocol displays live player counts, ping latency (ms), favicons, and MOTDs with **1-click direct server join**.
- **Security Hardening** — Windows DPAPI token encryption, HTTPS & trusted CDN allowlisting, heuristic `.jar` mod scanner, Zip-Slip / path-traversal guards, and log token redaction.
- **Bilingual (FR / EN) & 5 Accent Themes** — Matte desktop gaming aesthetic (*KZ Carbon, Crimson, Cobalt, Amber, Monochrome*), Command Palette (`Ctrl+K`), Official Mojang News, `F2` Screenshots Gallery, Crash Analyzer, and GitHub Auto-Updater.

## Quick Start

### Prerequisites
- Python 3.12+ (Windows 10/11 recommended — uses native Edge WebView2)

### Install & Run
```bash
git clone https://github.com/Nalock-dot/KZ-Luncher.git
cd KZ-Luncher
pip install -r requirements.txt
python main.py
```
Or simply double-click **`Lancer KZ-Luncher.bat`** on Windows.

### Run Tests
```bash
python -m pytest tests -v
```

### Build a Standalone `.exe` (or Automated GitHub Release)
```bash
pip install pyinstaller
pyinstaller --noconsole --onefile --icon "frontend/assets/icon.ico" --add-data "frontend;frontend" --name "KZ-Luncher" main.py
```
Pushing any version tag (`git tag v2.0.0 && git push --tags`) automatically builds and publishes `KZ-Luncher.exe` via `.github/workflows/release.yml`.

## Community

Join the **K4ZOKU** Discord server: https://discord.com/invite/K4ZOKU

## Disclaimer & Compliance

- **Official Game Files Only**: KZ-Luncher does **not** include or redistribute any Minecraft binaries, assets, or copyrighted files. All game files are downloaded directly from Mojang's official servers (`piston-meta.mojang.com` / `resources.download.minecraft.net`).
- **Account & License Verification**: Official Microsoft OAuth2 login verifies Minecraft Java Edition ownership directly through Mojang's profile API. The built-in local/offline profile mode is intended strictly for **local mod development, testing, or offline play by licensed owners**—not for bypassing authentication.
- **Not Affiliated**: KZ-Luncher is an independent open-source project and is not affiliated with, endorsed by, or associated with Mojang AB or Microsoft Corporation.

## License

MIT — see [LICENSE](LICENSE).
