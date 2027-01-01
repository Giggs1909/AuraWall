//! Local wallpaper library helpers (PRD Section 7): built-in signature shaders,
//! imported files and .aurawall packages stored under %APPDATA%\AuraWall\Wallpapers.

use serde_json::{json, Map, Value};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Decodes the shared 480x300 placeholder PNG (hex-embedded in placeholder.rs) used when
/// an imported wallpaper has no thumbnail.
pub fn placeholder_png() -> Vec<u8> {
    let hex = crate::placeholder::PLACEHOLDER_PNG_HEX.as_bytes();
    let val = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(hex.len() / 2);
    let mut i = 0;
    while i + 1 < hex.len() {
        if let (Some(h), Some(l)) = (val(hex[i]), val(hex[i + 1])) {
            out.push((h << 4) | l);
        }
        i += 2;
    }
    out
}

/// (engine id, display name, wgsl file name, bundled frontend thumbnail route).
pub const BUILTINS: [(&str, &str, &str, &str); 6] = [
    ("kala", "Kala", "kala.wgsl", "/thumbs/kala.svg"),
    ("hujan", "Hujan Kota", "hujan.wgsl", "/thumbs/hujan-kota.svg"),
    ("ripples", "Ripples", "ripples.wgsl", "/thumbs/ripples.svg"),
    ("pasir", "Pasir", "pasir.wgsl", "/thumbs/pasir.svg"),
    ("api", "Api", "api.wgsl", "/thumbs/api.svg"),
    ("kertas", "Kertas", "kertas.wgsl", "/thumbs/kertas.svg"),
];

pub const PLAIN_EXTS: [&str; 22] = [
    "mp4", "webm", "mkv", "mov", "avi", "m4v", "ts", "wmv", // Video
    "gif", "apng", // GIF
    "png", "jpg", "jpeg", "webp", "bmp", "avif", // Image
    "html", "htm", "url", // Web
    "wgsl", "glsl", "frag", // Shader
];

pub fn is_builtin(id: &str) -> bool {
    let t = id.trim();
    BUILTINS
        .iter()
        .any(|(bid, bname, _, _)| bid.eq_ignore_ascii_case(t) || bname.eq_ignore_ascii_case(t))
        || t.eq_ignore_ascii_case("hujan-kota")
}

pub fn fnv1a_hex(s: &str, chars: usize) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let full = format!("{h:016x}");
    full[..chars.min(full.len())].to_string()
}

/// Lowercase ascii slug, max 32 chars, never empty.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for c in s.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
        if out.len() >= 32 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "wallpaper".to_string()
    } else {
        trimmed.to_string()
    }
}

/// `<slug>-<6 hex>` id used for imported wallpapers.
pub fn make_id(base: &str, hash_src: &str) -> String {
    format!("{}-{}", slug(base), fnv1a_hex(hash_src, 6))
}

/// Resolves a folder under Wallpapers after rejecting traversal/odd ids.
pub fn wallpaper_dir(id: &str) -> Result<PathBuf, String> {
    let ok = !id.is_empty()
        && id.len() <= 128
        && id != "."
        && id != ".."
        && !id.contains("..")
        && !id.contains(['/', '\\', ':', '\0']);
    if !ok {
        return Err("Invalid wallpaper id".into());
    }
    Ok(crate::config::wallpapers_dir().join(id))
}

pub fn infer_type(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "webm" | "mkv" | "mov" | "avi" | "m4v" | "ts" | "wmv" => "Video",
        "gif" | "apng" => "GIF",
        "wgsl" | "glsl" | "frag" => "Shader",
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "avif" => "Image",
        "html" | "htm" | "url" => "Web",
        _ => "Video",
    }
}

fn gpu_hint(ty: &str) -> f64 {
    match ty {
        "Video" => 2.0,
        "GIF" | "Shader" | "Web" => 1.0,
        _ => 0.0,
    }
}

