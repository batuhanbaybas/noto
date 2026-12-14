//! The single main window. All Notes, Recently Deleted and Settings are pages
//! (routes) inside it, so switching between them never opens another window.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "main";
/// Sent to the open main window with the route to show (e.g. "trash").
pub const NAVIGATE: &str = "app:navigate";

const SIZE: (f64, f64) = (780.0, 680.0);
const MIN_SIZE: (f64, f64) = (560.0, 420.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Notes,
    Trash,
    Settings,
}

impl Page {
    /// Frontend route without the leading slash. Must match `src/routes`.
    pub fn route(self) -> &'static str {
        match self {
            Page::Notes => "notes",
            Page::Trash => "trash",
            Page::Settings => "settings",
        }
    }
}

/// Shows `page` in the main window, creating or focusing the window first.
pub fn open(app: &AppHandle, page: Page) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.unminimize()?;
        window.show()?;
        window.set_focus()?;
        return app.emit_to(LABEL, NAVIGATE, page.route());
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(page.route().into()))
        .title("Noto")
        .inner_size(SIZE.0, SIZE.1)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
        .center()
        .build()?;
    window.set_focus()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_match_the_frontend() {
        assert_eq!(Page::Notes.route(), "notes");
        assert_eq!(Page::Trash.route(), "trash");
        assert_eq!(Page::Settings.route(), "settings");
    }
}
