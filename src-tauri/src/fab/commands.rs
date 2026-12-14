//! Thin Tauri command handlers for the floating button.

use tauri::AppHandle;

use super::action::{self, QuickAction};
use super::error::FabError;
use super::layout::Direction;
use super::settings::FabSettings;
use super::snooze;
use super::status::{self, FabStatus};
use super::store::{load_settings, with_db};
use super::tip;
use super::{repository, window};

/// Grows or shrinks the button's window; returns which way the fan opens.
#[tauri::command]
pub fn fab_set_expanded(app: AppHandle, expanded: bool) -> Result<Direction, FabError> {
    window::set_expanded(&app, expanded)
}

#[tauri::command]
pub fn fab_run_action(app: AppHandle, action: QuickAction) -> Result<(), FabError> {
    action::run(&app, action)
}

#[tauri::command]
pub fn fab_get_settings(app: AppHandle) -> Result<FabSettings, FabError> {
    load_settings(&app)
}

/// Validates and saves the settings, then applies them to the open button.
#[tauri::command]
pub fn fab_update_settings(app: AppHandle, settings: FabSettings) -> Result<FabSettings, FabError> {
    with_db(&app, |conn| repository::save_settings(conn, &settings))?;
    window::apply_settings(&app)?;
    Ok(settings)
}

/// Tucks the button away for a short while (it is not turned off).
#[tauri::command]
pub fn fab_hide(app: AppHandle) -> Result<(), FabError> {
    snooze::hide(&app)
}

/// Shows the hover hint next to the button.
#[tauri::command]
pub fn fab_show_tip(app: AppHandle) -> Result<(), FabError> {
    tip::show(&app)
}

#[tauri::command]
pub fn fab_hide_tip(app: AppHandle) {
    tip::hide(&app);
}

#[tauri::command]
pub fn fab_get_status(app: AppHandle) -> FabStatus {
    status::current(&app)
}

/// Turns the button on or off (remembered across restarts).
#[tauri::command]
pub fn fab_set_enabled(app: AppHandle, enabled: bool) -> Result<FabStatus, FabError> {
    window::set_enabled(&app, enabled)?;
    Ok(status::current(&app))
}

/// Brings back a button that was tucked away, without waiting for the timer.
#[tauri::command]
pub fn fab_reveal(app: AppHandle) -> Result<FabStatus, FabError> {
    snooze::reveal(&app)?;
    Ok(status::current(&app))
}
