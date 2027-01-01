#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cleanup;
mod commands;
mod companion;
mod config;
mod db;
mod engine;
mod placeholder;
mod platforms;
mod smart_pause;
mod tray;
mod wallpapers;
mod weather;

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
    // MSI uninstall custom action: restore wallpaper + clean up, then exit headless.
    if cleanup::handle_cli() {
        return;
    }
    let dir = config::app_dir();
    if let Err(e) = db::init(&dir) {
        eprintln!("aurawall: db init failed: {e}");
    }

    tauri::Builder::default()
        .register_uri_scheme_protocol("aura", |_ctx, request| {
            engine::media::serve_asset(request)
        })
        .setup(|app| {
            cleanup::remember_original_wallpaper();
            cleanup::ensure_autostart();
            tray::setup(app);
            engine::media::init(app.handle().clone());
            smart_pause::start(app.handle().clone());
            if let Some(win) = app.get_webview_window("main") {
                fit_window_to_monitor(&win);
            }
            // Dev-only smoke hook: AURAWALL_AUTOAPPLY=<id>[,<next id>...] applies wallpapers
            // (with a pause/resume round-trip between them) once the app is up.
            #[cfg(debug_assertions)]
            if let Ok(ids) = std::env::var("AURAWALL_AUTOAPPLY") {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    for (i, id) in ids.split(',').map(str::trim).filter(|s| !s.is_empty()).enumerate() {
                        if i > 0 {
                            eprintln!("aurawall: auto pause -> {:?}", crate::engine::pause());
                            eprintln!("aurawall: auto resume -> {:?}", crate::engine::resume());
                        }
                        eprintln!("aurawall: auto apply '{id}' -> {:?}", crate::engine::apply(id));
                        std::thread::sleep(std::time::Duration::from_millis(3000));
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_config,
            commands::save_config,
            commands::apply_wallpaper,
            commands::pause_wallpaper,
            commands::resume_wallpaper,
            commands::generate_shader,
            commands::uninstall_app,
            commands::optimize_wallpaper,
            commands::import_file,
            commands::import_link,
            commands::get_wallpapers,
            commands::delete_wallpaper,
            commands::get_gpu_stats,
            commands::export_theme,
            commands::import_theme,
            commands::export_backup,
            commands::import_backup,
            commands::start_companion,
            commands::stop_companion,
            commands::get_weather_kudus,
            commands::browse_platform,
            commands::import_image
        ])
        .run(tauri::generate_context!())
        .expect("error while running AuraWall");
}
