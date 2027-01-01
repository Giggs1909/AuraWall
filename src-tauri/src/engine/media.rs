//! Hosted media wallpapers (Lively / Wallpaper Engine style): a transparent Tauri
//! webview window (label `wallpaper-view`) plays imported Video/GIF/Image/Web files
//! and is reparented behind the desktop icons into the WorkerW/Progman host.
//! Media files are served to the page by the `aura://` custom protocol (Range-aware).

use serde_json::{json, Value};
use std::borrow::Cow;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL: &str = "wallpaper-view";
const MAIN_TIMEOUT: Duration = Duration::from_secs(12);
const ATTACH_INTERVAL: Duration = Duration::from_millis(1000);
const MAX_HTML_BYTES: u64 = 4 * 1024 * 1024;

// ---------------------------------------------------------------------------
// Win32 FFI (raw externs, no `windows` crate)
// ---------------------------------------------------------------------------

type HWND = isize;

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[allow(non_snake_case)]
extern "system" {
    fn SetParent(hwnd_child: HWND, hwnd_new_parent: HWND) -> HWND;
    fn GetParent(hwnd: HWND) -> HWND;
    fn IsWindow(hwnd: HWND) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn SetWindowPos(
        hwnd: HWND,
        insert_after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
}

const SW_HIDE: i32 = 0;
const SW_SHOWNA: i32 = 8;
const HWND_TOP: HWND = 0;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

static APP: OnceLock<AppHandle> = OnceLock::new();

struct State {
    active: bool,
    paused: bool,
    hwnd: isize,
    page_ready: bool,
    pending_js: Option<String>,
}

static STATE: Mutex<State> = Mutex::new(State {
    active: false,
    paused: false,
    hwnd: 0,
    page_ready: false,
    pending_js: None,
});

static ATTACH_THREAD: std::sync::Once = std::sync::Once::new();

/// Store the app handle once during `setup`; all later media calls need it.
pub fn init(app: AppHandle) {
    let _ = APP.set(app);
}

fn lock() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn eval(script: &str) {
    if let Some(app) = APP.get() {
        if let Some(win) = app.get_webview_window(LABEL) {
            let _ = win.eval(script);
        }
    }
}

pub fn is_active() -> bool {
    let st = lock();
    st.active && st.hwnd != 0
}

/// Hide the hosted media window (called before a builtin shader takes over).
pub fn hide() {
    let (was_active, hwnd) = {
        let mut st = lock();
        let was_active = st.active;
        st.active = false;
        st.paused = false;
        (was_active, st.hwnd)
    };
    if was_active {
        eval("window.awPause&&window.awPause();");
    }
    if hwnd != 0 {
        unsafe {
            if IsWindow(hwnd) != 0 {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

pub fn set_paused(paused: bool) -> Result<Value, String> {
    lock().paused = paused;
    eval(if paused {
        "window.awPause&&window.awPause();"
    } else {
        "window.awResume&&window.awResume();"
    });
    Ok(json!({ "paused": paused }))
}

// ---------------------------------------------------------------------------
// Apply
// ---------------------------------------------------------------------------

/// Play an imported wallpaper by id. Missing folders are an `Err` (like unknown shader
/// ids); files that cannot be played fall back to `{"status":"static"}`.
pub fn play(id: &str) -> Result<Value, String> {
    let Some(app) = APP.get().cloned() else {
        return Ok(json!({"status": "static", "id": id, "reason": "media engine not ready"}));
    };
    let Some((cfg, kind)) = prepare(id)? else {
        return Ok(json!({"status": "static", "id": id, "reason": "unsupported wallpaper format"}));
    };
    let js = format!(
        "window.awPlay&&window.awPlay({});",
        serde_json::to_string(&cfg).map_err(|e| e.to_string())?
    );
    let res = on_main(&app, move || show_and_play(&js)).unwrap_or_else(Err);
    match res {
        Ok(()) => Ok(json!({"status": "live", "type": kind, "id": id})),
        Err(e) => {
            eprintln!("aurawall: media playback failed for '{id}': {e}");
            Ok(json!({"status": "static", "type": kind, "id": id, "reason": e}))
        }
    }
}

fn on_main<R: Send + 'static>(
    app: &AppHandle,
    f: impl FnOnce() -> R + Send + 'static,
) -> Result<R, String> {
    let (tx, rx) = mpsc::sync_channel(1);
    app.run_on_main_thread(move || {
        let _ = tx.send(f());
    })
    .map_err(|e| format!("main thread dispatch: {e}"))?;
    rx.recv_timeout(MAIN_TIMEOUT)
        .map_err(|_| "main thread did not respond".to_string())
}

/// Must run on the main thread.
fn show_and_play(js: &str) -> Result<(), String> {
    let app = APP.get().ok_or("app handle not initialized")?;
    let existing = app
        .get_webview_window(LABEL)
        .filter(|w| w.hwnd().map(|h| !h.0.is_null()).unwrap_or(false));
    match existing {
        Some(win) => {
            let hwnd = win.hwnd().map_err(|e| format!("window handle: {e}"))?.0 as isize;
            let ready = {
                let mut st = lock();
                st.hwnd = hwnd;
                st.active = true;
                if st.page_ready {
                    true
                } else {
                    st.pending_js = Some(js.to_string());
                    false
                }
            };
            if ready {
                win.eval(js).map_err(|e| format!("eval failed: {e}"))?;
            }
        }
        None => {
            // The page-load handler consumes pending_js once the document is ready.
            lock().pending_js = Some(js.to_string());
            let win = match create_window(app) {
                Ok(w) => w,
                Err(e) => {
                    lock().pending_js = None;
                    return Err(e);
                }
            };
            let hwnd = win.hwnd().map_err(|e| format!("window handle: {e}"))?.0 as isize;
            let mut st = lock();
            st.hwnd = hwnd;
            st.active = true;
        }
    }
    let hwnd = lock().hwnd;
    if hwnd != 0 {
        unsafe { attach(hwnd) };
    }
    ensure_attach_thread();
    Ok(())
}

fn create_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    let (sw, sh) = crate::engine::renderer::screen_size();
    let (sw, sh) = (sw.max(1) as f64, sh.max(1) as f64);
    {
        let mut st = lock();
        st.page_ready = false;
        st.hwnd = 0;
    }
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("wallpaper.html".into()))
        .title("AuraWall Wallpaper")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .position(0.0, 0.0)
        .inner_size(sw, sh)
        .on_page_load(|window, payload| {
            if matches!(
                payload.event(),
                tauri::webview::PageLoadEvent::Finished
            ) {
                let js = {
                    let mut st = lock();
                    st.page_ready = true;
                    st.pending_js.take()
                };
                if let Some(js) = js {
                    let _ = window.eval(js);
                }
            }
        })
        .build()
        .map_err(|e| format!("create {LABEL} window: {e}"))
}

// ---------------------------------------------------------------------------
// Desktop attach (WorkerW/Progman host)
// ---------------------------------------------------------------------------

fn ensure_attach_thread() {
    ATTACH_THREAD.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("aura-media-attach".into())
            .spawn(|| loop {
                std::thread::sleep(ATTACH_INTERVAL);
                attach_tick();
            });
    });
}

