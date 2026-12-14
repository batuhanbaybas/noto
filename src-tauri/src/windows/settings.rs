//! The "Settings" window.

use tauri::AppHandle;

use super::utility::{self, UtilityWindow};

const WINDOW: UtilityWindow = UtilityWindow {
    label: "settings",
    route: "settings",
    title: "Settings",
    size: (760.0, 760.0),
    min_size: (560.0, 480.0),
};

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    utility::open(app, &WINDOW)
}
