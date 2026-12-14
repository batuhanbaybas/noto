//! Notes feature: model, repository, use cases, and Tauri commands.

pub mod commands;
mod error;
mod model;
mod repository;
mod service;
mod trash;
mod trash_repository;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod trash_tests;

pub use service::create_and_open;
pub use trash::{TRASH_CHANGED, list_deleted, purge_expired, restore_and_open};
