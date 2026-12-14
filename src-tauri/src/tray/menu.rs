//! Tray menu construction and click handling.

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Wry};
use tauri_plugin_autostart::ManagerExt;

use super::visibility;

const ID_NEW_NOTE: &str = "new_note";
const ID_TOGGLE_NOTES: &str = "toggle_notes";
const ID_ALWAYS_ON_TOP: &str = "always_on_top";
const ID_SHORTCUTS: &str = "shortcuts";
const ID_ALL_NOTES: &str = "all_notes";
const ID_TRASH: &str = "trash";
const ID_AUTOSTART: &str = "autostart";
const ID_QUIT: &str = "quit";

/// Tray menu handles kept in managed state so they live as long as the app.
pub struct TrayMenu {
    pub menu: Menu<Wry>,
    pub new_note: MenuItem<Wry>,
    pub autostart: CheckMenuItem<Wry>,
    /// Only present in the menu while at least one note window exists.
    pub toggle_notes: MenuItem<Wry>,
    /// Also only present while note windows exist.
    pub always_on_top: CheckMenuItem<Wry>,
}

impl TrayMenu {
    pub fn build(app: &AppHandle) -> tauri::Result<Self> {
        let new_note = MenuItem::with_id(app, ID_NEW_NOTE, "New Note", true, None::<&str>)?;
        let toggle = MenuItem::with_id(
            app,
            ID_TOGGLE_NOTES,
            "Show / Hide Notes",
            true,
            None::<&str>,
        )?;
        let enabled = app.autolaunch().is_enabled().unwrap_or(false);
        let autostart = CheckMenuItem::with_id(
            app,
            ID_AUTOSTART,
            "Launch at Login",
            true,
            enabled,
            None::<&str>,
        )?;
        let always_on_top = CheckMenuItem::with_id(
            app,
            ID_ALWAYS_ON_TOP,
            "Always on Top",
            true,
            false,
            None::<&str>,
        )?;
        let shortcuts =
            MenuItem::with_id(app, ID_SHORTCUTS, "Keyboard Shortcuts…", true, None::<&str>)?;
        let all_notes = MenuItem::with_id(app, ID_ALL_NOTES, "All Notes…", true, None::<&str>)?;
        let quit = MenuItem::with_id(app, ID_QUIT, "Quit noto", true, None::<&str>)?;
        let trash = MenuItem::with_id(app, ID_TRASH, "Recently Deleted…", true, None::<&str>)?;
        let separator = PredefinedMenuItem::separator(app)?;
        let menu = Menu::with_items(
            app,
            &[
                &new_note,
                &all_notes,
                &toggle,
                &always_on_top,
                &trash,
                &shortcuts,
                &autostart,
                &separator,
                &quit,
            ],
        )?;
        Ok(Self {
            menu,
            new_note,
            autostart,
            toggle_notes: toggle,
            always_on_top,
        })
    }
}

pub fn handle_event(app: &AppHandle, id: &str, autostart: &CheckMenuItem<Wry>) {
    match id {
        ID_NEW_NOTE => {
            if let Err(err) = crate::notes::create_and_open(app) {
                eprintln!("failed to create note: {err}");
            }
        }
        ID_ALL_NOTES => {
            if let Err(err) = crate::windows::notes_list::open(app) {
                eprintln!("failed to open All Notes: {err}");
            }
        }
        ID_SHORTCUTS => {
            if let Err(err) = crate::windows::shortcuts::open(app) {
                eprintln!("failed to open Keyboard Shortcuts: {err}");
            }
        }
        ID_TRASH => {
            if let Err(err) = crate::windows::trash::open(app) {
                eprintln!("failed to open Recently Deleted: {err}");
            }
        }
        ID_TOGGLE_NOTES => visibility::toggle_all(app),
        // The native check mark flips on click, so decide from the real window
        // state; the resulting event re-syncs the mark.
        ID_ALWAYS_ON_TOP => crate::notes::toggle_all_always_on_top(app),
        ID_AUTOSTART => apply_autostart(app, autostart),
        ID_QUIT => app.exit(0),
        _ => {}
    }
}

/// The native check mark flips on click; mirror it into the login item and
/// revert the mark if the OS refuses so the menu never lies about the state.
fn apply_autostart(app: &AppHandle, item: &CheckMenuItem<Wry>) {
    let want = item.is_checked().unwrap_or(false);
    let manager = app.autolaunch();
    let result = if want {
        manager.enable()
    } else {
        manager.disable()
    };
    if let Err(err) = result {
        eprintln!("failed to update launch at login: {err}");
        let _ = item.set_checked(!want);
    }
}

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
