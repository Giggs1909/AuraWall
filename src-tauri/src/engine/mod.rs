//! Step 3: GPU live-wallpaper engine (renderer + shader registry + prompt matcher)
//! plus hosted media playback for imported Video/GIF/Image/Web wallpapers.

pub mod media;
pub mod renderer;
pub mod shader;

use serde_json::Value;

/// Start (or switch to) a live wallpaper by id: a built-in shader id renders through
/// wgpu; any other id is played as an imported media wallpaper via the hosted webview.
pub fn apply(id: &str) -> Result<Value, String> {
    if crate::wallpapers::is_builtin(id) || shader::find(id).is_some() {
        media::hide();
        // Clear any paused state left over from an earlier stop/pause before (re)attaching.
        let _ = renderer::resume();
        return renderer::apply(id);
    }
    let _ = renderer::stop();
    media::play(id)
}

/// Freeze rendering (keeps the last frame on the desktop; low power).
pub fn pause() -> Result<Value, String> {
    if media::is_active() {
        return media::set_paused(true);
    }
    renderer::pause()
}

/// Resume rendering after `pause_wallpaper()`.
pub fn resume() -> Result<Value, String> {
    if media::is_active() {
        return media::set_paused(false);
    }
    renderer::resume()
}