pub fn size_mb(bytes: u64) -> f64 {
    ((bytes as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0
}

/// First `main.*` file inside a wallpaper folder.
pub fn main_file(dir: &Path) -> Option<PathBuf> {
    let mut found: Option<PathBuf> = None;
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("main.") && entry.path().is_file() {
            found = Some(entry.path());
            break;
        }
    }
    found
}

pub fn builtin_list() -> Vec<Value> {
    BUILTINS
        .iter()
        .map(|(id, name, file, thumb)| {
            let size = crate::engine::shader::find(id)
                .map(|d| ((d.source.len() as f64 / (1024.0 * 1024.0)) * 1000.0).round() / 1000.0)
                .unwrap_or(0.0);
            json!({
                "id": id,
                "name": name,
                "type": "Shader",
                "originalPath": format!("wallpapers/{file}"),
                "optimizedPath": "",
                "thumbnailPath": thumb,
                "resolution": "1920x1080",
                "fps": 60,
                "sizeMB": size,
                "gpuUsage": 1.0,
                "favorite": false,
                "volume": 0,
                "speed": 1.0,
                "filter": "None",
                "parallax": 50,
                "builtin": true,
                "hasThumbnail": true
            })
        })
        .collect()
}

/// Builds the frontend wallpaper object from a Wallpapers\<id>\ manifest.
pub fn wallpaper_from_dir(id: &str, dir: &Path) -> Option<Value> {
    let text = fs::read_to_string(dir.join("manifest.json")).ok()?;
    let m: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    if !m.is_object() {
        return None;
    }
    let thumb = dir.join("thumbnail.png");
    let has_thumb = thumb.is_file();
    let main = main_file(dir);
    let main_ext = main
        .as_ref()
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let original_raw = m
        .get("originalPath")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let original = if !original_raw.is_empty() {
        let p = Path::new(&original_raw);
        if p.is_absolute() {
            original_raw
        } else {
            dir.join(p).to_string_lossy().into_owned()
        }
    } else {
        main.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
    };
    let ty = m
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| infer_type(main_ext));
    Some(json!({
        "id": id,
        "name": m.get("name").and_then(|v| v.as_str()).unwrap_or(id),
        "type": ty,
        "originalPath": original,
        "optimizedPath": m.get("optimizedPath").and_then(|v| v.as_str()).unwrap_or(""),
        "thumbnailPath": if has_thumb { thumb.to_string_lossy().into_owned() } else { String::new() },
        "resolution": m.get("resolution").and_then(|v| v.as_str()).unwrap_or(""),
        "fps": m.get("fps").and_then(|v| v.as_u64()).unwrap_or(0),
        "sizeMB": m.get("sizeMB").and_then(|v| v.as_f64()).unwrap_or(0.0),
        "gpuUsage": m.get("gpuUsage").and_then(|v| v.as_f64()).unwrap_or(0.0),
        "favorite": m.get("favorite").and_then(|v| v.as_bool()).unwrap_or(false),
        "volume": m.get("volume").and_then(|v| v.as_i64()).unwrap_or(0),
        "speed": m.get("speed").and_then(|v| v.as_f64()).unwrap_or(1.0),
        "filter": m.get("filter").and_then(|v| v.as_str()).unwrap_or("None"),
        "parallax": m.get("parallax").and_then(|v| v.as_i64()).unwrap_or(50),
        "builtin": false,
        "hasThumbnail": has_thumb
    }))
}

/// Built-in shaders first, then every folder in Wallpapers that has a valid manifest.
pub fn list() -> Vec<Value> {
    list_from(&crate::config::wallpapers_dir())
}

pub fn list_from(root: &Path) -> Vec<Value> {
    let mut out = builtin_list();
    let Ok(rd) = fs::read_dir(root) else {
        return out;
    };
    let mut dirs: Vec<PathBuf> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.path())
        .collect();
    dirs.sort();
    for dir in dirs {
        let Some(id) = dir.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if is_builtin(id) {
            continue;
        }
        if let Some(v) = wallpaper_from_dir(id, &dir) {
            out.push(v);
        }
    }
    out
}

pub fn write_manifest(dir: &Path, manifest: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    fs::write(dir.join("manifest.json"), text).map_err(|e| format!("Cannot write manifest: {e}"))
}

