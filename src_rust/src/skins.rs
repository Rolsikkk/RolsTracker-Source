#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde_json::Value;

use crate::config::{get_app_data_dir, get_exe_dir};
use crate::riot::models::{PlayerInfo, PlayerWeaponLoadout, WeaponSkinInfo};

#[derive(Clone, Debug)]
pub struct DefaultWeapon {
    pub uuid: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub category_order: i32,
    pub weapon_order: i32,
}

pub const DEFAULT_WEAPONS: &[DefaultWeapon] = &[
    // ПИСТОЛЕТЫ (cat 1)
    DefaultWeapon { uuid: "29a0cfab-485b-f5d5-779a-b59f85e204a8", name: "Classic", category: "ПИСТОЛЕТЫ", category_order: 1, weapon_order: 1 },
    DefaultWeapon { uuid: "42da8ccc-40d5-affc-beec-15aa47b42eda", name: "Shorty", category: "ПИСТОЛЕТЫ", category_order: 1, weapon_order: 2 },
    DefaultWeapon { uuid: "44d4e95c-4157-0037-81b2-17841bf2e8e3", name: "Frenzy", category: "ПИСТОЛЕТЫ", category_order: 1, weapon_order: 3 },
    DefaultWeapon { uuid: "1baa85b4-4c70-1284-64bb-6481dfc3bb4e", name: "Ghost", category: "ПИСТОЛЕТЫ", category_order: 1, weapon_order: 4 },
    DefaultWeapon { uuid: "e336c6b8-418d-9340-d77f-7a9e4cfe0702", name: "Sheriff", category: "ПИСТОЛЕТЫ", category_order: 1, weapon_order: 5 },
    // ПИСТОЛЕТЫ-ПУЛЕМЁТЫ (cat 2)
    DefaultWeapon { uuid: "f7e1b454-4ad4-1063-ec0a-159e56b58941", name: "Stinger", category: "ПИСТОЛЕТЫ-ПУЛЕМЁТЫ", category_order: 2, weapon_order: 6 },
    DefaultWeapon { uuid: "462080d1-4035-2937-7c09-27aa2a5c27a7", name: "Spectre", category: "ПИСТОЛЕТЫ-ПУЛЕМЁТЫ", category_order: 2, weapon_order: 7 },
    // ДРОБОВИКИ (cat 3)
    DefaultWeapon { uuid: "910be174-449b-c412-ab22-d0873436b21b", name: "Bucky", category: "ДРОБОВИКИ", category_order: 3, weapon_order: 8 },
    DefaultWeapon { uuid: "ec845bf4-4f79-ddda-a3da-0db3774b2794", name: "Judge", category: "ДРОБОВИКИ", category_order: 3, weapon_order: 9 },
    // ВИНТОВКИ (cat 4)
    DefaultWeapon { uuid: "ae3de142-4d85-2547-dd26-4e90bed35cf7", name: "Bulldog", category: "ВИНТОВКИ", category_order: 4, weapon_order: 10 },
    DefaultWeapon { uuid: "4ade7faa-4cf1-8376-95ef-39884480959b", name: "Guardian", category: "ВИНТОВКИ", category_order: 4, weapon_order: 11 },
    DefaultWeapon { uuid: "ee8e8d15-496b-07ac-e5f6-8fae5d4c7b1a", name: "Phantom", category: "ВИНТОВКИ", category_order: 4, weapon_order: 12 },
    DefaultWeapon { uuid: "9c82e19d-4575-0200-1a81-3eacf00cf872", name: "Vandal", category: "ВИНТОВКИ", category_order: 4, weapon_order: 13 },
    // СНАЙПЕРСКИЕ ВИНТОВКИ (cat 5)
    DefaultWeapon { uuid: "c4883e50-4494-202c-3ec3-6b8a9284f00b", name: "Marshal", category: "СНАЙПЕРСКИЕ ВИНТОВКИ", category_order: 5, weapon_order: 14 },
    DefaultWeapon { uuid: "5f0aaf7a-4289-3998-d5ff-eb9a5cf7ef5c", name: "Outlaw", category: "СНАЙПЕРСКИЕ ВИНТОВКИ", category_order: 5, weapon_order: 15 },
    DefaultWeapon { uuid: "a03b24d3-4319-996d-0f8c-94bbfba1dfc7", name: "Operator", category: "СНАЙПЕРСКИЕ ВИНТОВКИ", category_order: 5, weapon_order: 16 },
    // ПУЛЕМЕТЫ (cat 6)
    DefaultWeapon { uuid: "55d8a0f4-4274-ca67-fe2c-06ab45efdf58", name: "Ares", category: "ПУЛЕМЕТЫ", category_order: 6, weapon_order: 17 },
    DefaultWeapon { uuid: "63e6c2b6-4a8e-869c-3d4c-e38355226584", name: "Odin", category: "ПУЛЕМЕТЫ", category_order: 6, weapon_order: 18 },
    // ХОЛОДНОЕ ОРУЖИЕ (cat 7)
    DefaultWeapon { uuid: "2f59173c-4bed-b6c3-2191-dea9b58be9c7", name: "Нож", category: "ХОЛОДНОЕ ОРУЖИЕ", category_order: 7, weapon_order: 19 },
];

