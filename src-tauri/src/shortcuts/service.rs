//! Shortcut use cases: change, reset, and pause.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use super::accelerator::parse;
use super::action::Action;
use super::bindings::{
    Binding, Registry, bindings, effective, is_active, load_overrides, register_all,
    with_connection,
};
use super::error::ShortcutError;
use super::repository as repo;

/// Changes (or, with `None`, turns off) the shortcut of an action. Nothing is
/// kept unless the OS accepted it.
pub fn set(
    app: &AppHandle,
    action_id: &str,
    accelerator: Option<String>,
) -> Result<Vec<Binding>, ShortcutError> {
    let action = Action::from_id(action_id)
        .ok_or_else(|| ShortcutError::UnknownAction(action_id.to_owned()))?;
    let before = load_overrides(app)?;

    if let Some(accelerator) = &accelerator {
        let wanted = parse(accelerator)?.id();
        for other in Action::ALL.into_iter().filter(|a| *a != action) {
            let used = effective(other, &before).and_then(|a| parse(&a).ok());
            if used.is_some_and(|shortcut| shortcut.id() == wanted) {
                return Err(ShortcutError::Conflict(format!(
                    "Already used by \"{}\"",
                    other.label()
                )));
            }
        }
    }

    let is_default = accelerator.as_deref() == Some(action.default_accelerator());
    with_connection(app, |conn| {
        if is_default {
            repo::clear(conn, action.id())
        } else {
            repo::save(conn, action.id(), accelerator.as_deref())
        }
    })?;
    register_all(app)?;

    if accelerator.is_some() && !is_active(app, action) {
        // The OS or another app owns it: put the previous value back.
        with_connection(app, |conn| match before.get(action.id()) {
            None => repo::clear(conn, action.id()),
            Some(previous) => repo::save(conn, action.id(), previous.as_deref()),
        })?;
        register_all(app)?;
        return Err(ShortcutError::Unavailable(
            "This combination is already used by the system or another app".to_owned(),
        ));
    }
    bindings(app)
}

pub fn reset(app: &AppHandle, action_id: &str) -> Result<Vec<Binding>, ShortcutError> {
    let action = Action::from_id(action_id)
        .ok_or_else(|| ShortcutError::UnknownAction(action_id.to_owned()))?;
    let before = load_overrides(app)?;
    with_connection(app, |conn| repo::clear(conn, action.id()))?;
    register_all(app)?;
    if !is_active(app, action) {
        // Even the default is taken: keep the user's previous choice instead.
        if let Some(previous) = before.get(action.id()) {
            with_connection(app, |conn| {
                repo::save(conn, action.id(), previous.as_deref())
            })?;
            register_all(app)?;
        }
        return Err(ShortcutError::Unavailable(
            "The default combination is used by the system or another app".to_owned(),
        ));
    }
    bindings(app)
}

/// Unregisters everything. Used while the user is recording a new combination,
/// so pressing an existing shortcut does not trigger its action.
pub fn suspend(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
    if let Ok(mut active) = app.state::<Registry>().active.lock() {
        active.clear();
    }
}
