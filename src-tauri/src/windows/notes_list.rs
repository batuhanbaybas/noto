//! The "All Notes" window.

use tauri::AppHandle;

use super::utility::{self, UtilityWindow};

const WINDOW: UtilityWindow = UtilityWindow {
    label: "notes",
    route: "notes",
    title: "All Notes",
    size: (480.0, 600.0),
    min_size: (360.0, 360.0),
};

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    utility::open(app, &WINDOW)
}
