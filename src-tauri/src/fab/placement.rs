//! Puts the closed button in its chosen corner of the primary monitor.

use tauri::{AppHandle, PhysicalPosition, PhysicalSize, WebviewWindow};

use super::layout::{self, COLLAPSED, MARGIN};
use super::settings::Corner;
use crate::windows::placement::work_area;

pub fn place(app: &AppHandle, window: &WebviewWindow, corner: Corner) -> tauri::Result<()> {
    let Some(monitor) = app.primary_monitor()? else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let side = (COLLAPSED * scale).round() as u32;
    let margin = (MARGIN * scale).round() as u32;
    let rect = layout::corner_rect(work_area(&monitor), side, margin, corner);
    window.set_size(PhysicalSize::new(side, side))?;
    window.set_position(PhysicalPosition::new(rect.x, rect.y))
}
