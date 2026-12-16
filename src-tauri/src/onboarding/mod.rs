//! First-run tutorial: decides when to show it and opens its window.

pub mod commands;
mod error;
mod marker;
#[cfg(test)]
mod tests;

use tauri::{AppHandle, Manager};

/// Shows the tutorial on the first launch of a fresh install. Someone who
/// already has notes (for example after an update) knows the app.
pub fn show_on_first_run(app: &AppHandle) {
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    if marker::is_seen(&dir) {
        return;
    }
    match crate::notes::has_any(app) {
        Ok(false) => {
            if let Err(err) = crate::windows::tutorial::open(app) {
                // No marker is written, so the next launch tries again.
                eprintln!("failed to open the tutorial: {err}");
                return;
            }
        }
        Ok(true) => {}
        Err(err) => {
            eprintln!("failed to check for notes: {err}");
            return;
        }
    }
    if let Err(err) = marker::mark_seen(&dir) {
        eprintln!("failed to remember the tutorial: {err}");
    }
}
