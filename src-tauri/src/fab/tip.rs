//! The hover hint next to the button. It lives in its own small window instead
//! of growing the button's window: that window ignores the mouse (so it never
//! blocks the app underneath) and never takes focus (so showing it does not
//! pull the user out of the app they are typing in).

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use super::error::FabError;
use super::layout::{self, TIP_GAP, TIP_SIZE};
use super::window::{self, Runtime};
use crate::geometry::Rect;
use crate::windows::placement::work_area;

const LABEL: &str = "fab-tip";
/// Sent to the hint window each time it is shown so it can refresh its text.
const SHOW_EVENT: &str = "fab-tip-show";

fn tip_window(app: &AppHandle) -> Result<WebviewWindow, FabError> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return Ok(window);
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("fab-tip".into()))
        .title("noto")
        .inner_size(TIP_SIZE.0, TIP_SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .focusable(false)
        .focused(false)
        .visible(false)
        .build()?;
    window.set_ignore_cursor_events(true)?;
    Ok(window)
}

/// Shows the hint beside the button. Nothing happens while the fan is open.
pub fn show(app: &AppHandle) -> Result<(), FabError> {
    let Some(button) = app.get_webview_window(window::LABEL) else {
        return Ok(());
    };
    // A button that is tucked away (hidden) must not leave its hint behind.
    if !button.is_visible()? {
        return Ok(());
    }
    if app
        .state::<Runtime>()
        .0
        .lock()
        .map_or(true, |closed| closed.is_some())
    {
        return Ok(());
    }
    let Some(monitor) = button.current_monitor()? else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let (position, size) = (button.outer_position()?, button.outer_size()?);
    let rect = Rect {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };
    let area = work_area(&monitor);
    let tip_size = (
        (TIP_SIZE.0 * scale).round() as u32,
        (TIP_SIZE.1 * scale).round() as u32,
    );
    let direction = layout::direction_for(rect, area);
    let gap = (TIP_GAP * scale).round() as u32;
    let (x, y) = layout::tip_position(rect, tip_size, gap, area, direction);

    let tip = tip_window(app)?;
    tip.set_size(PhysicalSize::new(tip_size.0, tip_size.1))?;
    tip.set_position(PhysicalPosition::new(x, y))?;
    tip.emit(SHOW_EVENT, ())?;
    Ok(tip.show()?)
}

pub fn hide(app: &AppHandle) {
    if let Some(tip) = app.get_webview_window(LABEL) {
        let _ = tip.hide();
    }
}
