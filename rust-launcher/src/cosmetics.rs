//! K4ZOKU Cosmetic Locker (Lunar Client-inspired catalog, persistence, and outfit presets).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const VALID_SLOTS: &[&str] = &["cape", "wings", "hat", "face", "outfit", "aura"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CosmeticItem {
    pub id: String,
    pub name: String,
    pub slot: String,
    pub mode: String,
    pub rarity: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CosmeticPreset {
    pub id: String,
    pub name: String,
    pub color: String,
    pub equipped: HashMap<String, String>,
}

pub fn cosmetic_catalog() -> Vec<CosmeticItem> {
    let entries: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("cape_k4zoku_carbon", "Cape K4ZOKU Carbon", "cape", "3d", "signature", "Cape tactique carbone avec emblème K lumineux."),
        ("cape_k4zoku_cyber", "Cape K4ZOKU Cyber", "cape", "3d", "epic", "Circuits géométriques et bordure néon."),
        ("cape_k4zoku_royal", "Cape Royale K4ZOKU", "cape", "3d", "legendary", "Draperie sombre ornée d'or et d'une couronne."),
        ("cape_k4zoku_cozy", "Cape Pastel Étoilée", "cape", "3d", "rare", "Dégradé rose & bleu ciel parsemé d'étoiles."),
        ("cape_k4zoku_eclipse", "Cape Éclipse", "cape", "3d", "epic", "Vortex obsidienne aux éclats d'accent."),
        ("cape_flames", "Cape Brasier", "cape", "3d", "epic", "Flammes ardentes qui montent depuis le bas de la cape."),
        ("cape_sakura", "Cape Sakura", "cape", "3d", "rare", "Branche de cerisier en fleurs sous la pleine lune."),
        ("wings_cyber", "Ailes Cyber K4ZOKU", "wings", "3d", "legendary", "Lames énergétiques animées aux couleurs du thème."),
        ("wings_dragon", "Ailes Dragon de l'End", "wings", "3d", "epic", "Ailes de dragon voxel obsidienne aux nervures lumineuses."),
        ("wings_angel", "Ailes Séraphin", "wings", "3d", "rare", "Plumes blanches lumineuses et battement doux."),
        ("wings_phantom", "Ailes Fantôme", "wings", "3d", "rare", "Ailes sombres effilées inspirées du Phantom."),
        ("wings_butterfly", "Ailes Papillon", "wings", "3d", "rare", "Grandes ailes de papillon lumineuses à ta couleur."),
        ("wings_phoenix", "Ailes Phénix", "wings", "3d", "legendary", "Plumes de feu, du rouge profond au blanc brûlant."),
        ("hat_crown", "Couronne K4ZOKU", "hat", "3d", "legendary", "Couronne dorée 3D sertie de gemmes."),
        ("hat_halo", "Halo Céleste", "hat", "3d", "epic", "Anneau lumineux flottant au-dessus de la tête."),
        ("hat_horns", "Cornes Oni", "hat", "3d", "epic", "Paire de cornes voxel stylisées."),
        ("hat_cat_ears", "Oreilles Néko", "hat", "3d", "rare", "Oreilles voxel mignonnes teintées à ta couleur."),
        ("hat_bandana", "Bandeau K4ZOKU 3D", "hat", "3d", "signature", "Bandeau tactique 3D avec plaque lumineuse et rubans flottants."),
        ("hat_tophat", "Haut-de-forme", "hat", "3d", "epic", "Chapeau chic avec ruban à ta couleur et carte glissée dedans."),
        ("hat_wizard", "Chapeau de Sorcier", "hat", "3d", "legendary", "Long chapeau pointu qui se plie, avec une étoile au bout."),
        ("hat_headset", "Casque Gamer K4ZOKU", "hat", "3d", "signature", "Casque audio avec micro et logo K lumineux."),
        ("hat_bunny", "Oreilles de Lapin", "hat", "3d", "rare", "Deux grandes oreilles, dont une repliée."),
        ("hat_cap", "Casquette K4ZOKU", "hat", "3d", "signature", "Casquette avec visière à ta couleur et K en relief."),
        ("hat_viking", "Casque Viking", "hat", "3d", "epic", "Casque d'acier et d'or avec de grandes cornes."),
        ("hat_mushroom", "Chapeau Champignon", "hat", "3d", "rare", "Gros champignon à pois, teinté à ta couleur."),
        ("face_visor", "Visière Cyber K4ZOKU", "face", "3d", "epic", "Visière holographique 3D posée devant les yeux sans toucher au skin."),
        ("face_shades", "Lunettes Pixel 3D", "face", "3d", "rare", "Lunettes noires voxel en relief avec branches latérales."),
        ("face_mask", "Masque Tactique KZ", "face", "3d", "signature", "Masque ninja 3D sculpté avec bande lumineuse K4ZOKU."),
        ("face_blush", "Étoiles Pastel 3D", "face", "3d", "rare", "Petites étoiles pastel flottantes autour du visage."),
        ("face_kitsune", "Masque Kitsune", "face", "3d", "legendary", "Masque de renard japonais aux marques lumineuses."),
        ("face_hearts", "Lunettes Cœur", "face", "3d", "rare", "Verres en forme de cœur à ta couleur."),
        ("face_scouter", "Scouter Cyber", "face", "3d", "epic", "Écran transparent devant un œil, avec antenne."),
        ("outfit_hoodie_kz", "Katana K4ZOKU", "outfit", "3d", "signature", "Katana voxel 3D porté en diagonale dans le dos avec garde lumineuse."),
        ("outfit_jacket_tech", "Épaulettes Cyber KZ", "outfit", "3d", "epic", "Armure d'épaules futuriste 3D avec bandes d'énergie."),
        ("outfit_jersey_esport", "Écharpe K4ZOKU 3D", "outfit", "3d", "legendary", "Écharpe 3D enroulée au cou avec pan animé au vent."),
        ("outfit_backpack", "Sac à dos K4ZOKU", "outfit", "3d", "signature", "Sac d'aventurier avec poches, bretelles et couverture roulée."),
        ("outfit_jetpack", "Jetpack", "outfit", "3d", "legendary", "Deux réacteurs dans le dos, avec leurs flammes."),
        ("outfit_twin_blades", "Lames Jumelles", "outfit", "3d", "legendary", "Deux épées d'énergie croisées dans le dos."),
        ("outfit_fox_tail", "Queue de Renard", "outfit", "3d", "rare", "Queue touffue qui bouge, avec le bout blanc."),
        ("outfit_guitar", "Guitare Électrique", "outfit", "3d", "epic", "Guitare portée dans le dos avec sa sangle."),
        ("outfit_shield", "Bouclier K4ZOKU", "outfit", "3d", "epic", "Bouclier d'acier au grand K, porté dans le dos."),
        ("aura_ring", "Anneau d'Énergie", "aura", "3d", "epic", "Cercle énergétique rotatif sous les pieds."),
        ("aura_sparks", "Orbite Voxels", "aura", "3d", "legendary", "Cubes voxels lumineux qui gravitent autour du skin."),
        ("aura_drone", "Drone K4ZOKU", "aura", "3d", "signature", "Petit robot qui vole à côté de ton épaule."),
        ("aura_planets", "Système Solaire", "aura", "3d", "legendary", "Quatre planètes tournent autour de toi."),
        ("aura_notes", "Notes de Musique", "aura", "3d", "rare", "Notes lumineuses qui dansent autour de toi."),
        ("aura_flames", "Cercle de Flammes", "aura", "3d", "epic", "Anneau de feu à ta couleur sous tes pieds."),
    ];
    entries
        .iter()
        .map(|(id, name, slot, mode, rarity, desc)| CosmeticItem {
            id: (*id).to_string(),
            name: (*name).to_string(),
            slot: (*slot).to_string(),
            mode: (*mode).to_string(),
            rarity: (*rarity).to_string(),
            desc: (*desc).to_string(),
        })
        .collect()
}

