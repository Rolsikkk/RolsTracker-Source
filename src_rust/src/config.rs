use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CURRENT_VERSION: &str = "v3.6.1";
pub const GITHUB_REPO: &str = "Rolsikkk/RolsTraker";
pub const DEFAULT_DISCORD_CLIENT_ID: &str = "1558391767168978964";

static LOG_MUTEX: OnceLock<Mutex<()>> = OnceLock::new();
static INSTALL_MODE: OnceLock<Mutex<String>> = OnceLock::new();

fn install_mode_store() -> &'static Mutex<String> {
    INSTALL_MODE.get_or_init(|| Mutex::new("portable".to_string()))
}

pub fn set_install_mode(mode: &str) {
    if let Ok(mut guard) = install_mode_store().lock() {
        *guard = mode.to_string();
    }
}

pub fn get_install_mode() -> String {
    install_mode_store()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "portable".to_string())
}

pub fn get_exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn get_app_data_dir() -> PathBuf {
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let dir = PathBuf::from(local_app).join("RolsTracker");
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    get_exe_dir()
}

pub fn get_settings_path() -> PathBuf {
    get_app_data_dir().join("settings.json")
}

pub fn get_log_file_path() -> PathBuf {
    if get_install_mode() == "appdata" {
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            let dir = PathBuf::from(local_app).join("Programs").join("RolsTracker");
            let _ = fs::create_dir_all(&dir);
            return dir.join("debug.log");
        }
    }
    get_exe_dir().join("debug.log")
}

pub fn log_msg(msg: &str) {
    let mtx = LOG_MUTEX.get_or_init(|| Mutex::new(()));
    let _guard = mtx.lock();
    let path = get_log_file_path();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(file, "[{}] {}", now, msg);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub discord_client_id: String,
    pub window_width: i32,
    pub window_height: i32,
    pub setup_completed: bool,
    pub install_mode: String,
    pub client_id: String,
    pub tpm_device_id: String,
    #[serde(skip)]
    pub github_token: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            discord_client_id: DEFAULT_DISCORD_CLIENT_ID.to_string(),
            window_width: 1080,
            window_height: 680,
            setup_completed: false,
            install_mode: "portable".to_string(),
            client_id: String::new(),
            tpm_device_id: String::new(),
            github_token: String::new(),
        }
    }
}

fn generate_random_hex_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let hex = b"0123456789abcdef";
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678_9abc_def0)
        ^ ((std::process::id() as u64) << 32);

    let mut out = String::with_capacity(24);
    for _ in 0..24 {
        // SplitMix64 step
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        out.push(hex[(z as usize) & 0x0f] as char);
    }
    out
}

pub fn load_settings() -> Settings {
    let mut s = Settings::default();
    let app_path = get_settings_path();
    let read_path = if app_path.exists() {
        app_path.clone()
    } else {
        let fallback = get_exe_dir().join("settings.json");
        if fallback.exists() {
            fallback
        } else {
            app_path
        }
    };

    if let Ok(content) = fs::read_to_string(&read_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&content) {
            if let Some(d) = v.get("discordClientId").and_then(|x| x.as_str()) {
                s.discord_client_id = d.to_string();
            }
            if let Some(w) = v.get("windowWidth").and_then(|x| x.as_i64()) {
                s.window_width = w as i32;
            }
            if let Some(h) = v.get("windowHeight").and_then(|x| x.as_i64()) {
                s.window_height = h as i32;
            }
            if let Some(sc) = v.get("setupCompleted").and_then(|x| x.as_bool()) {
                s.setup_completed = sc;
            }
            if let Some(im) = v.get("installMode").and_then(|x| x.as_str()) {
                s.install_mode = im.to_string();
            }
            if let Some(cid) = v.get("clientId").and_then(|x| x.as_str()) {
                s.client_id = cid.to_string();
            }
            if let Some(tpm) = v.get("tpmDeviceId").and_then(|x| x.as_str()) {
                s.tpm_device_id = tpm.to_string();
            }
            if let Some(tok) = v
                .get("githubToken")
                .or_else(|| v.get("github_token"))
                .and_then(|x| x.as_str())
            {
                s.github_token = tok.to_string();
            }
        }
    } else {
        save_settings(&s);
    }

    if s.tpm_device_id.is_empty() {
        s.tpm_device_id = crate::tpm::get_tpm_device_fingerprint();
    }
    if s.client_id.is_empty() {
        s.client_id = generate_random_hex_id();
    }

    set_install_mode(&s.install_mode);
    s
}

