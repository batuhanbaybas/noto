//! Global keyboard shortcuts: which actions have one, how the user changes
//! them, and registering them with the OS.

mod accelerator;
mod action;
mod bindings;
pub mod commands;
mod dispatch;
mod error;
mod repository;
mod service;

#[cfg(test)]
mod tests;

use tauri::{AppHandle, Manager};

pub use bindings::{CHANGED, menu_hints};
pub use dispatch::handle;

/// Registers the shortcuts saved for this device. Failures are logged; a
/// shortcut that is taken elsewhere simply shows as inactive in the window.
pub fn init(app: &AppHandle) {
    app.manage(bindings::Registry::default());
    if let Err(err) = bindings::register_all(app) {
        eprintln!("failed to register shortcuts: {err}");
    }
}
