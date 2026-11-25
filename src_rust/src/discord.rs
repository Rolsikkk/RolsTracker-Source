use std::fs::{File, OpenOptions};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use serde_json::json;

use crate::config::DEFAULT_DISCORD_CLIENT_ID;

pub struct DiscordRpc {
    client_id: String,
    pipe: Option<File>,
    start_time: u64,
    last_state: String,
}

impl DiscordRpc {
    pub fn new(client_id: String) -> Self {
        let cid = if client_id.is_empty() {
            DEFAULT_DISCORD_CLIENT_ID.to_string()
        } else {
            client_id
        };
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut rpc = Self {
            client_id: cid,
            pipe: None,
            start_time,
            last_state: String::new(),
        };
        rpc.connect();
        rpc
    }

    pub fn connect(&mut self) {
        if self.pipe.is_some() || self.client_id.is_empty() {
            return;
        }

        for i in 0..10 {
            let pipe_name = format!(r"\\.\pipe\discord-ipc-{}", i);
            if let Ok(mut file) = OpenOptions::new().read(true).write(true).open(&pipe_name) {
                let handshake = json!({
                    "v": 1,
                    "client_id": self.client_id
                });
                let payload = handshake.to_string();
                let len = payload.len() as u32;

                let mut header = [0u8; 8];
                header[0..4].copy_from_slice(&0u32.to_le_bytes());
                header[4..8].copy_from_slice(&len.to_le_bytes());

                if file.write_all(&header).is_ok() && file.write_all(payload.as_bytes()).is_ok() {
                    self.pipe = Some(file);
                    break;
                }
            }
        }
    }

    pub fn update_presence(&mut self, state: &str, details: &str) {
        if self.client_id.is_empty() {
            return;
        }
        if self.pipe.is_none() {
            self.connect();
        }
        let pipe = match self.pipe.as_mut() {
            Some(p) => p,
            None => return,
        };

        if self.last_state != state || self.start_time == 0 {
            self.start_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            self.last_state = state.to_string();
        }

        let safe_details = if details.is_empty() || details == "RolsTracker" {
            "rolstracker.3fun.workers.dev"
        } else {
            details
        };

        let activity = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": {
                    "state": state,
                    "details": safe_details,
                    "timestamps": {
                        "start": self.start_time
                    },
                    "assets": {
                        "large_image": "https://raw.githubusercontent.com/Rolsikkk/RolsTraker/master/resources/icon.png",
                        "large_text": "RolsTracker 🎯 | rolstracker.3fun.workers.dev"
                    },
                    "buttons": [
                        {
                            "label": "Скачать RolsTracker 🚀",
                            "url": "https://github.com/Rolsikkk/RolsTraker/releases/latest"
                        },
                        {
                            "label": "Сайт проекта 🌐",
                            "url": "https://rolstracker.3fun.workers.dev"
                        }
                    ]
                }
            },
            "nonce": "1"
        });

        let payload = activity.to_string();
        let len = payload.len() as u32;

        let mut header = [0u8; 8];
        header[0..4].copy_from_slice(&1u32.to_le_bytes());
        header[4..8].copy_from_slice(&len.to_le_bytes());

        if pipe.write_all(&header).is_err() || pipe.write_all(payload.as_bytes()).is_err() {
            self.pipe = None;
        }
    }
}