pub fn write_placeholder_thumb(dir: &Path) -> Result<(), String> {
    fs::write(dir.join("thumbnail.png"), placeholder_png())
        .map_err(|e| format!("Cannot write thumbnail: {e}"))
}

/// Imports either a `.aurawall` package or a plain media file.
pub fn import_file(src: &Path) -> Result<Value, String> {
    if !src.is_file() {
        return Err("File cannot be read".into());
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "aurawall" {
        return import_archive(src);
    }
    import_plain_file(src)
}

/// Imports a plain media file (see `PLAIN_EXTS`) as a new wallpaper folder.
pub fn import_plain_file(src: &Path) -> Result<Value, String> {
    if !src.is_file() {
        return Err("File cannot be read".into());
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !PLAIN_EXTS.contains(&ext.as_str()) {
        return Err(format!("Unsupported file type: .{ext}"));
    }
    let abs = fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let name = src
        .file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Wallpaper")
        .to_string();
    let id = make_id(&name, &abs.to_string_lossy().to_lowercase());
    let dir = crate::config::wallpapers_dir().join(&id);
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create wallpaper folder: {e}"))?;
    let main_name = format!("main.{ext}");
    let res = (|| -> Result<Value, String> {
        fs::copy(src, dir.join(&main_name)).map_err(|e| format!("Cannot copy file: {e}"))?;
        write_placeholder_thumb(&dir)?;
        let len = fs::metadata(dir.join(&main_name)).map(|m| m.len()).unwrap_or(0);
        let ty = infer_type(&ext);
        let manifest = json!({
            "name": name,
            "type": ty,
            "originalPath": main_name,
            "optimizedPath": "",
            "resolution": "",
            "fps": if ty == "Video" { 30 } else { 0 },
            "sizeMB": size_mb(len),
            "gpuUsage": gpu_hint(ty),
            "favorite": false,
            "volume": 0,
            "speed": 1.0,
            "filter": "None",
            "parallax": 50,
            "createdAt": crate::config::unix_ts()
        });
        write_manifest(&dir, &manifest)?;
        wallpaper_from_dir(&id, &dir).ok_or_else(|| "Cannot read imported wallpaper".to_string())
    })();
    if res.is_err() {
        let _ = fs::remove_dir_all(&dir);
    }
    res
}

fn set_default(obj: &mut Map<String, Value>, key: &str, value: Value) {
    let missing = match obj.get(key) {
        None => true,
        Some(Value::Null) => true,
        Some(v) if key == "originalPath" => v.as_str().map_or(true, str::is_empty),
        _ => false,
    };
    if missing {
        obj.insert(key.to_string(), value);
    }
}

/// Extracts a `.aurawall` ZIP package (manifest.json, thumbnail.png, main.wgsl|mp4|gif, optional config.json).
pub fn import_archive(src: &Path) -> Result<Value, String> {
    import_archive_in(src, &crate::config::wallpapers_dir())
}

pub fn import_archive_in(src: &Path, root: &Path) -> Result<Value, String> {
    let unreadable = || "File cannot be read".to_string();
    let file = fs::File::open(src).map_err(|_| unreadable())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| unreadable())?;

    let mut manifest_idx: Option<usize> = None;
    let mut thumb_idx: Option<usize> = None;
    let mut config_idx: Option<usize> = None;
    let mut main_idx: Option<(usize, String)> = None;

    for i in 0..archive.len() {
        let Ok(entry) = archive.by_index(i) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let Some(enc) = entry.enclosed_name() else {
            continue;
        };
        let Some(fname) = enc.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let lc = fname.to_ascii_lowercase();
        if lc == "manifest.json" {
            if manifest_idx.is_none() {
                manifest_idx = Some(i);
            }
        } else if lc == "thumbnail.png" {
            if thumb_idx.is_none() {
                thumb_idx = Some(i);
            }
        } else if lc == "config.json" {
            if config_idx.is_none() {
                config_idx = Some(i);
            }
        } else if let Some(ext) = lc.strip_prefix("main.") {
            if PLAIN_EXTS.contains(&ext) && main_idx.is_none() {
                main_idx = Some((i, ext.to_string()));
            }
        }
    }

    let (Some(mi), Some(ti), Some((mai, main_ext))) = (manifest_idx, thumb_idx, main_idx) else {
        return Err(unreadable());
    };

    let manifest_text = {
        let mut f = archive.by_index(mi).map_err(|_| unreadable())?;
        let mut s = String::new();
        (&mut f)
            .take(2 * 1024 * 1024)
            .read_to_string(&mut s)
            .map_err(|_| unreadable())?;
        s
    };
    let manifest: Value =
        serde_json::from_str(manifest_text.trim_start_matches('\u{feff}')).map_err(|_| unreadable())?;
    if !manifest.is_object() {
        return Err(unreadable());
    }
    let name = manifest
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Wallpaper")
        .to_string();
    let id = make_id(&name, &manifest_text);
    fs::create_dir_all(root).map_err(|e| format!("Cannot create wallpaper folder: {e}"))?;
    let dir = root.join(&id);
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create wallpaper folder: {e}"))?;

    let res = (|| -> Result<Value, String> {
        {
            let mut f = archive.by_index(ti).map_err(|_| unreadable())?;
            if f.size() > 16 * 1024 * 1024 {
                return Err("Thumbnail is too large".into());
            }
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|_| unreadable())?;
            if buf.is_empty() {
                return Err(unreadable());
            }
            fs::write(dir.join("thumbnail.png"), &buf)
                .map_err(|e| format!("Cannot write thumbnail: {e}"))?;
        }
        let main_name = format!("main.{main_ext}");
        {
            let mut f = archive.by_index(mai).map_err(|_| unreadable())?;
            let mut out = fs::File::create(dir.join(&main_name))
                .map_err(|e| format!("Cannot write main file: {e}"))?;
            std::io::copy(&mut f, &mut out).map_err(|e| format!("Cannot extract main file: {e}"))?;
        }
        if let Some(ci) = config_idx {
            if let Ok(mut f) = archive.by_index(ci) {
                let mut buf = Vec::new();
                let _ = (&mut f).take(2 * 1024 * 1024).read_to_end(&mut buf);
                if !buf.is_empty() {
                    let _ = fs::write(dir.join("config.json"), &buf);
                }
            }
        }
        let len = fs::metadata(dir.join(&main_name)).map(|m| m.len()).unwrap_or(0);
        let ty = manifest
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| infer_type(&main_ext))
            .to_string();
        let mut normalized = manifest.clone();
        if let Some(obj) = normalized.as_object_mut() {
            obj.insert("name".into(), json!(name));
            set_default(obj, "type", json!(ty));
            obj.insert("originalPath".into(), json!(main_name));
            set_default(obj, "optimizedPath", json!(""));
            set_default(obj, "resolution", json!(""));
            set_default(obj, "fps", json!(if ty == "Video" { 30 } else { 0 }));
            obj.insert("sizeMB".into(), json!(size_mb(len)));
            set_default(obj, "gpuUsage", json!(gpu_hint(&ty)));
            set_default(obj, "favorite", json!(false));
            set_default(obj, "volume", json!(0));
            set_default(obj, "speed", json!(1.0));
            set_default(obj, "filter", json!("None"));
            set_default(obj, "parallax", json!(50));
            set_default(obj, "createdAt", json!(crate::config::unix_ts()));
        }
        write_manifest(&dir, &normalized)?;
        wallpaper_from_dir(&id, &dir).ok_or_else(|| "Cannot read imported wallpaper".to_string())
    })();
    if res.is_err() {
        let _ = fs::remove_dir_all(&dir);
    }
    res
}

