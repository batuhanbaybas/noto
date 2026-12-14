//! What the user can customise about the floating button. Pure data and
//! validation: no Tauri, no SQL.

use serde::{Deserialize, Serialize};

use super::action::QuickAction;
use super::error::FabError;

/// Lowest opacity (percent) so the button never becomes impossible to find.
pub const MIN_OPACITY: u8 = 10;
pub const MAX_OPACITY: u8 = 100;

/// The screen corner the button sticks to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TopLeft => "top_left",
            Self::TopRight => "top_right",
            Self::BottomLeft => "bottom_left",
            Self::BottomRight => "bottom_right",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::TopLeft,
            Self::TopRight,
            Self::BottomLeft,
            Self::BottomRight,
        ]
        .into_iter()
        .find(|corner| corner.as_str() == value)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FabSettings {
    pub corner: Corner,
    /// A note color key, or `None` to follow the app theme.
    pub color: Option<String>,
    /// Opacity (percent) while the pointer is away / over the button.
    pub idle_opacity: u8,
    pub hover_opacity: u8,
    /// Items of the fan, in display order. Empty means the button creates a new
    /// note directly instead of opening a fan.
    pub actions: Vec<QuickAction>,
}

impl Default for FabSettings {
    fn default() -> Self {
        Self {
            corner: Corner::BottomRight,
            color: None,
            idle_opacity: 40,
            hover_opacity: 100,
            actions: QuickAction::ALL.to_vec(),
        }
    }
}

impl FabSettings {
    /// Rejects values the UI never sends. The color key is checked against the
    /// database by the repository.
    pub fn validate(&self) -> Result<(), FabError> {
        let range = MIN_OPACITY..=MAX_OPACITY;
        if !range.contains(&self.idle_opacity) || !range.contains(&self.hover_opacity) {
            return Err(FabError::Invalid(format!(
                "opacity must be between {MIN_OPACITY} and {MAX_OPACITY}"
            )));
        }
        let mut seen = Vec::new();
        for action in &self.actions {
            if seen.contains(action) {
                return Err(FabError::Invalid("an action is listed twice".into()));
            }
            seen.push(*action);
        }
        Ok(())
    }
}
