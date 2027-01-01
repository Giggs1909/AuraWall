use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use tauri::Emitter;

// ---------------------------------------------------------------------------
// Existing commands (unchanged signatures)
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

pub(crate) fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

fn tail_lines(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join(" | ")
}

pub(crate) fn find_on_path(exe: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    let out = {
        let mut cmd = Command::new("where.exe");
        cmd.arg(exe);
        hidden(&mut cmd).output().ok()?
    };
    #[cfg(not(windows))]
    let out = {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", &format!("command -v {exe}")]);
        cmd.output().ok()?
    };
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(PathBuf::from)
}

// ---------------------------------------------------------------------------
// 1. optimize_wallpaper
// ---------------------------------------------------------------------------

fn normalize_mode(mode: &str) -> &'static str {
    let m = mode.trim().to_ascii_lowercase();
    match m.replace(['_', '-'], " ").as_str() {
        "ultra" | "ultra light" | "ultralight" | "light" => "ultra",
        "gacor" | "high" | "extreme" => "gacor",
        _ => "balanced",
    }
}

fn ffmpeg_args(src: &Path, out: &Path, mode: &str) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        src.to_string_lossy().into_owned(),
    ];
    match mode {
        "ultra" => {
            args.extend(["-vf", "scale=-2:720", "-r", "24", "-b:v", "2M"].map(String::from))
        }
        "balanced" => {
            args.extend(["-vf", "scale=-2:1080", "-r", "30", "-b:v", "5M"].map(String::from))
        }
        // gacor: keep original resolution/fps/bitrate, output container is still webm.
        _ => {}
    }
    args.push(out.to_string_lossy().into_owned());
    args
}

fn optimize_output_path(id: &str, mode: &str) -> PathBuf {
    let hash = crate::wallpapers::fnv1a_hex(&format!("{id}+{mode}"), 16);
    crate::config::cache_dir().join(hash).join(mode).join("output.webm")
}

#[tauri::command]
pub fn optimize_wallpaper(id: String, mode: String, app: tauri::AppHandle) -> Result<(), String> {
    let source = crate::wallpapers::optimize_source(&id)
        .ok_or_else(|| format!("Wallpaper source not found: {id}"))?;
    let mode = normalize_mode(&mode).to_string();
    let out_path = optimize_output_path(&id, &mode);

    std::thread::Builder::new()
        .name("aura-optimize".into())
        .spawn(move || {
            let emit = |percent: i32, status: &str, output: Option<&str>, message: Option<&str>| {
                let mut payload = json!({
                    "id": &id,
                    "percent": percent,
                    "status": status,
                    "output": output
                });
                if let Some(msg) = message {
                    payload["message"] = json!(msg);
                }
                let _ = app.emit("optimize_progress", payload);
            };

            let available = hidden(Command::new("ffmpeg").arg("-version"))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !available {
                emit(-1, "error", None, Some("FFmpeg not available"));
                return;
            }

            emit(0, "running", None, None);
            if let Some(parent) = out_path.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    emit(-1, "error", None, Some(&format!("Cannot create cache folder: {e}")));
                    return;
                }
            }
            let args = ffmpeg_args(&source, &out_path, &mode);
            let mut cmd = Command::new("ffmpeg");
            cmd.args(&args).stdout(Stdio::null()).stderr(Stdio::piped());
            let child = hidden(&mut cmd).spawn();
            let child = match child {
                Ok(c) => c,
                Err(e) => {
                    emit(-1, "error", None, Some(&format!("FFmpeg failed to start: {e}")));
                    return;
                }
            };
            emit(50, "running", None, None);
            match child.wait_with_output() {
                Ok(out) if out.status.success() && out_path.is_file() => {
                    emit(100, "done", Some(&out_path.to_string_lossy()), None);
                }
                Ok(out) => {
                    let tail = tail_lines(&String::from_utf8_lossy(&out.stderr), 2);
                    let msg = if tail.is_empty() {
                        format!("FFmpeg failed ({})", out.status)
                    } else {
                        format!("FFmpeg failed: {tail}")
                    };
                    emit(-1, "error", None, Some(&msg));
                }
                Err(e) => emit(-1, "error", None, Some(&format!("FFmpeg failed: {e}"))),
            }
        })
        .map_err(|e| format!("Cannot start optimize thread: {e}"))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// 2. import_file / 3. import_link
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn import_file(app: tauri::AppHandle, path: String) -> Result<Value, String> {
    let _ = app;
    crate::wallpapers::import_file(Path::new(&path))
}

