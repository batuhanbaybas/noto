//! Enables launch-at-login once on the first run of an installed build.

use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

const MARKER_FILE: &str = ".autostart-initialized";

/// Turns launch-at-login on the first time only, so a user who later disables
/// it from the tray menu is never overridden. Skipped in debug builds to avoid
/// registering a development binary as a login item.
pub fn ensure_enabled_on_first_run(app: &AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    let marker = dir.join(MARKER_FILE);
    if marker.exists() {
        return;
    }
    match app.autolaunch().enable() {
        // Write the marker only on success so a failure is retried next launch.
        Ok(()) => {
            let _ = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&marker, b""));
        }
        Err(err) => eprintln!("failed to enable launch at login: {err}"),
    }
}
