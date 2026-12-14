//! The tray icon image, which differs by platform.

use tauri::tray::TrayIconBuilder;
use tauri::{App, Wry};

/// macOS: a monochrome template image, recoloured by the system to match light
/// and dark menu bars.
#[cfg(target_os = "macos")]
pub fn apply(_app: &App, builder: TrayIconBuilder<Wry>) -> TrayIconBuilder<Wry> {
    builder.icon_templated(tauri::include_image!("icons/tray-template.png"))
}

/// Windows has no template images and a black mark would vanish on a dark
/// taskbar, so it shows the coloured app icon.
#[cfg(not(target_os = "macos"))]
pub fn apply(app: &App, builder: TrayIconBuilder<Wry>) -> TrayIconBuilder<Wry> {
    match app.default_window_icon() {
        Some(icon) => builder.icon(icon.clone()),
        None => builder,
    }
}
