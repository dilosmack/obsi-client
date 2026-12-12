//! Game-session lifecycle notifications to the frontend.
//!
//! Obsi Client owns no OpenGL context of its own (its UI is WebView2),
//! so "release all GL resources when Roblox launches" translates to
//! releasing the launcher UI's GPU load while a game session runs:
//! the frontend listens for these events and drops its backdrop
//! blur/animations (`body.gpu-paused`), handing the shared-memory
//! iGPU entirely to RobloxPlayerBeta.exe. When the session ends the
//! effects are restored.
//!
//! Transition detection itself lives in `crate::session` (process
//! polling); this module only owns the event names/payloads so the
//! contract with the frontend stays in one place.

/// Tauri event name emitted when a Roblox session starts.
pub const SESSION_STARTED_EVENT: &str = "game-session-started";
/// Tauri event name emitted when a Roblox session ends.
pub const SESSION_ENDED_EVENT: &str = "game-session-ended";

pub fn on_game_started(app: &tauri::AppHandle) {
    use tauri::Emitter;
    let _ = app.emit(SESSION_STARTED_EVENT, ());
}

pub fn on_game_ended(app: &tauri::AppHandle) {
    use tauri::Emitter;
    let _ = app.emit(SESSION_ENDED_EVENT, ());
}
