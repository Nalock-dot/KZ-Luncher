# Code signing policy

*[Version française plus bas](#politique-de-signature)*

> **Status:** KZ-Luncher is preparing its application to SignPath Foundation. **Versions published so far are not signed.** This page describes the rules that apply once the application is accepted.

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## Roles

| Role | Who |
| :--- | :--- |
| Committers and reviewers | [Nalock-dot](https://github.com/Nalock-dot) |
| Approvers | [Nalock-dot](https://github.com/Nalock-dot) |

Changes proposed by anyone else are reviewed by a maintainer before they are merged. Every signing request is approved by hand.

## What is signed

- Only `KZ-Luncher.exe`, built by [GitHub Actions](.github/workflows/release.yml) from the public source code of this repository. The KZ-Client mod it contains is built in the same run.
- Files from other projects, such as `WebView2Loader.dll` (Microsoft), are not signed with this certificate.
- The SHA-256 hashes of each release are in its `SHA256SUMS.txt` file.

## Privacy policy

KZ-Luncher has no account of its own, no advertising and no usage statistics. By default, the K4ZOKU team receives no data from the launcher. To work, it contacts the services below. Like any website, they see your IP address.

| Service | When | What is sent |
| :--- | :--- | :--- |
| GitHub | At startup, and when you update | Nothing about you: it reads the latest version and the announcement banner |
| Mojang, Minecraft.net, Modrinth, CurseForge, YouTube | To show the news and videos | Nothing about you |
| Mojang, Fabric, Quilt, Forge, NeoForge, Adoptium | When you install or start the game | The files requested |
| Modrinth | When you search, install or update mods | Your search, and the SHA-1 hashes of the mods to update |
| Microsoft, Xbox and Minecraft services | Only if you sign in with Microsoft | The sign-in itself, and your skin if you change it. Tokens stay on your PC, encrypted by Windows |
| mc-heads.net | To show or import a skin by player name, yours included | That player name |
| Minecraft servers you added | To show whether they are online, and when you join | A connection to the server |
| Discord, on your PC | Only if you entered a Discord application ID | Instance name, Minecraft version, and the server joined from the launcher |
| Cosmetics server | Only if you entered an address in the settings (empty by default) | Your player ID, guild tag and equipped cosmetics, and the IDs of the players you meet |

Mods, shaders and modpacks you install are made by other people and can have their own rules. The privacy policies of the services above apply to what they receive: [GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement), [Microsoft, Xbox and Minecraft](https://privacy.microsoft.com/privacystatement), [Modrinth](https://modrinth.com/legal/privacy), [Discord](https://discord.com/privacy), [Google and YouTube](https://policies.google.com/privacy).

## Changes made to your system

- Data is kept in `%APPDATA%\.kz-luncher`.
- **Only if you accept**, the launcher asks Windows to run Java on the fastest graphics card. It asks before the first launch, and a choice you already made in Windows is kept. Turning the option off in the launcher settings undoes the change.
- Desktop shortcuts are only created when you ask for them.

## Uninstall

1. Delete `KZ-Luncher.exe`, or the folder you extracted. If you used the installer, uninstall KZ-Luncher from Windows Settings > Apps.
2. If you accepted the graphics card option, turn it off in the launcher settings before step 1. You can also remove Java from the list in Windows Settings > System > Display > Graphics.
3. To also delete instances **and worlds**, delete `%APPDATA%\.kz-luncher`. This cannot be undone: back up your worlds first.
4. Delete the desktop shortcuts.

## Report a problem

Open an [issue](https://github.com/Nalock-dot/KZ-Luncher/issues) or ask on the [K4ZOKU Discord](https://discord.com/invite/K4ZOKU). To report misuse of a SignPath Foundation certificate, write to support@signpath.io.

---

# Politique de signature

> **Où on en est :** KZ-Luncher prépare sa demande auprès de SignPath Foundation. **Les versions publiées jusqu'ici ne sont pas signées.** Cette page décrit les règles qui s'appliqueront si la demande est acceptée.

La signature gratuite est fournie par [SignPath.io](https://about.signpath.io/), avec un certificat de [SignPath Foundation](https://signpath.org/).

- **Qui décide :** [Nalock-dot](https://github.com/Nalock-dot) relit les changements et valide chaque signature à la main.
- **Ce qui est signé :** seulement `KZ-Luncher.exe`, compilé par GitHub à partir du code public de ce dépôt.

## Vie privée

KZ-Luncher n'a ni compte à lui, ni publicité, ni statistiques d'utilisation. Par défaut, l'équipe K4ZOKU ne reçoit aucune donnée du launcher. Pour fonctionner, il contacte les services ci-dessous. Comme n'importe quel site, ils voient ton adresse IP.

| Service | Quand | Ce qui est envoyé |
| :--- | :--- | :--- |
| GitHub | Au démarrage et pour les mises à jour | Rien sur toi : il lit la dernière version et le bandeau d'annonce |
| Mojang, Minecraft.net, Modrinth, CurseForge, YouTube | Pour afficher les actus et les vidéos | Rien sur toi |
| Mojang, Fabric, Quilt, Forge, NeoForge, Adoptium | Quand tu installes ou lances le jeu | Les fichiers demandés |
| Modrinth | Quand tu cherches, installes ou mets à jour des mods | Ta recherche et l'empreinte SHA-1 des mods à mettre à jour |
| Microsoft, Xbox et Minecraft | Seulement si tu te connectes avec Microsoft | La connexion, et ton skin si tu le changes. Les jetons restent sur ton PC, chiffrés par Windows |
| mc-heads.net | Pour afficher ou importer un skin par pseudo, le tien compris | Ce pseudo |
| Les serveurs Minecraft que tu as ajoutés | Pour voir s'ils sont en ligne, et quand tu les rejoins | Une connexion au serveur |
| Discord, sur ton PC | Seulement si tu as mis un identifiant d'application Discord | Le nom de l'instance, la version de Minecraft et le serveur rejoint depuis le launcher |
| Serveur de cosmétiques | Seulement si tu as mis une adresse dans les paramètres (vide par défaut) | Ton identifiant de joueur, ton tag de guilde, tes cosmétiques, et l'identifiant des joueurs que tu croises |

Les mods, shaders et modpacks que tu installes sont faits par d'autres personnes et peuvent avoir leurs propres règles.

## Ce que le launcher change sur ton PC

- Tes données sont dans `%APPDATA%\.kz-luncher`.
- **Seulement si tu acceptes**, il demande à Windows d'utiliser la carte graphique la plus puissante pour Java. Il pose la question avant le premier lancement et garde un choix déjà fait dans Windows. Désactiver l'option dans les paramètres du launcher annule le changement.
- Les raccourcis sur le Bureau sont créés seulement si tu le demandes.

## Désinstaller

1. Supprime `KZ-Luncher.exe` ou le dossier extrait. Si tu as utilisé l'installateur, désinstalle KZ-Luncher depuis Paramètres Windows > Applications.
2. Si tu as accepté l'option de carte graphique, désactive-la dans les paramètres du launcher avant l'étape 1. Tu peux aussi retirer Java de la liste dans Paramètres Windows > Système > Écran > Graphiques.
3. Pour supprimer aussi tes instances **et tes mondes**, supprime `%APPDATA%\.kz-luncher`. C'est définitif : sauvegarde tes mondes avant.
4. Supprime les raccourcis du Bureau.
