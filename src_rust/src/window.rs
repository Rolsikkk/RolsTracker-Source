use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetAncestor, GetClassNameA, GetWindowRect, GetWindowTextA,
    IsWindowVisible, MoveWindow, SetWindowPos, GA_ROOT, SWP_NOZORDER, SWP_SHOWWINDOW,
};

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
    let class_str = String::from_utf8_lossy(&class_buf[..len as usize]);

    if class_str == "CabinetWClass" || class_str == "Progman" || class_str == "WorkerW" || class_str == "Shell_TrayWnd" {
        return 1;
    }

    if class_str == "CASCADIA_HOSTING_WINDOW_CLASS" || class_str == "ConsoleWindowClass" {
        let mut title_buf = [0u8; 512];
        let t_len = GetWindowTextA(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        let title_str = String::from_utf8_lossy(&title_buf[..t_len as usize]).to_lowercase();

        let search = &mut *(lparam as *mut TermSearch);
        if title_str.contains("rolstracker") || title_str.contains("rolstraker") {
            search.exact = hwnd;
            return 0; // Found exact!
        }
        if search.fallback.is_null() {
            search.fallback = hwnd;
        }
    }

    1
}

pub fn apply_optimal_window_size() {
    let _ = std::process::Command::new("cmd")
        .args(["/c", "mode con cols=120 lines=35"])
        .status();

    unsafe {
        let console = windows_sys::Win32::System::Console::GetConsoleWindow();
        let mut target_hwnd = console;

        if !console.is_null() {
            let mut class_buf = [0u8; 256];
            let len = GetClassNameA(console, class_buf.as_mut_ptr(), class_buf.len() as i32);
            let class_str = String::from_utf8_lossy(&class_buf[..len as usize]);
            if class_str == "ConsoleWindowClass" {
                let root = GetAncestor(console, GA_ROOT);
                if !root.is_null() && IsWindowVisible(root) != 0 {
                    target_hwnd = root;
                }
            }
        }

        let mut search = TermSearch {
            exact: null_mut(),
            fallback: null_mut(),
        };
        EnumWindows(Some(enum_win_proc), &mut search as *mut _ as isize);

        if !search.exact.is_null() {
            target_hwnd = search.exact;
        } else if target_hwnd.is_null() && !search.fallback.is_null() {
            target_hwnd = search.fallback;
        }

        if !target_hwnd.is_null() {
            let mut cur_rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetWindowRect(target_hwnd, &mut cur_rect) != 0 {
                let target_w = 1120;
                let target_h = 700;
                let x = cur_rect.left;
                let y = cur_rect.top;
                MoveWindow(target_hwnd, x, y, target_w, target_h, 1);
                SetWindowPos(target_hwnd, null_mut(), x, y, target_w, target_h, SWP_NOZORDER | SWP_SHOWWINDOW);
            }
        }
    }
}
