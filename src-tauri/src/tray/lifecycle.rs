//! Keeps the app alive without windows and hides it from the Dock on macOS.

use tauri::{App, AppHandle, RunEvent};

/// Applies platform behavior that must be set before the event loop starts.
pub fn configure_app(app: &mut App) {
    // Accessory apps have no Dock icon and no app menu; they only appear in the
    // menu bar. Windows has no equivalent: the tray-only look comes from having
    // no taskbar-visible window until a note is opened.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// Prevents the implicit "last window closed" exit. A programmatic exit
/// (`code` is `Some`), such as the tray "Quit" item, is still allowed.
pub fn handle_run_event(app: &AppHandle, event: RunEvent) {
    if let RunEvent::ExitRequested { code, api, .. } = event {
        match code {
            None => api.prevent_exit(),
            // Quitting: write the last window positions before they are lost.
            Some(_) => {
                crate::notes::save_open_windows_now(app);
                crate::fab::save_position_now(app);
            }
        }
    }
}
