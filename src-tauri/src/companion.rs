//! LAN companion remote (PRD Section 7): a tiny std-only HTTP server on port 47831
//! that applies the six signature wallpapers and pauses/resumes the engine.
//! Every /api call requires the 6-digit token from config.companionToken.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const PORT: u16 = 47831;
const MAX_FAILS: u32 = 3;
const BLOCK_SECS: u64 = 60;
const MAX_REQUEST_BYTES: usize = 16 * 1024;

struct Running {
    info: Value,
    handle: Option<std::thread::JoinHandle<()>>,
}

struct Attempt {
    fails: u32,
    blocked_until: Option<Instant>,
}

struct Shared {
    token: String,
    attempts: Mutex<HashMap<IpAddr, Attempt>>,
}

static RUNNING: OnceLock<Mutex<Option<Running>>> = OnceLock::new();
static STOP: AtomicBool = AtomicBool::new(false);

fn running_mutex() -> &'static Mutex<Option<Running>> {
    RUNNING.get_or_init(|| Mutex::new(None))
}

/// Reads companionToken from config; generates and persists a new 6-digit token if missing/invalid.
fn ensure_token() -> String {
    let mut cfg = crate::config::load();
    let existing = cfg
        .get("companionToken")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    if existing.len() == 6 && existing.chars().all(|c| c.is_ascii_digit()) {
        return existing;
    }
    let token = crate::config::random_six_digits();
    if let Some(obj) = cfg.as_object_mut() {
        obj.insert("companionToken".into(), json!(token));
        let _ = crate::config::save(cfg);
    }
    token
}

fn lan_ip() -> Option<IpAddr> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    // UDP connect only selects a route; no packet is sent.
    sock.connect("8.8.8.8:80").ok()?;
    sock.local_addr().ok().map(|a| a.ip())
}

/// Starts the companion server (idempotent). Returns {url, token, lan}.
pub fn start() -> Result<Value, String> {
    let mut guard = running_mutex()
        .lock()
        .map_err(|_| "companion state poisoned".to_string())?;
    if let Some(r) = guard.as_ref() {
        return Ok(r.info.clone());
    }

    let (listener, host, lan) = match TcpListener::bind(("0.0.0.0", PORT)) {
        Ok(l) => match lan_ip() {
            Some(ip) => (l, ip.to_string(), true),
            None => (l, "127.0.0.1".to_string(), false),
        },
        Err(_) => match TcpListener::bind(("127.0.0.1", PORT)) {
            Ok(l) => (l, "127.0.0.1".to_string(), false),
            Err(e) => return Err(format!("Companion server not available: {e}")),
        },
    };
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;

    let token = ensure_token();
    let info = json!({
        "url": format!("http://{host}:{PORT}"),
        "token": token,
        "lan": lan
    });
    let shared = Arc::new(Shared {
        token,
        attempts: Mutex::new(HashMap::new()),
    });
    STOP.store(false, Ordering::SeqCst);
    let handle = std::thread::Builder::new()
        .name("aura-companion".into())
        .spawn(move || serve(listener, shared))
        .map_err(|e| format!("Cannot start companion thread: {e}"))?;
    *guard = Some(Running {
        info: info.clone(),
        handle: Some(handle),
    });
    Ok(info)
}

/// Stops the companion server and waits for the accept loop to exit (idempotent).
pub fn stop() -> Result<(), String> {
    STOP.store(true, Ordering::SeqCst);
    let handle = {
        let mut guard = running_mutex()
            .lock()
            .map_err(|_| "companion state poisoned".to_string())?;
        guard.take().and_then(|mut r| r.handle.take())
    };
    if let Some(h) = handle {
        let _ = h.join();
    }
    Ok(())
}

