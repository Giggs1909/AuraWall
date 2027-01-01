use serde_json::{json, Map, Value};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// %APPDATA%\AuraWall — also holds config.json, aurawall.db and Cache\.
pub fn app_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("AuraWall");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    app_dir().join("config.json")
}

pub fn db_path() -> PathBuf {
    app_dir().join("aurawall.db")
}

pub fn cache_dir() -> PathBuf {
    let dir = app_dir().join("Cache");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn random_six_digits() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut x = nanos ^ ((std::process::id() as u64) << 32) ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    let n = x.wrapping_mul(0x2545_F491_4F6C_DD1D) % 900_000;
    format!("{}", 100_000 + n)
}

pub fn default_config() -> Value {
    json!({
        "mode": "Balanced",
        "layoutPreset": "Mac",
        "theme": "Auto",
        "accent": "#FF6B2C",
        "radius": 20,
        "shadow": "Soft",
        "cardOpacity": 100,
        "font": "Inter",
        "animation": "Full",
        "animationSpeed": "Normal",
        "magneticOn": true,
        "magneticStrength": "Soft",
        "smartPauseOn": true,
        "playlistOn": false,
        "playlist": [],
        "multiMonitorMode": "PerMonitor",
        "widgets": [],
        "companionToken": random_six_digits()
    })
}

fn fill_missing(target: &mut Map<String, Value>, defaults: &Map<String, Value>) {
    for (k, v) in defaults {
        if !target.contains_key(k) {
            target.insert(k.clone(), v.clone());
        }
    }
}

/// Missing or corrupt config resets to defaults (PRD Section 12); the corrupt copy is kept as config.json.broken.
pub fn load() -> Value {
    let path = config_path();
    let defaults = default_config();
    let parsed = fs::read_to_string(&path)
        .ok()
        .map(|s| s.trim_start_matches('\u{feff}').to_string())
        .and_then(|s| serde_json::from_str::<Value>(&s).ok());

    match parsed {
        Some(Value::Object(mut map)) => {
            if let Value::Object(d) = &defaults {
                fill_missing(&mut map, d);
            }
            Value::Object(map)
        }
        _ => {
            if path.exists() {
                let _ = fs::copy(&path, path.with_extension("json.broken"));
            }
            let _ = save(defaults.clone());
            defaults
        }
    }
}

pub fn save(config: Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(config_path(), text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_and_db_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("aurawall-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        std::env::set_var("APPDATA", &tmp);

        // first load writes defaults
        let cfg = load();
        assert_eq!(cfg["mode"], "Balanced");
        assert_eq!(cfg["accent"], "#FF6B2C");
        assert!(config_path().exists());
        let token = cfg["companionToken"].as_str().unwrap().to_string();
        assert_eq!(token.len(), 6);

        // save round-trips and keeps partial updates filled with defaults
        let mut edited = cfg.clone();
        edited["theme"] = json!("Light");
        edited["radius"] = json!(28);
        save(edited.clone()).unwrap();
        let reloaded = load();
        assert_eq!(reloaded["theme"], "Light");
        assert_eq!(reloaded["radius"], 28);
        assert_eq!(reloaded["companionToken"], cfg["companionToken"]);

        // corrupt config resets to defaults and keeps a .broken copy
        fs::write(config_path(), "{not json").unwrap();
        let reset = load();
        assert_eq!(reset["theme"], "Auto");
        assert!(config_path().with_extension("json.broken").exists());

        // db tables exist
        crate::db::init(&app_dir()).unwrap();
        assert!(db_path().exists());
        let conn = rusqlite::Connection::open(db_path()).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('wallpapers','widgets')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 2);

        let _ = fs::remove_dir_all(&tmp);
    }
}
