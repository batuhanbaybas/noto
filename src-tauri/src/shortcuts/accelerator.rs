//! Validation of accelerator strings such as `CommandOrControl+Alt+N`.

use tauri_plugin_global_shortcut::{Modifiers, Shortcut};

use super::error::ShortcutError;

/// Parses an accelerator and requires a modifier other than Shift alone, so a
/// global shortcut can never hijack plain typing (`N`, `Shift+N`, ...).
pub fn parse(accelerator: &str) -> Result<Shortcut, ShortcutError> {
    let shortcut: Shortcut = accelerator.parse().map_err(|_| {
        ShortcutError::Invalid(format!("\"{accelerator}\" is not a valid shortcut"))
    })?;
    let strong = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER;
    if !shortcut.mods.intersects(strong) {
        return Err(ShortcutError::NeedsModifier(
            "Use Ctrl, Alt, or Cmd/Win together with a key".to_owned(),
        ));
    }
    Ok(shortcut)
}
