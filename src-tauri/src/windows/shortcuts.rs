//! The "Keyboard Shortcuts" window.

use tauri::AppHandle;

use super::utility::{self, UtilityWindow};

const WINDOW: UtilityWindow = UtilityWindow {
    label: "shortcuts",
    route: "shortcuts",
    title: "Keyboard Shortcuts",
    size: (520.0, 420.0),
    min_size: (420.0, 320.0),
};

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    utility::open(app, &WINDOW)
}
