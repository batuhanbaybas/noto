//! Regular (decorated) windows opened from the tray, such as "Recently Deleted"
//! and "Keyboard Shortcuts". One instance each: a second request focuses it.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub struct UtilityWindow {
    pub label: &'static str,
    /// Frontend route without the leading slash.
    pub route: &'static str,
    pub title: &'static str,
    pub size: (f64, f64),
    pub min_size: (f64, f64),
}

pub fn open(app: &AppHandle, spec: &UtilityWindow) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(spec.label) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let window = WebviewWindowBuilder::new(app, spec.label, WebviewUrl::App(spec.route.into()))
        .title(spec.title)
        .inner_size(spec.size.0, spec.size.1)
        .min_inner_size(spec.min_size.0, spec.min_size.1)
        .center()
        .build()?;
    window.set_focus()
}
