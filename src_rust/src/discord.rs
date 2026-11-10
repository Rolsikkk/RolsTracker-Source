use std::fs::{File, OpenOptions};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use serde_json::json;

pub const DISCORD_CLIENT_ID: &str = "1558391767168978964";

pub struct DiscordRpc {
    pipe: Option<File>,
    start_time: u64,
}

impl DiscordRpc {
    pub fn new() -> Self {
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut rpc = Self {
            pipe: None,
            start_time,
        };
        rpc.connect();
        rpc
    }

    pub fn connect(&mut self) {
        if self.pipe.is_some() {
            return;
        }

        for i in 0..10 {
            let pipe_name = format!(r"\\.\pipe\discord-ipc-{}", i);
            if let Ok(mut file) = OpenOptions::new().read(true).write(true).open(&pipe_name) {
                let handshake = json!({
                    "v": 1,
                    "client_id": DISCORD_CLIENT_ID
                });
                let payload = handshake.to_string();
                let len = payload.len() as u32;

                let mut header = [0u8; 8];
                header[0..4].copy_from_slice(&0u32.to_le_bytes()); // Opcode 0 = Handshake
                header[4..8].copy_from_slice(&len.to_le_bytes());

                if file.write_all(&header).is_ok() && file.write_all(payload.as_bytes()).is_ok() {
                    self.pipe = Some(file);
                    break;
                }
            }
        }
    }

    pub fn update_presence(&mut self, state: &str, details: &str) {
        if self.pipe.is_none() {
            self.connect();
        }

        let pipe = match self.pipe.as_mut() {
            Some(p) => p,
            None => return,
        };

        let activity = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": {
                    "state": state,
                    "details": if details.is_empty() { "rolstracker.3fun.workers.dev" } else { details },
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
        header[0..4].copy_from_slice(&1u32.to_le_bytes()); // Opcode 1 = Frame
        header[4..8].copy_from_slice(&len.to_le_bytes());

        if pipe.write_all(&header).is_err() || pipe.write_all(payload.as_bytes()).is_err() {
            self.pipe = None;
        }
    }
}
