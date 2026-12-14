//! System tray (macOS menu bar) integration and tray-resident app lifecycle.
//!
//! noto is a tray application: it has no main window, it keeps running when
//! every window is closed, and it is only quit from the tray menu. All of that
//! native behavior lives here so the rest of the backend stays platform-agnostic.

mod autostart;
mod lifecycle;
mod menu;
mod visibility;

use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Listener, Manager};

pub use lifecycle::{configure_app, handle_run_event};
pub use visibility::{show_all, toggle_all as toggle_all_notes};

/// Builds the tray icon with its menu and registers the login-item behavior.
pub fn setup(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    autostart::ensure_enabled_on_first_run(app.handle());

    let items = menu::TrayMenu::build(app.handle())?;
    let autostart_item = items.autostart.clone();

    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&items.menu)
        // Left click is the fast path: it creates a note right away, from any
        // screen. Right click opens the menu on both macOS and Windows.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
                && let Err(err) = crate::notes::create_and_open(tray.app_handle())
            {
                eprintln!("failed to create note: {err}");
            }
        })
        .on_menu_event(move |app, event| {
            menu::handle_event(app, event.id.as_ref(), &autostart_item);
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app.handle())?;

    // No notes yet at startup, so the toggle starts out hidden.
    items.sync_note_items(app.handle(), None);
    let handle = app.handle().clone();
    app.listen(crate::windows::note::NOTES_CHANGED, move |event| {
        // The payload is the label of a window being destroyed, or "" if none.
        let gone = serde_json::from_str::<String>(event.payload()).unwrap_or_default();
        let excluding = (!gone.is_empty()).then_some(gone.as_str());
        handle
            .state::<menu::TrayMenu>()
            .sync_note_items(&handle, excluding);
    });
    app.manage(items);

    // Keep the shortcut hints in the menu in step with the shortcuts window.
    let handle = app.handle().clone();
    app.listen(crate::shortcuts::CHANGED, move |_| {
        if let Some(menu) = handle.try_state::<menu::TrayMenu>() {
            menu.sync_shortcut_hints(&handle);
        }
    });
    Ok(())
}
