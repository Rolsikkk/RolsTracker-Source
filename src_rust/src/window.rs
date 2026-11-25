use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::Console::{
    GetConsoleMode, GetConsoleWindow, GetStdHandle, SetConsoleMode, SetConsoleOutputCP,
    SetConsoleScreenBufferSize, SetConsoleTitleW, SetConsoleWindowInfo, COORD,
    ENABLE_QUICK_EDIT_MODE, SMALL_RECT, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows_sys::Win32::System::Registry::{
    RegGetValueW, HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
    RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetAncestor, GetClassNameA, GetWindowRect, GetWindowTextA, IsWindowVisible,
    MoveWindow, SetWindowPos, GA_ROOT, SWP_NOZORDER, SWP_SHOWWINDOW,
};

use crate::config::log_msg;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

struct TermSearch {
    exact: HWND,
    fallback: HWND,
}

unsafe extern "system" fn enum_win_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }

    let mut class_buf = [0u8; 256];
    let len = GetClassNameA(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    let class_str = String::from_utf8_lossy(&class_buf[..len.max(0) as usize]);

    if class_str == "CabinetWClass"
        || class_str == "Progman"
        || class_str == "WorkerW"
        || class_str == "Shell_TrayWnd"
    {
        return 1;
    }

    if class_str == "CASCADIA_HOSTING_WINDOW_CLASS" || class_str == "ConsoleWindowClass" {
        let mut title_buf = [0u8; 512];
        let t_len = GetWindowTextA(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        let title_str = String::from_utf8_lossy(&title_buf[..t_len.max(0) as usize]).to_lowercase();

        let search = &mut *(lparam as *mut TermSearch);
        if title_str.contains("rolstracker") || title_str.contains("rolstraker") {
            search.exact = hwnd;
            return 0;
        }
        if search.fallback.is_null() {
            search.fallback = hwnd;
        }
    }

    1
}

unsafe fn get_top_level_console_window() -> HWND {
    let console = GetConsoleWindow();
    if !console.is_null() {
        let mut class_buf = [0u8; 256];
        let len = GetClassNameA(console, class_buf.as_mut_ptr(), class_buf.len() as i32);
        let class_str = String::from_utf8_lossy(&class_buf[..len.max(0) as usize]);
        if class_str == "ConsoleWindowClass" {
            let root = GetAncestor(console, GA_ROOT);
            if !root.is_null() && IsWindowVisible(root) != 0 {
                return root;
            }
            return console;
        }
    }

    let mut search = TermSearch {
        exact: null_mut(),
        fallback: null_mut(),
    };
    EnumWindows(Some(enum_win_proc), &mut search as *mut _ as isize);
    if !search.exact.is_null() {
        return search.exact;
    }
    if !search.fallback.is_null() {
        return search.fallback;
    }
    console
}

pub fn setup_console_and_window(window_width: i32, window_height: i32) {
    unsafe {
        let title = to_wide("RolsTracker");
        SetConsoleTitleW(title.as_ptr());
        SetConsoleOutputCP(65001);

        // Disable Quick Edit Mode so clicking doesn't freeze console output
        let h_input = GetStdHandle(STD_INPUT_HANDLE);
        let mut prev_mode: u32 = 0;
        if GetConsoleMode(h_input, &mut prev_mode) != 0 {
            SetConsoleMode(h_input, prev_mode & !ENABLE_QUICK_EDIT_MODE);
        }

        let con_cols: i16 = 120;
        let con_lines: i16 = 31;
        let _ = std::process::Command::new("cmd.exe")
            .args(["/c", &format!("mode con cols={} lines={}", con_cols, con_lines)])
            .creation_flags(CREATE_NO_WINDOW)
            .status();

        let h_out = GetStdHandle(STD_OUTPUT_HANDLE);
        if !h_out.is_null() && h_out != windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
            let coord = COORD {
                X: con_cols,
                Y: con_lines,
            };
            SetConsoleScreenBufferSize(h_out, coord);
            let s_rect = SMALL_RECT {
                Left: 0,
                Top: 0,
                Right: con_cols - 1,
                Bottom: con_lines - 1,
            };
            SetConsoleWindowInfo(h_out, 1, &s_rect);
        }
    }

    let target_w = if window_width > 0 { window_width } else { 1080 };
    let target_h = if window_height > 0 { window_height } else { 680 };

    std::thread::spawn(move || {
        for attempt in 0..5 {
            std::thread::sleep(std::time::Duration::from_millis(if attempt == 0 { 80 } else { 250 }));
            unsafe {
                let console = get_top_level_console_window();
                if console.is_null() {
                    continue;
                }
                let h_mon = MonitorFromWindow(console, MONITOR_DEFAULTTONEAREST);
                let mut mi: MONITORINFO = std::mem::zeroed();
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(h_mon, &mut mi) != 0 {
                    let mut cur_rect = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    if GetWindowRect(console, &mut cur_rect) != 0 {
                        let mut new_x = cur_rect.left;
                        let mut new_y = cur_rect.top;
                        if new_x + target_w > mi.rcWork.right {
                            new_x = mi.rcWork.left.max(mi.rcWork.right - target_w);
                        }
                        if new_y + target_h > mi.rcWork.bottom {
                            new_y = mi.rcWork.top.max(mi.rcWork.bottom - target_h);
                        }
                        MoveWindow(console, new_x, new_y, target_w, target_h, 1);
                        SetWindowPos(
                            console,
                            null_mut(),
                            new_x,
                            new_y,
                            target_w,
                            target_h,
                            SWP_NOZORDER | SWP_SHOWWINDOW,
                        );
                    }
                }
            }
        }
    });
}

