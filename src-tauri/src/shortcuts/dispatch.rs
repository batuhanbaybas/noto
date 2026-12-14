//! Runs the action behind a pressed global shortcut.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Shortcut, ShortcutEvent, ShortcutState};

use super::action::Action;
use super::bindings::Registry;

/// Plugin handler. It fires for both press and release, so only press counts.
pub fn handle(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() != ShortcutState::Pressed {
        return;
    }
    let action = app.try_state::<Registry>().and_then(|registry| {
        let active = registry.active.lock().ok()?;
        active.get(&shortcut.id()).copied()
    });
    if let Some(action) = action {
        let app = app.clone();
        // Off the event thread: creating windows must not block hotkey delivery.
        tauri::async_runtime::spawn(async move { run(&app, action) });
    }
}

fn run(app: &AppHandle, action: Action) {
    match action {
        Action::NewNote => {
            if let Err(err) = crate::notes::create_and_open(app) {
                eprintln!("failed to create note from shortcut: {err}");
            }
        }
        Action::ToggleNotes => crate::tray::toggle_all_notes(app),
        Action::AlwaysOnTop => crate::notes::toggle_all_always_on_top(app),
        Action::ToggleFab => {
            if let Err(err) = crate::fab::toggle_hidden(app) {
                eprintln!("failed to toggle the floating button: {err}");
            }
        }
    }
}
