//! Automatic Minecraft crash log analyzer with French diagnostic hints and 1-click fix actions.

use serde_json::{json, Value};

const CRASH_RULES: &[(&[&str], &str, &str, &str, &str)] = &[
    (
        &["OutOfMemoryError", "Java heap space", "GC overhead limit exceeded"],
        "Mémoire RAM insuffisante (OutOfMemoryError)",
        "Augmente la RAM allouée dans Paramètres (recommandé : 4 à 6 GB pour le moddé).",
        "bump_ram",
        "Passer la RAM à 6 GB",
    ),
    (
        &[
            "UnsupportedClassVersionError",
            "has been compiled by a more recent version of the Java Runtime",
        ],
        "Version de Java incompatible",
        "Installe Java 21 (pour MC 1.20.5+) ou Java 17 (pour MC 1.18–1.20.4) dans Paramètres → Runtime Java.",
        "install_java21",
        "Installer Java 21",
    ),
    (
        &[
            "Incompatible mod set",
            "ModResolutionException",
            "Missing or unsupported mandatory dependencies",
        ],
        "Conflit ou dépendance de mod manquante",
        "Un mod nécessite probablement Fabric API ou une autre version de Minecraft. Vérifie tes mods installés.",
        "install_fabric_api",
        "Installer Fabric API",
    ),
    (
        &[
            "GLFW error",
            "Pixel format not accelerated",
            "WGL: The driver does not appear to support OpenGL",
        ],
        "Erreur graphique OpenGL / Pilote GPU",
        "Mets à jour tes pilotes graphiques (NVIDIA / AMD / Intel) ou vérifie que Java utilise ta carte graphique dédiée.",
        "apply_stream_profile",
        "Appliquer le profil sûr",
    ),
    (
        &["MixinApplyError", "MixinTransformerError"],
        "Erreur de compatibilité Mixin entre deux mods",
        "Deux mods modifient la même partie du jeu. Essaie de désactiver le dernier mod installé.",
        "open_mods",
        "Ouvrir mes Mods",
    ),
    (
        &["Address already in use", "BindException"],
        "Port réseau déjà utilisé",
        "Une autre instance ou un serveur utilise déjà ce port local.",
        "",
        "",
    ),
];

pub fn analyze_crash(log_lines: &[String], exit_code: i32) -> Option<Value> {
    if exit_code == 0 {
        return None;
    }
    let start = log_lines.len().saturating_sub(200);
    let tail = log_lines[start..].join("\n").to_ascii_lowercase();

    for (needles, title, suggestion, action_id, action_label) in CRASH_RULES {
        if needles
            .iter()
            .any(|n| tail.contains(&n.to_ascii_lowercase()))
        {
            return Some(json!({
                "exit_code": exit_code,
                "title": title,
                "suggestion": suggestion,
                "action_id": action_id,
                "action_label": action_label,
            }));
        }
    }

    Some(json!({
        "exit_code": exit_code,
        "title": format!("Minecraft s'est arrêté de manière inattendue (code {exit_code})"),
        "suggestion": "Consulte les dernières lignes rouges dans la Console pour identifier la cause exacte.",
        "action_id": "verify_files",
        "action_label": "Vérifier les fichiers (SHA-1)",
    }))
}
