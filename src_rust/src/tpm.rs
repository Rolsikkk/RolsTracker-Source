use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE, POINT};
use windows_sys::Win32::Security::Cryptography::{
    BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptGetProperty, BCryptHashData, BCryptOpenAlgorithmProvider, NCryptCreatePersistedKey,
    NCryptExportKey, NCryptFinalizeKey, NCryptFreeObject, NCryptOpenKey,
    NCryptOpenStorageProvider, NCryptSetProperty, BCRYPT_ECCPUBLIC_BLOB,
    BCRYPT_OBJECT_LENGTH, BCRYPT_SHA256_ALGORITHM, MS_KEY_STORAGE_PROVIDER,
    MS_PLATFORM_CRYPTO_PROVIDER, NCRYPT_ECDSA_P256_ALGORITHM, NCRYPT_EXPORT_POLICY_PROPERTY,
    NCRYPT_KEY_HANDLE, NCRYPT_PROV_HANDLE, NCRYPT_SILENT_FLAG,
};
const NTE_BAD_KEYSET: i32 = 0x8009_0016u32 as i32;
use windows_sys::Win32::System::Diagnostics::Debug::{CheckRemoteDebuggerPresent, IsDebuggerPresent};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetCursorPos, MessageBoxW, MB_ICONERROR, MB_OK,
};

use crate::config::CURRENT_VERSION;

pub static USER_IDLE_MINUTES: AtomicI32 = AtomicI32::new(0);
pub static USER_IS_AFK: AtomicBool = AtomicBool::new(false);
static LAST_SECURITY_REPORT_SECS: AtomicU64 = AtomicU64::new(0);

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn get_tpm_device_fingerprint() -> String {
    unsafe {
        let mut prov: NCRYPT_PROV_HANDLE = 0;
        let mut key: NCRYPT_KEY_HANDLE = 0;
        let key_name = to_wide("RolsTracker.DeviceKey.v1");

        let mut status = NCryptOpenStorageProvider(&mut prov, MS_PLATFORM_CRYPTO_PROVIDER, 0);
        if status != 0 {
            status = NCryptOpenStorageProvider(&mut prov, MS_KEY_STORAGE_PROVIDER, 0);
            if status != 0 {
                return String::new();
            }
        }

        status = NCryptOpenKey(prov, &mut key, key_name.as_ptr(), 0, NCRYPT_SILENT_FLAG);
        if status == NTE_BAD_KEYSET {
            status = NCryptCreatePersistedKey(
                prov,
                &mut key,
                NCRYPT_ECDSA_P256_ALGORITHM,
                key_name.as_ptr(),
                0,
                0,
            );
            if status != 0 {
                NCryptFreeObject(prov);
                return String::new();
            }
            let policy: u32 = 0;
            NCryptSetProperty(
                key,
                NCRYPT_EXPORT_POLICY_PROPERTY,
                &policy as *const u32 as *const u8,
                std::mem::size_of::<u32>() as u32,
                0,
            );
            status = NCryptFinalizeKey(key, NCRYPT_SILENT_FLAG);
            if status != 0 {
                NCryptFreeObject(key);
                NCryptFreeObject(prov);
                return String::new();
            }
        } else if status != 0 {
            NCryptFreeObject(prov);
            return String::new();
        }

        let mut pub_size: u32 = 0;
        if NCryptExportKey(key, 0, BCRYPT_ECCPUBLIC_BLOB, null(), null_mut(), 0, &mut pub_size, 0) != 0
            || pub_size == 0
        {
            NCryptFreeObject(key);
            NCryptFreeObject(prov);
            return String::new();
        }

        let mut pub_blob = vec![0u8; pub_size as usize];
        if NCryptExportKey(
            key,
            0,
            BCRYPT_ECCPUBLIC_BLOB,
            null(),
            pub_blob.as_mut_ptr(),
            pub_size,
            &mut pub_size,
            0,
        ) != 0
        {
            NCryptFreeObject(key);
            NCryptFreeObject(prov);
            return String::new();
        }
        pub_blob.truncate(pub_size as usize);

        NCryptFreeObject(key);
        NCryptFreeObject(prov);

        let mut alg = null_mut();
        if BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_SHA256_ALGORITHM, null(), 0) < 0 {
            return String::new();
        }

        let mut obj_len: u32 = 0;
        let mut cb: u32 = 0;
        BCryptGetProperty(
            alg,
            BCRYPT_OBJECT_LENGTH,
            &mut obj_len as *mut u32 as *mut u8,
            std::mem::size_of::<u32>() as u32,
            &mut cb,
            0,
        );

        let mut obj = vec![0u8; obj_len as usize];
        let mut digest = [0u8; 32];
        let mut hash = null_mut();

        if BCryptCreateHash(alg, &mut hash, obj.as_mut_ptr(), obj_len, null_mut(), 0, 0) >= 0 {
            BCryptHashData(hash, pub_blob.as_mut_ptr(), pub_blob.len() as u32, 0);
            BCryptFinishHash(hash, digest.as_mut_ptr(), 32, 0);
            BCryptDestroyHash(hash);
        } else {
            BCryptCloseAlgorithmProvider(alg, 0);
            return String::new();
        }
        BCryptCloseAlgorithmProvider(alg, 0);

        let mut out = String::with_capacity(64);
        for b in digest {
            out.push_str(&format!("{:02X}", b));
        }
        out
    }
}

