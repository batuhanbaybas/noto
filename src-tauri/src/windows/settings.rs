//! The "Settings" window.

use tauri::AppHandle;

use super::utility::{self, UtilityWindow};

const WINDOW: UtilityWindow = UtilityWindow {
    label: "settings",
    route: "settings",
    title: "Settings",
    size: (680.0, 640.0),
    min_size: (520.0, 420.0),
};

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    utility::open(app, &WINDOW)
}
