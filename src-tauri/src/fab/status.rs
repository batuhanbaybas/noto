//! Whether the button is turned on, and whether it is tucked away right now.
//! Both the tray and the Settings page show this, so changes are broadcast.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::store::is_enabled;
use super::window::LABEL;

/// Sent to every window whenever `FabStatus` may have changed.
pub const STATE_EVENT: &str = "fab-state-changed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FabStatus {
    /// The user wants the button on (survives restarts).
    pub enabled: bool,
    /// On, but temporarily out of sight after a right click.
    pub hidden: bool,
}

pub fn current(app: &AppHandle) -> FabStatus {
    let enabled = is_enabled(app);
    let shown = app
        .get_webview_window(LABEL)
        .is_some_and(|window| window.is_visible().unwrap_or(false));
    FabStatus {
        enabled,
        hidden: enabled && !shown,
    }
}

pub fn notify(app: &AppHandle) {
    let _ = app.emit(STATE_EVENT, current(app));
}
