use serde_json::Value;

#[tauri::command]
pub fn load_config() -> Value {
    crate::config::load()
}

#[tauri::command]
pub fn save_config(config: Value) -> Result<Value, String> {
    crate::config::save(config.clone())?;
    Ok(config)
}

#[tauri::command]
pub fn apply_wallpaper(id: String) -> Result<Value, String> {
    crate::engine::apply(&id)
}

#[tauri::command]
pub fn pause_wallpaper() -> Result<Value, String> {
    crate::engine::pause()
}

#[tauri::command]
pub fn resume_wallpaper() -> Result<Value, String> {
    crate::engine::resume()
}

#[tauri::command]
pub fn generate_shader(prompt: String) -> crate::engine::shader::GenerateResult {
    crate::engine::shader::generate(&prompt)
}

#[tauri::command]
pub fn uninstall_app(delete_data: bool) -> Result<(), String> {
    crate::cleanup::launch_uninstaller(delete_data)
}
