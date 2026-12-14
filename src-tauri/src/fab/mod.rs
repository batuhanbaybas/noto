//! The floating action button: a small, draggable, always-on-top "+" that fans
//! out the app's main actions. It makes creating a note one click away on any
//! screen, without relying on global shortcuts that other apps may use.

mod action;
pub mod commands;
mod error;
mod layout;
mod placement;
mod repository;
#[cfg(test)]
mod repository_tests;
mod settings;
#[cfg(test)]
mod settings_tests;
mod snooze;
mod store;
#[cfg(test)]
mod tests;
mod tip;
mod window;

pub use snooze::toggle as toggle_hidden;
pub use store::is_enabled;
pub use window::{init, set_enabled};
