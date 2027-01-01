#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod db;

use tauri::Manager;

/// Shrink the configured 1100x680 (logical) window so it always fits the physical
/// monitor: a 720p screen at 150% DPI only has ~853x480 logical px.
fn fit_window_to_monitor(window: &tauri::WebviewWindow) {
    let mon = match window.primary_monitor() {
        Ok(Some(m)) => m,
        _ => return,
    };
    let ms = mon.size();
    let win_sf = window.scale_factor().unwrap_or(1.0);
    let max_w = 1100.0 * win_sf;
    let max_h = 680.0 * win_sf;
    let w = (ms.width as f64 * 0.94).min(max_w);
    let h = (ms.height as f64 * 0.90).min(max_h);
    let _ = window.set_size(tauri::PhysicalSize::new(w.round() as u32, h.round() as u32));
    let _ = window.center();
}

fn main() {
    let dir = config::app_dir();
    if let Err(e) = db::init(&dir) {
        eprintln!("aurawall: db init failed: {e}");
    }

    tauri::Builder::default()
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                fit_window_to_monitor(&win);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_config,
            commands::save_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running AuraWall");
}
