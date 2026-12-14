//! Show or hide every note window at once from the tray.

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::windows::note::is_note_window;

fn note_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_values()
        .filter(|w| is_note_window(w.label()))
        .collect()
}

/// Hides all windows if any is visible, otherwise shows them all.
/// Hiding (not closing) keeps editor state and window geometry intact.
pub fn toggle_all(app: &AppHandle) {
    let any_visible = note_windows(app)
        .iter()
        .any(|w| w.is_visible().unwrap_or(false));

    if any_visible {
        for window in note_windows(app) {
            let _ = window.hide();
        }
    } else {
        show_all(app);
    }
}

/// Shows, un-minimizes, and focuses every window.
pub fn show_all(app: &AppHandle) {
    for window in note_windows(app) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Number of note windows (visible or hidden), not counting `excluding`.
pub fn note_window_count(app: &AppHandle, excluding: Option<&str>) -> usize {
    note_windows(app)
        .iter()
        .filter(|w| Some(w.label()) != excluding)
        .count()
}
