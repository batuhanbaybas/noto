//! Saves note window positions and sizes without slowing the UI.
//!
//! Window events arrive many times per second while dragging. They are sent to
//! one background thread that waits until the window stops changing and then
//! writes the latest geometry once. The thread sleeps while nothing happens.

use std::collections::HashMap;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use super::window_state;
use crate::geometry::WindowGeometry;
use crate::windows::{note, placement};

/// How long a window must stay still before its geometry is written.
const QUIET_PERIOD: Duration = Duration::from_millis(400);

pub struct GeometrySaver(Sender<(String, WindowGeometry)>);

/// Starts the background writer and registers it as managed state.
pub fn start(app: &AppHandle) {
    let (tx, rx) = mpsc::channel::<(String, WindowGeometry)>();
    let app_for_thread = app.clone();

    std::thread::spawn(move || {
        let mut pending: HashMap<String, WindowGeometry> = HashMap::new();
        loop {
            // Nothing pending: block. Something pending: wait for quiet.
            let next = if pending.is_empty() {
                rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                rx.recv_timeout(QUIET_PERIOD)
            };
            match next {
                Ok((id, geometry)) => {
                    pending.insert(id, geometry);
                }
                Err(RecvTimeoutError::Timeout) => write_all(&app_for_thread, &mut pending),
                Err(RecvTimeoutError::Disconnected) => {
                    write_all(&app_for_thread, &mut pending);
                    break;
                }
            }
        }
    });
    app.manage(GeometrySaver(tx));
}

fn write_all(app: &AppHandle, pending: &mut HashMap<String, WindowGeometry>) {
    for (id, geometry) in pending.drain() {
        // A note deleted while its window was moving no longer exists; that
        // failure is expected and harmless.
        let _ = window_state::save_geometry(app, &id, &geometry);
    }
}

/// Queues a geometry to be saved once the window stops changing.
pub fn record(app: &AppHandle, note_id: &str, geometry: WindowGeometry) {
    if let Some(saver) = app.try_state::<GeometrySaver>() {
        let _ = saver.0.send((note_id.to_owned(), geometry));
    }
}

/// Saves every open note window right now. Used before the app quits so the
/// last move is not lost to the quiet period.
pub fn save_open_windows_now(app: &AppHandle) {
    for id in note::open_note_ids(app) {
        let Some(window) = app.get_webview_window(&format!("note-{id}")) else {
            continue;
        };
        if let Some(geometry) = placement::capture(&window) {
            let _ = window_state::save_geometry(app, &id, &geometry);
        }
    }
}
