# KZ-Luncher v2.3.12

<p align="center">
  <img src="frontend/assets/icon.png" alt="Logo KZ-Luncher" width="96" /><br/>
  <strong>Un launcher Minecraft natif 100 % Rust, ultra-rapide et open-source, avec son propre mod compagnon en jeu (<code>KZ-Client</code>).</strong><br/>
  Construit avec <strong>Rust</strong> (<code>tao</code> + <code>wry</code> Edge WebView2), Java 21 &amp; Fabric Loom 1.21.4.<br/>
  <a href="https://github.com/Nalock-dot/KZ-Luncher/releases/latest">Télécharger la dernière version</a> · <a href="https://k4zoku.com/">Site K4ZOKU</a> · <a href="https://discord.com/invite/K4ZOKU">Rejoindre le Discord K4ZOKU</a>
</p>

---

## Architecture & Performances (100 % Natif Rust)

**KZ-Luncher** est entièrement développé en **Rust natif** (`rust-launcher/`), embarquant directement l'interface HTML/CSS/JS (`frontend/`), le mod compagnon `kz-client-1.21.4.jar` (`rust-launcher/resources/`) **et** `WebView2Loader.dll` dans un seul exécutable autonome **`KZ-Luncher.exe`** :
- **Exécutable autonome & démarrage instantané** — Aucun runtime externe (zéro Python, zéro Node.js) et aucune DLL à garder à côté de l'`.exe` ; utilise Edge WebView2 natif de Windows (`tao` + `wry` + `rust-embed`) avec mode sombre et coins arrondis Windows 11 (DWM).
- **Sécurité native** — Chiffrement des tokens Microsoft via Windows DPAPI, validation HTTPS stricte, auto-mise à jour vérifiée par `SHA256SUMS.txt`, scanner heuristique de `.jar` et masquage automatique des tokens dans les logs.
- **Multi-threading natif** — Téléchargements Mojang & Modrinth vérifiés en SHA-1 en parallèle, ping serveur SLP concurrent avec résolution DNS **SRV**, miniatures PNG streaming basse mémoire, édition binaire NBT GZip (`level.dat`) pure Rust et Rich Presence Discord via Named Pipes Windows.

---

## Fonctionnalités principales