pub fn is_playable_weapon(weapon_uuid: &str) -> bool {
    DEFAULT_WEAPONS
        .iter()
        .any(|dw| dw.uuid.eq_ignore_ascii_case(weapon_uuid))
}

fn extract_chroma_variant(chroma_name: &str, skin_name: &str) -> String {
    if chroma_name.is_empty() {
        return String::new();
    }
    let clean = chroma_name.replace(['\r', '\n'], " ");
    if let Some(last_quote) = clean.rfind('"') {
        if last_quote > 0 {
            if let Some(prev_quote) = clean[..last_quote].rfind('"') {
                let variant = &clean[prev_quote + 1..last_quote];
                if variant != skin_name && !variant.is_empty() && variant.len() < 35 {
                    return variant.to_string();
                }
            }
        }
    }
    if let (Some(p_open), Some(p_close)) = (clean.rfind('('), clean.rfind(')')) {
        if p_close > p_open {
            let inner = &clean[p_open + 1..p_close];
            if let (Some(q1), Some(q2)) = (inner.find('"'), inner.rfind('"')) {
                if q2 > q1 {
                    return inner[q1 + 1..q2].to_string();
                }
            }
            return inner.to_string();
        }
    }
    String::new()
}

#[derive(Clone, Default)]
struct SkinMetadata {
    skin_name: String,
    is_standard: bool,
}

#[derive(Clone, Default)]
struct ChromaMetadata {
    variant_name: String,
    total_chromas: usize,
}

#[derive(Default)]
struct WeaponDbInner {
    weapon_names: HashMap<String, String>,
    weapon_categories: HashMap<String, String>,
    skin_meta: HashMap<String, SkinMetadata>,
    chroma_meta: HashMap<String, ChromaMetadata>,
}

#[derive(Clone, Default)]
pub struct WeaponDb {
    inner: Arc<RwLock<WeaponDbInner>>,
}

