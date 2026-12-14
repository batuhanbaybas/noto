//! Notes feature: model, repository, use cases, and Tauri commands.

pub mod commands;
mod error;
mod model;
mod repository;
mod service;

#[cfg(test)]
mod tests;

pub use service::create_and_open;