fn default_presets() -> Vec<CosmeticPreset> {
    let mut eq1 = HashMap::new();
    eq1.insert("cape".into(), "cape_k4zoku_carbon".into());
    eq1.insert("wings".into(), String::new());
    eq1.insert("hat".into(), "hat_bandana".into());
    eq1.insert("face".into(), "face_visor".into());
    eq1.insert("outfit".into(), "outfit_hoodie_kz".into());
    eq1.insert("aura".into(), "aura_ring".into());

    let mut eq2 = HashMap::new();
    eq2.insert("cape".into(), String::new());
    eq2.insert("wings".into(), "wings_cyber".into());
    eq2.insert("hat".into(), "hat_crown".into());
    eq2.insert("face".into(), "face_mask".into());
    eq2.insert("outfit".into(), "outfit_jersey_esport".into());
    eq2.insert("aura".into(), "aura_sparks".into());

    vec![
        CosmeticPreset {
            id: "preset-k4zoku-pro".into(),
            name: "K4ZOKU Pro".into(),
            color: "#22c55e".into(),
            equipped: eq1,
        },
        CosmeticPreset {
            id: "preset-k4zoku-legend".into(),
            name: "K4ZOKU Légende".into(),
            color: "#38bdf8".into(),
            equipped: eq2,
        },
    ]
}

fn sanitize_hex(color: &str) -> String {
    let clean = color.trim();
    if clean.len() == 7
        && clean.starts_with('#')
        && clean[1..].chars().all(|c| c.is_ascii_hexdigit())
    {
        return clean.to_ascii_lowercase();
    }
    "#22c55e".to_string()
}

#[derive(Debug, Clone)]
pub struct CosmeticsLocker {
    pub meta_file: PathBuf,
    pub equipped: HashMap<String, String>,
    pub color: String,
    pub presets: Vec<CosmeticPreset>,
    catalog: Vec<CosmeticItem>,
}

impl CosmeticsLocker {
    pub fn new(root_dir: &Path) -> Self {
        let mut equipped = HashMap::new();
        for s in VALID_SLOTS {
            equipped.insert((*s).to_string(), String::new());
        }
        let mut locker = Self {
            meta_file: root_dir.join("cosmetics.json"),
            equipped,
            color: "#22c55e".to_string(),
            presets: default_presets(),
            catalog: cosmetic_catalog(),
        };
        locker.load();
        locker
    }

