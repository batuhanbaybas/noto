//! Creates and focuses note windows. One window per note, enforced by label.

use super::placement;
use crate::geometry::WindowGeometry;
use tauri::{
    AppHandle, Emitter, LogicalPosition, Manager, WebviewUrl, WebviewWindowBuilder, Window,
    WindowEvent,
};

/// Emitted when a note window is created or destroyed. The payload is the
/// label of the window being destroyed, or an empty string.
pub const NOTES_CHANGED: &str = "windows:notes-changed";
/// Sent to one note window so it can play its "here I am" animation.
pub const NOTE_REVEAL: &str = "note:reveal";

const LABEL_PREFIX: &str = "note-";
const DEFAULT_SIZE: (f64, f64) = (440.0, 440.0);
const MIN_SIZE: (f64, f64) = (220.0, 160.0);
/// Step (logical px) used to cascade windows away from the screen center, so a
/// new note never hides the previous one completely.
const CASCADE_STEP: f64 = 28.0;
const CASCADE_SLOTS: usize = 10;

pub fn is_note_window(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}

/// How a note window should come up.
pub struct OpenOptions<'a> {
    pub always_on_top: bool,
    /// Saved position and size; `None` cascades from the screen center.
    pub geometry: Option<&'a WindowGeometry>,
    /// False restores a note that the user had hidden: created, but not shown.
    pub visible: bool,
}

/// Opens the window for `note_id`, or focuses it if it already exists.
/// Window labels are unique, so a duplicate can never be created.
pub fn open(app: &AppHandle, note_id: &str, options: &OpenOptions) -> tauri::Result<()> {
    let label = format!("{LABEL_PREFIX}{note_id}");

    if let Some(window) = app.get_webview_window(&label) {
        window.unminimize()?;
        if options.visible {
            window.show()?;
        }
        return window.set_focus();
    }

    let open_count = app
        .webview_windows()
        .keys()
        .filter(|l| is_note_window(l))
        .count();
    let offset = CASCADE_STEP * (open_count % CASCADE_SLOTS) as f64;

    // Each note window loads its own route and needs no state from others.
    let window = WebviewWindowBuilder::new(
        app,
        &label,
        WebviewUrl::App(format!("notes/{note_id}").into()),
    )
    .title("Note")
    .inner_size(DEFAULT_SIZE.0, DEFAULT_SIZE.1)
    .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
    .center()
    // Notes draw their own title area; the frontend provides the drag region.
    .decorations(false)
    .always_on_top(options.always_on_top)
    // Transparent window so the rounded corners drawn by the frontend show the
    // desktop behind them instead of the webview's white background.
    // macOS needs `macOSPrivateApi` (tauri.conf.json) + the `macos-private-api` feature.
    .transparent(true)
    // Shown after it is placed, so it never flashes at the wrong position.
    .visible(false)
    // Windows: keep the app tray-only. No effect on macOS (Accessory app).
    .skip_taskbar(true)
    .build()?;
    match options.geometry {
        // Restore where the user left it, kept inside the monitor.
        Some(geometry) => placement::apply(&window, geometry, MIN_SIZE)?,
        None if offset > 0.0 => {
            // `outer_position` is physical; convert so the step is DPI independent.
            let origin: LogicalPosition<f64> =
                window.outer_position()?.to_logical(window.scale_factor()?);
            window.set_position(LogicalPosition::new(origin.x + offset, origin.y + offset))?;
        }
        None => {}
    }
    window.show()?;
    let _ = app.emit(NOTES_CHANGED, "");
    if options.visible {
        window.set_focus()?;
    }
    Ok(())
}

/// Destroys the note's window if it exists. Unlike `close`, this cannot be
/// vetoed, so a deleted note never leaves a stale window behind.
pub fn close(app: &AppHandle, note_id: &str) {
    if let Some(window) = app.get_webview_window(&format!("{LABEL_PREFIX}{note_id}")) {
        let _ = window.destroy();
    }
}

/// Reacts to window events: tells the tray when a note window is gone, and
/// queues position/size changes to be saved.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let Some(note_id) = window.label().strip_prefix(LABEL_PREFIX) else {
        return;
    };
    match event {
        WindowEvent::Destroyed => {
            let _ = window.emit(NOTES_CHANGED, window.label());
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            let app = window.app_handle();
            let geometry = app
                .get_webview_window(window.label())
                .and_then(|w| placement::capture(&w));
            if let Some(geometry) = geometry {
                crate::notes::record_window_geometry(app, note_id, geometry);
            }
        }
        _ => {}
    }
}

/// Applies the always-on-top setting to an open note window, if there is one.
pub fn set_always_on_top(app: &AppHandle, note_id: &str, value: bool) -> tauri::Result<()> {
    match app.get_webview_window(&format!("{LABEL_PREFIX}{note_id}")) {
        Some(window) => window.set_always_on_top(value),
        None => Ok(()),
    }
}

/// Ids of the notes that currently have a window (visible or hidden).
pub fn open_note_ids(app: &AppHandle) -> Vec<String> {
    app.webview_windows()
        .keys()
        .filter_map(|label| label.strip_prefix(LABEL_PREFIX).map(str::to_owned))
        .collect()
}

/// True if at least one note window exists (ignoring `excluding`) and every one
/// of them is always on top.
pub fn all_always_on_top(app: &AppHandle, excluding: Option<&str>) -> bool {
    let windows: Vec<_> = app
        .webview_windows()
        .into_iter()
        .filter(|(label, _)| is_note_window(label) && Some(label.as_str()) != excluding)
        .collect();
    !windows.is_empty()
        && windows
            .iter()
            .all(|(_, w)| w.is_always_on_top().unwrap_or(false))
}

/// Shows (and focuses) or hides an open note window. Hiding keeps the editor
/// state and geometry intact.
pub fn set_visible(app: &AppHandle, note_id: &str, visible: bool) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(&format!("{LABEL_PREFIX}{note_id}")) else {
        return Ok(());
    };
    if visible {
        window.unminimize()?;
        window.show()?;
        window.set_focus()
    } else {
        window.hide()
    }
}

/// True if the note has a window and it is currently shown.
pub fn is_visible(app: &AppHandle, note_id: &str) -> bool {
    app.get_webview_window(&format!("{LABEL_PREFIX}{note_id}"))
        .is_some_and(|w| w.is_visible().unwrap_or(false))
}

/// Asks a note window to briefly highlight itself so the user can spot it.
pub fn reveal(app: &AppHandle, note_id: &str) {
    let label = format!("{LABEL_PREFIX}{note_id}");
    let _ = app.emit_to(label, NOTE_REVEAL, ());
}
