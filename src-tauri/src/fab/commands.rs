//! Thin Tauri command handlers for the floating button.

use tauri::AppHandle;

use super::action::{self, QuickAction};
use super::error::FabError;
use super::layout::Direction;
use super::window;

/// Grows or shrinks the button's window; returns which way the fan opens.
#[tauri::command]
pub fn fab_set_expanded(app: AppHandle, expanded: bool) -> Result<Direction, FabError> {
    window::set_expanded(&app, expanded)
}

#[tauri::command]
pub fn fab_run_action(app: AppHandle, action: QuickAction) -> Result<(), FabError> {
    action::run(&app, action)
}
