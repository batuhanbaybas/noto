//! The floating button's native window: creation, placement, and growing into
//! the open state. Platform differences are handled by Tauri's window options.
//!
//! The window is transparent, always on top, and shown on every desktop/space.
//! On macOS it cannot appear above another app's full-screen space.

use std::sync::Mutex;

use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder, Window,
    WindowEvent,
};

use super::error::FabError;
use super::layout::{self, COLLAPSED, Direction, EXPANDED};
use super::placement::place;
use super::repository::{self as repo, Position};
use super::saver;
use super::store::with_db;
use crate::geometry::Rect;
use crate::windows::placement::{self, work_area};

pub const LABEL: &str = "fab";

/// `Some(closed rectangle)` while the window is open (grown).
#[derive(Default)]
struct Runtime(Mutex<Option<Rect>>);

/// Starts the position saver and shows the button unless the user turned it off.
pub fn init(app: &AppHandle) {
    app.manage(Runtime::default());
    saver::start(app);
    match with_db(app, repo::load) {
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
    let saved = with_db(app, repo::load)?.position;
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
    place(app, &window, saved.as_ref())?;
    Ok(window.show()?)
}

/// Turns the button on or off and remembers the choice.
pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<(), FabError> {
    with_db(app, |conn| repo::set_enabled(conn, enabled))?;
    if enabled {
        return open(app);
    }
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

/// Writes the current position (only while closed, when it is meaningful).
pub fn save_position_now(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if app
        .state::<Runtime>()
        .0
        .lock()
        .map_or(true, |c| c.is_some())
    {
        return;
    }
    let Some(saved) = placement::capture(&window) else {
        return;
    };
    let position = Position {
        monitor_name: saved.monitor_name,
        x: saved.ratios.x,
        y: saved.ratios.y,
    };
    if let Err(err) = with_db(app, |conn| repo::save_position(conn, &position)) {
        eprintln!("failed to save the floating button position: {err}");
    }
}

/// Window event hook: remember where the user drags the button.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() == LABEL && matches!(event, WindowEvent::Moved(_)) {
        saver::moved(window.app_handle());
    }
}
