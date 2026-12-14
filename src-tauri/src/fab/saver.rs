//! Saves the button's position once it stops moving. Dragging fires window
//! events many times per second; one background thread waits for quiet.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use tauri::{AppHandle, Manager};

const QUIET_PERIOD: Duration = Duration::from_millis(400);

pub struct PositionSaver(Sender<()>);

pub fn start(app: &AppHandle) {
    let (tx, rx) = mpsc::channel::<()>();
    let app_for_thread = app.clone();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            // Keep waiting while more events arrive, then save once.
            while !matches!(
                rx.recv_timeout(QUIET_PERIOD),
                Err(RecvTimeoutError::Timeout)
            ) {}
            super::window::save_position_now(&app_for_thread);
        }
    });
    app.manage(PositionSaver(tx));
}

/// Notes that the window moved; the position is saved after it settles.
pub fn moved(app: &AppHandle) {
    if let Some(saver) = app.try_state::<PositionSaver>() {
        let _ = saver.0.send(());
    }
}
