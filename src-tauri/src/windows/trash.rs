//! The "Recently Deleted" window.

use tauri::AppHandle;

use super::utility::{self, UtilityWindow};

const WINDOW: UtilityWindow = UtilityWindow {
    label: "trash",
    route: "trash",
    title: "Recently Deleted",
    size: (620.0, 720.0),
    min_size: (360.0, 360.0),
};

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    utility::open(app, &WINDOW)
}
