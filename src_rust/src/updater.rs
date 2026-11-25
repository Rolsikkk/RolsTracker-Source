use std::sync::Arc;
use tokio::sync::Mutex;
use serde_json::Value;

use crate::config::{log_msg, CURRENT_VERSION, GITHUB_REPO};
use crate::ui::app::App;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct SemVer {
    major: i32,
    minor: i32,
    patch: i32,
    build: i32,
}

fn parse_semver(v: &str) -> SemVer {
    let mut nums = [0i32; 4];
    let mut count = 0;
    let bytes = v.as_bytes();
    let mut i = 0;
    while i < bytes.len() && count < 4 {
        if bytes[i].is_ascii_digit() {
            let mut n = 0i32;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                n = n.saturating_mul(10).saturating_add((bytes[i] - b'0') as i32);
                i += 1;
            }
            nums[count] = n;
            count += 1;
        } else {
            i += 1;
        }
    }
    SemVer {
        major: nums[0],
        minor: nums[1],
        patch: nums[2],
        build: nums[3],
    }
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    let r = parse_semver(remote);
    let l = parse_semver(local);
    if r.major != l.major {
        return r.major > l.major;
    }
    if r.minor != l.minor {
        return r.minor > l.minor;
    }
    if r.patch != l.patch {
        return r.patch > l.patch;
    }
    r.build > l.build
}

fn get_github_auth_token(settings_token: &str) -> String {
    if let Ok(tok) = std::env::var("GITHUB_TOKEN") {
        if !tok.is_empty() {
            return tok;
        }
    }
    if !settings_token.is_empty() {
        return settings_token.to_string();
    }
    String::new()
}