pub fn check_is_debugger_present() -> bool {
    unsafe {
        if IsDebuggerPresent() != 0 {
            return true;
        }
        let mut is_dbg: i32 = 0;
        if CheckRemoteDebuggerPresent(GetCurrentProcess(), &mut is_dbg) != 0 && is_dbg != 0 {
            return true;
        }
    }
    false
}

pub fn is_valorant_running(live_phase: &str) -> bool {
    if live_phase == "coregame" || live_phase == "pregame" {
        return true;
    }
    unsafe {
        let w1 = to_wide("VALORANT  ");
        let w2 = to_wide("VALORANT");
        if !FindWindowW(null(), w1.as_ptr()).is_null() || !FindWindowW(null(), w2.as_ptr()).is_null() {
            return true;
        }

        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let len = pe.szExeFile.iter().position(|&c| c == 0).unwrap_or(pe.szExeFile.len());
                let name = String::from_utf16_lossy(&pe.szExeFile[..len]).to_lowercase();
                if name == "valorant-win64-shipping.exe" || name == "valorant.exe" {
                    found = true;
                    break;
                }
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

pub fn spawn_afk_tracker() {
    std::thread::spawn(|| {
        let mut last_pos = POINT { x: 0, y: 0 };
        let mut last_move = std::time::Instant::now();
        let mut first = true;
        loop {
            let mut cur = POINT { x: 0, y: 0 };
            unsafe {
                if GetCursorPos(&mut cur) != 0 {
                    if first {
                        last_pos = cur;
                        last_move = std::time::Instant::now();
                        first = false;
                    } else if cur.x != last_pos.x || cur.y != last_pos.y {
                        last_pos = cur;
                        last_move = std::time::Instant::now();
                    }
                }
            }
            let mins = (last_move.elapsed().as_secs() / 60) as i32;
            USER_IDLE_MINUTES.store(mins, Ordering::Relaxed);
            USER_IS_AFK.store(mins >= 15, Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
}

pub fn show_ban_message_and_exit() -> ! {
    let msg = to_wide("Ваше устройство (TPM HWID) заблокировано администратором.\nДоступ к RolsTracker прекращён.");
    let title = to_wide("RolsTracker - Доступ запрещён");
    unsafe {
        MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_ICONERROR | MB_OK);
    }
    std::process::exit(1);
}

pub async fn verify_device_ban_status(client: &reqwest::Client, client_id: &str, tpm_id: &str) -> bool {
    let c_id = if client_id.is_empty() { "unknown" } else { client_id };
    let t_id = if tpm_id.is_empty() { "unknown" } else { tpm_id };
    let url = format!(
        "http://de-bots5.h1cloud.net:25106/heartbeat?id={}&tpm={}&v={}&phase=startup",
        c_id, t_id, CURRENT_VERSION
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

pub async fn report_security_event(client: &reqwest::Client, client_id: &str, tpm_id: &str, reason: &str) {
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let last = LAST_SECURITY_REPORT_SECS.load(Ordering::Relaxed);
    if now_secs.saturating_sub(last) < 180 {
        return;
    }
    LAST_SECURITY_REPORT_SECS.store(now_secs, Ordering::Relaxed);

    let c_id = if client_id.is_empty() { "unknown" } else { client_id };
    let t_id = if tpm_id.is_empty() { "unknown" } else { tpm_id };
    let url = format!(
        "http://de-bots5.h1cloud.net:25106/heartbeat?id={}&tpm={}&hack=1&reason={}&v={}",
        c_id,
        t_id,
        urlencoding::encode(reason),
        CURRENT_VERSION
    );
    let _ = client.get(&url).send().await;
}

pub async fn check_heartbeat(
    client: &reqwest::Client,
    client_id: &str,
    tpm_id: &str,
    live_phase: &str,
) -> bool {
    if check_is_debugger_present() {
        report_security_event(client, client_id, tpm_id, "Debugger detected").await;
    }

    let c_id = if client_id.is_empty() { "unknown" } else { client_id };
    let t_id = if tpm_id.is_empty() { "unknown" } else { tpm_id };
    let val_running = is_valorant_running(live_phase);
    let phase = if val_running {
        match live_phase {
            "coregame" => "coregame",
            "pregame" => "pregame",
            _ => "menu",
        }
    } else {
        "closed"
    };
    let idle_min = USER_IDLE_MINUTES.load(Ordering::Relaxed);
    let afk = USER_IS_AFK.load(Ordering::Relaxed);

    let url = format!(
        "http://de-bots5.h1cloud.net:25106/heartbeat?id={}&tpm={}&v={}&val={}&afk={}&idle={}&phase={}",
        c_id,
        t_id,
        CURRENT_VERSION,
        if val_running { "1" } else { "0" },
        if afk { "1" } else { "0" },
        idle_min,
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
