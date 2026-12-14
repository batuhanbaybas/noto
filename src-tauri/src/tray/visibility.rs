//! Show or hide every note window at once from the tray.

use tauri::{AppHandle, Manager};

/// Hides all windows if any is visible, otherwise shows them all.
/// Hiding (not closing) keeps editor state and window geometry intact.
pub fn toggle_all(app: &AppHandle) {
    let any_visible = app
        .webview_windows()
        .values()
        .any(|w| w.is_visible().unwrap_or(false));

    if any_visible {
        for window in app.webview_windows().values() {
            let _ = window.hide();
        }
    } else {
        show_all(app);
    }
}

/// Shows, un-minimizes, and focuses every window.
pub fn show_all(app: &AppHandle) {
    for window in app.webview_windows().values() {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
