use std::path::PathBuf;
use base64::Engine;
use super::models::{Lockfile, Session};

pub fn read_shard_from_log() -> Option<(String, String)> {
    let local_app_data = std::env::var("LOCALAPPDATA").ok()?;
    let log_path = PathBuf::from(local_app_data).join("VALORANT").join("Saved").join("Logs").join("ShooterGame.log");
    
    if let Ok(content) = std::fs::read_to_string(log_path) {
        for line in content.lines().take(5000) {
            if let Some(idx) = line.find("glz-") {
                let sub = &line[idx + 4..];
                if let Some(dash) = sub.find("-1.") {
                    let region = &sub[..dash];
                    let after = &sub[dash + 3..];
                    if let Some(dot) = after.find(".a.pvp.net") {
                        let shard = &after[..dot];
                        return Some((region.to_lowercase(), shard.to_lowercase()));
                    }
                }
            } else if let Some(idx) = line.find("https://pd.") {
                let sub = &line[idx + 11..];
                if let Some(dot) = sub.find(".a.pvp.net") {
                    let shard = &sub[..dot];
                    return Some((shard.to_lowercase(), shard.to_lowercase()));
                }
            }
        }
    }
    None
}

pub fn get_client_version() -> String {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let log_path = PathBuf::from(local_app_data).join("VALORANT").join("Saved").join("Logs").join("ShooterGame.log");
        if let Ok(content) = std::fs::read_to_string(log_path) {
            for line in content.lines() {
                if let Some(idx) = line.find("CI server version:") {
                    let part = line[idx + 18..].trim();
                    let v: String = part.chars().take_while(|c| !c.is_whitespace()).collect();
                    if !v.is_empty() {
                        return v;
                    }
                }
            }
        }
    }
    "release-13.06-shipping-18-5590001".to_string()
}

pub async fn get_session(lock: &Lockfile, client: &reqwest::Client) -> Option<Session> {
    let auth = base64::engine::general_purpose::STANDARD.encode(format!("riot:{}", lock.password));
    let url = format!("https://127.0.0.1:{}/entitlements/v1/token", lock.port);

    let res = client
        .get(&url)
        .header("Authorization", format!("Basic {}", auth))
        .send()
        .await
        .ok()?;

    if res.status() != 200 {
        return None;
    }

    let json_val: serde_json::Value = res.json().await.ok()?;
    let access_token = json_val.get("accessToken")?.as_str()?.to_string();
    let token = json_val.get("token")?.as_str()?.to_string();
    let puuid = json_val
        .get("subject")
        .or_else(|| json_val.get("puuid"))?
        .as_str()?
        .to_string();

    let mut region = "eu".to_string();
    let mut shard = "eu".to_string();

    if let Some((r, s)) = read_shard_from_log() {
        region = r;
        shard = s;
    } else {
        let reg_url = format!("https://127.0.0.1:{}/riotclient/region-locale", lock.port);
        if let Ok(r_res) = client
            .get(&reg_url)
            .header("Authorization", format!("Basic {}", auth))
            .send()
            .await
        {
            if r_res.status() == 200 {
                if let Ok(r_json) = r_res.json::<serde_json::Value>().await {
                    if let Some(r) = r_json.get("region").and_then(|v| v.as_str()) {
                        let r_lower = r.to_lowercase();
                        if !r_lower.is_empty() && r_lower != "na" {
                            region = r_lower.clone();
                            shard = if region == "latam" || region == "br" {
                                "na".to_string()
                            } else {
                                region.clone()
                            };
                        }
                    }
                }
            }
        }
    }

    let client_version = get_client_version();
    let glz_host = format!("glz-{}-1.{}.a.pvp.net", region, shard);
    let pd_host = format!("pd.{}.a.pvp.net", shard);

    Some(Session {
        puuid,
        access_token,
        token,
        client_version,
        region,
        pd_host,
        glz_host,
    })
}
