//! Notes feature: model, repository, use cases, and Tauri commands.

pub mod commands;
mod error;
mod model;
mod repository;
mod service;
mod trash;
mod trash_repository;
mod window_state;
mod window_state_repository;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod trash_tests;
#[cfg(test)]
mod window_state_tests;

pub use service::create_and_open;
pub use trash::purge_expired;
pub use window_state::set_all_always_on_top;