fn run_ytdlp(exe: &Path, args: &[String]) -> Result<std::process::Output, String> {
    let is_cmd = exe
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "cmd" | "bat"))
        .unwrap_or(false);
    let mut cmd = if is_cmd {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(exe);
        c
    } else {
        Command::new(exe)
    };
    cmd.args(args);
    hidden(&mut cmd)
        .output()
        .map_err(|e| format!("yt-dlp failed to start: {e}"))
}

#[tauri::command]
pub fn import_link(url: String) -> Result<Value, String> {
    let url = url.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Unsupported URL".into());
    }
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or("")
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    if host.is_empty() {
        return Err("Unsupported URL".into());
    }
    if host == "shadertoy.com" || host.ends_with(".shadertoy.com") {
        return Err("Shadertoy import requires an API key".into());
    }
    let exe = find_on_path("yt-dlp").ok_or_else(|| "yt-dlp not installed".to_string())?;

    let id = crate::wallpapers::make_id(
        &format!("link-{host}"),
        &format!("{url}:{}", crate::config::unix_ts()),
    );
    let root = crate::config::wallpapers_dir();
    let dir = root.join(&id);
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create wallpaper folder: {e}"))?;

    let res = (|| -> Result<Value, String> {
        let out_tpl = dir.join("main.%(ext)s");
        let args = vec![
            "-f".to_string(),
            "bv*[height<=1080]+ba/b".to_string(),
            "--merge-output-format".to_string(),
            "mp4".to_string(),
            "-o".to_string(),
            out_tpl.to_string_lossy().into_owned(),
            "--no-playlist".to_string(),
            url.clone(),
        ];
        let out = run_ytdlp(&exe, &args)?;
        if !out.status.success() {
            let tail = tail_lines(&String::from_utf8_lossy(&out.stderr), 3);
            return Err(if tail.is_empty() {
                "yt-dlp failed".to_string()
            } else {
                format!("yt-dlp failed: {tail}")
            });
        }
        let main = crate::wallpapers::main_file(&dir)
            .ok_or_else(|| "yt-dlp did not produce an output file".to_string())?;
        crate::wallpapers::write_placeholder_thumb(&dir)?;
        let len = fs::metadata(&main).map(|m| m.len()).unwrap_or(0);
        let ext = main
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("mp4")
            .to_ascii_lowercase();
        let manifest = json!({
            "name": host,
            "type": "Video",
            "originalPath": format!("main.{ext}"),
            "optimizedPath": "",
            "resolution": "1920x1080",
            "fps": 30,
            "sizeMB": crate::wallpapers::size_mb(len),
            "gpuUsage": 3.5,
            "favorite": false,
            "volume": 0,
            "speed": 1.0,
            "filter": "None",
            "parallax": 50,
            "createdAt": crate::config::unix_ts(),
            "sourceUrl": url
        });
        crate::wallpapers::write_manifest(&dir, &manifest)?;
        crate::wallpapers::wallpaper_from_dir(&id, &dir)
            .ok_or_else(|| "Cannot read imported wallpaper".to_string())
    })();
    if res.is_err() {
        let _ = fs::remove_dir_all(&dir);
    }
    res
}

// ---------------------------------------------------------------------------
// 4. get_wallpapers / 5. delete_wallpaper
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_wallpapers() -> Result<Vec<Value>, String> {
    Ok(crate::wallpapers::list())
}

#[tauri::command]
pub fn delete_wallpaper(id: String) -> Result<bool, String> {
    if crate::wallpapers::is_builtin(&id) {
        return Err("Cannot delete built-in wallpaper".into());
    }
    let dir = crate::wallpapers::wallpaper_dir(&id)?;
    if !dir.is_dir() {
        return Ok(false);
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("Cannot delete wallpaper: {e}"))?;
    Ok(true)
}

// ---------------------------------------------------------------------------
// 6. get_gpu_stats
// ---------------------------------------------------------------------------

static SYSINFO: Mutex<Option<sysinfo::System>> = Mutex::new(None);

