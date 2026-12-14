//! Reads and applies a note window's position and size, relative to the
//! monitor's work area. Platform differences (menu bar on macOS, taskbar on
//! Windows) are handled by Tauri's `work_area`.

use tauri::{Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::geometry::{self, Rect, WindowGeometry};

pub fn work_area(monitor: &Monitor) -> Rect {
    let area = monitor.work_area();
    Rect {
        x: area.position.x,
        y: area.position.y,
        width: area.size.width,
        height: area.size.height,
    }
}

/// The window's current geometry, or `None` when it cannot be measured
/// reliably (minimized windows report meaningless coordinates).
pub fn capture(window: &WebviewWindow) -> Option<WindowGeometry> {
    if window.is_minimized().unwrap_or(false) {
        return None;
    }
    let monitor = window.current_monitor().ok()??;
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    let rect = Rect {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };
    Some(WindowGeometry {
        monitor_name: monitor.name().cloned(),
        ratios: geometry::to_ratios(rect, work_area(&monitor)),
    })
}

/// The saved monitor if it is still connected, otherwise the primary one.
fn target_monitor(window: &WebviewWindow, saved: &Option<String>) -> Option<Monitor> {
    let saved_monitor = saved.as_ref().and_then(|name| {
        window
            .available_monitors()
            .ok()?
            .into_iter()
            .find(|m| m.name() == Some(name))
    });
    saved_monitor
        .or_else(|| window.primary_monitor().ok().flatten())
        .or_else(|| window.current_monitor().ok().flatten())
}

/// Moves and resizes the window to `saved`, kept inside the monitor's work area.
/// `min_logical` is the smallest allowed size in logical pixels.
pub fn apply(
    window: &WebviewWindow,
    saved: &WindowGeometry,
    min_logical: (f64, f64),
) -> tauri::Result<()> {
    let Some(monitor) = target_monitor(window, &saved.monitor_name) else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let min = (
        (min_logical.0 * scale).ceil() as u32,
        (min_logical.1 * scale).ceil() as u32,
    );
    let rect = geometry::from_ratios(saved.ratios, work_area(&monitor), min);
    window.set_size(PhysicalSize::new(rect.width, rect.height))?;
    window.set_position(PhysicalPosition::new(rect.x, rect.y))
}
