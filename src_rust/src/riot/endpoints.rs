use std::collections::{HashMap, HashSet};
use base64::Engine;
use chrono::{FixedOffset, NaiveDateTime, TimeZone};
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::Value;

use super::models::{Lockfile, MatchState, PlayerInfo, PostMatchInfo, RankCacheEntry, Session};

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

fn get_json_str<'a>(v: &'a Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(val) = v.get(*k) {
            if let Some(s) = val.as_str() {
                return s.to_string();
            }
            if let Some(n) = val.as_i64() {
                return n.to_string();
            }
        }
    }
    String::new()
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
    let auth_header = format!("Basic {}", auth);

    // 1. /chat/v5/participants (bypasses streamer mode using local chat session participants)
    let part_url = format!("https://127.0.0.1:{}/chat/v5/participants", lock.port);
    if let Ok(res) = client.get(&part_url).header("Authorization", &auth_header).send().await {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                if let Some(participants) = j.get("participants").and_then(|v| v.as_array()) {
                    for p in participants {
                        let puuid = get_json_str(p, &["puuid"]);
                        let g_name = get_json_str(p, &["game_name", "gameName", "name"]);
                        let g_tag = get_json_str(p, &["game_tag", "gameTag", "tag"]);
                        if !puuid.is_empty() && !g_name.is_empty() && g_name != "Player" {
                            name_cache.insert(puuid, (g_name, g_tag));
                        }
                    }
                }
            }
        }
    }

    // 2. /chat/v4/presences
    let pres_url = format!("https://127.0.0.1:{}/chat/v4/presences", lock.port);
    if let Ok(res) = client.get(&pres_url).header("Authorization", &auth_header).send().await {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                if let Some(presences) = j.get("presences").and_then(|v| v.as_array()) {
                    for p in presences {
                        let mut puuid = get_json_str(p, &["puuid"]);
                        if puuid.is_empty() {
                            let id_str = get_json_str(p, &["id"]);
                            if let Some(at) = id_str.find('@') {
                                puuid = id_str[..at].to_string();
                            }
                        }
                        let g_name = get_json_str(p, &["game_name", "gameName", "name"]);
                        let g_tag = get_json_str(p, &["game_tag", "gameTag", "tag"]);
                        if !puuid.is_empty() && !g_name.is_empty() && g_name != "Player" {
                            name_cache.insert(puuid, (g_name, g_tag));
                        }
                    }
                }
            }
        }
    }
}

