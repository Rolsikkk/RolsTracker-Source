use std::collections::HashMap;
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::Value;

use super::models::{Lockfile, MatchState, PlayerInfo, Session};

pub const CLIENT_PLATFORM: &str = "eyJwbGF0Zm9ybVR5cGUiOiJQQyIsInBsYXRmb3JtT1MiOiJXaW5kb3dzIiwicGxhdGZvcm1PU1ZlcnNpb24iOiIxMC4wLjE5MDQyLjEuMjU2LjY0Yml0IiwicGxhdGZvcm1DaGlwc2V0IjoiVW5rbm93biJ9";

pub fn make_riot_headers(session: &Session) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(&format!("Bearer {}", session.access_token)) {
        headers.insert("Authorization", v);
    }
    if let Ok(v) = HeaderValue::from_str(&session.token) {
        headers.insert("X-Riot-Entitlements-JWT", v);
    }
    if let Ok(v) = HeaderValue::from_str(CLIENT_PLATFORM) {
        headers.insert("X-Riot-ClientPlatform", v);
    }
    if let Ok(v) = HeaderValue::from_str(&session.client_version) {
        headers.insert("X-Riot-ClientVersion", v);
    }
    headers
}

pub async fn update_names_from_local_chat(
    lock: &Lockfile,
    client: &reqwest::Client,
    name_cache: &mut HashMap<String, (String, String)>,
) {
    if lock.port == 0 || lock.password.is_empty() {
        return;
    }
    let auth = base64::engine::general_purpose::STANDARD.encode(format!("riot:{}", lock.password));
    let url = format!("https://127.0.0.1:{}/chat/v5/participants", lock.port);

    if let Ok(res) = client
        .get(&url)
        .header("Authorization", format!("Basic {}", auth))
        .send()
        .await
    {
        if res.status() == 200 {
            if let Ok(json_val) = res.json::<Value>().await {
                if let Some(participants) = json_val.get("participants").and_then(|v| v.as_array()) {
                    for p in participants {
                        let puuid = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        let name = p.get("game_name").and_then(|v| v.as_str()).unwrap_or("");
                        let tag = p.get("game_tag").and_then(|v| v.as_str()).unwrap_or("");
                        if !puuid.is_empty() && !name.is_empty() && name != "Player" {
                            name_cache.insert(puuid.to_string(), (name.to_string(), tag.to_string()));
                        }
                    }
                }
            }
        }
    }
}

