//! What the buttons of the fan do. The same actions as the tray menu, so both
//! entry points stay in step.

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use super::error::FabError;
use crate::windows::app_window::Page;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuickAction {
    NewNote,
    AllNotes,
    ToggleNotes,
    RecentlyDeleted,
}

impl QuickAction {
    /// Every action, in the default order of the fan.
    pub const ALL: [Self; 4] = [
        Self::NewNote,
        Self::AllNotes,
        Self::ToggleNotes,
        Self::RecentlyDeleted,
    ];
}

pub fn run(app: &AppHandle, action: QuickAction) -> Result<(), FabError> {
    match action {
        QuickAction::NewNote => {
            crate::notes::create_and_open(app).map_err(|err| FabError::Window(err.to_string()))?;
        }
        QuickAction::ToggleNotes => crate::notes::toggle_all_visible(app),
        QuickAction::AllNotes => crate::windows::app_window::open(app, Page::Notes)?,
        QuickAction::RecentlyDeleted => crate::windows::app_window::open(app, Page::Trash)?,
    }
    Ok(())
}
