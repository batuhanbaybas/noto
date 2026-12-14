//! Tray menu construction and click handling.

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Wry};
use tauri_plugin_autostart::ManagerExt;

use super::visibility;

const ID_NEW_NOTE: &str = "new_note";
const ID_TOGGLE_NOTES: &str = "toggle_notes";
const ID_TRASH: &str = "trash";
const ID_AUTOSTART: &str = "autostart";
const ID_QUIT: &str = "quit";

/// Tray menu handles kept in managed state so they live as long as the app.
pub struct TrayMenu {
    pub menu: Menu<Wry>,
    pub autostart: CheckMenuItem<Wry>,
    /// Only present in the menu while at least one note window exists.
    pub toggle_notes: MenuItem<Wry>,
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
        let quit = MenuItem::with_id(app, ID_QUIT, "Quit noto", true, None::<&str>)?;
        let trash = MenuItem::with_id(app, ID_TRASH, "Recently Deleted…", true, None::<&str>)?;
        let separator = PredefinedMenuItem::separator(app)?;
        let menu = Menu::with_items(
            app,
            &[&new_note, &toggle, &trash, &autostart, &separator, &quit],
        )?;
        Ok(Self {
            menu,
            autostart,
            toggle_notes: toggle,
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
        ID_TRASH => {
            if let Err(err) = crate::windows::trash::open(app) {
                eprintln!("failed to open Recently Deleted: {err}");
            }
        }
        ID_TOGGLE_NOTES => visibility::toggle_all(app),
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

/// Position of "Show / Hide Notes": right after "New Note".
const TOGGLE_POSITION: usize = 1;

impl TrayMenu {
    /// Shows "Show / Hide Notes" only while note windows exist (hidden ones
    /// count). `excluding` is a window that is being destroyed right now.
    pub fn sync_toggle_notes(&self, app: &AppHandle, excluding: Option<&str>) {
        let wanted = visibility::note_window_count(app, excluding) > 0;
        let present = self.menu.get(ID_TOGGLE_NOTES).is_some();
        let result = match (wanted, present) {
            (true, false) => self.menu.insert(&self.toggle_notes, TOGGLE_POSITION),
            (false, true) => self.menu.remove(&self.toggle_notes),
            _ => Ok(()),
        };
        if let Err(err) = result {
            eprintln!("failed to update the tray menu: {err}");
        }
    }
}