pub fn save_settings(s: &Settings) {
    let settings_path = get_settings_path();
    let mut root = if let Ok(content) = fs::read_to_string(&settings_path) {
        serde_json::from_str::<Value>(&content).unwrap_or_else(|_| serde_json::json!({}))
    } else {
        serde_json::json!({})
    };

    if let Some(obj) = root.as_object_mut() {
        obj.insert("discordClientId".to_string(), Value::String(s.discord_client_id.clone()));
        obj.insert("windowWidth".to_string(), Value::Number((s.window_width as i64).into()));
        obj.insert("windowHeight".to_string(), Value::Number((s.window_height as i64).into()));
        obj.insert("setupCompleted".to_string(), Value::Bool(s.setup_completed));
        obj.insert("installMode".to_string(), Value::String(s.install_mode.clone()));
        obj.insert("clientId".to_string(), Value::String(s.client_id.clone()));
        obj.insert("tpmDeviceId".to_string(), Value::String(s.tpm_device_id.clone()));
        obj.remove("fixedAgentUuid");
        obj.remove("fixedAgentName");
    }

    if let Ok(pretty) = serde_json::to_string_pretty(&root) {
        let _ = fs::write(&settings_path, pretty);
    }
}

pub fn install_to_appdata_and_create_shortcut(settings: &mut Settings) {
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let target_dir = PathBuf::from(&local_app).join("Programs").join("RolsTracker");
        if fs::create_dir_all(&target_dir).is_ok() {
            if let Ok(current_exe) = std::env::current_exe() {
                let target_exe = target_dir.join("RolsTracker.exe");
                let _ = fs::copy(&current_exe, &target_exe);
                create_desktop_shortcut(&target_exe, "RolsTracker.lnk");

                settings.install_mode = "appdata".to_string();
                settings.setup_completed = true;
                set_install_mode("appdata");
                save_settings(settings);
                log_msg(&format!(
                    "Installed to AppData and created desktop shortcut: {}",
                    target_exe.display()
                ));
            }
        }
    }
}

pub fn run_portable_mode(settings: &mut Settings) {
    settings.install_mode = "portable".to_string();
    settings.setup_completed = true;
    set_install_mode("portable");
    save_settings(settings);
    log_msg(&format!(
        "Selected Portable Mode: running from {}",
        get_exe_dir().display()
    ));
}

fn create_desktop_shortcut(target_exe: &PathBuf, shortcut_name: &str) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let desktop_dir = std::env::var("USERPROFILE")
        .map(|u| PathBuf::from(u).join("Desktop"))
        .unwrap_or_else(|_| get_exe_dir());
    let link_path = desktop_dir.join(shortcut_name);

    let exe_str = target_exe.to_string_lossy().replace('\'', "''");
    let dir_str = target_exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();
    let lnk_str = link_path.to_string_lossy().replace('\'', "''");

    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Description='RolsTracker - Valorant Match Tracker & Stats';$s.IconLocation='{},0';$s.Save()",
        lnk_str, exe_str, dir_str, exe_str
    );

    let _ = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

pub fn open_log_folder() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let log_file = get_log_file_path();
    if !log_file.exists() {
        log_msg("Log file created for viewer");
    }
    let arg = format!("/select,\"{}\"", log_file.display());
    let _ = std::process::Command::new("explorer.exe")
        .arg(arg)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

pub fn restart_app(clear_cache: bool) -> ! {
    if clear_cache {
        let app_data = get_app_data_dir();
        let _ = fs::remove_file(app_data.join("settings.json"));
        let _ = fs::remove_file(app_data.join("weapons_cache.json"));
        let exe_dir = get_exe_dir();
        let _ = fs::remove_file(exe_dir.join("settings.json"));
        let _ = fs::remove_file(exe_dir.join("weapons_cache.json"));
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    std::process::exit(0);
}
