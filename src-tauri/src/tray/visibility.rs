//! Show or hide every note window at once from the tray or the floating button.

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::windows::note::is_note_window;

fn note_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_values()
        .filter(|w| is_note_window(w.label()))
        .collect()
}

/// Hides all notes if any is visible, otherwise shows them all. The choice is
/// remembered, so hidden notes stay hidden after a restart.
pub fn toggle_all(app: &AppHandle) {
    crate::notes::toggle_all_visible(app);
}

/// Shows, un-minimizes, and focuses every note.
pub fn show_all(app: &AppHandle) {
    crate::notes::set_all_visible(app, true);
}

/// Number of note windows (visible or hidden), not counting `excluding`.
pub fn note_window_count(app: &AppHandle, excluding: Option<&str>) -> usize {
    note_windows(app)
        .iter()
        .filter(|w| Some(w.label()) != excluding)
        .count()
}