pub async fn get_live_match_state(session: &Session, client: &reqwest::Client) -> MatchState {
    let headers = make_riot_headers(session);
    let mut state = MatchState::default();

    // 1. Core-Game check
    let core_url = format!("https://{}/core-game/v1/players/{}", session.glz_host, session.puuid);
    if let Ok(res) = client.get(&core_url).headers(headers.clone()).send().await {
        if res.status() == 200 {
            if let Ok(player_json) = res.json::<Value>().await {
                let match_id = player_json
                    .get("MatchID")
                    .or_else(|| player_json.get("matchId"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if !match_id.is_empty() {
                    let match_url = format!("https://{}/core-game/v1/matches/{}", session.glz_host, match_id);
                    if let Ok(m_res) = client.get(&match_url).headers(headers.clone()).send().await {
                        if m_res.status() == 200 {
                            if let Ok(m_json) = m_res.json::<Value>().await {
                                state.match_id = match_id;
                                state.phase = "coregame".to_string();
                                state.map_id = m_json.get("MapID").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                state.mode = m_json.get("ModeID").and_then(|v| v.as_str()).unwrap_or("").to_string();

                                if let Some(players) = m_json.get("Players").and_then(|v| v.as_array()) {
                                    for p in players {
                                        let subject = p.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
                                        if subject.is_empty() {
                                            continue;
                                        }
                                        let team_id = p.get("TeamID").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                        let character_id = p.get("CharacterID").and_then(|v| v.as_str()).unwrap_or("").to_string();

                                        let mut incognito = false;
                                        let mut account_level = 0;
                                        if let Some(identity) = p.get("PlayerIdentity") {
                                            incognito = identity.get("Incognito").and_then(|v| v.as_bool()).unwrap_or(false);
                                            account_level = identity.get("AccountLevel").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                        }

                                        state.players.push(PlayerInfo {
                                            puuid: subject.to_string(),
                                            team_id,
                                            character_id,
                                            incognito,
                                            account_level,
                                            ..Default::default()
                                        });
                                    }
                                }
                                return state;
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Pre-Game check
    let pre_url = format!("https://{}/pregame/v1/players/{}", session.glz_host, session.puuid);
    if let Ok(res) = client.get(&pre_url).headers(headers.clone()).send().await {
        if res.status() == 200 {
            if let Ok(player_json) = res.json::<Value>().await {
                let match_id = player_json
                    .get("MatchID")
                    .or_else(|| player_json.get("matchId"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if !match_id.is_empty() {
                    let match_url = format!("https://{}/pregame/v1/matches/{}", session.glz_host, match_id);
                    if let Ok(m_res) = client.get(&match_url).headers(headers.clone()).send().await {
                        if m_res.status() == 200 {
                            if let Ok(m_json) = m_res.json::<Value>().await {
                                state.match_id = match_id;
                                state.phase = "pregame".to_string();
                                state.map_id = m_json.get("MapID").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                state.mode = m_json.get("ModeID").and_then(|v| v.as_str()).unwrap_or("").to_string();

                                // Extract AllyTeam and EnemyTeam or Teams
                                let parse_team = |players: &Vec<Value>, team_id: &str, state_players: &mut Vec<PlayerInfo>| {
                                    for p in players {
                                        let subject = p.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
                                        if subject.is_empty() {
                                            continue;
                                        }
                                        let character_id = p.get("CharacterID").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                        let character_selection_state = p
                                            .get("CharacterSelectionState")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();

                                        state_players.push(PlayerInfo {
                                            puuid: subject.to_string(),
                                            team_id: team_id.to_string(),
                                            character_id,
                                            character_selection_state,
                                            ..Default::default()
                                        });
                                    }
                                };

                                if let Some(ally) = m_json.get("AllyTeam").and_then(|t| t.get("Players")).and_then(|v| v.as_array()) {
                                    parse_team(ally, "Blue", &mut state.players);
                                }
                                if let Some(enemy) = m_json.get("EnemyTeam").and_then(|t| t.get("Players")).and_then(|v| v.as_array()) {
                                    parse_team(enemy, "Red", &mut state.players);
                                }
                                if state.players.is_empty() {
                                    if let Some(teams) = m_json.get("Teams").and_then(|v| v.as_array()) {
                                        for t in teams {
                                            let tid = t.get("TeamID").and_then(|v| v.as_str()).unwrap_or("Blue");
                                            if let Some(players) = t.get("Players").and_then(|v| v.as_array()) {
                                                parse_team(players, tid, &mut state.players);
                                            }
                                        }
                                    }
                                }

                                return state;
                            }
                        }
                    }
                }
            }
        }
    }

    state.phase = "none".to_string();
    state
}

pub async fn resolve_display_names(
    session: &Session,
    client: &reqwest::Client,
    players: &mut [PlayerInfo],
    name_cache: &HashMap<String, (String, String)>,
) {
    let mut missing_puuids: Vec<Value> = Vec::new();
    for p in players.iter_mut() {
        if let Some((name, tag)) = name_cache.get(&p.puuid) {
            p.game_name = name.clone();
            p.tag_line = tag.clone();
        } else {
            missing_puuids.push(Value::String(p.puuid.clone()));
        }
    }

    if missing_puuids.is_empty() {
        return;
    }

    let headers = make_riot_headers(session);
    let url = format!("https://{}/name-service/v2/players", session.pd_host);

    if let Ok(res) = client
        .put(&url)
        .headers(headers)
        .json(&missing_puuids)
        .send()
        .await
    {
        if res.status() == 200 {
            if let Ok(arr) = res.json::<Vec<Value>>().await {
                for item in arr {
                    let subject = item.get("Subject").and_then(|v| v.as_str()).unwrap_or("");
                    let game_name = item.get("GameName").and_then(|v| v.as_str()).unwrap_or("");
                    let tag_line = item.get("TagLine").and_then(|v| v.as_str()).unwrap_or("");

                    if !subject.is_empty() && !game_name.is_empty() {
                        for p in players.iter_mut() {
                            if p.puuid == subject && (p.game_name.is_empty() || p.game_name == "Player") {
                                p.game_name = game_name.to_string();
                                p.tag_line = tag_line.to_string();
                            }
                        }
                    }
                }
            }
        }
    }
}

pub async fn fetch_mmr(
    session: &Session,
    client: &reqwest::Client,
    puuid: &str,
) -> Option<(i32, i32, i32, i32, i32, i32)> {
    let headers = make_riot_headers(session);
    let url = format!("https://{}/mmr/v1/players/{}", session.pd_host, puuid);

    let res = client.get(&url).headers(headers).send().await.ok()?;
    if res.status() != 200 {
        return None;
    }

    let j: Value = res.json().await.ok()?;
    let mut tier = 0;
    let mut rr = 0;
    let mut peak_tier = 0;
    let mut peak_rr = 0;
    let mut total_wins = 0;
    let mut total_games = 0;

    if let Some(lcu) = j.get("LatestCompetitiveUpdate") {
        tier = lcu.get("TierAfterUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        rr = lcu.get("RankedRatingAfterUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    }

    if let Some(comp) = j.get("QueueSkills").and_then(|q| q.get("competitive")) {
        let latest_season_id = j
            .get("LatestCompetitiveUpdate")
            .and_then(|lcu| lcu.get("SeasonID"))
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if let Some(seasons) = comp.get("SeasonalInfoBySeasonID").and_then(|v| v.as_object()) {
            if !latest_season_id.is_empty() {
                if let Some(s_data) = seasons.get(latest_season_id) {
                    if let Some(t) = s_data.get("CompetitiveTier").and_then(|v| v.as_i64()) {
                        if t > 0 {
                            tier = t as i32;
                            if let Some(r) = s_data.get("RankedRating").and_then(|v| v.as_i64()) {
                                rr = r as i32;
                            }
                        }
                    }
                    total_games = s_data.get("NumberOfGames").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    total_wins = s_data.get("NumberOfWinsWithPlacements").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                }
            }

            for (_s_id, s_data) in seasons {
                if let Some(t) = s_data.get("CompetitiveTier").and_then(|v| v.as_i64()) {
                    let t_val = t as i32;
                    let r_val = s_data.get("RankedRating").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    if t_val > peak_tier {
                        peak_tier = t_val;
                        peak_rr = r_val;
                    } else if t_val == peak_tier && r_val > peak_rr {
                        peak_rr = r_val;
                    }
                }
            }
        }
    }

    let losses = (total_games - total_wins).max(0);
    Some((tier, rr, total_wins, losses, peak_tier, peak_rr))
}

pub async fn get_owned_agents(session: &Session, client: &reqwest::Client) -> Vec<String> {
    let headers = make_riot_headers(session);
    let url = format!(
        "https://{}/store/v1/entitlements/{}/01d62523-410e-e814-ab36-87936416381a",
        session.pd_host, session.puuid
    );

    let mut owned = Vec::new();
    if let Ok(res) = client.get(&url).headers(headers).send().await {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                if let Some(ent_groups) = j.get("EntitlementsByTypes").and_then(|v| v.as_array()) {
                    for group in ent_groups {
                        let type_id = group.get("ItemTypeID").and_then(|v| v.as_str()).unwrap_or("");
                        if type_id.is_empty() || type_id == "01bb38e1-da47-4e6a-9b3d-945fe4655707" {
                            if let Some(items) = group.get("Entitlements").and_then(|v| v.as_array()) {
                                for item in items {
                                    if let Some(id) = item.get("ItemID").and_then(|v| v.as_str()) {
                                        owned.push(id.to_lowercase());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    owned
}

pub async fn lock_in_agent(
    session: &Session,
    client: &reqwest::Client,
    match_id: &str,
    character_id: &str,
) -> Result<(), String> {
    let headers = make_riot_headers(session);
    let url = format!(
        "https://{}/pregame/v1/matches/{}/lock/{}",
        session.glz_host, match_id, character_id
    );

    let res = client
        .post(&url)
        .headers(headers)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.status().is_success() {
        Ok(())
    } else {
        Err(format!("HTTP {}", res.status()))
    }
}

pub async fn dodge_match(session: &Session, client: &reqwest::Client, match_id: &str) -> Result<(), String> {
    let headers = make_riot_headers(session);
    let url = format!("https://{}/pregame/v1/matches/{}/quit", session.glz_host, match_id);

    let res = client
        .post(&url)
        .headers(headers)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.status().is_success() {
        Ok(())
    } else {
        Err(format!("HTTP {}", res.status()))
    }
}