fn attach_tick() {
    let hwnd = {
        let st = lock();
        if !st.active || st.hwnd == 0 {
            0
        } else {
            st.hwnd
        }
    };
    if hwnd == 0 {
        return;
    }
    unsafe {
        if IsWindow(hwnd) == 0 {
            let mut st = lock();
            if st.hwnd == hwnd {
                st.hwnd = 0;
                st.active = false;
                st.page_ready = false;
            }
            return;
        }
        let Some((host, _)) = crate::engine::renderer::discover_host() else {
            return;
        };
        let (sw, sh) = crate::engine::renderer::screen_size();
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let size_ok = GetWindowRect(hwnd, &mut rc) != 0
            && rc.right - rc.left == sw
            && rc.bottom - rc.top == sh;
        if GetParent(hwnd) != host || !size_ok {
            attach(hwnd);
        } else if IsWindowVisible(hwnd) == 0 {
            ShowWindow(hwnd, SW_SHOWNA);
        }
    }
}

unsafe fn attach(hwnd: HWND) {
    let Some((host, _)) = crate::engine::renderer::discover_host() else {
        return;
    };
    let (sw, sh) = crate::engine::renderer::screen_size();
    SetParent(hwnd, host);
    SetWindowPos(
        hwnd,
        HWND_TOP,
        0,
        0,
        sw.max(1),
        sh.max(1),
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    ShowWindow(hwnd, SW_SHOWNA);
}

// ---------------------------------------------------------------------------
// Wallpaper -> page config
// ---------------------------------------------------------------------------

fn prepare(id: &str) -> Result<Option<(Value, &'static str)>, String> {
    let dir = crate::wallpapers::wallpaper_dir(id)?;
    if !dir.is_dir() {
        return Err(format!("wallpaper not found: {id}"));
    }
    let Some(main) = crate::wallpapers::main_file(&dir) else {
        return Err(format!("wallpaper main file not found: {id}"));
    };
    let ext = main
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let paused = lock().paused;
    Ok(match ext.as_str() {
        "mp4" | "webm" | "mkv" | "mov" | "avi" | "m4v" | "ts" | "wmv" => Some((
            json!({"kind": "video", "src": asset_url(&main), "paused": paused}),
            "Video",
        )),
        "gif" | "apng" => Some((json!({"kind": "gif", "src": asset_url(&main)}), "GIF")),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "avif" => {
            Some((json!({"kind": "image", "src": asset_url(&main)}), "Image"))
        }
        "html" | "htm" => {
            let small = fs::metadata(&main).map(|m| m.len() <= MAX_HTML_BYTES).unwrap_or(false);
            match fs::read_to_string(&main) {
                Ok(html) if small => Some((json!({"kind": "web", "html": html, "paused": paused}), "Web")),
                _ => None,
            }
        }
        "url" => match parse_url_file(&main) {
            Some(url) => Some((json!({"kind": "web", "src": url, "paused": paused}), "Web")),
            None => None,
        },
        // Imported .wgsl/.glsl/.frag shaders are stored but have no playback path yet.
        _ => None,
    })
}

/// Reads `URL=` from a Windows `.url` Internet Shortcut (http/https only).
fn parse_url_file(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}').trim();
        if let Some((key, val)) = line.split_once('=') {
            if key.trim().eq_ignore_ascii_case("url") {
                let url = val.trim();
                if url.starts_with("http://") || url.starts_with("https://") {
                    return Some(url.to_string());
                }
            }
        }
    }
    None
}

