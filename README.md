# KZ-Luncher v2.3

<p align="center">
  <img src="frontend/assets/icon.png" alt="Logo KZ-Luncher" width="96" /><br/>
  <strong>Un launcher Minecraft natif 100 % Rust, ultra-rapide et open-source, avec son propre mod compagnon en jeu (<code>KZ-Client</code>).</strong><br/>
  Construit avec <strong>Rust</strong> (<code>tao</code> + <code>wry</code> Edge WebView2), Java 21 &amp; Fabric Loom 1.21.4.<br/>
  <a href="https://k4zoku.com/">Site K4ZOKU</a> · <a href="https://discord.com/invite/K4ZOKU">Rejoindre le Discord K4ZOKU</a>
</p>

---

## Architecture & Performances (100 % Natif Rust)

**KZ-Luncher** est entièrement développé en **Rust natif** (`rust-launcher/`), embarquant directement l'interface HTML/CSS/JS (`frontend/`) et le mod compagnon `kz-client-1.21.4.jar` (`rust-launcher/resources/`) dans un seul exécutable optimisé **`KZ-Luncher.exe`** :
- **Démarrage instantané & empreinte minimale** — Aucun runtime externe (zéro Python, zéro Node.js) ; utilise Edge WebView2 natif de Windows (`tao` + `wry` + `rust-embed`) avec mode sombre et coins arrondis Windows 11 (DWM).
- **Sécurité native** — Chiffrement des tokens via Windows DPAPI, validation HTTPS stricte, scanner heuristique de `.jar` et masquage automatique des tokens dans les logs.
- **Multi-threading natif** — Téléchargements Mojang & Modrinth vérifiés en SHA-1 en parallèle, ping serveur SLP concurrent, édition binaire NBT GZip (`level.dat`) pure Rust et Rich Presence Discord via Named Pipes Windows.

---

## Fonctionnalités principales

### Client en jeu — Mod compagnon `KZ-Client` (Fabric 1.21.4)
Déployé et synchronisé automatiquement en temps réel avec le launcher (`config/kz-client-sync.json`, zéro dépendance externe requise) :
- **Écran Titre & Menu Pause personnalisés (style Lunar Client)** — Fond crépusculaire flouté avec parallaxe, blason hexagonal `K`, boutons en verre dépoli assortis à votre thème, dock d'icônes rapide et accès direct à vos serveurs favoris.
- **Menu rapide `Shift Droit`** — Interface sombre mate avec profils (*Default, Arena PvP, Survie Chill, Stream HUD*), grille de 12 modules activables en 1 clic (*FPS, CPS G/D, Ping HUD, Keystrokes AZERTY/QWERTY, Coordonnées XYZ, Biome HUD, Durabilité Armure, Effets de Potions, Toggle Sprint, Zoom lissé `[C]`, Fullbright `[G]`, Badge KZ*).
- **Cosmétiques 3D K4ZOKU visibles en jeu (`F5` & Inventaire)** — Capes pixel-art ondulantes en 8 segments, ailes 3D extrudées animées, couronne, halo rotatif, cornes Oni, oreilles Néko, bandeau, visière, lunettes 3D, masque tactique, katana 3D, écharpe, épaulettes et auras — compatibles **Vanilla, Sodium et Iris Shaders**.
- **Commandes Solo en direct** — Jour/Nuit, Temps clair, Survie/Créatif/Aventure/Spectateur, Soin 20❤ + Faim, +30 XP et GameRules (*KeepInventory, Cycle Jour/Nuit, MobGriefing*) exécutés en direct sans quitter votre monde.

