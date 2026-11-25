use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::sync::{Arc, Mutex};
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::Value;

use crate::agents::AgentDatabase;
use crate::riot::endpoints::make_riot_headers;
use crate::riot::models::{PlayerStats, RankCacheEntry, Session};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn exec_curl_tracker(url: &str) -> Option<String> {
    let output = std::process::Command::new("curl.exe")
        .args([
            "-s",
            "--compressed",
            "-m",
            "4",
            "-H",
            "User-Agent: OverwolfClient/0.239.0.19",
            "-H",
            "Accept: application/json, text/plain, */*",
            "-H",
            "Referer: https://tracker.gg/",
            "-H",
            "Origin: https://tracker.gg",
            url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    if output.stdout.is_empty() {
        return None;
    }
    let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if s.starts_with('{') {
        Some(s)
    } else {
        None
    }
}

fn parse_tracker_json(j: &Value) -> Option<PlayerStats> {
    if let Some(errors) = j.get("errors").and_then(|v| v.as_array()) {
        if let Some(err) = errors.first() {
            let code = err.get("code").and_then(|v| v.as_str()).unwrap_or("");
            let msg = err.get("message").and_then(|v| v.as_str()).unwrap_or("");
            let code_low = code.to_lowercase();
            let msg_low = msg.to_lowercase();
            if code == "CollectorResultStatus::Private"
                || code_low.contains("private")
                || msg_low.contains("private")
            {
                return Some(PlayerStats {
                    is_private: true,
                    has_data: true,
                    is_loaded: true,
                    source: "Tracker.gg".to_string(),
                    ..Default::default()
                });
            }
        }
        return None;
    }

    let segments = j
        .get("data")
        .and_then(|d| d.get("segments"))
        .and_then(|s| s.as_array())?;

    let mut comp_stats: Option<(f32, f32, i32, i32, i32, i32, i32, i32)> = None;
    let mut fallback_stats: Option<(f32, f32, i32, i32, i32, i32, i32, i32)> = None;
    let mut fav_agent = String::new();

    for seg in segments {
        let seg_type = seg.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let playlist = seg
            .get("attributes")
            .and_then(|a| a.get("playlist"))
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if let Some(s) = seg.get("stats").and_then(|v| v.as_object()) {
            if let Some(kd_val) = s
                .get("kDRatio")
                .and_then(|v| v.get("value"))
                .and_then(|v| v.as_f64())
            {
                let kd = kd_val as f32;
                let hs = s
                    .get("headshotsPercentage")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32;
                let won = s
                    .get("matchesWon")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let played = s
                    .get("matchesPlayed")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let acs = s
                    .get("scorePerRound")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_f64())
                    .map(|v| v.round() as i32)
                    .unwrap_or(0);
                let hsc = s
                    .get("dealtHeadshots")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let bsc = s
                    .get("dealtBodyshots")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let lsc = s
                    .get("dealtLegshots")
                    .and_then(|v| v.get("value"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;

                if playlist == "competitive" && comp_stats.is_none() {
                    comp_stats = Some((kd, hs, hsc, bsc, lsc, won, played, acs));
                } else if fallback_stats.is_none() {
                    fallback_stats = Some((kd, hs, hsc, bsc, lsc, won, played, acs));
                }
            }
        }

        if seg_type == "agent" && fav_agent.is_empty() {
            if let Some(name) = seg
                .get("metadata")
                .and_then(|m| m.get("name"))
                .and_then(|v| v.as_str())
            {
                if !name.is_empty() {
                    fav_agent = name.to_string();
                }
            }
        }
    }

    let chosen = comp_stats.or(fallback_stats)?;
    Some(PlayerStats {
        kd_ratio: chosen.0,
        hs_percent: chosen.1,
        headshots: chosen.2,
        bodyshots: chosen.3,
        legshots: chosen.4,
        matches_won: chosen.5,
        matches_played: chosen.6,
        acs: chosen.7,
        fav_agent,
        is_private: false,
        has_data: true,
        is_loaded: true,
        source: "Tracker.gg".to_string(),
    })
}

pub async fn fetch_player_stats(
    general_client: &reqwest::Client,
    riot_client: &reqwest::Client,
    session: &Session,
    puuid: &str,
    game_name: &str,
    tag_line: &str,
    rank_entry: Option<&RankCacheEntry>,
    match_details_cache: &Arc<Mutex<HashMap<String, Value>>>,
    agent_db: &AgentDatabase,
) -> PlayerStats {
    // 1. Try Tracker.gg via curl.exe first (bypasses Cloudflare TLS fingerprinting), then reqwest fallback
    if !game_name.is_empty() && game_name != "Player" && !tag_line.is_empty() {
        let url = format!(
            "https://api.tracker.gg/api/v2/valorant/standard/profile/riot/{}%23{}?playlist=competitive",
            urlencoding::encode(game_name),
            urlencoding::encode(tag_line)
        );

        let url_clone = url.clone();
        let curl_res = tokio::task::spawn_blocking(move || exec_curl_tracker(&url_clone))
            .await
            .ok()
            .flatten();

        if let Some(body) = curl_res {
            if let Ok(j) = serde_json::from_str::<Value>(&body) {
                if let Some(st) = parse_tracker_json(&j) {
                    return st;
                }
            }
        }

        // Reqwest fallback if curl.exe didn't return JSON
        let mut headers = HeaderMap::new();
        headers.insert("User-Agent", HeaderValue::from_static("OverwolfClient/0.239.0.19"));
        headers.insert("Accept", HeaderValue::from_static("application/json, text/plain, */*"));
        headers.insert("Referer", HeaderValue::from_static("https://tracker.gg/"));
        headers.insert("Origin", HeaderValue::from_static("https://tracker.gg"));

        if let Ok(res) = general_client.get(&url).headers(headers).send().await {
            if let Ok(body) = res.text().await {
                if body.starts_with('{') {
                    if let Ok(j) = serde_json::from_str::<Value>(&body) {
                        if let Some(st) = parse_tracker_json(&j) {
                            return st;
                        }
                    }
                }
            }
        }
    }

    // 2. Fallback to Riot Match History API (works even for private profiles!)
    if !session.access_token.is_empty() && !session.pd_host.is_empty() && !puuid.is_empty() {
        let pd_headers = make_riot_headers(session);
        let comp_url = format!(
            "https://{}/match-history/v1/history/{}?startIndex=0&endIndex=20&queue=competitive",
            session.pd_host, puuid
        );
        let mut hist_json: Option<Value> = None;

        if let Ok(res) = riot_client.get(&comp_url).headers(pd_headers.clone()).send().await {
            if res.status() == 200 {
                if let Ok(body) = res.text().await {
                    if !body.contains("\"History\":[]") {
                        hist_json = serde_json::from_str::<Value>(&body).ok();
                    }
                }
            }
        }

        if hist_json.is_none() {
            let all_url = format!(
                "https://{}/match-history/v1/history/{}?startIndex=0&endIndex=20",
                session.pd_host, puuid
            );
            if let Ok(res) = riot_client.get(&all_url).headers(pd_headers.clone()).send().await {
                if res.status() == 200 {
                    hist_json = res.json::<Value>().await.ok();
                }
            }
        }

        if let Some(hj) = hist_json {
            if let Some(history) = hj.get("History").and_then(|v| v.as_array()) {
                if !history.is_empty() {
                    let mut tot_kills = 0i32;
                    let mut tot_deaths = 0i32;
                    let mut tot_hs = 0i32;
                    let mut tot_bs = 0i32;
                    let mut tot_ls = 0i32;
                    let mut tot_won = 0i32;
                    let mut tot_played = 0i32;
                    let mut tot_score = 0i32;
                    let mut tot_rounds = 0i32;
                    let mut agent_counts: HashMap<String, i32> = HashMap::new();

                    for item in history {
                        let match_id = item
                            .get("MatchID")
                            .or_else(|| item.get("matchId"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        if match_id.is_empty() {
                            continue;
                        }
                        let q_id = item
                            .get("QueueID")
                            .or_else(|| item.get("queueId"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        if matches!(
                            q_id,
                            "deathmatch" | "spikerush" | "swiftplay" | "ggteam" | "hurm" | "onefa" | "snowball"
                        ) {
                            continue;
                        }

                        let cached = {
                            match_details_cache
                                .lock()
                                .ok()
                                .and_then(|c| c.get(match_id).cloned())
                        };

                        let match_j = if let Some(m) = cached {
                            Some(m)
                        } else {
                            let m_url = format!(
                                "https://{}/match-details/v1/matches/{}",
                                session.pd_host, match_id
                            );
                            if let Ok(m_res) =
                                riot_client.get(&m_url).headers(pd_headers.clone()).send().await
                            {
                                if m_res.status() == 200 {
                                    if let Ok(mj) = m_res.json::<Value>().await {
                                        if let Ok(mut cache) = match_details_cache.lock() {
                                            if cache.len() > 200 {
                                                if let Some(k) = cache.keys().next().cloned() {
                                                    cache.remove(&k);
                                                }
                                            }
                                            cache.insert(match_id.to_string(), mj.clone());
                                        }
                                        Some(mj)
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        };

                        if let Some(mj) = match_j {
                            let mut player_team_id = String::new();
                            if let Some(players) = mj.get("players").and_then(|v| v.as_array()) {
                                for pl in players {
                                    let s = pl
                                        .get("subject")
                                        .or_else(|| pl.get("Subject"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("");
                                    if s == puuid {
                                        tot_played += 1;
                                        player_team_id = pl
                                            .get("teamId")
                                            .or_else(|| pl.get("TeamID"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let char_id = pl
                                            .get("characterId")
                                            .or_else(|| pl.get("CharacterID"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("");
                                        if !char_id.is_empty() {
                                            *agent_counts.entry(char_id.to_string()).or_insert(0) += 1;
                                        }
                                        if let Some(st) = pl.get("stats") {
                                            tot_kills += st.get("kills").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                            tot_deaths += st.get("deaths").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                            tot_score += st.get("score").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                            tot_rounds += st.get("roundsPlayed").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                        }
                                        break;
                                    }
                                }
                            }

                            if !player_team_id.is_empty() {
                                if let Some(teams) = mj.get("teams").and_then(|v| v.as_array()) {
                                    for tm in teams {
                                        let t_id = tm
                                            .get("teamId")
                                            .or_else(|| tm.get("TeamID"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("");
                                        if t_id == player_team_id {
                                            if tm.get("won").and_then(|v| v.as_bool()).unwrap_or(false) {
                                                tot_won += 1;
                                            }
                                            break;
                                        }
                                    }
                                }
                            }

                            if let Some(rounds) = mj.get("roundResults").and_then(|v| v.as_array()) {
                                for rr in rounds {
                                    if let Some(rps_arr) = rr.get("playerStats").and_then(|v| v.as_array()) {
                                        for rps in rps_arr {
                                            let sub = rps
                                                .get("subject")
                                                .or_else(|| rps.get("Subject"))
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("");
                                            if sub == puuid {
                                                if let Some(dmg_arr) = rps.get("damage").and_then(|v| v.as_array()) {
                                                    for dmg in dmg_arr {
                                                        tot_hs += dmg.get("headshots").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                                        tot_bs += dmg.get("bodyshots").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                                        tot_ls += dmg.get("legshots").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if tot_played > 0 {
                        let kd_ratio = if tot_deaths > 0 {
                            tot_kills as f32 / tot_deaths as f32
                        } else {
                            tot_kills as f32
                        };
                        let total_shots = tot_hs + tot_bs + tot_ls;
                        let hs_percent = if total_shots > 0 {
                            tot_hs as f32 * 100.0 / total_shots as f32
                        } else {
                            0.0
                        };

                        let (matches_won, matches_played) = if let Some(rk) = rank_entry {
                            let sg = rk.wins + rk.losses;
                            if sg > 0 {
                                (rk.wins, sg)
                            } else {
                                (tot_won, tot_played)
                            }
                        } else {
                            (tot_won, tot_played)
                        };

                        let fav_agent = agent_counts
                            .into_iter()
                            .max_by_key(|(_, c)| *c)
                            .map(|(cid, _)| agent_db.get_agent_name(&cid))
                            .unwrap_or_default();

                        return PlayerStats {
                            kd_ratio,
                            hs_percent,
                            headshots: tot_hs,
                            bodyshots: tot_bs,
                            legshots: tot_ls,
                            matches_won,
                            matches_played,
                            acs: if tot_rounds > 0 { tot_score / tot_rounds } else { 0 },
                            fav_agent,
                            is_private: false,
                            has_data: true,
                            is_loaded: true,
                            source: "Riot Games".to_string(),
                        };
                    }
                }
            }
        }
    }

    PlayerStats {
        kd_ratio: -2.0,
        is_loaded: true,
        ..Default::default()
    }
}

pub fn open_tracker_in_browser(game_name: &str, tag_line: &str) {
    if game_name.is_empty() {
        return;
    }
    let mut g_name = game_name.to_string();
    let mut t_line = tag_line.to_string();

    if let Some(pos) = g_name.find('#') {
        if t_line.is_empty() {
            t_line = g_name[pos + 1..].to_string();
        }
        g_name = g_name[..pos].to_string();
    }
    if t_line.starts_with('#') {
        t_line = t_line[1..].to_string();
    }

    let url = format!(
        "https://tracker.gg/valorant/profile/riot/{}%23{}/overview",
        urlencoding::encode(&g_name),
        urlencoding::encode(&t_line)
    );

    std::thread::spawn(move || {
        crate::window::launch_url_in_browser(&url);
    });
}