/// Mirrors Tauri's `convertFileSrc` on Windows: `http://<scheme>.localhost/<encodeURIComponent(path)>`.
fn asset_url(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut enc = String::with_capacity(raw.len() + 16);
    for b in raw.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => enc.push(*b as char),
            _ => enc.push_str(&format!("%{b:02X}")),
        }
    }
    format!("http://aura.localhost/{enc}")
}

// ---------------------------------------------------------------------------
// `aura://` custom protocol (serves only files inside Wallpapers\, Range-aware)
// ---------------------------------------------------------------------------

pub fn serve_asset(request: tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Cow<'static, [u8]>> {
    match asset_response(&request) {
        Ok(resp) => resp,
        Err((status, msg)) => tauri::http::Response::builder()
            .status(status)
            .header("Content-Type", "text/plain; charset=utf-8")
            .header("Access-Control-Allow-Origin", "*")
            .body(Cow::Owned(msg.into_bytes()))
            .unwrap_or_else(|_| tauri::http::Response::new(Cow::Owned(Vec::new()))),
    }
}

fn asset_response(
    request: &tauri::http::Request<Vec<u8>>,
) -> Result<tauri::http::Response<Cow<'static, [u8]>>, (u16, String)> {
    if request.method() != "GET" {
        return Err((405, "method not allowed".into()));
    }
    let raw = request.uri().path();
    let decoded = percent_decode(raw.strip_prefix('/').unwrap_or(raw));
    let file = Path::new(&decoded)
        .canonicalize()
        .map_err(|_| (404, "not found".into()))?;
    let root = crate::config::wallpapers_dir()
        .canonicalize()
        .map_err(|_| (404, "not found".into()))?;
    if !file.starts_with(&root) || !file.is_file() {
        return Err((403, "forbidden".into()));
    }
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mime = mime_for(&ext);
    let mut f = fs::File::open(&file).map_err(|e| (500, e.to_string()))?;
    let len = f.metadata().map_err(|e| (500, e.to_string()))?.len();

    let range = match request.headers().get("range").and_then(|v| v.to_str().ok()) {
        Some(h) => match parse_range(h, len) {
            Some(r) => Some(r),
            None => {
                return tauri::http::Response::builder()
                    .status(416)
                    .header("Content-Range", format!("bytes */{len}"))
                    .header("Access-Control-Allow-Origin", "*")
                    .body(Cow::Owned(Vec::new()))
                    .map_err(|e| (500, e.to_string()));
            }
        },
        None => None,
    };

    let (status, body) = match range {
        Some((start, end)) => {
            let n = end - start + 1;
            let mut buf = vec![0u8; n as usize];
            f.seek(SeekFrom::Start(start)).map_err(|e| (500, e.to_string()))?;
            f.read_exact(&mut buf).map_err(|e| (500, e.to_string()))?;
            (206u16, buf)
        }
        None => {
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|e| (500, e.to_string()))?;
            (200u16, buf)
        }
    };

    let mut builder = tauri::http::Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("Accept-Ranges", "bytes")
        .header("Access-Control-Allow-Origin", "*")
        .header("Content-Length", body.len().to_string());
    if let Some((start, end)) = range {
        builder = builder.header("Content-Range", format!("bytes {start}-{end}/{len}"));
    }
    builder
        .body(Cow::Owned(body))
        .map_err(|e| (500, e.to_string()))
}

