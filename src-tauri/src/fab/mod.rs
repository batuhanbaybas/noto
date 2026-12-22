//! The floating action button: a small, draggable, always-on-top noto button that fans
//! out the app's main actions. It makes creating a note one click away on any
//! screen.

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
mod status;
mod store;
#[cfg(test)]
mod tests;
mod tip;
mod window;

pub use snooze::reveal;
pub use status::{STATE_EVENT, current as status};
pub use store::is_enabled;
pub use window::{init, set_enabled};
