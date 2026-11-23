# KZ-Luncher v2.0

<p align="center">
  <img src="frontend/assets/icon.png" alt="Logo KZ-Luncher" width="96" /><br/>
  <strong>Un launcher Minecraft rapide, sobre et open-source conçu avec Python &amp; WebView2.</strong><br/>
  <a href="https://discord.com/invite/K4ZOKU">Rejoindre le Discord K4ZOKU</a>
</p>

---

## Fonctionnalités principales

- **KZ Turbo (Moteur FPS Ultra-Fluide)** — Suite d'optimisation en 1 clic installant *Fabric API, Sodium, Lithium, FerriteCore, ImmediatelyFast, Entity Culling, ModernFix, Dynamic FPS, BadOptimizations, Sodium Extra* (HUD FPS intégré), *Reese's Sodium Options* et *Iris Shaders*, avec profils `options.txt` / Sodium optimisés, **Generational ZGC** sur Java 21+ et mode **Fluide** (0 animation) pour le stream.
- **Gestionnaire d'instances unifié** — Gérez vos **Mods** (activer/désactiver, supprimer, **mise à jour SHA-1 Modrinth en 1 clic**, scanner de sécurité heuristique), **Mondes** (liste des sauvegardes & **backup `.zip` en 1 clic**), **Packs de ressources & Shaders**, et un éditeur rapide de **`options.txt`** par instance.
- **Import & Export `.mrpack` complet** — Installez des Modpacks Modrinth en 1 clic, importez des archives `.mrpack` locales ou **exportez votre propre instance en `.mrpack`**.
- **Raccourcis Bureau & Lancement direct** — Créez des raccourcis Windows `.lnk` par instance (`main.py --launch <id>`).
- **Télémétrie en direct & Discord RPC** — Affichage en temps réel de la RAM utilisée par Minecraft (`WorkingSet`) dans la barre de titre, Discord Rich Presence natif Windows et lien direct vers la communauté **Discord K4ZOKU**.
- **Serveurs Quick-Join (Ping SLP en direct)** — Protocole Minecraft Server List Ping intégré affichant joueurs en ligne, latence (ms), icône et MOTD avec **connexion directe au serveur en 1 clic**.
- **Sécurité renforcée** — Chiffrement des tokens via Windows DPAPI, liste blanche HTTPS & CDN de confiance, analyse heuristique des `.jar`, protection Zip-Slip / traversée de chemin et masquage des tokens dans les logs.
- **Bilingue (FR / EN) & 5 Thèmes** — Direction artistique desktop matte (*KZ Carbon, Crimson, Cobalt, Amber, Monochrome* + un thème secret), Palette de commandes (`Ctrl+K`), Actualités Minecraft Java / CurseForge / Mods / Vidéos YouTube, Galerie de captures `F2`, Analyseur de crash et Mise à jour automatique GitHub.

## Démarrage rapide

### Prérequis
- Python 3.12+ (Windows 10/11 recommandé — utilise Edge WebView2 natif)

### Installation & Lancement
```bash
git clone https://github.com/Nalock-dot/KZ-Luncher.git
cd KZ-Luncher
pip install -r requirements.txt
python main.py
```
Ou double-cliquez simplement sur **`Lancer KZ-Luncher.bat`** sous Windows.

### Lancer les tests
```bash
python -m pytest tests -v
```

### Compiler un `.exe` autonome (ou Release GitHub automatique)
```bash
pip install pyinstaller
pyinstaller --noconsole --onefile --icon "frontend/assets/icon.ico" --add-data "frontend;frontend" --name "KZ-Luncher" main.py
```
Pousser un tag de version (`git tag v2.0.0 && git push --tags`) compile et publie automatiquement `KZ-Luncher.exe` via `.github/workflows/release.yml`.

## Communauté

Rejoignez le serveur Discord **K4ZOKU** : https://discord.com/invite/K4ZOKU

## Avertissement & Conformité

- **Fichiers officiels uniquement** : KZ-Luncher **n'inclut ni ne redistribue** aucun binaire, asset ou fichier protégé de Minecraft. Tous les fichiers du jeu sont téléchargés directement depuis les serveurs officiels de Mojang (`piston-meta.mojang.com` / `resources.download.minecraft.net`).
- **Compte & vérification de licence** : La connexion officielle Microsoft OAuth2 vérifie la possession de Minecraft Java Edition directement via l'API Mojang. Le mode profil local/hors-ligne est destiné uniquement au **développement de mods en local, aux tests ou au jeu hors-ligne pour les détenteurs d'une licence**, et non à contourner l'authentification.
- **Projet indépendant** : KZ-Luncher est un projet open-source indépendant et n'est ni affilié, ni approuvé, ni associé à Mojang AB ou Microsoft Corporation.

## Licence

MIT — voir [LICENSE](LICENSE).
