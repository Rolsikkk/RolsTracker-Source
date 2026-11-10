use std::path::Path;
use serde_json::Value;

pub fn get_client_id() -> String {
    let settings_path = Path::new("settings.json");
    if let Ok(content) = std::fs::read_to_string(settings_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&content) {
            if let Some(id) = v.get("clientId").and_then(|s| s.as_str()) {
                if !id.is_empty() {
                    return id.to_string();
                }
            }
        }
    }

    let mut id = String::new();
    let hex = "0123456789abcdef";
    for _ in 0..24 {
        let idx = (rand_simple() % 16) as usize;
        id.push(hex.as_bytes()[idx] as char);
    }
    id
}

fn rand_simple() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(123456);
    nanos ^ (std::process::id() << 8)
}

pub async fn check_heartbeat(
    client: &reqwest::Client,
    client_id: &str,
    phase: &str,
    val_running: bool,
) -> bool {
    let url = format!(
        "http://de-bots5.h1cloud.net:25106/heartbeat?id={}&tpm={}&v=3.6.1&val={}&phase={}",
        client_id,
        client_id,
        if val_running { "1" } else { "0" },
        phase
    );

    if let Ok(res) = client.get(&url).send().await {
        if res.status() == 403 {
            return false;
        }
        if let Ok(text) = res.text().await {
            if text.contains("\"banned\"") {
                return false;
            }
        }
    }
    true
}
