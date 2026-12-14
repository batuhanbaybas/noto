//! Puts the closed button at its saved (or default) spot on a monitor.

use tauri::{AppHandle, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use super::layout::{self, COLLAPSED, MARGIN};
use super::repository::Position;
use crate::geometry::{self, Ratios};
use crate::windows::placement::work_area;

fn target_monitor(app: &AppHandle, saved: Option<&str>) -> Option<Monitor> {
    let named = saved.and_then(|name| {
        app.available_monitors()
            .ok()?
            .into_iter()
            .find(|m| m.name().map(String::as_str) == Some(name))
    });
    named.or_else(|| app.primary_monitor().ok().flatten())
}

pub fn place(
    app: &AppHandle,
    window: &WebviewWindow,
    saved: Option<&Position>,
) -> tauri::Result<()> {
    let name = saved.and_then(|p| p.monitor_name.as_deref());
    let Some(monitor) = target_monitor(app, name) else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let side = (COLLAPSED * scale).round() as u32;
    let area = work_area(&monitor);
    let rect = match saved {
        Some(p) => geometry::from_ratios(
            Ratios {
                x: p.x,
                y: p.y,
                width: f64::from(side) / f64::from(area.width.max(1)),
                height: f64::from(side) / f64::from(area.height.max(1)),
            },
            area,
            (side, side),
        ),
        None => layout::default_rect(area, side, (MARGIN * scale).round() as u32),
    };
    window.set_size(PhysicalSize::new(side, side))?;
    window.set_position(PhysicalPosition::new(rect.x, rect.y))
}
