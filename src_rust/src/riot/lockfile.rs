use std::path::PathBuf;
use super::models::Lockfile;

pub fn read_lockfile() -> Option<Lockfile> {
    let local_app_data = std::env::var("LOCALAPPDATA").ok()?;
    let candidate_paths = [
        PathBuf::from(&local_app_data).join("Riot Games").join("Riot Games").join("Config").join("lockfile"),
        PathBuf::from(&local_app_data).join("Riot Games").join("Riot Client").join("Config").join("lockfile"),
        PathBuf::from(&local_app_data).join("Riot Games").join("Config").join("lockfile"),
    ];

    for path in &candidate_paths {
        if let Ok(content) = std::fs::read_to_string(path) {
            let line = content.lines().next().unwrap_or("").trim();
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 5 {
                if let (Ok(pid), Ok(port)) = (parts[1].parse::<u32>(), parts[2].parse::<u16>()) {
                    return Some(Lockfile {
                        name: parts[0].to_string(),
                        pid,
                        port,
                        password: parts[3].to_string(),
                        protocol: parts[4].to_string(),
                    });
                }
            }
        }
    }
    None
}
