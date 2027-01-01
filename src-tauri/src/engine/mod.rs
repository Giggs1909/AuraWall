//! Step 3: GPU live-wallpaper engine (renderer + shader registry + prompt matcher).

pub mod renderer;
pub mod shader;

use serde_json::Value;

/// Start (or switch to) a live wallpaper by id (`kala`, `hujan`, `ripples`, `pasir`, `api`, `kertas`).
pub fn apply(id: &str) -> Result<Value, String> {
    renderer::apply(id)
}

/// Freeze rendering (keeps the last frame on the desktop; low power).
pub fn pause() -> Result<Value, String> {
    renderer::pause()
}

/// Resume rendering after `pause_wallpaper()`.
pub fn resume() -> Result<Value, String> {
    renderer::resume()
}