impl WeaponDb {
    pub fn load_from_disk_and_spawn_refresh(client: reqwest::Client) -> Self {
        let db = Self::default();
        let cache_path = get_app_data_dir().join("weapons_cache.json");
        let fallback_path = get_exe_dir().join("weapons_cache.json");

        let mut loaded_from_disk = false;
        let content_opt = if cache_path.exists() {
            std::fs::read_to_string(&cache_path).ok()
        } else if fallback_path.exists() {
            std::fs::read_to_string(&fallback_path).ok()
        } else {
            None
        };

        if let Some(content) = content_opt {
            if content.len() > 1000 {
                db.parse_weapons_json(&content);
                loaded_from_disk = true;
            }
        }

        let db_clone = db.clone();
        tokio::spawn(async move {
            if loaded_from_disk {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
            if let Ok(res) = client
                .get("https://valorant-api.com/v1/weapons?language=ru-RU")
                .send()
                .await
            {
                if res.status() == 200 {
                    if let Ok(body) = res.text().await {
                        if body.len() > 1000 {
                            db_clone.parse_weapons_json(&body);
                            let _ = std::fs::write(&cache_path, &body);
                        }
                    }
                }
            }
        });

        db
    }

    pub fn parse_weapons_json(&self, json_str: &str) {
        let Ok(root) = serde_json::from_str::<Value>(json_str) else {
            return;
        };
        let Some(arr) = root.get("data").and_then(|d| d.as_array()) else {
            return;
        };

        let Ok(mut inner) = self.inner.write() else {
            return;
        };

        for w in arr {
            let w_uuid = w.get("uuid").and_then(|s| s.as_str()).unwrap_or("");
            if w_uuid.is_empty() || !is_playable_weapon(w_uuid) {
                continue;
            }
            let w_lower = w_uuid.to_lowercase();
            let mut w_name = w
                .get("displayName")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            let w_cat = w
                .get("category")
                .and_then(|s| s.as_str())
                .unwrap_or("");

            let cat_clean = if w_cat.contains("Sidearm") {
                "ПИСТОЛЕТЫ"
            } else if w_cat.contains("SMG") {
                "ПИСТОЛЕТЫ-ПУЛЕМЁТЫ"
            } else if w_cat.contains("Shotgun") {
                "ДРОБОВИКИ"
            } else if w_cat.contains("Rifle") {
                "ВИНТОВКИ"
            } else if w_cat.contains("Sniper") {
                "СНАЙПЕРСКИЕ ВИНТОВКИ"
            } else if w_cat.contains("Heavy") {
                "ПУЛЕМЕТЫ"
            } else if w_cat.contains("Melee") {
                "ХОЛОДНОЕ ОРУЖИЕ"
            } else {
                "ДРУГОЕ"
            };

            if w_cat.contains("Melee") && (w_name == "Холодное оружие" || w_name.is_empty()) {
                w_name = "Нож".to_string();
            }

            inner.weapon_names.insert(w_lower.clone(), w_name.clone());
            inner
                .weapon_categories
                .insert(w_lower, cat_clean.to_string());

            if let Some(skins) = w.get("skins").and_then(|s| s.as_array()) {
                for s in skins {
                    let s_uuid = s.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                    let s_name = s
                        .get("displayName")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if s_uuid.is_empty() {
                        continue;
                    }

                    let is_std = s_name.contains("Стандарт")
                        || s_name.contains("Standard")
                        || s_name == w_name
                        || s_name == "Melee";

                    let sm = SkinMetadata {
                        skin_name: s_name.clone(),
                        is_standard: is_std,
                    };
                    inner.skin_meta.insert(s_uuid.clone(), sm.clone());

                    if let Some(levels) = s.get("levels").and_then(|l| l.as_array()) {
                        for l in levels {
                            if let Some(l_uuid) = l.get("uuid").and_then(|v| v.as_str()) {
                                inner.skin_meta.insert(l_uuid.to_lowercase(), sm.clone());
                            }
                        }
                    }

                    if let Some(chromas) = s.get("chromas").and_then(|c| c.as_array()) {
                        let total_chromas = chromas.len();
                        for (c_idx, c) in chromas.iter().enumerate() {
                            let c_uuid =
                                c.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                            let c_name = c.get("displayName").and_then(|v| v.as_str()).unwrap_or("");
                            if c_uuid.is_empty() {
                                continue;
                            }
                            let variant_name = if total_chromas > 1 {
                                if c_idx == 0 {
                                    "Базовая".to_string()
                                } else {
                                    let v = extract_chroma_variant(c_name, &s_name);
                                    if v.is_empty() {
                                        format!("Расцветка {}", c_idx + 1)
                                    } else {
                                        v
                                    }
                                }
                            } else {
                                String::new()
                            };
                            inner.chroma_meta.insert(
                                c_uuid.clone(),
                                ChromaMetadata {
                                    variant_name,
                                    total_chromas,
                                },
                            );
                            if !inner.skin_meta.contains_key(&c_uuid) {
                                inner.skin_meta.insert(c_uuid, sm.clone());
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn resolve_skin(
        &self,
        weapon_uuid: &str,
        skin_uuid: &str,
        chroma_uuid: &str,
    ) -> WeaponSkinInfo {
        let w_lower = weapon_uuid.to_lowercase();
        let s_lower = skin_uuid.to_lowercase();
        let c_lower = chroma_uuid.to_lowercase();

        let weapon_def = DEFAULT_WEAPONS
            .iter()
            .find(|dw| dw.uuid.eq_ignore_ascii_case(weapon_uuid));
        let mut w_name = weapon_def
            .map(|dw| dw.name.to_string())
            .unwrap_or_else(|| "Оружие".to_string());
        let mut w_cat = weapon_def
            .map(|dw| dw.category.to_string())
            .unwrap_or_else(|| "ВИНТОВКИ".to_string());
        let cat_ord = weapon_def.map(|dw| dw.category_order).unwrap_or(4);
        let w_ord = weapon_def.map(|dw| dw.weapon_order).unwrap_or(10);

        let mut s_name = String::new();
        let mut is_std = true;
        let mut var_name = String::new();
        let mut has_chromas = false;

        if let Ok(inner) = self.inner.read() {
            if let Some(n) = inner.weapon_names.get(&w_lower) {
                w_name = n.clone();
            }
            if let Some(c) = inner.weapon_categories.get(&w_lower) {
                w_cat = c.clone();
            }
            if let Some(sm) = inner.skin_meta.get(&s_lower) {
                s_name = sm.skin_name.clone();
                is_std = sm.is_standard;
            }
            if let Some(cm) = inner.chroma_meta.get(&c_lower) {
                var_name = cm.variant_name.clone();
                has_chromas = cm.total_chromas > 1;
            }
        }

        let (skin_name, is_custom, chroma_name, full_name) = if s_name.is_empty() || is_std {
            let std_name = format!("Стандартный {}", w_name);
            (std_name.clone(), false, String::new(), std_name)
        } else {
            let full = if !var_name.is_empty() && var_name != "Базовая" {
                format!("{} ({})", s_name, var_name)
            } else {
                s_name.clone()
            };
            (s_name, true, var_name, full)
        };

        WeaponSkinInfo {
            weapon_uuid: weapon_def.map(|d| d.uuid.to_string()).unwrap_or(w_lower),
            weapon_name: w_name,
            category: w_cat,
            category_order: cat_ord,
            weapon_order: w_ord,
            skin_uuid: s_lower,
            skin_name,
            chroma_uuid: c_lower,
            chroma_name,
            full_name,
            is_custom,
            has_chromas,
        }
    }

    pub fn parse_loadouts_json(
        &self,
        val: &Value,
        fallback_puuid: &str,
    ) -> HashMap<String, PlayerWeaponLoadout> {
        let mut result = HashMap::new();

        if let Some(loadouts_arr) = val.get("Loadouts").and_then(|v| v.as_array()) {
            for entry in loadouts_arr {
                let mut subject = entry.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
                let loadout_obj = entry.get("Loadout").unwrap_or(entry);
                if subject.is_empty() {
                    subject = loadout_obj
                        .get("Subject")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                }
                if subject.is_empty() && !fallback_puuid.is_empty() {
                    subject = fallback_puuid;
                }
                if subject.is_empty() {
                    continue;
                }

                let mut p_loadout = PlayerWeaponLoadout {
                    puuid: subject.to_string(),
                    weapons: HashMap::new(),
                    loaded: true,
                };

                for dw in DEFAULT_WEAPONS {
                    p_loadout
                        .weapons
                        .insert(dw.uuid.to_string(), self.resolve_skin(dw.uuid, "", ""));
                }

                if let Some(items) = loadout_obj.get("Items").and_then(|i| i.as_object()) {
                    for (weapon_id, item_val) in items {
                        if !is_playable_weapon(weapon_id) {
                            continue;
                        }
                        let mut skin_id = String::new();
                        let mut chroma_id = String::new();

                        if let Some(sockets) = item_val.get("Sockets") {
                            if let Some(sock_map) = sockets.as_object() {
                                for (sock_key, sock_val) in sock_map {
                                    let s_id = sock_val
                                        .get("ID")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(sock_key)
                                        .to_lowercase();
                                    let item_id = sock_val
                                        .get("Item")
                                        .and_then(|i| i.get("ID"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();

                                    if s_id == "bcef87d6-209b-46c6-8b19-fbe40bd95abc" {
                                        skin_id = item_id;
                                    } else if s_id == "3ad1b2b2-acdb-4524-852f-954a76ddae0a" {
                                        chroma_id = item_id;
                                    }
                                }
                            } else if let Some(sock_arr) = sockets.as_array() {
                                for sock_val in sock_arr {
                                    let s_id = sock_val
                                        .get("ID")
                                        .or_else(|| sock_val.get("id"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_lowercase();
                                    let item_id = sock_val
                                        .get("Item")
                                        .and_then(|i| i.get("ID").or_else(|| i.get("id")))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string();

                                    if s_id == "bcef87d6-209b-46c6-8b19-fbe40bd95abc" {
                                        skin_id = item_id;
                                    } else if s_id == "3ad1b2b2-acdb-4524-852f-954a76ddae0a" {
                                        chroma_id = item_id;
                                    }
                                }
                            }
                        }

                        if skin_id.is_empty() {
                            skin_id = item_val
                                .get("SkinID")
                                .or_else(|| item_val.get("skinId"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                        }
                        if chroma_id.is_empty() {
                            chroma_id = item_val
                                .get("ChromaID")
                                .or_else(|| item_val.get("chromaId"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                        }

                        let canon_w = DEFAULT_WEAPONS
                            .iter()
                            .find(|dw| dw.uuid.eq_ignore_ascii_case(weapon_id))
                            .map(|dw| dw.uuid)
                            .unwrap_or(weapon_id);
                        let wsi = self.resolve_skin(canon_w, &skin_id, &chroma_id);
                        p_loadout.weapons.insert(canon_w.to_string(), wsi);
                    }
                }

                result.insert(subject.to_lowercase(), p_loadout);
            }
        }

        if let Some(guns_arr) = val.get("Guns").and_then(|v| v.as_array()) {
            let mut subject = val
                .get("Subject")
                .or_else(|| val.get("subject"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if subject.is_empty() && !fallback_puuid.is_empty() {
                subject = fallback_puuid;
            }
            if !subject.is_empty() {
                let mut p_loadout = PlayerWeaponLoadout {
                    puuid: subject.to_string(),
                    weapons: HashMap::new(),
                    loaded: true,
                };
                for dw in DEFAULT_WEAPONS {
                    p_loadout
                        .weapons
                        .insert(dw.uuid.to_string(), self.resolve_skin(dw.uuid, "", ""));
                }
                for gun in guns_arr {
                    let w_id = gun
                        .get("ID")
                        .or_else(|| gun.get("id"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if !is_playable_weapon(w_id) {
                        continue;
                    }
                    let skin_id = gun
                        .get("SkinLevelID")
                        .or_else(|| gun.get("SkinID"))
                        .or_else(|| gun.get("skinId"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let chroma_id = gun
                        .get("ChromaID")
                        .or_else(|| gun.get("chromaId"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");

                    let canon_w = DEFAULT_WEAPONS
                        .iter()
                        .find(|dw| dw.uuid.eq_ignore_ascii_case(w_id))
                        .map(|dw| dw.uuid)
                        .unwrap_or(w_id);
                    let wsi = self.resolve_skin(canon_w, skin_id, chroma_id);
                    p_loadout.weapons.insert(canon_w.to_string(), wsi);
                }
                result.insert(subject.to_lowercase(), p_loadout);
            }
        }

        result
    }
}

pub fn is_kuronami_name(skin_name: &str, full_name: &str) -> bool {
    let s_low = skin_name.to_lowercase();
    let f_low = full_name.to_lowercase();
    s_low.contains("kuronami")
        || f_low.contains("kuronami")
        || s_low.contains("куронами")
        || f_low.contains("куронами")
}

pub fn check_kuronami_weapon(w_name: &str, skin_name: &str, full_name: &str) -> Option<String> {
    if !is_kuronami_name(skin_name, full_name) {
        return None;
    }
    let w_low = w_name.to_lowercase();
    if w_low.contains("vandal") || w_name.contains("Вандал") {
        Some("Вандал".to_string())
    } else if w_low.contains("phantom") || w_name.contains("Фантом") {
        Some("Фантом".to_string())
    } else {
        Some(w_name.to_string())
    }
}

pub fn is_nocturnum_name(skin_name: &str, full_name: &str) -> bool {
    let s_low = skin_name.to_lowercase();
    let f_low = full_name.to_lowercase();
    if s_low.contains("nocturnum") || f_low.contains("nocturnum") {
        return true;
    }
    (s_low.contains("остри") || f_low.contains("остри"))
        && (s_low.contains("тьм") || f_low.contains("тьм"))
}

pub fn check_nocturnum_weapon(w_name: &str, skin_name: &str, full_name: &str) -> Option<String> {
    if !is_nocturnum_name(skin_name, full_name) {
        return None;
    }
    let w_low = w_name.to_lowercase();
    if w_low.contains("phantom") || w_name.contains("Фантом") {
        Some("Фантом".to_string())
    } else if w_low.contains("vandal") || w_name.contains("Вандал") {
        Some("Вандал".to_string())
    } else if w_low.contains("classic") || w_name.contains("Классик") {
        Some("Classic".to_string())
    } else if w_low.contains("marshal") || w_name.contains("Маршал") {
        Some("Marshal".to_string())
    } else if w_low.contains("bulldog") || w_name.contains("Бульдог") {
        Some("Bulldog".to_string())
    } else {
        Some(w_name.to_string())
    }
}

pub fn is_primordium_name(skin_name: &str, full_name: &str) -> bool {
    let s_low = skin_name.to_lowercase();
    let f_low = full_name.to_lowercase();
    s_low.contains("primord")
        || f_low.contains("primord")
        || s_low.contains("первоначал")
        || f_low.contains("первоначал")
}

pub fn check_primordium_weapon(w_name: &str, skin_name: &str, full_name: &str) -> Option<String> {
    if !is_primordium_name(skin_name, full_name) {
        return None;
    }
    let w_low = w_name.to_lowercase();
    if w_low.contains("vandal") || w_name.contains("Вандал") {
        Some("Вандал".to_string())
    } else if w_low.contains("phantom") || w_name.contains("Фантом") {
        Some("Фантом".to_string())
    } else if w_low.contains("spectre") || w_name.contains("Спектр") {
        Some("Spectre".to_string())
    } else if w_low.contains("shorty") || w_name.contains("Шорти") {
        Some("Shorty".to_string())
    } else if w_low.contains("melee")
        || w_name.contains("Нож")
        || w_name.contains("Клинк")
        || skin_name.contains("Клинки")
        || full_name.contains("Blades")
    {
        Some("Клинки".to_string())
    } else {
        Some(w_name.to_string())
    }
}

pub fn is_neo_frontier_name(skin_name: &str, full_name: &str) -> bool {
    let s_low = skin_name.to_lowercase();
    let f_low = full_name.to_lowercase();
    s_low.contains("neo frontier")
        || f_low.contains("neo frontier")
        || s_low.contains("neo_frontier")
        || f_low.contains("neo_frontier")
        || s_low.contains("neofrontier")
        || f_low.contains("neofrontier")
        || s_low.contains("фронтир")
        || f_low.contains("фронтир")
}

pub fn check_neo_frontier_weapon(w_name: &str, skin_name: &str, full_name: &str) -> Option<String> {
    if !is_neo_frontier_name(skin_name, full_name) {
        return None;
    }
    let w_low = w_name.to_lowercase();
    if w_low.contains("sheriff") || w_name.contains("Шериф") {
        Some("Шериф".to_string())
    } else if w_low.contains("marshal") || w_name.contains("Маршал") {
        Some("Маршал".to_string())
    } else if w_low.contains("phantom") || w_name.contains("Фантом") {
        Some("Фантом".to_string())
    } else if w_low.contains("odin") || w_name.contains("Один") {
        Some("Один".to_string())
    } else if w_low.contains("melee")
        || w_name.contains("Нож")
        || w_name.contains("Топор")
        || skin_name.contains("Топор")
        || full_name.contains("Axe")
    {
        Some("Топор".to_string())
    } else {
        Some(w_name.to_string())
    }
}

pub fn apply_loadout_to_player(loadout: &PlayerWeaponLoadout, player: &mut PlayerInfo) {
    if !loadout.loaded {
        return;
    }
    let mut custom_count = 0;
    let mut k_found = false;
    let mut k_w = String::new();
    let mut n_found = false;
    let mut n_w = String::new();
    let mut pr_found = false;
    let mut pr_w = String::new();
    let mut nf_found = false;
    let mut nf_w = String::new();

    for w in loadout.weapons.values() {
        if w.is_custom {
            custom_count += 1;
        }
        if let Some(out) = check_kuronami_weapon(&w.weapon_name, &w.skin_name, &w.full_name) {
            k_found = true;
            k_w = out;
        }
        if let Some(out) = check_nocturnum_weapon(&w.weapon_name, &w.skin_name, &w.full_name) {
            n_found = true;
            n_w = out;
        }
        if let Some(out) = check_primordium_weapon(&w.weapon_name, &w.skin_name, &w.full_name) {
            pr_found = true;
            pr_w = out;
        }
        if let Some(out) = check_neo_frontier_weapon(&w.weapon_name, &w.skin_name, &w.full_name) {
            nf_found = true;
            nf_w = out;
        }
    }

    player.skins_loaded = true;
    player.custom_skin_count = custom_count;
    player.is_booster = custom_count <= 2;
    player.has_kuronami = k_found;
    player.kuronami_weapon = k_w;
    player.has_nocturnum = n_found;
    player.nocturnum_weapon = n_w;
    player.has_primordium = pr_found;
    player.primordium_weapon = pr_w;
    player.has_neo_frontier = nf_found;
    player.neo_frontier_weapon = nf_w;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loadout_parsing_and_collections() {
        let db = WeaponDb::default();
        let weapons_json = r#"{
            "data": [{
                "uuid": "9c82e19d-4575-0200-1a81-3eacf00cf872",
                "displayName": "Vandal",
                "category": "EEquippableCategory::Rifle",
                "skins": [{
                    "uuid": "skin-kuro",
                    "displayName": "Kuronami Vandal",
                    "levels": [{"uuid": "lvl-kuro"}],
                    "chromas": [
                        {"uuid": "chr-0", "displayName": "Kuronami Vandal"},
                        {"uuid": "chr-1", "displayName": "Kuronami Vandal (Variant 1 \"Purple\")"}
                    ]
                }]
            }]
        }"#;
        db.parse_weapons_json(weapons_json);

        let loadout_json: Value = serde_json::from_str(r#"{
            "Subject": "test-puuid",
            "Guns": [{
                "ID": "9c82e19d-4575-0200-1a81-3eacf00cf872",
                "SkinLevelID": "lvl-kuro",
                "ChromaID": "chr-1"
            }]
        }"#).unwrap();

        let parsed = db.parse_loadouts_json(&loadout_json, "");
        let pl = parsed.get("test-puuid").expect("loadout missing");
        assert_eq!(pl.weapons.len(), 19);

        let mut p = PlayerInfo::default();
        apply_loadout_to_player(pl, &mut p);
        assert!(p.skins_loaded);
        assert_eq!(p.custom_skin_count, 1);
        assert!(p.has_kuronami);
        assert_eq!(p.kuronami_weapon, "Вандал");
    }
}
