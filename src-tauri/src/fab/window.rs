//! The floating button's native window: creation, placement, and growing into
//! the open state. Platform differences are handled by Tauri's window options.
//!
//! The window is transparent, always on top, and shown on every desktop/space.
//! On macOS it cannot appear above another app's full-screen space.

use std::sync::Mutex;

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};

use super::error::FabError;
use super::layout::{self, COLLAPSED, Direction, EXPANDED};
use super::placement::place;
use super::repository as repo;
use super::store::{load_settings, with_db};
use crate::geometry::Rect;
use crate::windows::placement::work_area;

pub const LABEL: &str = "fab";
/// Sent to the button's window when its settings changed.
pub const SETTINGS_EVENT: &str = "fab-settings-changed";

/// `Some(closed rectangle)` while the window is open (grown).
#[derive(Default)]
pub(super) struct Runtime(pub(super) Mutex<Option<Rect>>);

/// Shows the button unless the user turned it off.
pub fn init(app: &AppHandle) {
    app.manage(Runtime::default());
    app.manage(super::snooze::Snooze::default());
    match with_db(app, |conn| Ok(repo::load(conn)?)) {
        Ok(saved) if saved.enabled => {
            if let Err(err) = open(app) {
                eprintln!("failed to show the floating button: {err}");
            }
        }
        Ok(_) => {}
        Err(err) => eprintln!("failed to load the floating button state: {err}"),
    }
}

/// Shows the button, creating its window the first time.
pub fn open(app: &AppHandle) -> Result<(), FabError> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return Ok(window.show()?);
    }
    let corner = load_settings(app)?.corner;
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("fab".into()))
        .title("noto")
        .inner_size(COLLAPSED, COLLAPSED)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .visible(false)
        .build()?;
    place(app, &window, corner)?;
    Ok(window.show()?)
}

/// Turns the button on or off and remembers the choice.
pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<(), FabError> {
    with_db(app, |conn| Ok(repo::set_enabled(conn, enabled)?))?;
    let result = apply_enabled(app, enabled);
    super::status::notify(app);
    result
}

fn apply_enabled(app: &AppHandle, enabled: bool) -> Result<(), FabError> {
    if enabled {
        return open(app);
    }
    super::tip::hide(app);
    if let Some(window) = app.get_webview_window(LABEL) {
        if let Ok(mut closed) = app.state::<Runtime>().0.lock() {
            *closed = None;
        }
        window.destroy()?;
    }
    Ok(())
}

/// Grows the window for the fan (returning which way it opens) or shrinks it
/// back. The button itself does not move on screen.
pub fn set_expanded(app: &AppHandle, expanded: bool) -> Result<Direction, FabError> {
    let window = app
        .get_webview_window(LABEL)
        .ok_or_else(|| FabError::Window("the floating button is not open".into()))?;
    let runtime = app.state::<Runtime>();
    let mut closed = runtime
        .0
        .lock()
        .map_err(|_| FabError::Window("window state lock poisoned".into()))?;

    if !expanded {
        if let Some(rect) = closed.take() {
            window.set_size(PhysicalSize::new(rect.width, rect.height))?;
            window.set_position(PhysicalPosition::new(rect.x, rect.y))?;
        }
        return Ok(Direction { dx: 1, dy: 1 });
    }

    let monitor = window
        .current_monitor()?
        .ok_or_else(|| FabError::Window("no monitor for the floating button".into()))?;
    let (position, size) = (window.outer_position()?, window.outer_size()?);
    let rect = (*closed).unwrap_or(Rect {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    });
    let direction = layout::direction_for(rect, work_area(&monitor));
    let side = (EXPANDED * monitor.scale_factor()).round() as u32;
    let open = layout::expanded_rect(rect, side, direction);
    *closed = Some(rect);
    window.set_size(PhysicalSize::new(open.width, open.height))?;
    window.set_position(PhysicalPosition::new(open.x, open.y))?;
    Ok(direction)
}

/// Moves the button to its saved corner and tells it to reload its look. Called
/// after the user changed a setting. The settings window takes focus, which
/// closes the fan, so the button is normally closed here; if it is not, the
/// corner is left alone rather than fighting the open fan.
pub fn apply_settings(app: &AppHandle) -> Result<(), FabError> {
    let Some(window) = app.get_webview_window(LABEL) else {
        return Ok(());
    };
    let is_open = app
        .state::<Runtime>()
        .0
        .lock()
        .map_or(true, |closed| closed.is_some());
    if !is_open {
        place(app, &window, load_settings(app)?.corner)?;
    }
    Ok(window.emit(SETTINGS_EVENT, ())?)
}