#[tauri::command]
pub fn get_gpu_stats() -> Result<Value, String> {
    let (cpu, ram) = {
        let mut guard = SYSINFO
            .lock()
            .map_err(|_| "stats state poisoned".to_string())?;
        if guard.is_none() {
            let mut sys = sysinfo::System::new().map_err(|e| format!("sysinfo init failed: {e}"))?;
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            *guard = Some(sys);
        }
        let sys = guard.as_mut().expect("sysinfo initialized above");
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let cpu = sys.global_cpu_usage().clamp(0.0, 100.0);
        let total = sys.total_memory();
        let ram = if total > 0 {
            (sys.used_memory() as f64 / total as f64 * 100.0) as f32
        } else {
            0.0
        };
        (
            (cpu * 10.0).round() / 10.0,
            (ram.clamp(0.0, 100.0) * 10.0).round() / 10.0,
        )
    };
    // PRD allows an estimate instead of a DXGI query: 720p30 ~= 2.0, 1080p30 ~= 3.5.
    let mode = crate::config::load()
        .get("mode")
        .and_then(|v| v.as_str())
        .unwrap_or("Balanced")
        .to_ascii_lowercase();
    let gpu = if mode.contains("ultra") { 2.0 } else { 3.5 };
    Ok(json!({"cpu": cpu, "gpu": gpu, "ram": ram}))
}

// ---------------------------------------------------------------------------
// 7. export_theme / 8. import_theme
// ---------------------------------------------------------------------------

fn export_dir() -> Result<PathBuf, String> {
    let dir = crate::config::documents_dir().join("AuraWall");
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create export folder: {e}"))?;
    Ok(dir)
}

