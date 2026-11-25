use std::path::PathBuf;
use std::sync::OnceLock;
use base64::Engine;
use serde_json::Value;
use super::models::{Lockfile, Session};

static CACHED_CLIENT_VERSION: OnceLock<String> = OnceLock::new();

pub fn read_shard_from_log() -> Option<(String, String)> {
    let local_app_data = std::env::var("LOCALAPPDATA").ok()?;
    let log_path = PathBuf::from(local_app_data)
        .join("VALORANT")
        .join("Saved")
        .join("Logs")
        .join("ShooterGame.log");

    if let Ok(content) = std::fs::read_to_string(log_path) {
        for line in content.lines().take(5000) {
            let lower = line.to_lowercase();
            if let Some(idx) = lower.find("glz-") {
                let sub = &lower[idx + 4..];
                if let Some(dash) = sub.find("-1.") {
                    let region = &sub[..dash];
                    let after = &sub[dash + 3..];
                    if let Some(dot) = after.find(".a.pvp.net") {
                        let shard = &after[..dot];
                        if !region.is_empty() && !shard.is_empty() {
                            return Some((region.to_string(), shard.to_string()));
                        }
                    }
                }
            } else if let Some(idx) = lower.find("https://pd.") {
                let sub = &lower[idx + 11..];
                if let Some(dot) = sub.find(".a.pvp.net") {
                    let shard = &sub[..dot];
                    if !shard.is_empty() {
                        return Some((shard.to_string(), shard.to_string()));
                    }
                }
            }
        }
    }
    None
}

pub async fn get_client_version(client: &reqwest::Client) -> String {
    if let Some(v) = CACHED_CLIENT_VERSION.get() {
        return v.clone();
    }

    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let log_path = PathBuf::from(local_app_data)
            .join("VALORANT")
            .join("Saved")
            .join("Logs")
            .join("ShooterGame.log");
        if let Ok(content) = std::fs::read_to_string(log_path) {
            for line in content.lines() {
                if let Some(idx) = line.find("CI server version:") {
                    let part = line[idx + 18..].trim();
                    let v: String = part.chars().take_while(|c| !c.is_whitespace()).collect();
                    if v.starts_with("release-") {
                        let _ = CACHED_CLIENT_VERSION.set(v.clone());
                        return v;
                    }
                }
            }
        }
    }

    if let Ok(res) = client.get("https://valorant-api.com/v1/version").send().await {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                if let Some(v) = j
                    .get("data")
                    .and_then(|d| d.get("riotClientVersion"))
                    .and_then(|x| x.as_str())
                {
                    if !v.is_empty() {
                        let vs = v.to_string();
                        let _ = CACHED_CLIENT_VERSION.set(vs.clone());
                        return vs;
                    }
                }
            }
        }
    }

    "release-13.06-shipping-18-5590001".to_string()
}

pub async fn get_session(
    lock: &Lockfile,
    riot_client: &reqwest::Client,
    general_client: &reqwest::Client,
) -> Option<Session> {
    let auth = base64::engine::general_purpose::STANDARD.encode(format!("riot:{}", lock.password));
    let url = format!("https://127.0.0.1:{}/entitlements/v1/token", lock.port);

    let res = riot_client
        .get(&url)
        .header("Authorization", format!("Basic {}", auth))
        .send()
        .await
        .ok()?;

    if res.status() != 200 {
        return None;
    }

    let json_val: Value = res.json().await.ok()?;
    let access_token = json_val.get("accessToken")?.as_str()?.to_string();
    let token = json_val.get("token")?.as_str()?.to_string();
    let puuid = json_val
        .get("subject")
        .or_else(|| json_val.get("puuid"))?
        .as_str()?
        .to_string();

    let mut region = String::new();
    let mut shard = String::new();

    if let Some((r, s)) = read_shard_from_log() {
        region = r;
        shard = s;
    } else {
        let reg_url = format!("https://127.0.0.1:{}/riotclient/region-locale", lock.port);
        if let Ok(r_res) = riot_client
            .get(&reg_url)
            .header("Authorization", format!("Basic {}", auth))
            .send()
            .await
        {
            if r_res.status() == 200 {
                if let Ok(r_json) = r_res.json::<Value>().await {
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

    if region.is_empty() {
        region = "eu".to_string();
    }
    if shard.is_empty() {
        shard = "eu".to_string();
    }

    let client_version = get_client_version(general_client).await;
    let glz_host = format!("glz-{}-1.{}.a.pvp.net", region, shard);
    let pd_host = format!("pd.{}.a.pvp.net", shard);

    Some(Session {
        puuid,
        access_token,
        token,
        client_version,
        region,
        shard,
        pd_host,
        glz_host,
    })
}