### Client en jeu — Mod compagnon `KZ-Client` (Fabric 1.21.4)
Déployé et synchronisé automatiquement en temps réel avec le launcher (`config/kz-client-sync.json`, zéro dépendance externe requise) :
- **Écran Titre & Menu Pause personnalisés (style Lunar Client)** — Fond crépusculaire flouté avec parallaxe, blason hexagonal `K`, boutons en verre dépoli assortis à votre thème, dock d'icônes rapide et accès direct à vos serveurs favoris.
- **Menu rapide `Shift Droit` & Éditeur de HUD Drag & Drop** — Interface sombre mate avec profils (*Default, Arena PvP, Survie Chill, Stream HUD*), **éditeur visuel de HUD** (déplacement à la souris, taille à la molette `60 %–180 %`, opacité réglable, placement automatique qui esquive les barres de boss, icônes d'effets et scoreboard) et modules activables en 1 clic : *FPS, CPS G/D, Ping HUD, Keystrokes AZERTY/QWERTY, Coordonnées XYZ, Biome HUD, Boussole horizontale, Horloge/Chrono, Durabilité Armure, Effets de Potions, Toggle Sprint, Zoom lissé `[C]`, Fullbright `[G]`, Freelook 360° `[Alt Gauche]`, Crosshair+ (remplace le viseur vanilla), Waypoints Solo `[N]`, Mixeur audio rapide et Badge KZ*.
- **47 cosmétiques 3D K4ZOKU visibles en jeu (`F5` & Inventaire)** — Capes, ailes 3D, chapeaux, masques/visières, accessoires de dos et auras (dont *Jetpack, Bouclier K4ZOKU, Guitare Électrique, Casque Gamer, Masque Kitsune, Ailes Phénix, Drone, Système Solaire…*) générés depuis un pipeline 3D unifié (`tools/build-cosmetics.mjs`), teinte personnalisable et compatibles **Vanilla, Sodium et Iris Shaders** *(visibles en local en jeu)*.
- **Commandes Solo en direct** — Jour/Nuit, Temps clair, Survie/Créatif/Aventure/Spectateur, Soin 20❤ + Faim, +30 XP, gestion rapide des Waypoints et GameRules (*KeepInventory, Cycle Jour/Nuit, MobGriefing*) exécutés en direct sans quitter votre monde.

### Launcher Desktop (`KZ-Luncher`)
- **Tous les Modloaders & Instances Pro** — Support complet **Vanilla, Fabric, Quilt, NeoForge et Forge**, groupes & favoris (`★`), menu clic droit, copie des touches entre instances, import de dossiers externes (*Prism, MultiMC, Modrinth App, CurseForge*), import/export **`.mrpack`** (double-clic pris en charge), **détecteur de conflits & doublons de mods**, **auto-backup `.zip` des mondes Solo + restauration 1-clic**, options globales partagées (`options.txt`), export/import **`.kzprofile`** et **Quick Play** direct (mondes solo & serveurs).
- **Page « Serveurs » dédiée** — Liste en direct avec icône du serveur, joueurs en ligne, **vrai ping réseau**, résolution DNS **SRV** (identique à Minecraft), favoris (`★`) synchronisés avec l'accueil, copie d'adresse en 1 clic et choix de l'instance à lancer.
- **Accueil & Écosystème K4ZOKU** — Onglet **K4ZOKU** (changelogs des releases & Discord), onglet **Vidéos** connecté à la chaîne YouTube K4ZOKU, bannière d'annonces et vitrine de modpacks officiels.
- **KZ Turbo, Écran Hz & GPU dédié** — Suite de 14 mods Fabric (*Fabric API, Sodium, Lithium, FerriteCore, ImmediatelyFast, Entity Culling, ModernFix, Cubes Without Borders [Plein écran sans bordure], BadOptimizations, Sodium Extra, Reese's Sodium Options, Iris Shaders, ScalableLux, Particle Core*), profil *Fluide & Beau* calé sur la fréquence Hz de votre écran, **`Mode Stream Discord (Anti-1 FPS)`**, **Generational ZGC** sur Java 21+ et option réversible pour lancer Java sur la **carte graphique la plus puissante** (PC à double GPU).
- **Casier Cosmétiques 3D (47 objets) & Bibliothèque de Skins 3D** — Prévisualisation 3D interactive dans le launcher (cartes skins 3D retournables au survol, import par pseudo / PNG / skin actuel avec détection auto des bras larges ou fins, renommage, tri et application directe sur votre compte Microsoft).
- **Profil style Discord, 6 Thèmes & Auto-Updater sécurisé** — Carte profil bas-gauche avec switch rapide multi-comptes, import d'avatar/bannière (`PNG/JPG/WEBP/GIF`), 6 thèmes complets (*KZ Carbon, Crimson, Cobalt, Amber, Monochrome, Cozy Pastel*) + mode **Fluide**, galerie de captures `F2` accélérée, Modrinth Pro (badges *Installé ✓*, galerie & choix exact de version), glisser-déposer natif, réparation SHA-1 en 1 clic, diagnostic de crash actionnable et **mise à jour automatique vérifiée par `SHA256SUMS.txt`**.

---

## Démarrage rapide

### Télécharger (Windows 10 / 11)
Téléchargez la dernière version depuis les [GitHub Releases](https://github.com/Nalock-dot/KZ-Luncher/releases/latest) (`KZ-Luncher-v2.3.12-Windows-x64-Portable.zip` ou directement `KZ-Luncher.exe` qui fonctionne seul).  
Les versions n'étant pas encore signées, Windows SmartScreen peut afficher *« Windows a protégé votre ordinateur »* : cliquez sur **« Informations complémentaires » → « Exécuter quand même »**. Les empreintes officielles sont dans `SHA256SUMS.txt`.

### Compiler depuis les sources
Prérequis : **Windows 10 / 11** avec **Rust** (`cargo`).
```bash
git clone https://github.com/Nalock-dot/KZ-Luncher.git
cd KZ-Luncher/rust-launcher
cargo build --release
```
L'exécutable optimisé est généré dans `rust-launcher/target/release/KZ-Luncher.exe`.
Double-cliquez ensuite sur **`Lancer KZ-Luncher.bat`**, générez un pack portable avec **`build_portable.ps1`**, ou compilez l'installeur Windows avec Inno Setup (**`installer.iss`**).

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

## Code signing policy

Les versions publiées ne sont pas encore signées : la demande auprès de SignPath Foundation est en préparation. Les règles de signature, la politique de confidentialité et la désinstallation sont dans [CODE_SIGNING.md](CODE_SIGNING.md).

## Licence

MIT — voir [LICENSE](LICENSE).