    fn find_item(&self, id: &str) -> Option<&CosmeticItem> {
        self.catalog.iter().find(|c| c.id == id)
    }

    pub fn load(&mut self) {
        let Ok(raw_text) = fs::read_to_string(&self.meta_file) else {
            return;
        };
        let Ok(raw) = serde_json::from_str::<Value>(&raw_text) else {
            return;
        };
        if let Some(eq) = raw.get("equipped").and_then(|v| v.as_object()) {
            for slot in VALID_SLOTS {
                let val = eq.get(*slot).and_then(|v| v.as_str()).unwrap_or("");
                let ok = self.find_item(val).map(|i| i.slot == *slot).unwrap_or(false);
                self.equipped
                    .insert((*slot).to_string(), if ok { val.to_string() } else { String::new() });
            }
        }
        if let Some(col) = raw.get("color").and_then(|v| v.as_str()) {
            self.color = sanitize_hex(col);
        }
        if let Some(arr) = raw.get("presets").and_then(|v| v.as_array()) {
            let mut loaded = Vec::new();
            for p in arr {
                let Some(id) = p.get("id").and_then(|v| v.as_str()) else { continue };
                let Some(name) = p.get("name").and_then(|v| v.as_str()) else { continue };
                let color = sanitize_hex(p.get("color").and_then(|v| v.as_str()).unwrap_or("#22c55e"));
                let mut peq = HashMap::new();
                for s in VALID_SLOTS {
                    let val = p
                        .get("equipped")
                        .and_then(|v| v.get(*s))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let valid = self.find_item(val).is_some();
                    peq.insert((*s).to_string(), if valid { val.to_string() } else { String::new() });
                }
                loaded.push(CosmeticPreset {
                    id: id.to_string(),
                    name: name.chars().take(32).collect(),
                    color,
                    equipped: peq,
                });
            }
            self.presets = loaded;
        }
    }

    pub fn save(&self) {
        if let Some(parent) = self.meta_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let payload = json!({
            "equipped": self.equipped,
            "color": self.color,
            "presets": self.presets,
        });
        if let Ok(s) = serde_json::to_string_pretty(&payload) {
            let _ = fs::write(&self.meta_file, s);
        }
    }

    pub fn get_state(&self) -> Value {
        json!({
            "catalog": self.catalog,
            "equipped": self.equipped,
            "color": self.color,
            "presets": self.presets,
        })
    }

    pub fn equip(&mut self, item_id: &str) -> Result<Value, String> {
        let Some(item) = self.find_item(item_id).cloned() else {
            return Err(format!("Cosmétique inconnu : {item_id}"));
        };
        let slot = item.slot;
        let current = self.equipped.get(&slot).cloned().unwrap_or_default();
        if current == item_id {
            self.equipped.insert(slot, String::new());
        } else {
            self.equipped.insert(slot, item_id.to_string());
        }
        self.save();
        Ok(self.get_state())
    }

    pub fn unequip_slot(&mut self, slot: &str) -> Value {
        if VALID_SLOTS.contains(&slot) {
            self.equipped.insert(slot.to_string(), String::new());
            self.save();
        }
        self.get_state()
    }

    pub fn clear_all(&mut self) -> Value {
        for s in VALID_SLOTS {
            self.equipped.insert((*s).to_string(), String::new());
        }
        self.save();
        self.get_state()
    }

    pub fn set_color(&mut self, hex_color: &str) -> Value {
        self.color = sanitize_hex(hex_color);
        self.save();
        self.get_state()
    }

    pub fn save_preset(&mut self, name: &str) -> Value {
        let trimmed: String = name.trim().chars().take(32).collect();
        let clean_name = if trimmed.is_empty() {
            format!("Tenue {}", self.presets.len() + 1)
        } else {
            trimmed
        };
        let short_id = &uuid::Uuid::new_v4().simple().to_string()[..8];
        let preset = CosmeticPreset {
            id: format!("preset-{short_id}"),
            name: clean_name,
            color: self.color.clone(),
            equipped: self.equipped.clone(),
        };
        self.presets.insert(0, preset);
        self.presets.truncate(12);
        self.save();
        self.get_state()
    }

    pub fn apply_preset(&mut self, preset_id: &str) -> Result<Value, String> {
        let Some(found) = self.presets.iter().find(|p| p.id == preset_id).cloned() else {
            return Err("Preset introuvable.".to_string());
        };
        self.color = sanitize_hex(&found.color);
        for s in VALID_SLOTS {
            let val = found.equipped.get(*s).map(|v| v.as_str()).unwrap_or("");
            let valid = self.find_item(val).is_some();
            self.equipped
                .insert((*s).to_string(), if valid { val.to_string() } else { String::new() });
        }
        self.save();
        Ok(self.get_state())
    }

    pub fn delete_preset(&mut self, preset_id: &str) -> Value {
        self.presets.retain(|p| p.id != preset_id);
        self.save();
        self.get_state()
    }
}