pub async fn get_presences_party_map(
    lock: &Lockfile,
    client: &reqwest::Client,
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if lock.port == 0 || lock.password.is_empty() {
        return map;
    }
    let auth = base64::engine::general_purpose::STANDARD.encode(format!("riot:{}", lock.password));
    let url = format!("https://127.0.0.1:{}/chat/v4/presences", lock.port);

    if let Ok(res) = client
        .get(&url)
        .header("Authorization", format!("Basic {}", auth))
        .send()
        .await
    {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                if let Some(presences) = j.get("presences").and_then(|v| v.as_array()) {
                    for p in presences {
                        let mut puuid = get_json_str(p, &["puuid"]);
                        if puuid.is_empty() {
                            let id_str = get_json_str(p, &["id"]);
                            if let Some(at) = id_str.find('@') {
                                puuid = id_str[..at].to_string();
                            }
                        }
                        let priv_b64 = get_json_str(p, &["private"]);
                        if puuid.is_empty() || priv_b64.is_empty() {
                            continue;
                        }
                        if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(&priv_b64) {
                            if let Ok(priv_j) = serde_json::from_slice::<Value>(&decoded) {
                                let party_id = get_json_str(&priv_j, &["partyId", "partyID", "party_id"]);
                                if !party_id.is_empty()
                                    && party_id != "00000000-0000-0000-0000-000000000000"
                                {
                                    map.insert(puuid, party_id);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

pub async fn resolve_own_party(
    session: &Session,
    client: &reqwest::Client,
    players: &mut [PlayerInfo],
) {
    if session.glz_host.is_empty() || session.access_token.is_empty() || session.puuid.is_empty() {
        return;
    }
    let headers = make_riot_headers(session);
    let p_url = format!("https://{}/parties/v1/players/{}", session.glz_host, session.puuid);
    if let Ok(res) = client.get(&p_url).headers(headers.clone()).send().await {
        if res.status() == 200 {
            if let Ok(pj) = res.json::<Value>().await {
                let current_party_id = get_json_str(&pj, &["CurrentPartyID"]);
                if !current_party_id.is_empty()
                    && current_party_id != "00000000-0000-0000-0000-000000000000"
                {
                    let party_url = format!("https://{}/parties/v1/parties/{}", session.glz_host, current_party_id);
                    if let Ok(party_res) = client.get(&party_url).headers(headers).send().await {
                        if party_res.status() == 200 {
                            if let Ok(part_j) = party_res.json::<Value>().await {
                                if let Some(members) = part_j.get("Members").and_then(|v| v.as_array()) {
                                    if members.len() > 1 {
                                        let mut member_puuids = HashSet::new();
                                        for m in members {
                                            let sub = get_json_str(m, &["Subject", "subject"]);
                                            if !sub.is_empty() {
                                                member_puuids.insert(sub);
                                            }
                                        }
                                        for p in players.iter_mut() {
                                            if member_puuids.contains(&p.puuid) {
                                                p.party_id = current_party_id.clone();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn extract_muted(p: &Value) -> bool {
    if let Some(m) = p
        .get("PlayerIdentity")
        .and_then(|id| id.get("Muted"))
        .and_then(|v| v.as_bool())
    {
        return m;
    }
    p.get("IsMuted")
        .or_else(|| p.get("isMuted"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub async fn get_live_match_state(session: &Session, client: &reqwest::Client) -> MatchState {
    let headers = make_riot_headers(session);
    let mut state = MatchState {
        phase: "none".to_string(),
        ..Default::default()
    };

    // 1. Core-Game check
    let core_url = format!("https://{}/core-game/v1/players/{}", session.glz_host, session.puuid);
    match client.get(&core_url).headers(headers.clone()).send().await {
        Ok(res) => {
            let status = res.status().as_u16();
            if status == 200 {
                if let Ok(player_json) = res.json::<Value>().await {
                    let match_id = get_json_str(&player_json, &["MatchID", "matchId"]);
                    if !match_id.is_empty() {
                        let match_url = format!("https://{}/core-game/v1/matches/{}", session.glz_host, match_id);
                        match client.get(&match_url).headers(headers.clone()).send().await {
                            Ok(m_res) => {
                                let m_status = m_res.status().as_u16();
                                if m_status == 200 {
                                    if let Ok(m_json) = m_res.json::<Value>().await {
                                        state.phase = "coregame".to_string();
                                        state.match_id = match_id;
                                        state.map_id = get_json_str(&m_json, &["MapID", "mapId"]);
                                        state.game_mode = get_json_str(&m_json, &["ModeID", "modeId"]);

                                        if let Some(players) = m_json.get("Players").and_then(|v| v.as_array()) {
                                            for p in players {
                                                let puuid = get_json_str(p, &["Subject", "subject", "puuid"]);
                                                if puuid.is_empty() {
                                                    continue;
                                                }
                                                let team_id = get_json_str(p, &["TeamID", "teamId"]);
                                                let character_id = get_json_str(p, &["CharacterID", "characterId"]);
                                                let party_id = get_json_str(p, &["PartyID", "partyId"]);
                                                let is_connected = p
                                                    .get("IsConnected")
                                                    .or_else(|| p.get("isConnected"))
                                                    .and_then(|v| v.as_bool())
                                                    .unwrap_or(true);
                                                let is_reconnectable = p
                                                    .get("IsReconnectable")
                                                    .or_else(|| p.get("isReconnectable"))
                                                    .and_then(|v| v.as_bool())
                                                    .unwrap_or(true);
                                                let is_muted = extract_muted(p);
                                                let connection_status = if !is_connected {
                                                    if is_reconnectable {
                                                        "[AFK]".to_string()
                                                    } else {
                                                        "[ВЫШЕЛ]".to_string()
                                                    }
                                                } else {
                                                    String::new()
                                                };

                                                state.players.push(PlayerInfo {
                                                    puuid,
                                                    team_id,
                                                    character_id,
                                                    party_id,
                                                    is_connected,
                                                    is_reconnectable,
                                                    connection_status,
                                                    is_muted,
                                                    ..Default::default()
                                                });
                                            }
                                        }
                                        return state;
                                    }
                                } else if m_status != 404 && m_status != 400 {
                                    state.is_error = true;
                                    return state;
                                }
                            }
                            Err(_) => {
                                state.is_error = true;
                                return state;
                            }
                        }
                    }
                }
            } else if status != 404 && status != 400 {
                state.is_error = true;
                return state;
            }
        }
        Err(_) => {
            state.is_error = true;
            return state;
        }
    }

    // 2. Pre-Game check
    let pre_url = format!("https://{}/pregame/v1/players/{}", session.glz_host, session.puuid);
    match client.get(&pre_url).headers(headers.clone()).send().await {
        Ok(res) => {
            let status = res.status().as_u16();
            if status == 200 {
                if let Ok(player_json) = res.json::<Value>().await {
                    let match_id = get_json_str(&player_json, &["MatchID", "matchId"]);
                    if match_id.is_empty() {
                        return state;
                    }
                    let match_url = format!("https://{}/pregame/v1/matches/{}", session.glz_host, match_id);
                    match client.get(&match_url).headers(headers).send().await {
                        Ok(m_res) => {
                            let m_status = m_res.status().as_u16();
                            if m_status == 200 {
                                if let Ok(m_json) = m_res.json::<Value>().await {
                                    state.phase = "pregame".to_string();
                                    state.match_id = match_id;
                                    state.map_id = get_json_str(&m_json, &["MapID", "mapId"]);
                                    state.game_mode = get_json_str(&m_json, &["ModeID", "modeId"]);

                                    if let Some(teams) = m_json.get("Teams").and_then(|v| v.as_array()) {
                                        for team in teams {
                                            let mut tid = get_json_str(team, &["TeamID", "teamId"]);
                                            if tid.is_empty() {
                                                tid = "Ally".to_string();
                                            }
                                            if let Some(players) = team.get("Players").and_then(|v| v.as_array()) {
                                                for p in players {
                                                    let puuid = get_json_str(p, &["Subject", "subject", "puuid"]);
                                                    if puuid.is_empty() {
                                                        continue;
                                                    }
                                                    state.players.push(PlayerInfo {
                                                        puuid,
                                                        team_id: tid.clone(),
                                                        character_id: get_json_str(p, &["CharacterID", "characterId"]),
                                                        party_id: get_json_str(p, &["PartyID", "partyId"]),
                                                        is_muted: extract_muted(p),
                                                        ..Default::default()
                                                    });
                                                }
                                            }
                                        }
                                    } else if let Some(ally_players) = m_json
                                        .get("AllyTeam")
                                        .and_then(|t| t.get("Players"))
                                        .and_then(|v| v.as_array())
                                    {
                                        for p in ally_players {
                                            let puuid = get_json_str(p, &["Subject", "subject", "puuid"]);
                                            if puuid.is_empty() {
                                                continue;
                                            }
                                            state.players.push(PlayerInfo {
                                                puuid,
                                                team_id: "Ally".to_string(),
                                                character_id: get_json_str(p, &["CharacterID", "characterId"]),
                                                party_id: get_json_str(p, &["PartyID", "partyId"]),
                                                is_muted: extract_muted(p),
                                                ..Default::default()
                                            });
                                        }
                                    }
                                    return state;
                                }
                            } else if m_status != 404 && m_status != 400 {
                                state.is_error = true;
                            }
                        }
                        Err(_) => {
                            state.is_error = true;
                        }
                    }
                }
            } else if status != 404 && status != 400 {
                state.is_error = true;
            }
        }
        Err(_) => {
            state.is_error = true;
        }
    }

    state
}

pub async fn resolve_display_names(
    session: &Session,
    client: &reqwest::Client,
    players: &mut [PlayerInfo],
    name_cache: &mut HashMap<String, (String, String)>,
) {
    if players.is_empty() {
        return;
    }

    let mut uncached: Vec<Value> = Vec::new();
    for p in players.iter_mut() {
        if let Some((gn, tl)) = name_cache.get(&p.puuid) {
            p.game_name = gn.clone();
            p.tag_line = tl.clone();
        } else {
            uncached.push(Value::String(p.puuid.clone()));
        }
    }

    if !uncached.is_empty() {
        let headers = make_riot_headers(session);
        let url = format!("https://{}/name-service/v2/players", session.pd_host);
        if let Ok(res) = client.put(&url).headers(headers).json(&uncached).send().await {
            if res.status() == 200 {
                if let Ok(arr) = res.json::<Vec<Value>>().await {
                    for item in arr {
                        let subject = get_json_str(&item, &["Subject", "subject"]);
                        let game_name = get_json_str(&item, &["GameName", "gameName"]);
                        let tag_line = get_json_str(&item, &["TagLine", "tagLine"]);
                        if subject.is_empty() {
                            continue;
                        }
                        if !game_name.is_empty() && game_name != "Player" {
                            if name_cache.len() > 500 {
                                if let Some(k) = name_cache.keys().next().cloned() {
                                    name_cache.remove(&k);
                                }
                            }
                            name_cache.insert(subject, (game_name, tag_line));
                        } else if !name_cache.contains_key(&subject) {
                            name_cache.insert(
                                subject,
                                (
                                    "Player".to_string(),
                                    if tag_line.is_empty() { "VAL".to_string() } else { tag_line },
                                ),
                            );
                        }
                    }
                }
            }
        }

        for p in players.iter_mut() {
            if let Some((gn, tl)) = name_cache.get(&p.puuid) {
                p.game_name = gn.clone();
                p.tag_line = tl.clone();
            } else if p.game_name.is_empty() {
                p.game_name = "Player".to_string();
                p.tag_line = "VAL".to_string();
            }
        }
    }
}

pub async fn fetch_mmr(
    session: &Session,
    client: &reqwest::Client,
    puuid: &str,
) -> Option<RankCacheEntry> {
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
        if !lcu.is_null() {
            let t = lcu.get("TierAfterUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            if t > 0 {
                tier = t;
            }
            if let Some(r) = lcu.get("RankedRatingAfterUpdate").and_then(|v| v.as_i64()) {
                rr = r as i32;
            }
        }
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
                        let t_val = t as i32;
                        if t_val > 0 {
                            tier = t_val;
                            if let Some(r) = s_data.get("RankedRating").and_then(|v| v.as_i64()) {
                                rr = r as i32;
                            }
                        }
                    }
                    total_games = s_data.get("NumberOfGames").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    total_wins = s_data
                        .get("NumberOfWinsWithPlacements")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                }
            }

            if tier == 0 {
                for s_data in seasons.values() {
                    if let Some(t) = s_data.get("CompetitiveTier").and_then(|v| v.as_i64()) {
                        let t_val = t as i32;
                        let r_val = s_data.get("RankedRating").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        if t_val > tier {
                            tier = t_val;
                            rr = r_val;
                        }
                    }
                }
            }

            for s_data in seasons.values() {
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
                if let Some(rk) = s_data.get("Rank").and_then(|v| v.as_i64()) {
                    let rk_val = rk as i32;
                    if rk_val > peak_tier {
                        peak_tier = rk_val;
                        peak_rr = 0;
                    }
                }
                if let Some(wbt) = s_data.get("WinsByTier").and_then(|v| v.as_object()) {
                    for t_str in wbt.keys() {
                        if let Ok(t_val) = t_str.parse::<i32>() {
                            if t_val > peak_tier {
                                peak_tier = t_val;
                                peak_rr = 0;
                            }
                        }
                    }
                }
            }

            if tier > peak_tier {
                peak_tier = tier;
                peak_rr = rr;
            }
        }
    }

    Some(RankCacheEntry {
        tier,
        rr,
        wins: total_wins,
        losses: (total_games - total_wins).max(0),
        peak_tier,
        peak_rr,
    })
}

pub async fn get_owned_agents(session: &Session, client: &reqwest::Client) -> HashSet<String> {
    let mut owned: HashSet<String> = [
        "add6443a-41bd-e414-f6ad-e58d267f4e95", // Jett
        "eb93336a-449b-9c1b-0a54-a891f7921d69", // Phoenix
        "320b2a48-4d9b-a075-30f1-1f93a9b638fa", // Sova
        "9f0d8ba9-4140-b941-57d3-a7ad57c6b417", // Brimstone
        "569fdd95-4d10-43ab-ca70-79becc718b46", // Sage
    ]
    .into_iter()
    .map(|s| s.to_string())
    .collect();

    if session.access_token.is_empty() || session.pd_host.is_empty() || session.puuid.is_empty() {
        return owned;
    }

    let headers = make_riot_headers(session);
    let parse_ent = |j: &Value, owned: &mut HashSet<String>| {
        if let Some(groups) = j.get("EntitlementsByTypes").and_then(|v| v.as_array()) {
            for group in groups {
                let type_id = get_json_str(group, &["ItemTypeID", "itemTypeID"]).to_lowercase();
                if type_id.is_empty() || type_id == "01bb38e1-da47-4e6a-9b3d-945fe4655707" {
                    if let Some(items) = group.get("Entitlements").and_then(|v| v.as_array()) {
                        for item in items {
                            let id = get_json_str(item, &["ItemID", "itemId"]).to_lowercase();
                            if !id.is_empty() {
                                owned.insert(id);
                            }
                        }
                    }
                }
            }
        }
    };

    // 1. Specific Agents category ID: 01bb38e1-da47-4e6a-9b3d-945fe4655707
    let url = format!(
        "https://{}/store/v1/entitlements/{}/01bb38e1-da47-4e6a-9b3d-945fe4655707",
        session.pd_host, session.puuid
    );
    if let Ok(res) = client.get(&url).headers(headers.clone()).send().await {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                parse_ent(&j, &mut owned);
            }
        }
    }

    // 2. Fallback to all entitlements
    if owned.len() <= 5 {
        let url_all = format!("https://{}/store/v1/entitlements/{}", session.pd_host, session.puuid);
        if let Ok(res) = client.get(&url_all).headers(headers).send().await {
            if res.status() == 200 {
                if let Ok(j) = res.json::<Value>().await {
                    parse_ent(&j, &mut owned);
                }
            }
        }
    }

    crate::config::log_msg(&format!(
        "[AGENTS] Fetched {} owned agents for {}",
        owned.len(),
        session.puuid
    ));
    owned
}

pub async fn lock_in_agent(
    session: &Session,
    client: &reqwest::Client,
    match_id: &str,
    character_id: &str,
) -> Result<(), String> {
    if session.access_token.is_empty()
        || session.glz_host.is_empty()
        || match_id.is_empty()
        || character_id.is_empty()
    {
        return Err("Матч не активен".to_string());
    }
    let headers = make_riot_headers(session);

    // 1. Hover/select first
    let sel_url = format!(
        "https://{}/pregame/v1/matches/{}/select/{}",
        session.glz_host, match_id, character_id
    );
    let _ = client.post(&sel_url).headers(headers.clone()).send().await;

    // 2. Lock in
    let lock_url = format!(
        "https://{}/pregame/v1/matches/{}/lock/{}",
        session.glz_host, match_id, character_id
    );
    let res = client
        .post(&lock_url)
        .headers(headers)
        .send()
        .await
        .map_err(|_| "Ошибка сети".to_string())?;

    let code = res.status().as_u16();
    if code == 200 {
        Ok(())
    } else if code == 400 {
        Err("Агент уже взят или недоступен".to_string())
    } else {
        Err(format!("Код ошибки: {}", code))
    }
}

pub async fn dodge_match(
    session: &Session,
    client: &reqwest::Client,
    match_id: &str,
) -> Result<(), String> {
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

pub async fn fetch_penalties(session: &Session, client: &reqwest::Client) -> Option<String> {
    if session.access_token.is_empty() || session.pd_host.is_empty() {
        return None;
    }
    let headers = make_riot_headers(session);
    let url = format!("https://{}/restrictions/v3/penalties", session.pd_host);
    let res = client.get(&url).headers(headers).send().await.ok()?;
    if res.status() != 200 {
        return None;
    }
    let j: Value = res.json().await.ok()?;
    let mut entries = Vec::new();
    let mut seen = HashSet::new();

    if let Some(penalties) = j.get("Penalties").and_then(|v| v.as_array()) {
        for p in penalties {
            let mut ptype = get_json_str(p, &["Penalty", "PenaltyType"]);
            if ptype.is_empty() {
                ptype = "RESTRICTION".to_string();
            }
            if ptype == "WARNING" {
                continue;
            }
            let expiry_raw = get_json_str(p, &["Expiry"]);
            let msk_time = format_expiry_msk(&expiry_raw);

            let friendly = match ptype.as_str() {
                "RESTRICTION" | "QUEUE_RESTRICTION" | "COMPETITIVE_RESTRICTION" => "Бан поиска",
                "CHAT_RESTRICTION" => "Бан чата",
                "VOICE_RESTRICTION" => "Бан войса",
                "COMMUNICATIONS_RESTRICTION" => "Бан чата и войса",
                "TIME_BAN" | "BAN" => "Бан аккаунта",
                _ => ptype.as_str(),
            };

            let entry = format!("{} до {}", friendly, msk_time);
            if seen.insert(entry.clone()) {
                entries.push(entry);
            }
        }
    }

    Some(entries.join(" | "))
}

fn format_expiry_msk(expiry: &str) -> String {
    if let Some(t_idx) = expiry.find('T') {
        let trimmed = expiry.split('.').next().unwrap_or(expiry).trim_end_matches('Z');
        if trimmed.len() >= t_idx + 1 {
            if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S") {
                if let Some(msk) = FixedOffset::east_opt(3 * 3600) {
                    let utc_dt = chrono::Utc.from_utc_datetime(&naive);
                    let msk_dt = utc_dt.with_timezone(&msk);
                    return format!("{} (МСК)", msk_dt.format("%d.%m.%Y %H:%M"));
                }
            }
        }
    }
    expiry.to_string()
}

pub async fn fetch_latest_competitive_update(
    session: &Session,
    client: &reqwest::Client,
) -> Option<PostMatchInfo> {
    if session.access_token.is_empty() || session.puuid.is_empty() || session.pd_host.is_empty() {
        return None;
    }
    let headers = make_riot_headers(session);
    let url = format!(
        "https://{}/mmr/v1/players/{}/competitiveupdates?startIndex=0&endIndex=3",
        session.pd_host, session.puuid
    );

    let res = client.get(&url).headers(headers).send().await.ok()?;
    if res.status() != 200 {
        return None;
    }
    let j: Value = res.json().await.ok()?;
    let m = j.get("Matches")?.as_array()?.first()?;
    let mid = get_json_str(m, &["MatchID"]);
    if mid.is_empty() {
        return None;
    }

    Some(PostMatchInfo {
        match_id: mid,
        tier_after: m.get("TierAfterUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        tier_before: m.get("TierBeforeUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        rr_after: m.get("RankedRatingAfterUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        rr_before: m.get("RankedRatingBeforeUpdate").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        rr_earned: m.get("RankedRatingEarned").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        performance_bonus: m
            .get("RankedRatingPerformanceBonus")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32,
        movement: get_json_str(m, &["CompetitiveMovement"]),
        afk_penalty: 0,
    })
}
