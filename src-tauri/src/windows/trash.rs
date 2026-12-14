//! The "Recently Deleted" window. A normal, decorated window (unlike notes),
//! opened from the tray. One instance only: a second request focuses it.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "trash";

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("trash".into()))
        .title("Recently Deleted")
        .inner_size(480.0, 600.0)
        .min_inner_size(360.0, 360.0)
        .center()
        .build()?;
    window.set_focus()
}
