use std::collections::HashMap;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct AgentMeta {
    pub uuid: &'static str,
    pub name: &'static str,
    pub role: &'static str,
}

pub const ALL_AGENTS: &[AgentMeta] = &[
    // Duelists
    AgentMeta { uuid: "add6443a-41bd-e414-f6ad-e58d267f4e95", name: "Jett", role: "Дуэлянт" },
    AgentMeta { uuid: "a3bfb853-43b2-7238-a4f1-ad90e9e46bcc", name: "Reyna", role: "Дуэлянт" },
    AgentMeta { uuid: "f94c3b30-42be-e959-889c-5aa313dba261", name: "Raze", role: "Дуэлянт" },
    AgentMeta { uuid: "eb93336a-449b-9c1b-0a54-a891f7921d69", name: "Phoenix", role: "Дуэлянт" },
    AgentMeta { uuid: "7f94d92c-4234-0a36-9646-3a87eb8b5c89", name: "Yoru", role: "Дуэлянт" },
    AgentMeta { uuid: "bb2a4828-46eb-8cd1-e765-15848195d751", name: "Neon", role: "Дуэлянт" },
    AgentMeta { uuid: "0e38b510-41a8-5780-5e8f-568b2a4f2d6c", name: "Iso", role: "Дуэлянт" },

    // Initiators
    AgentMeta { uuid: "320b2a48-4d9b-a075-30f1-1f93a9b638fa", name: "Sova", role: "Зачинщик" },
    AgentMeta { uuid: "5f8d3a7f-467b-97f3-062c-13acf203c006", name: "Breach", role: "Зачинщик" },
    AgentMeta { uuid: "6f2a04ca-43e0-be17-7f36-b3908627744d", name: "Skye", role: "Зачинщик" },
    AgentMeta { uuid: "601dbbe7-43ce-be57-2a40-4abd24953621", name: "KAY/O", role: "Зачинщик" },
    AgentMeta { uuid: "dade69b4-4f5a-8528-247b-219e5a1facd6", name: "Fade", role: "Зачинщик" },
    AgentMeta { uuid: "e370fa57-4757-3604-3648-499e1f642d3f", name: "Gekko", role: "Зачинщик" },
    AgentMeta { uuid: "b444168c-4e35-8076-db47-ef9bf368f384", name: "Tejo", role: "Зачинщик" },

    // Controllers
    AgentMeta { uuid: "9f0d8ba9-4140-b941-57d3-a7ad57c6b417", name: "Brimstone", role: "Специалист" },
    AgentMeta { uuid: "8e253930-4c05-31dd-1b6c-968525494517", name: "Omen", role: "Специалист" },
    AgentMeta { uuid: "707eab51-4836-f488-046a-cda6bf494859", name: "Viper", role: "Специалист" },
    AgentMeta { uuid: "41fb69c1-4189-7b37-f117-bcaf1e96f1bf", name: "Astra", role: "Специалист" },
    AgentMeta { uuid: "95b78ed7-4637-86d9-7e41-71ba8c293152", name: "Harbor", role: "Специалист" },
    AgentMeta { uuid: "1dbf2edd-4729-0984-3115-daa5eed44993", name: "Clove", role: "Специалист" },

    // Sentinels
    AgentMeta { uuid: "569fdd95-4d10-43ab-ca70-79becc718b46", name: "Sage", role: "Страж" },
    AgentMeta { uuid: "117ed9e3-49f3-6512-3ccf-0cada7e3823b", name: "Cypher", role: "Страж" },
    AgentMeta { uuid: "1e58de9c-4950-5125-93e9-a0aee9f98746", name: "Killjoy", role: "Страж" },
    AgentMeta { uuid: "22697a3d-45bf-8dd7-4fec-84a9e28c69d7", name: "Chamber", role: "Страж" },
    AgentMeta { uuid: "cc8b64c8-4b25-4ff9-6e7f-37b4da43d235", name: "Deadlock", role: "Страж" },
    AgentMeta { uuid: "efba5359-4016-a1e5-7626-b1ae76895940", name: "Vyse", role: "Страж" },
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

        if let Ok(res) = client.get("https://valorant-api.com/v1/agents?language=ru-RU&isPlayableCharacter=true").send().await {
            if res.status() == 200 {
                if let Ok(j) = res.json::<Value>().await {
                    if let Some(arr) = j.get("data").and_then(|v| v.as_array()) {
                        for item in arr {
                            if let (Some(u), Some(n)) = (item.get("uuid").and_then(|v| v.as_str()), item.get("displayName").and_then(|v| v.as_str())) {
                                agents.insert(u.to_lowercase(), n.to_string());
                            }
                        }
                    }
                }
            }
        }

        let mut maps = HashMap::new();
        maps.insert("/Game/Maps/Ascent/Ascent".to_string(), "Ascent".to_string());
        maps.insert("/Game/Maps/Bonsai/Bonsai".to_string(), "Split".to_string());
        maps.insert("/Game/Maps/Canyon/Canyon".to_string(), "Fracture".to_string());
        maps.insert("/Game/Maps/Duality/Duality".to_string(), "Bind".to_string());
        maps.insert("/Game/Maps/Foxtrot/Foxtrot".to_string(), "Breeze".to_string());
        maps.insert("/Game/Maps/Infinity/Infinity".to_string(), "Abyss".to_string());
        maps.insert("/Game/Maps/Jam/Jam".to_string(), "Lotus".to_string());
        maps.insert("/Game/Maps/Juliett/Juliett".to_string(), "Sunset".to_string());
        maps.insert("/Game/Maps/Port/Port".to_string(), "Icebox".to_string());
        maps.insert("/Game/Maps/Triad/Triad".to_string(), "Haven".to_string());
        maps.insert("/Game/Maps/Pitt/Pitt".to_string(), "Pearl".to_string());

        if let Ok(res) = client.get("https://valorant-api.com/v1/maps?language=ru-RU").send().await {
            if res.status() == 200 {
                if let Ok(j) = res.json::<Value>().await {
                    if let Some(arr) = j.get("data").and_then(|v| v.as_array()) {
                        for item in arr {
                            if let (Some(u), Some(n)) = (item.get("mapUrl").and_then(|v| v.as_str()), item.get("displayName").and_then(|v| v.as_str())) {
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
        let lower = character_id.to_lowercase();
        self.agents.get(&lower).cloned().unwrap_or_else(|| {
            if lower.is_empty() {
                "Выбирает...".to_string()
            } else {
                "Агент".to_string()
            }
        })
    }

    pub fn get_map_name(&self, map_id: &str) -> String {
        self.maps.get(map_id).cloned().unwrap_or_else(|| {
            if map_id.is_empty() {
                "Ожидание...".to_string()
            } else {
                map_id.to_string()
            }
        })
    }
}
