use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

static EXITING: AtomicBool = AtomicBool::new(false);

const WALLPAPERS: [(&str, &str); 6] = [
    ("kala", "Kala"),
    ("hujan", "Hujan Kota"),
    ("ripples", "Ripples"),
    ("pasir", "Pasir"),
    ("api", "Api"),
    ("kertas", "Kertas"),
];

fn show_main(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    let win = app.get_webview_window("main")?;
    let _ = win.show();
    let _ = win.unminimize();
    let _ = win.set_focus();
    Some(win)
}

fn on_menu(app: &AppHandle, id: &str) {
    match id {
        "open" => {
            show_main(app);
        }
        "pause" => {
            let _ = crate::engine::pause();
        }
        "resume" => {
            let _ = crate::engine::resume();
        }
        "settings" => {
            if let Some(win) = show_main(app) {
                let _ = win.emit("navigate", "settings");
            }
        }
        "exit" => {
            EXITING.store(true, Ordering::SeqCst);
            app.exit(0);
        }
        other => {
            if let Some(id) = other.strip_prefix("wp:") {
                let _ = crate::engine::apply(id);
            }
        }
    }
}

pub fn setup(app: &tauri::App) {
    let open = match MenuItemBuilder::with_id("open", "Open AuraWall").build(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let pause = match MenuItemBuilder::with_id("pause", "Pause Wallpaper").build(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let resume = match MenuItemBuilder::with_id("resume", "Resume Wallpaper").build(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let mut sub = SubmenuBuilder::new(app, "Change Wallpaper");
    for (id, name) in WALLPAPERS {
        match MenuItemBuilder::with_id(format!("wp:{id}"), name).build(app) {
            Ok(i) => sub = sub.item(&i),
            Err(_) => {}
        }
    }
    let sub = match sub.build() {
        Ok(s) => s,
        Err(_) => return,
    };
    let settings = match MenuItemBuilder::with_id("settings", "Settings").build(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let exit = match MenuItemBuilder::with_id("exit", "Exit").build(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let menu = match MenuBuilder::new(app)
        .item(&open)
        .item(&pause)
        .item(&resume)
        .item(&sub)
        .item(&settings)
        .separator()
        .item(&exit)
        .build()
    {
        Ok(m) => m,
        Err(_) => return,
    };

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("AuraWall")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_menu(app, event.id.as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let _ = builder.build(app);

    // Close (X) hides to tray; wallpaper keeps running. Exit only via tray menu.
    if let Some(win) = app.get_webview_window("main") {
        let w = win.clone();
        win.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if !EXITING.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        });
        // Autostart / --minimized: start hidden in tray.
        if std::env::args().any(|a| a == "--minimized" || a == "--tray") {
            let _ = win.hide();
        }
    }
}
