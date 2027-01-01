//! Browse live/static wallpaper catalogs on external platforms and import them.
//! Uses curl.exe (built into Windows 10+) and yt-dlp (when installed); no network crates.

use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Command;

fn curl_exe() -> PathBuf {
    if let Some(p) = crate::commands::find_on_path("curl") {
        return p;
    }
    PathBuf::from(r"C:\Windows\System32\curl.exe")
}

fn curl(args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(curl_exe());
    crate::commands::hidden(&mut cmd);
    let out = cmd.args(args).output().map_err(|e| format!("curl failed: {e}"))?;
    if !out.status.success() {
        return Err("Platform request failed".into());
    }
    String::from_utf8(out.stdout).map_err(|_| "Invalid response".to_string())
}

fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{:02X}", b));
        }
    }
    o
}

fn wallhaven(query: &str) -> Result<Value, String> {
    let url = format!(
        "https://wallhaven.cc/api/v1/search?sorting=toplist&categories=111&purity=100&atleast=1920x1080&ratios=16x9&page=1&q={}",
        enc(query)
    );
    let body = curl(&["-s", "-L", "--max-time", "12", "-A", "aurawall/0.1.3", &url])?;
    let json: Value = serde_json::from_str(&body).map_err(|_| "Bad Wallhaven response".to_string())?;
    let items = json["data"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|d| {
            let url = d["path"].as_str()?.to_string();
            let thumb = d["thumbs"]["large"].as_str().or(d["thumbs"]["original"].as_str()).unwrap_or(&url).to_string();
            let res = d["resolution"].as_str().unwrap_or("").to_string();
            let id = d["id"].as_str().unwrap_or("").to_string();
            Some(json!({
                "id": id,
                "title": format!("Wallhaven {}", id),
                "thumb": thumb,
                "url": url,
                "resolution": res,
                "kind": "Image",
                "source": "wallhaven"
            }))
        })
        .collect::<Vec<_>>();
    Ok(json!({ "items": items }))
}

fn reddit() -> Result<Value, String> {
    let body = curl(&[
        "-s",
        "-L",
        "--max-time",
        "12",
        "-A",
        "aurawall/0.1.3 (Windows wallpaper app)",
        "https://www.reddit.com/r/LivingBackgrounds/hot.json?limit=25&raw_json=1",
    ])?;
    let json: Value = serde_json::from_str(&body).map_err(|_| "Bad Reddit response".to_string())?;
    let items = json["data"]["children"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|c| {
            let d = &c["data"];
            let url = d["url_overridden_by_dest"]
                .as_str()
                .or_else(|| d["url"].as_str())
                .unwrap_or("")
                .to_string();
            if !(url.starts_with("http") && !url.contains("reddit.com/r/")) {
                return None;
            }
            let thumb = d["thumbnail"].as_str().unwrap_or("");
            if !thumb.starts_with("http") {
                return None;
            }
            let is_video = url.contains("v.redd.it") || url.contains(".mp4") || url.contains("gfycat") || url.contains("imgur.com/a/");
            Some(json!({
                "id": d["id"].as_str().unwrap_or(""),
                "title": d["title"].as_str().unwrap_or("Reddit post"),
                "thumb": thumb,
                "url": url,
                "resolution": "",
                "kind": if is_video { "Video" } else { "Image" },
                "source": "reddit"
            }))
        })
        .collect::<Vec<_>>();
    Ok(json!({ "items": items }))
}

fn youtube(query: &str) -> Result<Value, String> {
    let exe = crate::commands::find_on_path("yt-dlp").ok_or_else(|| "yt-dlp not installed".to_string())?;
    let q = if query.trim().is_empty() { "live wallpaper 4k" } else { query.trim() };
    let out = std::process::Command::new(exe)
        .args([format!("ytsearch12:{q} live wallpaper"), "--flat-playlist".into(), "-J".into(), "--no-warnings".into()])
        .output()
        .map_err(|e| format!("yt-dlp failed: {e}"))?;
    if !out.status.success() {
        return Err("YouTube search failed".into());
    }
    let json: Value = serde_json::from_slice(&out.stdout).map_err(|_| "Bad YouTube response".to_string())?;
    let items = json["entries"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| {
            let id = e["id"].as_str()?.to_string();
            Some(json!({
                "id": id,
                "title": e["title"].as_str().unwrap_or("YouTube video"),
                "thumb": format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"),
                "url": format!("https://www.youtube.com/watch?v={id}"),
                "resolution": "",
                "kind": "Video",
                "source": "youtube"
            }))
        })
        .collect::<Vec<_>>();
    Ok(json!({ "items": items }))
}

pub fn browse(source: &str, query: &str) -> Result<Value, String> {
    match source {
        "wallhaven" => wallhaven(query),
        "reddit" => reddit(),
        "youtube" => youtube(query),
        other => Err(format!("Unknown source: {other}")),
    }
}

/// Download a direct image URL (Wallhaven / Reddit i.redd.it / imgur) and import it as an Image wallpaper.
pub fn import_image(url: &str) -> Result<Value, String> {
    let u = url.trim();
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("Unsupported URL".into());
    }
    let path_part = u.split(['?', '#']).next().unwrap_or(u);
    let ext = path_part.rsplit('.').next().unwrap_or("jpg").to_ascii_lowercase();
    let ext = if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif") { ext } else { "jpg".into() };
    let dir = crate::config::cache_dir().join("downloads");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("dl-{}-{}.{}", crate::config::unix_ts(), crate::wallpapers::fnv1a_hex(u, 6), ext));
    let status = Command::new(curl_exe())
        .args(["-s", "-L", "--max-time", "60", "-A", "aurawall/0.1.3", "-o"])
        .arg(&file)
        .arg(u)
        .status()
        .map_err(|e| format!("Download failed: {e}"))?;
    if !status.success() {
        let _ = std::fs::remove_file(&file);
        return Err("Download failed".into());
    }
    let meta = std::fs::metadata(&file).map_err(|e| e.to_string())?;
    if meta.len() < 1024 {
        let _ = std::fs::remove_file(&file);
        return Err("Downloaded file is empty or blocked".into());
    }
    let res = crate::wallpapers::import_file(&file);
    let _ = std::fs::remove_file(&file);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enc_escapes_query() {
        assert_eq!(enc("rain night"), "rain%20night");
        assert_eq!(enc("a&b=c"), "a%26b%3Dc");
    }

    #[test]
    fn unknown_source_is_rejected() {
        assert!(browse("nope", "").is_err());
    }
}