/// Parses a single-range `Range: bytes=start-end` header (open and suffix ranges included).
fn parse_range(header: &str, len: u64) -> Option<(u64, u64)> {
    if len == 0 {
        return None;
    }
    let spec = header.trim().strip_prefix("bytes=")?;
    let spec = spec.split(',').next()?.trim();
    let (a, b) = spec.split_once('-')?;
    let (start, end) = if a.trim().is_empty() {
        let n: u64 = b.trim().parse().ok()?;
        if n == 0 {
            return None;
        }
        (len.saturating_sub(n), len - 1)
    } else {
        let start: u64 = a.trim().parse().ok()?;
        if start >= len {
            return None;
        }
        let end = if b.trim().is_empty() {
            len - 1
        } else {
            b.trim().parse::<u64>().ok()?.min(len - 1)
        };
        if end < start {
            return None;
        }
        (start, end)
    };
    Some((start, end))
}

fn percent_decode(input: &str) -> String {
    let hex = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn mime_for(ext: &str) -> &'static str {
    match ext {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "ts" => "video/mp2t",
        "wmv" => "video/x-ms-wmv",
        "gif" => "image/gif",
        "apng" => "image/apng",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "html" | "htm" => "text/html; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_url_matches_tauri_convert_file_src_encoding() {
        let url = asset_url(Path::new(r"C:\Users\me\my-file (1).mp4"));
        assert_eq!(
            url,
            "http://aura.localhost/C%3A%5CUsers%5Cme%5Cmy-file%20(1).mp4"
        );
        assert_eq!(
            percent_decode("C%3A%5CUsers%5Cme%5Cmy-file%20(1).mp4"),
            r"C:\Users\me\my-file (1).mp4"
        );
    }

    #[test]
    fn parse_range_handles_open_closed_and_suffix_ranges() {
        assert_eq!(parse_range("bytes=0-", 1000), Some((0, 999)));
        assert_eq!(parse_range("bytes=0-99", 1000), Some((0, 99)));
        assert_eq!(parse_range("bytes=500-9999", 1000), Some((500, 999)));
        assert_eq!(parse_range("bytes=-200", 1000), Some((800, 999)));
        assert_eq!(parse_range("bytes=1000-", 1000), None);
        assert_eq!(parse_range("bytes=0-0", 1000), Some((0, 0)));
        assert_eq!(parse_range("items=0-1", 1000), None);
        assert_eq!(parse_range("bytes=0-", 0), None);
    }

    #[test]
    fn url_shortcut_parsing_accepts_http_only() {
        let tmp = std::env::temp_dir().join(format!("aurawall-url-test-{}.url", std::process::id()));
        std::fs::write(&tmp, "[InternetShortcut]\r\nURL=https://example.com/live\r\n").unwrap();
        assert_eq!(
            parse_url_file(&tmp).as_deref(),
            Some("https://example.com/live")
        );
        std::fs::write(&tmp, "[InternetShortcut]\nURL=file:///C:/Windows/clock.hta\n").unwrap();
        assert_eq!(parse_url_file(&tmp), None);
        let _ = std::fs::remove_file(&tmp);
    }
}