#[tauri::command]
pub fn export_theme() -> Result<String, String> {
    let cfg = crate::config::load();
    let text = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    let dir = export_dir()?;
    let path = dir.join(format!("theme-{}.auratheme", crate::config::unix_ts()));
    fs::write(&path, text).map_err(|e| format!("Cannot write theme: {e}"))?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn import_theme(path: String) -> Result<crate::config::Config, String> {
    let text = fs::read_to_string(&path).map_err(|e| format!("Cannot read theme file: {e}"))?;
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Invalid theme file: {e}"))?;
    let merged = crate::config::merge_defaults(value)?;
    let cfg: crate::config::Config = serde_json::from_value(merged)
        .map_err(|e| format!("Invalid theme config: {e}"))?;
    crate::config::save(cfg.to_value())?;
    Ok(cfg)
}

// ---------------------------------------------------------------------------
// 9. export_backup / 10. import_backup
// ---------------------------------------------------------------------------

fn zip_add<W: Write + Seek>(zw: &mut zip::ZipWriter<W>, name: &str, data: &[u8]) -> Result<(), String> {
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zw.start_file(name, opts).map_err(|e| format!("zip error: {e}"))?;
    zw.write_all(data).map_err(|e| format!("zip write error: {e}"))
}

fn write_backup_zip(
    dest: &Path,
    config_json: &[u8],
    db_bytes: Option<&[u8]>,
    presets_json: &[u8],
) -> Result<(), String> {
    let file = fs::File::create(dest).map_err(|e| format!("Cannot create backup: {e}"))?;
    let mut zw = zip::ZipWriter::new(file);
    zip_add(&mut zw, "config.json", config_json)?;
    if let Some(db) = db_bytes {
        zip_add(&mut zw, "aurawall.db", db)?;
    }
    zip_add(&mut zw, "presets.json", presets_json)?;
    zw.finish().map_err(|e| format!("zip finish error: {e}"))?;
    Ok(())
}

fn read_backup_zip(src: &Path) -> Result<(String, Option<Vec<u8>>), String> {
    let file = fs::File::open(src).map_err(|e| format!("Cannot open backup: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Invalid backup file: {e}"))?;
    let config_json = {
        let mut f = archive
            .by_name("config.json")
            .map_err(|_| "Backup does not contain config.json".to_string())?;
        let mut s = String::new();
        f.read_to_string(&mut s)
            .map_err(|e| format!("Cannot read config.json: {e}"))?;
        s
    };
    let db = match archive.by_name("aurawall.db") {
        Ok(mut f) => {
            let mut buf = Vec::new();
            f.read_to_end(&mut buf)
                .map_err(|e| format!("Cannot read aurawall.db: {e}"))?;
            Some(buf)
        }
        Err(_) => None,
    };
    Ok((config_json, db))
}

#[tauri::command]
pub fn export_backup() -> Result<String, String> {
    let cfg = crate::config::load();
    let config_json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    let presets = json!({
        "playlistOn": cfg.get("playlistOn").cloned().unwrap_or(json!(false)),
        "playlist": cfg.get("playlist").cloned().unwrap_or(json!([])),
        "layoutPreset": cfg.get("layoutPreset").cloned().unwrap_or(json!("Mac"))
    });
    let presets_json = serde_json::to_string_pretty(&presets).map_err(|e| e.to_string())?;
    let db = fs::read(crate::config::db_path()).ok();
    let dir = export_dir()?;
    let path = dir.join(format!("backup-{}.aurabackup", crate::config::unix_ts()));
    write_backup_zip(&path, config_json.as_bytes(), db.as_deref(), presets_json.as_bytes())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn import_backup(path: String) -> Result<crate::config::Config, String> {
    let (config_json, db) = read_backup_zip(Path::new(&path))?;
    let value: Value = serde_json::from_str(config_json.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Invalid backup config: {e}"))?;
    let merged = crate::config::merge_defaults(value)?;
    let cfg: crate::config::Config = serde_json::from_value(merged)
        .map_err(|e| format!("Invalid backup config: {e}"))?;
    crate::config::save(cfg.to_value())?;
    if let Some(bytes) = db {
        // Best-effort DB restore: overwrite aurawall.db, fall back to a side file if locked.
        let target = crate::config::db_path();
        let _ = fs::remove_file(format!("{}-wal", target.display()));
        let _ = fs::remove_file(format!("{}-shm", target.display()));
        if fs::write(&target, &bytes).is_err() {
            let _ = fs::write(target.with_extension("db.imported"), &bytes);
        }
    }
    Ok(cfg)
}

// ---------------------------------------------------------------------------
// 11. start_companion / stop_companion
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn start_companion() -> Result<Value, String> {
    crate::companion::start()
}

#[tauri::command]
pub fn stop_companion() -> Result<(), String> {
    crate::companion::stop()
}

// ---------------------------------------------------------------------------
// 12. get_weather_kudus
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_weather_kudus() -> Result<Value, String> {
    Ok(crate::weather::current())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optimize_modes_map_to_expected_ffmpeg_args() {
        assert_eq!(normalize_mode("Ultra Light"), "ultra");
        assert_eq!(normalize_mode("ULTRA"), "ultra");
        assert_eq!(normalize_mode("gacor"), "gacor");
        assert_eq!(normalize_mode("Balanced"), "balanced");
        assert_eq!(normalize_mode("nonsense"), "balanced");

        let src = Path::new("in.mp4");
        let out = Path::new("out.webm");
        let ultra = ffmpeg_args(src, out, "ultra").join(" ");
        assert!(ultra.contains("-vf scale=-2:720 -r 24 -b:v 2M"), "{ultra}");
        let balanced = ffmpeg_args(src, out, "balanced").join(" ");
        assert!(balanced.contains("-vf scale=-2:1080 -r 30 -b:v 5M"), "{balanced}");
        let gacor = ffmpeg_args(src, out, "gacor").join(" ");
        assert!(!gacor.contains("-vf") && !gacor.contains("-r") && !gacor.contains("-b:v"), "{gacor}");
        assert!(gacor.ends_with("out.webm"));
    }

    #[test]
    fn backup_zip_roundtrip_and_invalid_archive() {
        let tmp = std::env::temp_dir().join(format!("aurawall-backup-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let cfg = br#"{"mode":"Balanced","theme":"Dark"}"#;
        let presets = br#"{"playlistOn":false,"playlist":[]}"#;
        let db = b"SQLite format 3\0fake-db-bytes";

        let with_db = tmp.join("with-db.aurabackup");
        write_backup_zip(&with_db, cfg, Some(db), presets).unwrap();
        let (c, d) = read_backup_zip(&with_db).unwrap();
        assert_eq!(c.as_bytes(), cfg);
        assert_eq!(d.as_deref(), Some(&db[..]));

        let no_db = tmp.join("no-db.aurabackup");
        write_backup_zip(&no_db, cfg, None, presets).unwrap();
        let (c2, d2) = read_backup_zip(&no_db).unwrap();
        assert_eq!(c2.as_bytes(), cfg);
        assert!(d2.is_none());

        let bad = tmp.join("bad.aurabackup");
        fs::write(&bad, b"not a zip").unwrap();
        assert!(read_backup_zip(&bad).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }
}

#[tauri::command]
pub fn browse_platform(source: String, query: String) -> Result<Value, String> {
    crate::platforms::browse(&source, &query)
}

#[tauri::command]
pub fn import_image(url: String) -> Result<Value, String> {
    crate::platforms::import_image(&url)
}