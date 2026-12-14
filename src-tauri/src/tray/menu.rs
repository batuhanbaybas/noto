//! Tray menu construction and click handling.

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

use super::visibility;
use crate::windows::app_window::Page;

const ID_NEW_NOTE: &str = "new_note";
pub(super) const ID_TOGGLE_NOTES: &str = "toggle_notes";
pub(super) const ID_ALWAYS_ON_TOP: &str = "always_on_top";
const ID_SETTINGS: &str = "settings";
const ID_ALL_NOTES: &str = "all_notes";
const ID_TRASH: &str = "trash";
const ID_FAB: &str = "fab";
const ID_AUTOSTART: &str = "autostart";
const ID_QUIT: &str = "quit";

/// Tray menu handles kept in managed state so they live as long as the app.
pub struct TrayMenu {
    pub menu: Menu<Wry>,
    pub autostart: CheckMenuItem<Wry>,
    /// Shows or hides the floating button.
    pub fab: CheckMenuItem<Wry>,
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
        let fab = CheckMenuItem::with_id(
            app,
            ID_FAB,
            "Floating Button",
            true,
            crate::fab::is_enabled(app),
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
        let settings = MenuItem::with_id(app, ID_SETTINGS, "Settings…", true, None::<&str>)?;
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
                &settings,
                &fab,
                &autostart,
                &separator,
                &quit,
            ],
        )?;
        Ok(Self {
            menu,
            autostart,
            fab,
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
            if let Err(err) = crate::windows::app_window::open(app, Page::Notes) {
                eprintln!("failed to open All Notes: {err}");
            }
        }
        ID_SETTINGS => {
            if let Err(err) = crate::windows::app_window::open(app, Page::Settings) {
                eprintln!("failed to open Settings: {err}");
            }
        }
        ID_TRASH => {
            if let Err(err) = crate::windows::app_window::open(app, Page::Trash) {
                eprintln!("failed to open Recently Deleted: {err}");
            }
        }
        ID_TOGGLE_NOTES => visibility::toggle_all(app),
        // The native check mark flips on click, so decide from the real window
        // state; the resulting event re-syncs the mark.
        ID_ALWAYS_ON_TOP => crate::notes::toggle_all_always_on_top(app),
        ID_FAB => apply_fab(app),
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

/// Same idea as autostart: the check mark flips on click, so apply it and put
/// it back if the button could not be shown or hidden.
fn apply_fab(app: &AppHandle) {
    let item = &app.state::<TrayMenu>().fab;
    let want = item.is_checked().unwrap_or(false);
    // The button is on but tucked away: the click means "bring it back", not
    // "turn it off", so keep the check mark and show it.
    if !want && crate::fab::status(app).hidden {
        let _ = item.set_checked(true);
        if let Err(err) = crate::fab::reveal(app) {
            eprintln!("failed to show the floating button: {err}");
        }
        return;
    }
    if let Err(err) = crate::fab::set_enabled(app, want) {
        eprintln!("failed to update the floating button: {err}");
        let _ = item.set_checked(!want);
    }
}