/// Source file that optimize_wallpaper feeds to ffmpeg.
/// Custom wallpapers use Wallpapers\<id>\main.*; built-in shaders use src/wallpapers/<id>.wgsl
/// when running from a dev tree, otherwise the embedded WGSL is materialized into Cache.
pub fn optimize_source(id: &str) -> Option<PathBuf> {
    if let Ok(dir) = wallpaper_dir(id) {
        if dir.is_dir() {
            if let Some(main) = main_file(&dir) {
                return Some(main);
            }
        }
    }
    let def = crate::engine::shader::find(id)?;
    let dev_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("src")
        .join("wallpapers")
        .join(format!("{}.wgsl", def.id));
    if dev_path.is_file() {
        return Some(dev_path);
    }
    let dir = crate::config::cache_dir().join("shader-src");
    fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}.wgsl", def.id));
    fs::write(&path, def.source).ok()?;
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn ids_are_safe_slugs_and_reject_traversal() {
        assert_eq!(slug("Senja Kudus!! 2026"), "senja-kudus-2026");
        assert_eq!(slug("!!!"), "wallpaper");
        let id = make_id("Senja Kudus", "https://example.com/a");
        assert!(id.starts_with("senja-kudus-"));
        assert!(id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
        assert!(wallpaper_dir("../config").is_err());
        assert!(wallpaper_dir("a/b").is_err());
        assert!(wallpaper_dir("valid-id").is_ok());
        assert!(is_builtin("kala"));
        assert!(is_builtin("Hujan Kota"));
        assert!(!is_builtin("senja-kudus-abc123"));
    }

    #[test]
    fn infer_type_covers_extended_formats() {
        for ext in ["mp4", "webm", "mkv", "mov", "avi", "m4v", "ts", "wmv", "MP4"] {
            assert_eq!(infer_type(ext), "Video", "{ext}");
        }
        for ext in ["gif", "apng"] {
            assert_eq!(infer_type(ext), "GIF", "{ext}");
        }
        for ext in ["png", "jpg", "jpeg", "webp", "bmp", "avif"] {
            assert_eq!(infer_type(ext), "Image", "{ext}");
        }
        for ext in ["html", "htm", "url", "URL"] {
            assert_eq!(infer_type(ext), "Web", "{ext}");
        }
        for ext in ["wgsl", "glsl", "frag"] {
            assert_eq!(infer_type(ext), "Shader", "{ext}");
        }
        for ext in PLAIN_EXTS {
            assert!(ext == ext.to_ascii_lowercase());
        }
    }

    #[test]
    fn aurawall_package_extracts_and_preserves_fields() {
        // Uses an explicit library root instead of APPDATA so it never races the config test.
        let tmp = std::env::temp_dir().join(format!("aurawall-wp-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = tmp.join("Wallpapers");
        fs::create_dir_all(&root).unwrap();
        let zip_path = tmp.join("pkg.aurawall");
        {
            let f = fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("manifest.json", opts).unwrap();
            zw.write_all(br#"{"name":"Senja Kudus","type":"Shader"}"#).unwrap();
            zw.start_file("thumbnail.png", opts).unwrap();
            zw.write_all(&placeholder_png()).unwrap();
            zw.start_file("main.wgsl", opts).unwrap();
            zw.write_all(b"@fragment fn fs() -> @location(0) vec4f { return vec4f(1.0); }").unwrap();
            zw.finish().unwrap();
        }
        let v = import_archive_in(&zip_path, &root).unwrap();
        assert_eq!(v["name"], "Senja Kudus");
        assert_eq!(v["builtin"], false);
        assert_eq!(v["hasThumbnail"], true);
        assert_eq!(v["type"], "Shader");
        let id = v["id"].as_str().unwrap();
        assert!(id.starts_with("senja-kudus-"));
        assert!(root.join(id).join("main.wgsl").is_file());
        assert!(root.join(id).join("thumbnail.png").is_file());
        let listed = list_from(&root);
        assert_eq!(listed.len(), 7);
        assert_eq!(listed[0]["id"], "kala");
        assert_eq!(listed[0]["name"], "Kala");
        assert_eq!(listed[0]["builtin"], true);
        assert_eq!(listed[6]["id"], id);

        // missing thumbnail -> exact error string
        let bad = tmp.join("bad.aurawall");
        {
            let f = fs::File::create(&bad).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("manifest.json", opts).unwrap();
            zw.write_all(br#"{"name":"Broken"}"#).unwrap();
            zw.start_file("main.gif", opts).unwrap();
            zw.write_all(b"GIF89a").unwrap();
            zw.finish().unwrap();
        }
        assert_eq!(import_archive_in(&bad, &root).unwrap_err(), "File cannot be read");

        let _ = fs::remove_dir_all(&tmp);
    }
}
