use std::collections::HashMap;
use std::path::Path;
use serde_json::Value;

use crate::riot::models::{PlayerInfo, WeaponSkinInfo};

#[derive(Clone, Debug)]
pub struct DefaultWeapon {
    pub uuid: &'static str,
    pub name: &'static str,
    pub category: &'static str,
}

pub const DEFAULT_WEAPONS: &[DefaultWeapon] = &[
    DefaultWeapon { uuid: "29a0cfab-485b-f5d5-779a-b59f85e204a8", name: "Classic", category: "ПИСТОЛЕТЫ" },
    DefaultWeapon { uuid: "42da8ccc-40d5-affc-beec-15aa47b42eda", name: "Shorty", category: "ПИСТОЛЕТЫ" },
    DefaultWeapon { uuid: "44d4e95c-4157-0037-81b2-17841bf2e8e3", name: "Frenzy", category: "ПИСТОЛЕТЫ" },
    DefaultWeapon { uuid: "1baa85b4-4c70-1284-64bb-6481dfc3bb4e", name: "Ghost", category: "ПИСТОЛЕТЫ" },
    DefaultWeapon { uuid: "e336c6b8-418d-9340-d77f-7a9e4cfe0702", name: "Sheriff", category: "ПИСТОЛЕТЫ" },
    DefaultWeapon { uuid: "f7e1b454-4ad4-1063-ec0a-159e56b58941", name: "Stinger", category: "ПИСТОЛЕТЫ-ПУЛЕМЁТЫ" },
    DefaultWeapon { uuid: "462080d1-4035-2937-7c09-27aa2a5c27a7", name: "Spectre", category: "ПИСТОЛЕТЫ-ПУЛЕМЁТЫ" },
    DefaultWeapon { uuid: "910be174-449b-c412-ab22-d0873436b21b", name: "Bucky", category: "ДРОБОВИКИ" },
    DefaultWeapon { uuid: "ec845bf4-4f79-ddda-a3da-0db3774b2794", name: "Judge", category: "ДРОБОВИКИ" },
    DefaultWeapon { uuid: "ae3de142-4d85-2547-dd26-4e90bed35cf7", name: "Bulldog", category: "ВИНТОВКИ" },
    DefaultWeapon { uuid: "4ade7faa-4cf1-8376-95ef-39884480959b", name: "Guardian", category: "ВИНТОВКИ" },
    DefaultWeapon { uuid: "ee8e8d15-496b-07ac-e5f6-8fae5d4c7b1a", name: "Phantom", category: "ВИНТОВКИ" },
    DefaultWeapon { uuid: "9c82e19d-4575-0200-1a81-3eacf00cf872", name: "Vandal", category: "ВИНТОВКИ" },
    DefaultWeapon { uuid: "c4883e50-4494-202c-3ec3-6b8a9284f00b", name: "Marshal", category: "СНАЙПЕРСКИЕ ВИНТОВКИ" },
    DefaultWeapon { uuid: "5f0aaf7a-4289-3998-d5ff-eb9a5cf7ef5c", name: "Outlaw", category: "СНАЙПЕРСКИЕ ВИНТОВКИ" },
    DefaultWeapon { uuid: "a03b24d3-4319-996d-0f8c-94bbfba1dfc7", name: "Operator", category: "СНАЙПЕРСКИЕ ВИНТОВКИ" },
    DefaultWeapon { uuid: "55d8a0f4-4274-ca67-fe2c-06ab45efdf58", name: "Ares", category: "ПУЛЕМЕТЫ" },
    DefaultWeapon { uuid: "63e6c2b6-4a8e-869c-3d4c-e38355226584", name: "Odin", category: "ПУЛЕМЕТЫ" },
    DefaultWeapon { uuid: "2f59173c-4bed-b6c3-2191-dea9b58be9c7", name: "Нож", category: "ХОЛОДНОЕ ОРУЖИЕ" },
];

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
                                for c in chromas {
                                    let c_uuid = c.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                                    let c_name = c.get("displayName").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                    if !c_uuid.is_empty() {
                                        chroma_names.insert(c_uuid, c_name);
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
            .unwrap_or_else(|| "Стандарт".to_string());

        let chroma_name = self.chroma_names.get(&c_lower).cloned().unwrap_or_default();

        let is_custom = !(skin_name.contains("Стандарт")
            || skin_name.contains("Standard")
            || skin_name == weapon_name
            || skin_name == "Melee"
            || skin_name.is_empty());

        let full_name = if !chroma_name.is_empty() && chroma_name != skin_name {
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
