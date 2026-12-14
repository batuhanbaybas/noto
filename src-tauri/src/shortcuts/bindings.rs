//! The list of shortcuts shown to the user, and registering them with the OS.

use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use super::accelerator::parse;
use super::action::Action;
use super::error::ShortcutError;
use super::repository as repo;
use crate::db::Database;

/// Emitted whenever the set of registered shortcuts may have changed.
pub const CHANGED: &str = "shortcuts:changed";

/// Which shortcut ids are registered with the OS right now, and for what.
#[derive(Default)]
pub struct Registry {
    pub(super) active: Mutex<HashMap<u32, Action>>,
}

/// One row of the shortcuts window.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    pub action: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// `None` when the user turned the shortcut off.
    pub accelerator: Option<String>,
    pub default_accelerator: &'static str,
    pub is_default: bool,
    /// False if the shortcut is set but the OS or another app refused it.
    pub active: bool,
}

pub(super) type Overrides = HashMap<String, Option<String>>;

pub(super) fn load_overrides(app: &AppHandle) -> Result<Overrides, ShortcutError> {
    let db = app.state::<Database>();
    let conn = db
        .connection()
        .lock()
        .map_err(|_| ShortcutError::Database("database lock poisoned".into()))?;
    Ok(repo::overrides(&conn)?)
}

pub(super) fn with_connection<T>(
    app: &AppHandle,
    run: impl FnOnce(&rusqlite::Connection) -> rusqlite::Result<T>,
) -> Result<T, ShortcutError> {
    let db = app.state::<Database>();
    let conn = db
        .connection()
        .lock()
        .map_err(|_| ShortcutError::Database("database lock poisoned".into()))?;
    Ok(run(&conn)?)
}

/// The accelerator an action uses: its override, or the default.
pub(super) fn effective(action: Action, overrides: &Overrides) -> Option<String> {
    match overrides.get(action.id()) {
        Some(saved) => saved.clone(),
        None => Some(action.default_accelerator().to_owned()),
    }
}

pub(super) fn is_active(app: &AppHandle, action: Action) -> bool {
    app.state::<Registry>()
        .active
        .lock()
        .map(|active| active.values().any(|a| *a == action))
        .unwrap_or(false)
}

pub fn bindings(app: &AppHandle) -> Result<Vec<Binding>, ShortcutError> {
    let overrides = load_overrides(app)?;
    Ok(Action::ALL
        .into_iter()
        .map(|action| Binding {
            action: action.id(),
            label: action.label(),
            description: action.description(),
            accelerator: effective(action, &overrides),
            default_accelerator: action.default_accelerator(),
            is_default: !overrides.contains_key(action.id()),
            active: is_active(app, action),
        })
        .collect())
}

/// Registers every enabled shortcut with the OS, replacing earlier ones. A
/// shortcut that cannot be registered is skipped (and shows as inactive).
pub fn register_all(app: &AppHandle) -> Result<(), ShortcutError> {
    let overrides = load_overrides(app)?;
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();

    let mut active = HashMap::new();
    for action in Action::ALL {
        let Some(accelerator) = effective(action, &overrides) else {
            continue;
        };
        let registered = parse(&accelerator).and_then(|shortcut| {
            shortcuts
                .register(shortcut)
                .map(|()| shortcut.id())
                .map_err(|err| ShortcutError::Unavailable(err.to_string()))
        });
        match registered {
            Ok(id) => {
                active.insert(id, action);
            }
            Err(err) => eprintln!("shortcut for {} not registered: {err}", action.label()),
        }
    }
    if let Ok(mut registry) = app.state::<Registry>().active.lock() {
        *registry = active;
    }
    // Lets the tray refresh the shortcut hints shown next to its items.
    let _ = app.emit(CHANGED, ());
    Ok(())
}

/// Active accelerators per action id, for hints in native menus. Shortcuts that
/// are off or refused by the OS have none, so the menu never promises a key
/// that does nothing.
pub fn menu_hints(app: &AppHandle) -> Vec<(&'static str, Option<String>)> {
    bindings(app)
        .unwrap_or_default()
        .into_iter()
        .map(|b| (b.action, b.accelerator.filter(|_| b.active)))
        .collect()
}
