use std::collections::HashMap;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct AgentMeta {
    pub uuid: &'static str,
    pub name: &'static str,
    pub role: &'static str, // "Дуэлянт", "Инициатор", "Специалист", "Страж"
}

pub const ALL_AGENTS: &[AgentMeta] = &[
    // Дуэлянты
    AgentMeta { uuid: "ddd5a15c-4fbe-42fa-3789-11a55ca5ee04", name: "Hush", role: "Дуэлянт" },
    AgentMeta { uuid: "add6443a-41bd-e414-f6ad-e58d267f4e95", name: "Jett", role: "Дуэлянт" },
    AgentMeta { uuid: "a3bfb853-43b2-7238-a4f1-ad90e9e46bcc", name: "Reyna", role: "Дуэлянт" },
    AgentMeta { uuid: "f94c3b30-42be-e959-889c-5aa313dba261", name: "Raze", role: "Дуэлянт" },
    AgentMeta { uuid: "eb93336a-449b-9c1b-0a54-a891f7921d69", name: "Phoenix", role: "Дуэлянт" },
    AgentMeta { uuid: "7f94d92c-4234-0a36-9646-3a87eb8b5c89", name: "Yoru", role: "Дуэлянт" },
    AgentMeta { uuid: "bb2a4828-46eb-8cd1-e765-15848195d751", name: "Neon", role: "Дуэлянт" },
    AgentMeta { uuid: "0e38b510-41a8-5780-5e8f-568b2a4f2d6c", name: "Iso", role: "Дуэлянт" },

    // Инициаторы
    AgentMeta { uuid: "320b2a48-4d9b-a075-30f1-1f93a9b638fa", name: "Sova", role: "Инициатор" },
    AgentMeta { uuid: "5f8d3a7f-467b-97f3-062c-13acf203c006", name: "Breach", role: "Инициатор" },
    AgentMeta { uuid: "6f2a04ca-43e0-be17-7f36-b3908627744d", name: "Skye", role: "Инициатор" },
    AgentMeta { uuid: "601dbbe7-43ce-be57-2a40-4abd24953621", name: "KAY/O", role: "Инициатор" },
    AgentMeta { uuid: "dade69b4-4f5a-8528-247b-219e5a1facd6", name: "Fade", role: "Инициатор" },
    AgentMeta { uuid: "e370fa57-4757-3604-3648-499e1f642d3f", name: "Gekko", role: "Инициатор" },
    AgentMeta { uuid: "b444168c-4e35-8076-db47-ef9bf368f384", name: "Tejo", role: "Инициатор" },

    // Специалисты
    AgentMeta { uuid: "9f0d8ba9-4140-b941-57d3-a7ad57c6b417", name: "Brimstone", role: "Специалист" },
    AgentMeta { uuid: "8e253930-4c05-31dd-1b6c-968525494517", name: "Omen", role: "Специалист" },
    AgentMeta { uuid: "707eab51-4836-f488-046a-cda6bf494859", name: "Viper", role: "Специалист" },
    AgentMeta { uuid: "41fb69c1-4189-7b37-f117-bcaf1e96f1bf", name: "Astra", role: "Специалист" },
    AgentMeta { uuid: "95b78ed7-4637-86d9-7e41-71ba8c293152", name: "Harbor", role: "Специалист" },
    AgentMeta { uuid: "1dbf2edd-4729-0984-3115-daa5eed44993", name: "Clove", role: "Специалист" },

    // Стражи
    AgentMeta { uuid: "569fdd95-4d10-43ab-ca70-79becc718b46", name: "Sage", role: "Страж" },
    AgentMeta { uuid: "117ed9e3-49f3-6512-3ccf-0cada7e3823b", name: "Cypher", role: "Страж" },
    AgentMeta { uuid: "1e58de9c-4950-5125-93e9-a0aee9f98746", name: "Killjoy", role: "Страж" },
    AgentMeta { uuid: "22697a3d-45bf-8dd7-4fec-84a9e28c69d7", name: "Chamber", role: "Страж" },
    AgentMeta { uuid: "cc8b64c8-4b25-4ff9-6e7f-37b4da43d235", name: "Deadlock", role: "Страж" },
    AgentMeta { uuid: "efba5359-4016-a1e5-7626-b1ae76895940", name: "Vyse", role: "Страж" },
];

pub const EXTRA_FALLBACK_AGENTS: &[(&str, &str)] = &[
    ("7c8a4701-4de6-9355-b254-e09bc2a34b72", "Miks"),
    ("92eeef5d-43b5-1d4a-8d03-b3927a09034b", "Veto"),
    ("df1cb487-4902-002e-5c17-d28e83e78588", "Waylay"),
];

