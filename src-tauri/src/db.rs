use rusqlite::Connection;
use std::path::Path;

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS wallpapers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  type TEXT NOT NULL,
  original_path TEXT NOT NULL DEFAULT '',
  optimized_path TEXT NOT NULL DEFAULT '',
  thumbnail_path TEXT NOT NULL DEFAULT '',
  resolution TEXT NOT NULL DEFAULT '',
  fps INTEGER NOT NULL DEFAULT 0,
  size_mb REAL NOT NULL DEFAULT 0,
  gpu_usage REAL NOT NULL DEFAULT 0,
  favorite INTEGER NOT NULL DEFAULT 0,
  volume INTEGER NOT NULL DEFAULT 0,
  speed REAL NOT NULL DEFAULT 1.0,
  filter TEXT NOT NULL DEFAULT 'None',
  parallax INTEGER NOT NULL DEFAULT 50,
  created_at INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS widgets (
  id TEXT PRIMARY KEY,
  type TEXT NOT NULL,
  x REAL NOT NULL DEFAULT 0,
  y REAL NOT NULL DEFAULT 0,
  width REAL NOT NULL DEFAULT 0,
  height REAL NOT NULL DEFAULT 0,
  wallpaper_id TEXT NOT NULL DEFAULT 'all'
);
";

/// Opens/creates %APPDATA%\AuraWall\aurawall.db and ensures the schema exists.
pub fn init(dir: &Path) -> Result<(), String> {
    let conn = Connection::open(dir.join("aurawall.db")).map_err(|e| e.to_string())?;
    conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
    Ok(())
}