### Launcher Desktop (`KZ-Luncher`)
- **KZ Turbo (Moteur FPS & Anti-lag Stream Discord)** — Suite de 14 mods Fabric (*Fabric API, Sodium, Lithium, FerriteCore, ImmediatelyFast, Entity Culling, ModernFix, Cubes Without Borders [Plein écran sans bordure], BadOptimizations, Sodium Extra, Reese's Sodium Options, Iris Shaders, ScalableLux, Particle Core*), profils optimisés dont **`Mode Stream Discord (Anti-1 FPS)`**, patch automatique anti-freeze OpenGL (`use_no_error_g_l_context=false`, `cpu_render_ahead_limit=1`, distance d'ombres Iris optimisée) et **Generational ZGC** sur Java 21+.
- **Instances façon CurseForge** — Galerie Grille/Liste avec recherche, filtres et barre d'actions directe, et fiche détaillée complète : **Mods** (icônes & métadonnées extraites des `.jar`, activer/désactiver, mise à jour SHA-1 Modrinth en 1 clic, scanner de sécurité), **Data Packs, Resource Packs, Shaders**, **Mondes Solo** (backup `.zip` + éditeur **`Commandes Solo`** live & `level.dat` avec sauvegarde `.bak`), **Captures `F2`**, **Journaux `latest.log`** et éditeur rapide de **`options.txt`**.
- **Casier Cosmétiques 3D K4ZOKU & Garde-robe Skins** — Prévisualisation 3D interactive dans le launcher (23 accessoires 3D séparés, teinte personnalisable, tenues sauvegardées) synchronisée en direct avec Minecraft.
- **Profil style Discord (bas-gauche)** — Carte profil locale avec import d'avatar & bannière (`PNG/JPG/WEBP/GIF`), statut, tag de guilde et bio.
- **6 Thèmes complets + Mode Fluide** — *KZ Carbon, Crimson, Cobalt, Amber, Monochrome* + thème secret *Cozy Pastel* : chaque couleur adapte la palette, les arrondis, le motif Hero, la forme des particules animées et la couleur de `KZ-Client` en jeu. Interrupteur **Fluide** (0 animation) en 1 clic.
- **Modrinth Pro, Glisser-Déposer Natif & Diagnostic 1-Clic** — Badges *Installé ✓*, fiche détaillée avec galerie & sélecteur exact de version, glisser-déposer natif (`.jar`, `.zip` shaders/packs, `.mrpack`, skins `.png` 64×64), pré-vol automatique `Fabric API` avant lancement, réparation SHA-1 en 1 clic, bannière de crash actionnable + export rapport Markdown Discord, raccourcis Bureau `.lnk`, ping serveur SLP + Quick-Join, RAM Minecraft temps réel et Discord RPC.

---

## Démarrage rapide

### Prérequis
- **Windows 10 / 11** avec **Rust** (`cargo`) pour compiler depuis les sources (ou utiliser directement le pack portable `.zip`).

### Compilation & Lancement
```bash
git clone https://github.com/Nalock-dot/KZ-Luncher.git
cd KZ-Luncher/rust-launcher
cargo build --release
```
L'exécutable optimisé est généré dans `rust-launcher/target/release/KZ-Luncher.exe` (avec `WebView2Loader.dll` copié automatiquement à côté).
Double-cliquez ensuite sur **`Lancer KZ-Luncher.bat`**, ou générez un pack portable avec **`build_portable.ps1`**.

### Lancer les tests automatisés
```bash
cd rust-launcher
cargo test
```

### Recompiler le mod compagnon `KZ-Client` (Fabric 1.21.4)
```bash
cd companion-mod
./gradlew build
# Puis copier build/libs/kz-client-2.0.0.jar vers rust-launcher/resources/kz-client-1.21.4.jar
```

---

## Communauté

- Site web : https://k4zoku.com/
- Discord **K4ZOKU** : https://discord.com/invite/K4ZOKU

## Avertissement & Conformité

- **Fichiers officiels uniquement** : KZ-Luncher **n'inclut ni ne redistribue** aucun binaire, asset ou fichier protégé de Minecraft. Tous les fichiers du jeu sont téléchargés directement depuis les serveurs officiels de Mojang (`piston-meta.mojang.com` / `resources.download.minecraft.net`).
- **Compte & vérification de licence** : La connexion officielle Microsoft OAuth2 (via l'application enregistrée `KZ-Luncher` ou un Azure Client ID personnalisé dans *Paramètres*) vérifie la possession de Minecraft Java Edition via l'API Mojang. Le mode profil local/hors-ligne est destiné au développement, aux tests ou au jeu solo.
- **Projet indépendant** : KZ-Luncher est un projet open-source indépendant créé pour le plaisir et n'est ni affilié, ni approuvé, ni associé à Mojang AB ou Microsoft Corporation.

## Licence

MIT — voir [LICENSE](LICENSE).
