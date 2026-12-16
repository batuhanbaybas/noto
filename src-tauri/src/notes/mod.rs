//! Notes feature: model, repository, use cases, and Tauri commands.

pub mod commands;
mod error;
mod geometry_saver;
mod model;
mod note_list;
mod repository;
mod restore;
mod service;
mod trash;
mod trash_repository;
mod visibility;
mod window_state;
mod window_state_repository;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod trash_tests;
#[cfg(test)]
mod visibility_tests;
#[cfg(test)]
mod window_state_tests;

pub use geometry_saver::{
    record as record_window_geometry, save_open_windows_now, start as start_geometry_saver,
};
pub use restore::restore_notes;
pub use service::{create_and_open, has_any};
pub use trash::purge_expired;
pub use visibility::{set_all_visible, toggle_all as toggle_all_visible};
pub use window_state::toggle_all_always_on_top;