pub async fn check_auto_update(
    client: &reqwest::Client,
    app: &Arc<Mutex<App>>,
    settings_token: &str,
) {
    {
        let mut a = app.lock().await;
        a.update_status = "checking".to_string();
    }
    log_msg(&format!("[UPDATE] Checking for updates. Current version: {}", CURRENT_VERSION));

    // 1. Primary check: Cloudflare Worker API
    if let Ok(res) = client
        .get("https://rolstracker.3fun.workers.dev/api/version")
        .header("User-Agent", "RolsTracker-AutoUpdater")
        .header("Accept", "application/json")
        .send()
        .await
    {
        if res.status() == 200 {
            if let Ok(body) = res.text().await {
                if let Ok(j) = serde_json::from_str::<Value>(&body) {
                    let latest = j
                        .get("version")
                        .or_else(|| j.get("tag_name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let name = j
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&latest)
                        .to_string();
                    let notes = j
                        .get("notes")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let download_url = j
                        .get("download_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    if !latest.is_empty()
                        && is_newer_version(&latest, CURRENT_VERSION)
                        && !download_url.is_empty()
                    {
                        {
                            let mut a = app.lock().await;
                            a.update_info.available = true;
                            a.update_info.latest_version = latest.clone();
                            a.update_info.release_title = name;
                            a.update_info.release_notes = notes;
                            a.update_info.download_url = download_url;
                            a.update_status = format!("updating {}", latest);
                            a.show_update_modal = true;
                        }
                        start_update_download(client.clone(), Arc::clone(app), String::new());
                        return;
                    }
                }
            }
        }
    }

    // 2. Secondary fallback: GitHub Releases API
    let token = get_github_auth_token(settings_token);
    let gh_url = format!("https://api.github.com/repos/{}/releases/latest", GITHUB_REPO);
    let mut req = client
        .get(&gh_url)
        .header("User-Agent", "RolsTracker-AutoUpdater")
        .header("Accept", "application/vnd.github.v3+json");
    if !token.is_empty() {
        req = req.header("Authorization", format!("token {}", token));
    }

    if let Ok(res) = req.send().await {
        if res.status() == 200 {
            if let Ok(release) = res.json::<Value>().await {
                let latest = release
                    .get("tag_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let name = release
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&latest)
                    .to_string();
                let notes = release
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if !latest.is_empty() && is_newer_version(&latest, CURRENT_VERSION) {
                    let mut download_url = String::new();
                    if let Some(assets) = release.get("assets").and_then(|v| v.as_array()) {
                        for asset in assets {
                            let aname = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
                            if aname == "RolsTracker_rust.exe"
                                || aname == "RolsTracker.exe"
                                || aname == "RolsTraker.exe"
                            {
                                download_url = if !token.is_empty() {
                                    asset
                                        .get("url")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string()
                                } else {
                                    asset
                                        .get("browser_download_url")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string()
                                };
                                if aname == "RolsTracker_rust.exe" {
                                    break;
                                }
                            }
                        }
                    }

                    if !download_url.is_empty() {
                        {
                            let mut a = app.lock().await;
                            a.update_info.available = true;
                            a.update_info.latest_version = latest.clone();
                            a.update_info.release_title = name;
                            a.update_info.release_notes = notes;
                            a.update_info.download_url = download_url;
                            a.update_status = format!("updating {}", latest);
                            a.show_update_modal = true;
                        }
                        start_update_download(client.clone(), Arc::clone(app), token);
                        return;
                    }
                }
            }
        }
    }

    let mut a = app.lock().await;
    a.update_status.clear();
}

pub fn start_update_download(
    client: reqwest::Client,
    app: Arc<Mutex<App>>,
    token: String,
) {
    tokio::spawn(async move {
        let download_url = {
            let mut a = app.lock().await;
            if a.update_info.is_downloading || a.update_info.download_url.is_empty() {
                return;
            }
            a.update_info.is_downloading = true;
            a.update_info.download_percent = 0;
            a.update_info.status_text = "Подготовка: 0%".to_string();
            a.update_info.download_url.clone()
        };

        let Ok(current_exe) = std::env::current_exe() else {
            return;
        };
        let new_exe = format!("{}.new", current_exe.display());
        let old_exe = format!("{}.old", current_exe.display());

        let mut req = client.get(&download_url).header("User-Agent", "RolsTracker-AutoUpdater");
        if !token.is_empty() {
            req = req
                .header("Authorization", format!("token {}", token))
                .header("Accept", "application/octet-stream");
        }

        let Ok(mut res) = req.send().await else {
            let mut a = app.lock().await;
            a.update_info.is_downloading = false;
            a.update_info.status_text = "Ошибка загрузки файла. Попробуйте позже.".to_string();
            return;
        };

        if res.status() != 200 {
            let mut a = app.lock().await;
            a.update_info.is_downloading = false;
            a.update_info.status_text = "Ошибка загрузки файла. Попробуйте позже.".to_string();
            return;
        }

        let total = res.content_length().unwrap_or(0) as usize;
        let Ok(mut out_file) = std::fs::File::create(&new_exe) else {
            let mut a = app.lock().await;
            a.update_info.is_downloading = false;
            a.update_info.status_text = "Ошибка создания файла.".to_string();
            return;
        };

        use std::io::Write;
        let mut downloaded = 0usize;
        let mut last_percent = -1i32;

        while let Ok(Some(chunk)) = res.chunk().await {
            if out_file.write_all(&chunk).is_err() {
                break;
            }
            downloaded += chunk.len();
            if total > 0 {
                let pct = ((downloaded * 100) / total).min(100) as i32;
                if pct != last_percent {
                    last_percent = pct;
                    let mut a = app.lock().await;
                    a.update_info.download_percent = pct;
                    let cur_mb = downloaded as f64 / (1024.0 * 1024.0);
                    let tot_mb = total as f64 / (1024.0 * 1024.0);
                    a.update_info.status_text =
                        format!("Скачивание: {}% ({:.1} / {:.1} МБ)", pct, cur_mb, tot_mb);
                }
            }
        }
        drop(out_file);

        let fsize = std::fs::metadata(&new_exe).map(|m| m.len()).unwrap_or(0);
        if fsize < 1_000_000 || (total > 0 && downloaded < total) {
            let _ = std::fs::remove_file(&new_exe);
            let mut a = app.lock().await;
            a.update_info.is_downloading = false;
            a.update_info.status_text = "Ошибка: неполный файл. Попробуйте позже.".to_string();
            return;
        }

        {
            let mut a = app.lock().await;
            a.update_info.status_text = "Установка и перезапуск...".to_string();
        }
        tokio::time::sleep(std::time::Duration::from_millis(800)).await;

        let _ = std::fs::remove_file(&old_exe);
        let _ = std::fs::rename(&current_exe, &old_exe);
        let _ = std::fs::rename(&new_exe, &current_exe);

        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let _ = std::process::Command::new(&current_exe).spawn();
        std::process::exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("v3.6.2", "v3.6.1"));
        assert!(is_newer_version("v4.0.0", "v3.6.1"));
        assert!(!is_newer_version("v3.5.2", "v3.6.1"));
        assert!(!is_newer_version("v3.6.1", "v3.6.1"));
    }
}
