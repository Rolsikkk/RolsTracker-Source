use std::collections::{HashMap, HashSet};
use crate::riot::endpoints::make_riot_headers;
use crate::riot::models::{DetectedPartyInfo, MatchState, PlayerInfo, Session};
use serde_json::Value;

pub async fn detect_parties(
    session: &Session,
    client: &reqwest::Client,
    state: &MatchState,
    history_cache: &mut HashMap<String, Vec<String>>,
) -> HashMap<String, DetectedPartyInfo> {
    let mut detected: HashMap<String, DetectedPartyInfo> = HashMap::new();
    if session.access_token.is_empty() || session.pd_host.is_empty() {
        return detected;
    }

    let headers = make_riot_headers(session);

    // 1. Fetch missing match histories
    for p in &state.players {
        if p.puuid.is_empty() || history_cache.contains_key(&p.puuid) {
            continue;
        }

        let url = format!(
            "https://{}/match-history/v1/history/{}?startIndex=0&endIndex=20",
            session.pd_host, p.puuid
        );

        if let Ok(res) = client.get(&url).headers(headers.clone()).send().await {
            if res.status() == 200 {
                if let Ok(j) = res.json::<Value>().await {
                    let mut match_ids = Vec::new();
                    if let Some(history) = j.get("History").and_then(|v| v.as_array()) {
                        for item in history {
                            if let Some(mid) = item
                                .get("MatchID")
                                .or_else(|| item.get("matchId"))
                                .and_then(|v| v.as_str())
                            {
                                match_ids.push(mid.to_string());
                            }
                        }
                    }
                    history_cache.insert(p.puuid.clone(), match_ids);
                }
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(30)).await;
    }

    // 2. Separate teams
    let mut team_blue = Vec::new();
    let mut team_red = Vec::new();

    for p in &state.players {
        if p.team_id == "Red" || p.team_id == "Defender" {
            team_red.push(p.clone());
        } else {
            team_blue.push(p.clone());
        }
    }

    let mut party_counter = 1;

    let mut analyze_team = |team: &[PlayerInfo], detected: &mut HashMap<String, DetectedPartyInfo>| {
        let n = team.len();
        if n < 2 {
            return;
        }

        let mut shared = vec![vec![0; n]; n];
        for i in 0..n {
            for j in (i + 1)..n {
                let empty = Vec::new();
                let hist_i = history_cache.get(&team[i].puuid).unwrap_or(&empty);
                let hist_j: HashSet<_> = history_cache
                    .get(&team[j].puuid)
                    .unwrap_or(&empty)
                    .iter()
                    .collect();

                let common = hist_i.iter().filter(|m| hist_j.contains(m)).count() as i32;
                shared[i][j] = common;
                shared[j][i] = common;
            }
        }

        let mut visited = vec![false; n];
        for i in 0..n {
            if visited[i] {
                continue;
            }

            let mut comp = Vec::new();
            let mut q = vec![i];
            visited[i] = true;

            let mut head = 0;
            while head < q.len() {
                let u = q[head];
                head += 1;
                comp.push(u);

                for v in 0..n {
                    if !visited[v] && shared[u][v] >= 1 {
                        visited[v] = true;
                        q.push(v);
                    }
                }
            }

            if comp.len() >= 2 {
                let p_size = comp.len() as i32;
                let p_label = match p_size {
                    2 => "ДУО",
                    3 => "ТРИО",
                    4 => "4-СТАК",
                    _ => "5-СТАК",
                };

                for &u in &comp {
                    let mut max_shared = 0;
                    let mut partners = Vec::new();
                    for &v in &comp {
                        if v != u {
                            max_shared = max_shared.max(shared[u][v]);
                            let p_name = if !team[v].game_name.is_empty() {
                                team[v].game_name.clone()
                            } else {
                                "Игрок".to_string()
                            };
                            partners.push(p_name);
                        }
                    }

                    detected.insert(
                        team[u].puuid.clone(),
                        DetectedPartyInfo {
                            party_size: p_size,
                            shared_matches: max_shared,
                            party_label: format!("#{} {}", party_counter, p_label),
                            partner_names: partners,
                        },
                    );
                }
                party_counter += 1;
            }
        }
    };

    analyze_team(&team_blue, &mut detected);
    analyze_team(&team_red, &mut detected);

    detected
}