fn serve(listener: TcpListener, shared: Arc<Shared>) {
    while !STOP.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, addr)) => {
                let sh = shared.clone();
                std::thread::spawn(move || {
                    let _ = handle_conn(stream, addr, &sh);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

fn active_block(shared: &Shared, ip: IpAddr) -> Option<Duration> {
    let mut map = shared.attempts.lock().ok()?;
    let a = map.get_mut(&ip)?;
    match a.blocked_until {
        Some(until) => {
            let now = Instant::now();
            if until > now {
                Some(until - now)
            } else {
                a.blocked_until = None;
                a.fails = 0;
                None
            }
        }
        None => None,
    }
}

fn check_token(shared: &Shared, ip: IpAddr, token: &str) -> bool {
    let ok = !token.is_empty() && token.as_bytes() == shared.token.as_bytes();
    if let Ok(mut map) = shared.attempts.lock() {
        if ok {
            map.remove(&ip);
        } else if let Some(a) = map.get_mut(&ip) {
            a.fails = a.fails.saturating_add(1);
            if a.fails >= MAX_FAILS {
                a.fails = 0;
                a.blocked_until = Some(Instant::now() + Duration::from_secs(BLOCK_SECS));
            }
        } else {
            map.insert(
                ip,
                Attempt {
                    fails: 1,
                    blocked_until: None,
                },
            );
        }
        if map.len() > 256 {
            let now = Instant::now();
            map.retain(|_, a| a.blocked_until.map_or(a.fails > 0, |t| t > now));
        }
    }
    ok
}

fn handle_conn(mut stream: TcpStream, addr: std::net::SocketAddr, shared: &Shared) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut buf: Vec<u8> = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        if buf.len() >= MAX_REQUEST_BYTES {
            break;
        }
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let req = String::from_utf8_lossy(&buf);
    let first = req.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    if method.is_empty() || !target.starts_with('/') {
        return respond_json(&mut stream, 400, &json!({"ok": false, "error": "Bad Request"}));
    }
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (target, ""),
    };

    let ip = addr.ip();
    if active_block(shared, ip).is_some() {
        return respond_json(
            &mut stream,
            429,
            &json!({"ok": false, "error": "Too many attempts, blocked for 60s"}),
        );
    }

    if method == "GET" && path == "/" {
        return respond(&mut stream, 200, "OK", "text/html; charset=utf-8", PAGE);
    }

    let api_route = match path {
        "/api/apply" | "/api/pause" | "/api/resume" | "/api/token" => method == "POST",
        _ => false,
    };
    if !api_route {
        return respond_json(&mut stream, 404, &json!({"ok": false, "error": "Not found"}));
    }

    let token = query_param(query, "token").unwrap_or_default();
    if !check_token(shared, ip, &token) {
        if active_block(shared, ip).is_some() {
            return respond_json(
                &mut stream,
                429,
                &json!({"ok": false, "error": "Invalid token, blocked for 60s"}),
            );
        }
        return respond_json(&mut stream, 401, &json!({"ok": false, "error": "Invalid token"}));
    }

    match path {
        "/api/token" => respond_json(&mut stream, 200, &json!({"ok": true})),
        "/api/apply" => {
            let id = query_param(query, "id").unwrap_or_default();
            match crate::engine::apply(&id) {
                Ok(v) => respond_json(&mut stream, 200, &json!({"ok": true, "result": v})),
                Err(e) => respond_json(&mut stream, 400, &json!({"ok": false, "error": e})),
            }
        }
        "/api/pause" => match crate::engine::pause() {
            Ok(v) => respond_json(&mut stream, 200, &json!({"ok": true, "result": v})),
            Err(e) => respond_json(&mut stream, 500, &json!({"ok": false, "error": e})),
        },
        "/api/resume" => match crate::engine::resume() {
            Ok(v) => respond_json(&mut stream, 200, &json!({"ok": true, "result": v})),
            Err(e) => respond_json(&mut stream, 500, &json!({"ok": false, "error": e})),
        },
        _ => respond_json(&mut stream, 404, &json!({"ok": false, "error": "Not found"})),
    }
}

fn respond(stream: &mut TcpStream, status: u16, reason: &str, content_type: &str, body: &str) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Write);
    Ok(())
}

fn respond_json(stream: &mut TcpStream, status: u16, body: &Value) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        429 => "Too Many Requests",
        _ => "Internal Server Error",
    };
    respond(stream, status, reason, "application/json", &body.to_string())
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < b.len() => {
                let hi = (b[i + 1] as char).to_digit(16);
                let lo = (b[i + 2] as char).to_digit(16);
                match (hi, lo) {
                    (Some(h), Some(l)) => {
                        out.push(((h << 4) | l) as u8);
                        i += 3;
                    }
                    _ => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(k) == key {
            return Some(percent_decode(v));
        }
    }
    None
}

const PAGE: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>AuraWall Companion</title>
<style>
 body{font-family:system-ui,Segoe UI,sans-serif;background:#0f1117;color:#eceef4;margin:0;padding:24px;display:flex;justify-content:center}
 main{width:100%;max-width:460px}
 h1{font-size:20px;margin:0 0 4px}
 p{color:#9aa1b4;font-size:13px;margin:0 0 16px;line-height:1.45}
 .row{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:12px}
 button{background:#1c2030;color:#eceef4;border:1px solid #2d3348;border-radius:12px;padding:12px;font-size:14px;cursor:pointer}
 button:active{background:#2a3048}
 input{width:100%;box-sizing:border-box;background:#1c2030;color:#eceef4;border:1px solid #2d3348;border-radius:12px;padding:10px;font-size:15px;letter-spacing:2px;margin-bottom:12px}
 #status{font-size:13px;color:#9aa1b4;min-height:20px;margin-top:10px;word-break:break-word}
 .accent{background:#ff6b2c;border-color:#ff6b2c;color:#fff}
</style>
</head>
<body>
<main>
<h1>AuraWall Companion</h1>
<p>Enter the 6-digit token from AuraWall settings. This page only works on your local network.</p>
<input id="token" inputmode="numeric" maxlength="6" placeholder="6-digit token" autocomplete="off">
<div class="row">
<button onclick="apply('kala')">Kala</button>
<button onclick="apply('hujan')">Hujan Kota</button>
<button onclick="apply('ripples')">Ripples</button>
<button onclick="apply('pasir')">Pasir</button>
<button onclick="apply('api')">Api</button>
<button onclick="apply('kertas')">Kertas</button>
</div>
<div class="row">
<button class="accent" onclick="act('/api/pause')">Pause</button>
<button class="accent" onclick="act('/api/resume')">Resume</button>
</div>
<div id="status"></div>
</main>
<script>
const statusEl=document.getElementById('status');
function token(){return encodeURIComponent(document.getElementById('token').value.trim());}
async function call(url){
  try{
    const r=await fetch(url,{method:'POST'});
    const data=await r.json().catch(()=>({}));
    statusEl.textContent=r.ok?'OK':'Error: '+(data.error||r.status);
  }catch(e){statusEl.textContent='Connection failed';}
}
function apply(id){call('/api/apply?id='+encodeURIComponent(id)+'&token='+token());}
function act(path){call(path+'?token='+token());}
</script>
</body>
</html>
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_params_decode_token_and_id() {
        assert_eq!(query_param("token=123456&id=kala", "token").as_deref(), Some("123456"));
        assert_eq!(query_param("token=123456&id=kala", "id").as_deref(), Some("kala"));
        assert_eq!(query_param("id=hujan%2Dkota", "id").as_deref(), Some("hujan-kota"));
        assert_eq!(query_param("token=12%2", "token").as_deref(), Some("12%2"));
        assert_eq!(query_param("", "token"), None);
        assert_eq!(query_param("other=1", "token"), None);
    }
}
