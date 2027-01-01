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
