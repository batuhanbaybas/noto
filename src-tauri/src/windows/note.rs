//! Creates and focuses note windows. One window per note, enforced by label.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const LABEL_PREFIX: &str = "note-";
const DEFAULT_SIZE: (f64, f64) = (360.0, 440.0);
const MIN_SIZE: (f64, f64) = (220.0, 160.0);
/// First window position (logical px) and the step used to cascade new ones.
const CASCADE_ORIGIN: f64 = 120.0;
const CASCADE_STEP: f64 = 28.0;
const CASCADE_SLOTS: usize = 10;

pub fn is_note_window(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}

/// Opens the window for `note_id`, or focuses it if it already exists.
/// Window labels are unique, so a duplicate can never be created.
pub fn open(app: &AppHandle, note_id: &str) -> tauri::Result<()> {
    let label = format!("{LABEL_PREFIX}{note_id}");

    if let Some(window) = app.get_webview_window(&label) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }

    let open_count = app
        .webview_windows()
        .keys()
        .filter(|l| is_note_window(l))
        .count();
    let offset = CASCADE_ORIGIN + CASCADE_STEP * (open_count % CASCADE_SLOTS) as f64;

    // Each note window loads its own route and needs no state from others.
    let window = WebviewWindowBuilder::new(
        app,
        &label,
        WebviewUrl::App(format!("notes/{note_id}").into()),
    )
    .title("Note")
    .inner_size(DEFAULT_SIZE.0, DEFAULT_SIZE.1)
    .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
    .position(offset, offset)
    // Notes draw their own title area; the frontend provides the drag region.
    .decorations(false)
    // Transparent window so the rounded corners drawn by the frontend show the
    // desktop behind them instead of the webview's white background.
    // macOS needs `macOSPrivateApi` (tauri.conf.json) + the `macos-private-api` feature.
    .transparent(true)
    // Windows: keep the app tray-only. No effect on macOS (Accessory app).
    .skip_taskbar(true)
    .build()?;
    window.set_focus()
}

/// Destroys the note's window if it exists. Unlike `close`, this cannot be
/// vetoed, so a deleted note never leaves a stale window behind.
pub fn close(app: &AppHandle, note_id: &str) {
    if let Some(window) = app.get_webview_window(&format!("{LABEL_PREFIX}{note_id}")) {
        let _ = window.destroy();
    }
}
