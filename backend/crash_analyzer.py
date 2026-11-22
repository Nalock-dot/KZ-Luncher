"""Automatic Minecraft crash log analyzer with French diagnostic hints."""

from __future__ import annotations

from typing import Any

CRASH_RULES: list[tuple[list[str], str, str]] = [
    (
        ["OutOfMemoryError", "Java heap space", "GC overhead limit exceeded"],
        "Mémoire RAM insuffisante (OutOfMemoryError)",
        "Augmente la RAM allouée dans Paramètres (recommandé : 4 à 6 GB pour le moddé).",
    ),
    (
        ["UnsupportedClassVersionError", "has been compiled by a more recent version of the Java Runtime"],
        "Version de Java incompatible",
        "Installe Java 21 (pour MC 1.20.5+) ou Java 17 (pour MC 1.18–1.20.4) dans Paramètres → Runtime Java.",
    ),
    (
        ["Incompatible mod set", "ModResolutionException", "Missing or unsupported mandatory dependencies"],
        "Conflit ou dépendance de mod manquante",
        "Un mod nécessite probablement Fabric API ou une autre version de Minecraft. Vérifie tes mods installés.",
    ),
    (
        ["GLFW error", "Pixel format not accelerated", "WGL: The driver does not appear to support OpenGL"],
        "Erreur graphique OpenGL / Pilote GPU",
        "Mets à jour tes pilotes graphiques (NVIDIA / AMD / Intel) ou vérifie que Java utilise ta carte graphique dédiée.",
    ),
    (
        ["MixinApplyError", "MixinTransformerError"],
        "Erreur de compatibilité Mixin entre deux mods",
        "Deux mods modifient la même partie du jeu. Essaie de désactiver le dernier mod installé.",
    ),
    (
        ["Address already in use", "BindException"],
        "Port réseau déjà utilisé",
        "Une autre instance ou un serveur utilise déjà ce port local.",
    ),
]


def analyze_crash(log_lines: list[str], exit_code: int) -> dict[str, Any] | None:
    """Return a structured crash diagnosis if Minecraft exited abnormally."""
    if exit_code == 0:
        return None
    tail = "\n".join(log_lines[-200:])
    for needles, title, suggestion in CRASH_RULES:
        if any(needle.lower() in tail.lower() for needle in needles):
            return {
                "exit_code": exit_code,
                "title": title,
                "suggestion": suggestion,
            }
    return {
        "exit_code": exit_code,
        "title": f"Minecraft s'est arrêté de manière inattendue (code {exit_code})",
        "suggestion": "Consulte les dernières lignes rouges dans la Console pour identifier la cause exacte.",
    }