unsafe fn reg_read_string(root: HKEY, subkey: &str, value_name: Option<&str>) -> String {
    let sub_w = to_wide(subkey);
    let val_w = value_name.map(to_wide);
    let val_ptr = val_w.as_ref().map(|v| v.as_ptr()).unwrap_or(null());
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    let mut size: u32 = 0;

    if RegGetValueW(root, sub_w.as_ptr(), val_ptr, flags, null_mut(), null_mut(), &mut size) != 0
        || size < 2
    {
        return String::new();
    }

    let mut buf = vec![0u16; (size as usize / 2) + 1];
    if RegGetValueW(
        root,
        sub_w.as_ptr(),
        val_ptr,
        flags,
        null_mut(),
        buf.as_mut_ptr() as *mut _,
        &mut size,
    ) != 0
    {
        return String::new();
    }
    while buf.last() == Some(&0) {
        buf.pop();
    }
    String::from_utf16_lossy(&buf)
}

unsafe fn expand_env(s: &str) -> String {
    if s.is_empty() || !s.contains('%') {
        return s.to_string();
    }
    let w = to_wide(s);
    let len = ExpandEnvironmentStringsW(w.as_ptr(), null_mut(), 0);
    if len == 0 {
        return s.to_string();
    }
    let mut buf = vec![0u16; len as usize];
    if ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), len) == 0 {
        return s.to_string();
    }
    while buf.last() == Some(&0) {
        buf.pop();
    }
    String::from_utf16_lossy(&buf)
}

fn substitute_url(cmd_template: &str, raw_url: &str) -> String {
    let mut out = String::with_capacity(cmd_template.len() + raw_url.len() + 8);
    let chars: Vec<char> = cmd_template.chars().collect();
    let mut i = 0;
    let mut replaced = false;
    while i < chars.len() {
        if chars[i] == '%' && i + 1 < chars.len() && matches!(chars[i + 1], '1' | 'l' | 'L') {
            out.push_str(raw_url);
            i += 2;
            replaced = true;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    if !replaced {
        if cmd_template.contains("--single-argument") {
            out.push(' ');
            out.push_str(raw_url);
        } else {
            out.push_str(" \"");
            out.push_str(raw_url);
            out.push('"');
        }
    }
    out
}

fn start_detached_cmdline(cmdline: &str) -> bool {
    if cmdline.is_empty() {
        return false;
    }
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW,
    };
    let mut cmd_w = to_wide(cmdline);
    unsafe {
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            null(),
            cmd_w.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_NO_WINDOW,
            null(),
            null(),
            &si,
            &mut pi,
        );
        if ok != 0 {
            windows_sys::Win32::Foundation::CloseHandle(pi.hThread);
            windows_sys::Win32::Foundation::CloseHandle(pi.hProcess);
            return true;
        }
    }
    false
}

pub fn launch_url_in_browser(url: &str) -> bool {
    if url.is_empty() {
        return false;
    }

    // 1. Registered default browser handler from Windows Registry
    unsafe {
        for scheme in ["https", "http"] {
            let key = format!(
                "Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\{}\\UserChoice",
                scheme
            );
            let prog_id = reg_read_string(HKEY_CURRENT_USER, &key, Some("ProgId"));
            if prog_id.is_empty() {
                continue;
            }
            let sub = format!("{}\\shell\\open\\command", prog_id);
            let mut cmd = reg_read_string(HKEY_CLASSES_ROOT, &sub, None);
            if cmd.is_empty() {
                cmd = reg_read_string(HKEY_CURRENT_USER, &format!("Software\\Classes\\{}", sub), None);
            }
            if cmd.is_empty() {
                cmd = reg_read_string(HKEY_LOCAL_MACHINE, &format!("Software\\Classes\\{}", sub), None);
            }
            if cmd.is_empty() {
                continue;
            }
            cmd = expand_env(&cmd);
            let full_cmd = substitute_url(&cmd, url);
            if start_detached_cmdline(&full_cmd) {
                log_msg(&format!("Opened URL via registered handler ({})", prog_id));
                return true;
            }
        }
    }

    // 2. Well-known browser locations fallback
    let pf = std::env::var("ProgramFiles").unwrap_or_default();
    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_default();
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();

    let candidates = [
        (&pf, "Google\\Chrome\\Application\\chrome.exe"),
        (&pf86, "Google\\Chrome\\Application\\chrome.exe"),
        (&local, "Google\\Chrome\\Application\\chrome.exe"),
        (&pf, "Microsoft\\Edge\\Application\\msedge.exe"),
        (&pf86, "Microsoft\\Edge\\Application\\msedge.exe"),
        (&pf, "Mozilla Firefox\\firefox.exe"),
        (&pf86, "Mozilla Firefox\\firefox.exe"),
        (&pf, "BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        (&local, "BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        (&pf, "Yandex\\YandexBrowser\\Application\\browser.exe"),
        (&local, "Yandex\\YandexBrowser\\Application\\browser.exe"),
        (&local, "Programs\\Opera\\opera.exe"),
        (&pf, "Vivaldi\\Application\\vivaldi.exe"),
    ];

    for (base, rel) in candidates {
        if base.is_empty() {
            continue;
        }
        let path = Path::new(base).join(rel);
        if path.is_file() {
            let cmd = format!("\"{}\" \"{}\"", path.display(), url);
            if start_detached_cmdline(&cmd) {
                log_msg(&format!("Opened URL via browser fallback: {}", path.display()));
                return true;
            }
        }
    }

    // 3. Last resort: cmd.exe /c start
    let comspec = std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".to_string());
    if start_detached_cmdline(&format!("\"{}\" /c start \"\" \"{}\"", comspec, url)) {
        log_msg("Opened URL via cmd.exe fallback");
        return true;
    }

    log_msg(&format!("Failed to open URL in browser: {}", url));
    false
}
