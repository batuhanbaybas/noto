//! Thin command so one utility window can open another (All Notes, Recently
//! Deleted, Settings) without going back to the tray menu.

use serde::Deserialize;
use tauri::AppHandle;

use super::{notes_list, settings, trash};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppWindow {
    Notes,
    Trash,
    Settings,
}

/// Opens the window, or focuses it if it is already open.
#[tauri::command]
pub fn open_app_window(app: AppHandle, window: AppWindow) -> Result<(), String> {
    match window {
        AppWindow::Notes => notes_list::open(&app),
        AppWindow::Trash => trash::open(&app),
        AppWindow::Settings => settings::open(&app),
    }
    .map_err(|err| err.to_string())
}
