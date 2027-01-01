//! Kudus weather precipitation for the wallpaper shader uniforms (PRD Section 7 / 9).
//! Open-Meteo is fetched through curl.exe; cache lives in Cache\weather.json for 30 minutes.

use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const KUDUS_URL: &str = "https://api.open-meteo.com/v1/forecast?latitude=-6.804&longitude=110.84&hourly=precipitation_probability&forecast_days=1";
const CACHE_TTL_SECS: u64 = 30 * 60;
pub const FALLBACK_PRECIPITATION: f64 = 0.5;

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cache_path() -> std::path::PathBuf {
    crate::config::cache_dir().join("weather.json")
}

/// `hourly.precipitation_probability` first numeric entry, divided by 100 and clamped to 0..1.
pub fn parse_precipitation(body: &str) -> Option<f64> {
    let v: Value = serde_json::from_str(body).ok()?;
    let arr = v.get("hourly")?.get("precipitation_probability")?.as_array()?;
    let first = arr.iter().find_map(|x| x.as_f64())?;
    Some((first / 100.0).clamp(0.0, 1.0))
}

/// Returns the cached reading when it is younger than 30 minutes and well-formed.
fn read_cache_at(path: &Path, now: u64) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let fetched = v.get("fetched_at")?.as_u64()?;
    let prec = v.get("precipitation")?.as_f64()?;
    if now >= fetched && now - fetched < CACHE_TTL_SECS && (0.0..=1.0).contains(&prec) {
        Some(json!({"fetched_at": fetched, "precipitation": prec}))
    } else {
        None
    }
}

fn fetch_precipitation() -> Option<f64> {
    let mut cmd = Command::new("curl.exe");
    cmd.args(["-s", "--max-time", "8", KUDUS_URL]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    parse_precipitation(&String::from_utf8_lossy(&out.stdout))
}

/// Current precipitation probability (0..1); never fails, falls back to 0.5 without caching it.
pub fn current() -> Value {
    let now = now_secs();
    let path = cache_path();
    if let Some(v) = read_cache_at(&path, now) {
        return v;
    }
    match fetch_precipitation() {
        Some(p) => {
            let body = json!({"fetched_at": now, "precipitation": p});
            let _ = fs::write(&path, body.to_string());
            body
        }
        None => json!({"precipitation": FALLBACK_PRECIPITATION}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precipitation_parse_and_clamp() {
        let ok = r#"{"hourly":{"precipitation_probability":[42,null,10]}}"#;
        let p = parse_precipitation(ok).unwrap();
        assert!((p - 0.42).abs() < 1e-9);
        // clamp above 1.0 and below 0.0
        assert_eq!(parse_precipitation(r#"{"hourly":{"precipitation_probability":[250]}}"#), Some(1.0));
        assert_eq!(parse_precipitation(r#"{"hourly":{"precipitation_probability":[-20]}}"#), Some(0.0));
        // unusable responses -> None (caller falls back to 0.5)
        assert_eq!(parse_precipitation("not json"), None);
        assert_eq!(parse_precipitation(r#"{"hourly":{}}"#), None);
        assert_eq!(parse_precipitation(r#"{"hourly":{"precipitation_probability":[null]}}"#), None);
    }

    #[test]
    fn weather_cache_respects_ttl_and_fallback() {
        let dir = std::env::temp_dir().join(format!("aurawall-weather-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("weather.json");
        fs::write(&path, r#"{"fetched_at":1000,"precipitation":0.25}"#).unwrap();
        assert!(read_cache_at(&path, 1000 + 60).is_some());
        assert!(read_cache_at(&path, 1000 + CACHE_TTL_SECS).is_none());
        fs::write(&path, "garbage").unwrap();
        assert!(read_cache_at(&path, 1000).is_none());
        assert_eq!(FALLBACK_PRECIPITATION, 0.5);
        let _ = fs::remove_dir_all(&dir);
    }
}
