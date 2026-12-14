//! Pure geometry of the floating button. No Tauri, no SQL, so it is testable.
//!
//! The button lives in a small window. When it opens, the window grows toward
//! the middle of the screen so the fan of actions always has room, and the
//! button itself stays exactly where it was.

use serde::Serialize;

use super::settings::Corner;
use crate::geometry::Rect;

/// Side of the closed window, in logical pixels.
pub const COLLAPSED: f64 = 64.0;
/// Side of the open window. Keep in sync with `features/fab/lib/fabLayout.ts`.
pub const EXPANDED: f64 = 192.0;
/// Gap between the button and the screen edge.
pub const MARGIN: f64 = 24.0;

/// Which way the fan opens: +1 is right/down, -1 is left/up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Direction {
    pub dx: i8,
    pub dy: i8,
}

/// Opens toward the middle of the work area, away from the nearest edges.
pub fn direction_for(window: Rect, area: Rect) -> Direction {
    let centre_x = i64::from(window.x) * 2 + i64::from(window.width);
    let centre_y = i64::from(window.y) * 2 + i64::from(window.height);
    let area_x = i64::from(area.x) * 2 + i64::from(area.width);
    let area_y = i64::from(area.y) * 2 + i64::from(area.height);
    Direction {
        dx: if centre_x < area_x { 1 } else { -1 },
        dy: if centre_y < area_y { 1 } else { -1 },
    }
}

/// The open window: a square of `side` that keeps the closed window in the
/// corner opposite to the fan.
pub fn expanded_rect(closed: Rect, side: u32, direction: Direction) -> Rect {
    let grow = side.saturating_sub(closed.width) as i32;
    let grow_y = side.saturating_sub(closed.height) as i32;
    Rect {
        x: if direction.dx > 0 {
            closed.x
        } else {
            closed.x - grow
        },
        y: if direction.dy > 0 {
            closed.y
        } else {
            closed.y - grow_y
        },
        width: side,
        height: side,
    }
}

/// The closed window in `corner` of the work area, `margin` away from the edges.
pub fn corner_rect(area: Rect, side: u32, margin: u32, corner: Corner) -> Rect {
    let far = |length: u32| length.saturating_sub(side + margin) as i32;
    let (left, top) = match corner {
        Corner::TopLeft => (true, true),
        Corner::TopRight => (false, true),
        Corner::BottomLeft => (true, false),
        Corner::BottomRight => (false, false),
    };
    Rect {
        x: area.x + if left { margin as i32 } else { far(area.width) },
        y: area.y + if top { margin as i32 } else { far(area.height) },
        width: side,
        height: side,
    }
}
