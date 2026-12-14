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

impl TrayMenu {
    /// Shows each action's current shortcut next to its item. The OS lays the
    /// hints out in their own column, which also gives the menu more width.
    pub fn sync_shortcut_hints(&self, app: &AppHandle) {
        for (action, accelerator) in crate::shortcuts::menu_hints(app) {
            let accelerator = accelerator.as_deref();
            let result = match action {
                "new_note" => self.new_note.set_accelerator(accelerator),
                "toggle_notes" => self.toggle_notes.set_accelerator(accelerator),
                "always_on_top" => self.always_on_top.set_accelerator(accelerator),
                _ => Ok(()),
            };
            if let Err(err) = result {
                eprintln!("failed to show the shortcut hint for {action}: {err}");
            }
        }
    }
}