pub const FALLBACK_MAPS: &[(&str, &str)] = &[
    ("/Game/Maps/AbilityDraft/AbilityDraft", "Gauntlet"),
    ("/Game/Maps/Ascent/Ascent", "Ascent"),
    ("/Game/Maps/Bonsai/Bonsai", "Split"),
    ("/Game/Maps/Canyon/Canyon", "Fracture"),
    ("/Game/Maps/Duality/Duality", "Bind"),
    ("/Game/Maps/Duel/Duel_1/Skirmish_A", "Столкновение A"),
    ("/Game/Maps/Duel/Duel_2/Skirmish_B", "Столкновение B"),
    ("/Game/Maps/Duel/Duel_3/Skirmish_C", "Столкновение C"),
    ("/Game/Maps/Duel/Duel_Heady/Skirmish_E", "Столкновение E"),
    ("/Game/Maps/Duel/Duel_Platform/Skirmish_D", "Столкновение D"),
    ("/Game/Maps/Foxtrot/Foxtrot", "Breeze"),
    ("/Game/Maps/HURM/HURM_Alley/HURM_Alley", "District"),
    ("/Game/Maps/HURM/HURM_Bowl/HURM_Bowl", "Kasbah"),
    ("/Game/Maps/HURM/HURM_Helix/HURM_Helix", "Drift"),
    ("/Game/Maps/HURM/HURM_HighTide/HURM_HighTide", "Glitch"),
    ("/Game/Maps/HURM/HURM_Yard/HURM_Yard", "Piazza"),
    ("/Game/Maps/Infinity/Infinity", "Abyss"),
    ("/Game/Maps/Jam/Jam", "Lotus"),
    ("/Game/Maps/Juliett/Juliett", "Sunset"),
    ("/Game/Maps/NPEV2/NPEV2", "Базовое обучение"),
    ("/Game/Maps/Pitt/Pitt", "Pearl"),
    ("/Game/Maps/Plummet/Plummet", "Summit"),
    ("/Game/Maps/Port/Port", "Icebox"),
    ("/Game/Maps/Poveglia/Range", "Стрельбище"),
    ("/Game/Maps/PovegliaV2/RangeV2", "Стрельбище"),
    ("/Game/Maps/Rook/Rook", "Corrode"),
    ("/Game/Maps/Triad/Triad", "Haven"),
];

pub struct AgentDatabase {
    pub agents: HashMap<String, String>,
    pub maps: HashMap<String, String>,
}

impl AgentDatabase {
    pub async fn load_or_fetch(client: &reqwest::Client) -> Self {
        let mut agents = HashMap::new();
        for a in ALL_AGENTS {
            agents.insert(a.uuid.to_lowercase(), a.name.to_string());
        }
        for (u, n) in EXTRA_FALLBACK_AGENTS {
            agents.insert(u.to_lowercase(), n.to_string());
        }

        if let Ok(res) = client
            .get("https://valorant-api.com/v1/agents?language=ru-RU&isPlayableCharacter=true")
            .send()
            .await
        {
            if res.status() == 200 {
                if let Ok(j) = res.json::<Value>().await {
                    if let Some(arr) = j.get("data").and_then(|v| v.as_array()) {
                        for item in arr {
                            if let (Some(u), Some(n)) = (
                                item.get("uuid").and_then(|v| v.as_str()),
                                item.get("displayName").and_then(|v| v.as_str()),
                            ) {
                                agents.insert(u.to_lowercase(), n.to_string());
                            }
                        }
                    }
                }
            }
        }

        let mut maps = HashMap::new();
        for (url, name) in FALLBACK_MAPS {
            maps.insert((*url).to_string(), (*name).to_string());
        }

        if let Ok(res) = client
            .get("https://valorant-api.com/v1/maps?language=ru-RU")
            .send()
            .await
        {
            if res.status() == 200 {
                if let Ok(j) = res.json::<Value>().await {
                    if let Some(arr) = j.get("data").and_then(|v| v.as_array()) {
                        for item in arr {
                            if let (Some(u), Some(n)) = (
                                item.get("mapUrl").and_then(|v| v.as_str()),
                                item.get("displayName").and_then(|v| v.as_str()),
                            ) {
                                maps.insert(u.to_string(), n.to_string());
                            }
                        }
                    }
                }
            }
        }

        Self { agents, maps }
    }

    pub fn get_agent_name(&self, character_id: &str) -> String {
        if character_id.is_empty() {
            return String::new();
        }
        let lower = character_id.to_lowercase();
        if let Some(name) = self.agents.get(&lower) {
            return name.clone();
        }
        if character_id.len() == 36 {
            "?".to_string()
        } else {
            character_id.to_string()
        }
    }

    pub fn get_map_name(&self, map_id: &str) -> String {
        self.maps
            .get(map_id)
            .cloned()
            .unwrap_or_else(|| map_id.to_string())
    }
}
