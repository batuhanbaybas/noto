//! Keeps tray menu items in step with the app's state.

use tauri::menu::IsMenuItem;
use tauri::{AppHandle, Wry};

use super::menu::{ID_ALWAYS_ON_TOP, ID_TOGGLE_NOTES, TrayMenu};
use super::visibility;

impl TrayMenu {
    /// Shows the note-related items ("Show / Hide Notes", "Always on Top") only
    /// while note windows exist (hidden ones count), and keeps the "Always on
    /// Top" check mark in step with the windows. `excluding` is a window that
    /// is being destroyed right now.
    pub fn sync_note_items(&self, app: &AppHandle, excluding: Option<&str>) {
        let wanted = visibility::note_window_count(app, excluding) > 0;
        let items: [(&str, &dyn IsMenuItem<Wry>); 2] = [
            (ID_TOGGLE_NOTES, &self.toggle_notes),
            (ID_ALWAYS_ON_TOP, &self.always_on_top),
        ];
        // Right after "New Note", in order.
        for (offset, (id, item)) in items.into_iter().enumerate() {
            let present = self.menu.get(id).is_some();
            let result = match (wanted, present) {
                (true, false) => self.menu.insert(item, 1 + offset),
                (false, true) => self.menu.remove(item),
                _ => Ok(()),
            };
            if let Err(err) = result {
                eprintln!("failed to update the tray menu: {err}");
            }
        }
        if wanted {
            let pinned = crate::windows::note::all_always_on_top(app, excluding);
            let _ = self.always_on_top.set_checked(pinned);
        }
    }
}
