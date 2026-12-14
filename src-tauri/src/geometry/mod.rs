//! Pure window geometry math. No Tauri, no SQL, so it is easy to test.
//!
//! A note window is stored as ratios of its monitor's work area (the part not
//! covered by the menu bar or taskbar), all in physical pixels. Ratios survive
//! a change of resolution, scale factor, or monitor, and the display scale
//! cancels out because both sides are physical.

#[cfg(test)]
mod tests;

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Position and size as fractions (0.0..=1.0) of a monitor's work area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ratios {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What is saved for a note window on this device.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowGeometry {
    /// Monitor the ratios are relative to. `None` means the primary monitor.
    pub monitor_name: Option<String>,
    pub ratios: Ratios,
}

/// Converts a window rectangle to ratios of `area`. The result always satisfies
/// the database constraints: a window that sticks out is pulled back in range.
pub fn to_ratios(window: Rect, area: Rect) -> Ratios {
    if area.width == 0 || area.height == 0 {
        return Ratios {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };
    }
    let (aw, ah) = (f64::from(area.width), f64::from(area.height));
    let width = (f64::from(window.width) / aw).clamp(f64::EPSILON, 1.0);
    let height = (f64::from(window.height) / ah).clamp(f64::EPSILON, 1.0);
    Ratios {
        x: (f64::from(window.x - area.x) / aw).clamp(0.0, 1.0 - width),
        y: (f64::from(window.y - area.y) / ah).clamp(0.0, 1.0 - height),
        width,
        height,
    }
}

/// Converts ratios back to a rectangle inside `area`.
///
/// The size is kept between `min_size` and the whole work area, and the window
/// is moved so it lies fully inside the area. A note can therefore never end up
/// off-screen, even if the monitor became smaller or was unplugged.
pub fn from_ratios(ratios: Ratios, area: Rect, min_size: (u32, u32)) -> Rect {
    let width = scaled(ratios.width, area.width).clamp(min_size.0.min(area.width), area.width);
    let height = scaled(ratios.height, area.height).clamp(min_size.1.min(area.height), area.height);
    let x = area.x + scaled(ratios.x, area.width) as i32;
    let y = area.y + scaled(ratios.y, area.height) as i32;
    Rect {
        x: x.clamp(area.x, area.x + (area.width - width) as i32),
        y: y.clamp(area.y, area.y + (area.height - height) as i32),
        width,
        height,
    }
}

fn scaled(ratio: f64, extent: u32) -> u32 {
    (ratio.clamp(0.0, 1.0) * f64::from(extent)).round() as u32
}
