//! Installer/uninstaller glue (PRD Section 11): headless `--uninstall-cleanup`
//! run by the MSI deferred custom action, plus helpers for the in-app uninstall.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "AuraWall";
const DESKTOP_KEY: &str = r"HKCU\Control Panel\Desktop";

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(ui_action: u32, ui_param: u32, pv_param: *mut core::ffi::c_void, f_win_ini: u32) -> i32;
}

fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

fn reg_query(key: &str, value: &str) -> Option<String> {
    let out = hidden(Command::new("reg").args(["query", key, "/v", value])).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if let Some(idx) = line.find("REG_SZ") {
            return Some(line[idx + 6..].trim().to_string());
        }
    }
    None
}

fn appdata_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("AuraWall")
}

fn original_wallpaper_file() -> PathBuf {
    appdata_dir().join("original_wallpaper.txt")
}

/// Remember the user's Windows wallpaper the first time AuraWall runs, so the
/// uninstaller can put it back. Never overwrites an existing record.
pub fn remember_original_wallpaper() {
    let path = original_wallpaper_file();
    if path.exists() {
        return;
    }
    if let Some(w) = reg_query(DESKTOP_KEY, "WallPaper") {
        // Never record AuraWall's own static fallback as the "original".
        if w.to_ascii_lowercase().contains("\\aurawall\\") {
            return;
        }
        let _ = fs::create_dir_all(appdata_dir());
        let _ = fs::write(&path, w);
    }
}

fn restore_wallpaper() {
    let mut target = fs::read_to_string(original_wallpaper_file()).unwrap_or_default().trim().to_string();
    if target.is_empty() {
        target = reg_query(DESKTOP_KEY, "WallPaper").unwrap_or_default();
    }
    if target.to_ascii_lowercase().contains("\\aurawall\\") {
        target.clear();
    }
    #[cfg(windows)]
    unsafe {
        let mut wide: Vec<u16> = target.encode_utf16().collect();
        wide.push(0);
        // SPI_SETDESKWALLPAPER, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE
        SystemParametersInfoW(0x0014, 0, wide.as_mut_ptr() as *mut core::ffi::c_void, 0x0003);
    }
    let _ = fs::remove_file(original_wallpaper_file());
}

fn kill_other_instances() {
    let pid = std::process::id();
    let filter = format!("PID ne {pid}");
    let _ = hidden(Command::new("taskkill").args(["/F", "/IM", "aurawall.exe", "/FI", &filter])).output();
}

fn remove_autostart() {
    let _ = hidden(Command::new("reg").args(["delete", RUN_KEY, "/v", RUN_VALUE, "/f"])).output();
}

fn delete_appdata() {
    let dir = appdata_dir();
    for _ in 0..10 {
        if !dir.exists() {
            return;
        }
        if fs::remove_dir_all(&dir).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Register Run-on-Windows-startup (PRD Section 11, default ON). Installed builds
/// only — never register a dev/target binary path.
pub fn ensure_autostart() {
    let Ok(exe) = std::env::current_exe() else { return };
    let exe_s = exe.to_string_lossy();
    if exe_s.contains("\\target\\") {
        return;
    }
    if reg_query(RUN_KEY, RUN_VALUE).is_some() {
        return;
    }
    let _ = hidden(Command::new("reg").args([
        "add",
        RUN_KEY,
        "/v",
        RUN_VALUE,
        "/t",
        "REG_SZ",
        "/d",
        &format!("\"{exe_s}\" --minimized"),
        "/f",
    ]))
    .output();
}

/// Returns true when this process was launched as the uninstall cleanup helper
/// and should exit right after (before any Tauri/GUI startup).
pub fn handle_cli() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|a| a == "--uninstall-cleanup") {
        return false;
    }
    let delete_data = args.iter().any(|a| a == "--delete-data");

    kill_other_instances();
    std::thread::sleep(std::time::Duration::from_millis(400));
    restore_wallpaper();
    remove_autostart();
    if delete_data {
        delete_appdata();
    }
    true
}

/// MSI product code ({GUID}) from the registry Uninstall keys, if installed via MSI.
pub fn product_code() -> Option<String> {
    let script = "Get-ItemProperty 'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'AuraWall*' } | Select-Object -First 1 -ExpandProperty PSChildName";
    let out = hidden(Command::new("powershell").args(["-NoProfile", "-Command", script])).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

/// Launch the MSI uninstaller elevated (UAC). `delete_data` passes DELETE_APPDATA=1
/// to the custom action so %APPDATA%\AuraWall is removed too.
pub fn launch_uninstaller(delete_data: bool) -> Result<(), String> {
    let code = product_code().ok_or("AuraWall belum terpasang lewat installer (MSI)")?;
    let mut args = format!("/x {code}");
    if delete_data {
        args.push_str(" DELETE_APPDATA=1");
    }
    let ps = format!("Start-Process msiexec.exe -ArgumentList '{args}' -Verb RunAs");
    hidden(Command::new("powershell").args(["-NoProfile", "-Command", &ps]))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
