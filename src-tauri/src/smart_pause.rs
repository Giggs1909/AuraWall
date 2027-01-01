//! Smart Pause (PRD 9.3): while a fullscreen app (game, video) is in the foreground,
//! pause the live wallpaper; resume only when smart pause itself paused it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// True only when smart_pause was the one that called engine::pause(), so a manual
/// user pause is never undone by this watcher.
static AUTO_PAUSED: AtomicBool = AtomicBool::new(false);

pub fn start(app: tauri::AppHandle) {
    let _held = app;
    let _ = std::thread::Builder::new()
        .name("aura-smart-pause".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_secs(2));
            tick();
        });
}

fn tick() {
    let enabled = crate::config::load()
        .get("smartPauseOn")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let fullscreen = enabled && fullscreen_foreground();
    if fullscreen {
        if !AUTO_PAUSED.load(Ordering::SeqCst) && crate::engine::pause().is_ok() {
            AUTO_PAUSED.store(true, Ordering::SeqCst);
        }
    } else if AUTO_PAUSED.swap(false, Ordering::SeqCst) {
        let _ = crate::engine::resume();
    }
}

#[cfg(windows)]
fn fullscreen_foreground() -> bool {
    #[repr(C)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    type HWND = isize;

    #[allow(non_snake_case)]
    extern "system" {
        fn GetForegroundWindow() -> HWND;
        fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
        fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> i32;
        fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
        fn IsWindowVisible(hwnd: HWND) -> i32;
        fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
        fn GetSystemMetrics(index: i32) -> i32;
        fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    }

    const GWL_STYLE: i32 = -16;
    const WS_CAPTION: i32 = 0x00C0_0000;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const EXCLUDED_CLASSES: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == 0 || IsWindowVisible(hwnd) == 0 {
            return false;
        }
        // Ignore our own windows (main window, webview, wallpaper renderer).
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return false;
        }
        // Desktop/taskbar shell windows cover the screen but are not fullscreen apps.
        let mut class_buf = [0u16; 64];
        let n = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
        if n > 0 {
            let class = String::from_utf16_lossy(&class_buf[..n as usize]);
            if EXCLUDED_CLASSES.iter().any(|c| c.eq_ignore_ascii_case(&class)) {
                return false;
            }
        }
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        if sw <= 0 || sh <= 0 {
            return false;
        }
        let mut win = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut cli = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(hwnd, &mut win) == 0 || GetClientRect(hwnd, &mut cli) == 0 {
            return false;
        }
        // Must cover the whole primary screen (maximized windows leave the taskbar uncovered).
        let covers = win.left <= 0 && win.top <= 0 && win.right >= sw && win.bottom >= sh;
        if !covers {
            return false;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE);
        let client_full = (cli.right - cli.left) >= sw && (cli.bottom - cli.top) >= sh;
        let no_caption = (style & WS_CAPTION) == 0;
        client_full || no_caption
    }
}

#[cfg(not(windows))]
fn fullscreen_foreground() -> bool {
    false
}
