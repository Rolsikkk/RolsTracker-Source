use crate::riot::models::PlayerStats;
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::Value;

pub async fn fetch_tracker_stats(client: &reqwest::Client, name: &str, tag: &str) -> PlayerStats {
    let mut stats = PlayerStats::default();
    if name.is_empty() || name == "Player" || tag.is_empty() {
        return stats;
    }

    let url = format!(
        "https://api.tracker.gg/api/v2/valorant/standard/profile/riot/{}%23{}?playlist=competitive",
        urlencoding::encode(name),
        urlencoding::encode(tag)
    );

    let mut headers = HeaderMap::new();
    headers.insert(
        "User-Agent",
        HeaderValue::from_static("OverwolfClient/0.239.0.19"),
    );
    headers.insert(
        "Accept",
        HeaderValue::from_static("application/json, text/plain, */*"),
    );
    headers.insert("Referer", HeaderValue::from_static("https://tracker.gg/"));
    headers.insert("Origin", HeaderValue::from_static("https://tracker.gg"));

    if let Ok(res) = client.get(&url).headers(headers).send().await {
        if res.status() == 200 {
            if let Ok(j) = res.json::<Value>().await {
                stats.is_loaded = true;

                if let Some(segments) = j.get("data").and_then(|d| d.get("segments")).and_then(|s| s.as_array()) {
                    let mut chosen_segment = None;
                    for seg in segments {
                        if let Some(pl) = seg.get("attributes").and_then(|a| a.get("playlist")).and_then(|v| v.as_str()) {
                            if pl == "competitive" {
                                chosen_segment = Some(seg);
                                break;
                            }
                        }
                    }
                    if chosen_segment.is_none() && !segments.is_empty() {
                        chosen_segment = Some(&segments[0]);
                    }

                    if let Some(seg) = chosen_segment {
                        if let Some(s) = seg.get("stats") {
                            if let Some(kd_val) = s.get("kDRatio").or_else(|| s.get("kd")).and_then(|v| v.get("value")).and_then(|v| v.as_f64()) {
                                stats.kd = kd_val as f32;
                            }
                            if let Some(hs_val) = s.get("headshotsPercentage").and_then(|v| v.get("value")).and_then(|v| v.as_f64()) {
                                stats.hs_percent = hs_val as f32;
                            }
                            if let Some(wr_val) = s.get("winRatio").and_then(|v| v.get("value")).and_then(|v| v.as_f64()) {
                                stats.win_rate = wr_val as f32;
                            }
                            if let Some(acs_val) = s.get("scorePerRound").and_then(|v| v.get("value")).and_then(|v| v.as_f64()) {
                                stats.acs = acs_val as f32;
                            }
                            if let Some(mp_val) = s.get("matchesPlayed").and_then(|v| v.get("value")).and_then(|v| v.as_i64()) {
                                stats.matches_played = mp_val as i32;
                            }
                        }
                    }
                }
            }
        } else if res.status() == 451 || res.status() == 404 {
            stats.is_loaded = true;
            stats.is_private = true;
        }
    }

    stats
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

    let encoded_name = urlencoding::encode(&g_name);
    let encoded_tag = urlencoding::encode(&t_line);
    let url = format!(
        "https://tracker.gg/valorant/profile/riot/{}%23{}/overview",
        encoded_name,
        encoded_tag
    );

    std::thread::spawn(move || {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        let wide_url: Vec<u16> = OsStr::new(&url).encode_wide().chain(std::iter::once(0)).collect();
        let wide_open: Vec<u16> = OsStr::new("open").encode_wide().chain(std::iter::once(0)).collect();

        unsafe {
            let res = windows_sys::Win32::UI::Shell::ShellExecuteW(
                std::ptr::null_mut(),
                wide_open.as_ptr(),
                wide_url.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
            );

            if (res as usize) <= 32 {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                const DETACHED_PROCESS: u32 = 0x00000008;
                let _ = std::process::Command::new("rundll32.exe")
                    .args(["url.dll,FileProtocolHandler", &url])
                    .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
                    .spawn();
            }
        }
    });
}
