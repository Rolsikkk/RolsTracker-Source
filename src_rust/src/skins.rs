#![allow(dead_code)]

use std::collections::HashMap;
use std::path::Path;
use serde_json::Value;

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

pub struct WeaponDb {
    pub weapon_names: HashMap<String, String>,
    pub skin_names: HashMap<String, String>,
    pub chroma_names: HashMap<String, String>,
}

impl WeaponDb {
    pub async fn load_or_fetch(client: &reqwest::Client) -> Self {
        let cache_path = Path::new("weapons_cache.json");
        let content_opt = if cache_path.exists() {
            std::fs::read_to_string(cache_path).ok()
        } else {
            None
        };

        let json_str = if let Some(c) = content_opt {
            c
        } else {
            let fetched = match client.get("https://valorant-api.com/v1/weapons?language=ru-RU").send().await {
                Ok(r) => r.text().await.ok(),
                Err(_) => None,
            };

            if let Some(ref text) = fetched {
                let _ = std::fs::write(cache_path, text);
            }
            fetched.unwrap_or_default()
        };

        let mut weapon_names = HashMap::new();
        let mut skin_names = HashMap::new();
        let mut chroma_names = HashMap::new();

        if let Ok(v) = serde_json::from_str::<Value>(&json_str) {
            if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                for w in arr {
                    let w_uuid = w.get("uuid").and_then(|s| s.as_str()).unwrap_or("").to_lowercase();
                    let w_name = w.get("displayName").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    if !w_uuid.is_empty() {
                        weapon_names.insert(w_uuid.clone(), w_name.clone());
                    }

                    if let Some(skins) = w.get("skins").and_then(|s| s.as_array()) {
                        for s in skins {
                            let s_uuid = s.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                            let s_name = s.get("displayName").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            if !s_uuid.is_empty() {
                                skin_names.insert(s_uuid.clone(), s_name.clone());
                            }

                            if let Some(levels) = s.get("levels").and_then(|l| l.as_array()) {
                                for l in levels {
                                    if let Some(l_uuid) = l.get("uuid").and_then(|v| v.as_str()) {
                                        skin_names.insert(l_uuid.to_lowercase(), s_name.clone());
                                    }
                                }
                            }

                            if let Some(chromas) = s.get("chromas").and_then(|c| c.as_array()) {
                                let total_chromas = chromas.len();
                                for (c_idx, c) in chromas.iter().enumerate() {
                                    let c_uuid = c.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                                    let c_name = c.get("displayName").and_then(|v| v.as_str()).unwrap_or("");
                                    if !c_uuid.is_empty() {
                                        let var_name = if total_chromas > 1 {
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
                                        chroma_names.insert(c_uuid.clone(), var_name);
                                        if !skin_names.contains_key(&c_uuid) {
                                            skin_names.insert(c_uuid, s_name.clone());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Self {
            weapon_names,
            skin_names,
            chroma_names,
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

        let weapon_def = DEFAULT_WEAPONS.iter().find(|dw| dw.uuid.to_lowercase() == w_lower);
        let weapon_name = weapon_def
            .map(|dw| dw.name.to_string())
            .or_else(|| self.weapon_names.get(&w_lower).cloned())
            .unwrap_or_else(|| "Оружие".to_string());

        let category = weapon_def
            .map(|dw| dw.category.to_string())
            .unwrap_or_else(|| "ДРУГОЕ".to_string());

        let skin_name = self
            .skin_names
            .get(&s_lower)
            .cloned()
            .unwrap_or_else(|| format!("Стандартный {}", weapon_name));

        let chroma_name = self.chroma_names.get(&c_lower).cloned().unwrap_or_default();

        let is_custom = !(skin_name.contains("Стандарт")
            || skin_name.contains("Standard")
            || skin_name == weapon_name
            || skin_name == "Melee"
            || skin_name.is_empty());

        let full_name = if is_custom && !chroma_name.is_empty() && chroma_name != "Базовая" {
            format!("{} ({})", skin_name, chroma_name)
        } else {
            skin_name.clone()
        };

        WeaponSkinInfo {
            weapon_uuid: w_lower,
            weapon_name,
            category,
            skin_uuid: s_lower,
            skin_name,
            chroma_uuid: c_lower,
            chroma_name,
            full_name,
            is_custom,
        }
    }

    pub fn parse_loadouts_json(&self, val: &Value, fallback_puuid: &str) -> HashMap<String, PlayerWeaponLoadout> {
        let mut result = HashMap::new();

        // Format 1: /core-game/v1/matches/{id}/loadouts -> "Loadouts": [ ... ]
        if let Some(loadouts_arr) = val.get("Loadouts").and_then(|v| v.as_array()) {
            for entry in loadouts_arr {
                let mut subject = entry.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
                let mut loadout_obj = entry.get("Loadout");
                if loadout_obj.is_none() {
                    loadout_obj = Some(entry);
                }
                if let Some(lo) = loadout_obj {
                    if subject.is_empty() {
                        subject = lo.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
                    }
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

                // Initialize all 19 default weapons first
                for dw in DEFAULT_WEAPONS {
                    p_loadout.weapons.insert(
                        dw.uuid.to_string(),
                        self.resolve_skin(dw.uuid, "", ""),
                    );
                }

                if let Some(items) = loadout_obj.and_then(|l| l.get("Items")).and_then(|i| i.as_object()) {
                    for (weapon_id, item_val) in items {
                        let mut skin_id = String::new();
                        let mut chroma_id = String::new();

                        if let Some(sockets) = item_val.get("Sockets") {
                            if let Some(sock_map) = sockets.as_object() {
                                for (sock_key, sock_val) in sock_map {
                                    let s_key_lower = sock_key.to_lowercase();
                                    let s_id = sock_val.get("ID").and_then(|v| v.as_str()).unwrap_or(&s_key_lower).to_lowercase();
                                    let item_id = sock_val.get("Item").and_then(|i| i.get("ID")).and_then(|v| v.as_str()).unwrap_or("").to_string();

                                    if s_id == "bcef87d6-209b-46c6-8b19-fbe40bd95abc" {
                                        skin_id = item_id;
                                    } else if s_id == "3ad1b2b2-acdb-4524-852f-954a76ddae0a" {
                                        chroma_id = item_id;
                                    }
                                }
                            } else if let Some(sock_arr) = sockets.as_array() {
                                for sock_val in sock_arr {
                                    let s_id = sock_val.get("ID").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                                    let item_id = sock_val.get("Item").and_then(|i| i.get("ID")).and_then(|v| v.as_str()).unwrap_or("").to_string();

                                    if s_id == "bcef87d6-209b-46c6-8b19-fbe40bd95abc" {
                                        skin_id = item_id;
                                    } else if s_id == "3ad1b2b2-acdb-4524-852f-954a76ddae0a" {
                                        chroma_id = item_id;
                                    }
                                }
                            }
                        }

                        if skin_id.is_empty() {
                            skin_id = item_val.get("SkinID").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        }
                        if chroma_id.is_empty() {
                            chroma_id = item_val.get("ChromaID").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        }

                        let canon_w = DEFAULT_WEAPONS.iter().find(|dw| dw.uuid.eq_ignore_ascii_case(weapon_id)).map(|dw| dw.uuid).unwrap_or(weapon_id);
                        let wsi = self.resolve_skin(canon_w, &skin_id, &chroma_id);
                        p_loadout.weapons.insert(canon_w.to_string(), wsi);
                    }
                }

                result.insert(subject.to_string(), p_loadout);
            }
        }

        // Format 2: /personalization/v2/players/{puuid}/playerloadout -> "Guns": [ ... ]
        if let Some(guns_arr) = val.get("Guns").and_then(|v| v.as_array()) {
            let mut subject = val.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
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
                    p_loadout.weapons.insert(
                        dw.uuid.to_string(),
                        self.resolve_skin(dw.uuid, "", ""),
                    );
                }

                for gun in guns_arr {
                    let w_id = gun.get("ID").and_then(|v| v.as_str()).unwrap_or("");
                    let skin_id = gun.get("SkinLevelID")
                        .or_else(|| gun.get("SkinID"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let chroma_id = gun.get("ChromaID").and_then(|v| v.as_str()).unwrap_or("");

                    let canon_w = DEFAULT_WEAPONS.iter().find(|dw| dw.uuid.eq_ignore_ascii_case(w_id)).map(|dw| dw.uuid).unwrap_or(w_id);
                    let wsi = self.resolve_skin(canon_w, skin_id, chroma_id);
                    p_loadout.weapons.insert(canon_w.to_string(), wsi);
                }

                result.insert(subject.to_string(), p_loadout);
            }
        }

        result
    }
}

pub fn check_special_collections(
    skins: &[WeaponSkinInfo],
    player: &mut PlayerInfo,
) {
    let mut custom_count = 0;
    for s in skins {
        if s.is_custom {
            custom_count += 1;
        }

        let name_lower = s.skin_name.to_lowercase();
        let full_lower = s.full_name.to_lowercase();

        // 1. Kuronami
        if name_lower.contains("kuronami") || full_lower.contains("kuronami") || s.skin_name.contains("Куронами") {
            player.has_kuronami = true;
            player.kuronami_weapon = s.weapon_name.clone();
        }

        // 2. Nocturnum
        if name_lower.contains("nocturnum")
            || full_lower.contains("nocturnum")
            || (full_lower.contains("остри") && full_lower.contains("тьм"))
            || (s.skin_name.contains("Остри") && s.skin_name.contains("Тьм"))
        {
            player.has_nocturnum = true;
            player.nocturnum_weapon = s.weapon_name.clone();
        }

        // 3. Primordium
        if name_lower.contains("primord") || full_lower.contains("primord") || s.skin_name.contains("Первоначал") {
            player.has_primordium = true;
            player.primordium_weapon = s.weapon_name.clone();
        }

        // 4. Neo Frontier
        if name_lower.contains("neo frontier")
            || full_lower.contains("neo frontier")
            || name_lower.contains("neofrontier")
            || s.skin_name.contains("Фронтир")
            || full_lower.contains("фронтир")
        {
            player.has_neo_frontier = true;
            player.neo_frontier_weapon = s.weapon_name.clone();
        }
    }

    player.skins_loaded = true;
    player.custom_skin_count = custom_count;
    player.is_booster = custom_count <= 2;
}
