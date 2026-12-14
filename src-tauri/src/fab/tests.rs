use super::layout::{Direction, corner_rect, direction_for, expanded_rect, tip_position};
use super::settings::Corner;
use crate::geometry::Rect;

const AREA: Rect = Rect {
    x: 0,
    y: 0,
    width: 1000,
    height: 800,
};

fn at(x: i32, y: i32) -> Rect {
    Rect {
        x,
        y,
        width: 64,
        height: 64,
    }
}

#[test]
fn opens_toward_the_middle_of_the_screen() {
    assert_eq!(direction_for(at(10, 10), AREA), Direction { dx: 1, dy: 1 });
    assert_eq!(
        direction_for(at(900, 10), AREA),
        Direction { dx: -1, dy: 1 }
    );
    assert_eq!(
        direction_for(at(10, 700), AREA),
        Direction { dx: 1, dy: -1 }
    );
    assert_eq!(
        direction_for(at(900, 700), AREA),
        Direction { dx: -1, dy: -1 }
    );
}

#[test]
fn direction_respects_the_area_origin() {
    let second = Rect {
        x: 1000,
        y: 0,
        ..AREA
    };
    assert_eq!(direction_for(at(1010, 10), second).dx, 1);
    assert_eq!(direction_for(at(1900, 10), second).dx, -1);
}

#[test]
fn the_button_stays_put_when_the_window_grows() {
    let closed = at(900, 700);
    let open = expanded_rect(closed, 160, Direction { dx: -1, dy: -1 });
    assert_eq!((open.x, open.y), (804, 604));
    assert_eq!(open.x + open.width as i32, closed.x + closed.width as i32);
    assert_eq!(open.y + open.height as i32, closed.y + closed.height as i32);
    let open = expanded_rect(at(10, 10), 160, Direction { dx: 1, dy: 1 });
    assert_eq!((open.x, open.y), (10, 10));
}

#[test]
fn each_corner_keeps_the_margin_to_its_edges() {
    let at = |corner| {
        let r = corner_rect(AREA, 64, 24, corner);
        (r.x, r.y)
    };
    assert_eq!(at(Corner::TopLeft), (24, 24));
    assert_eq!(at(Corner::TopRight), (912, 24));
    assert_eq!(at(Corner::BottomLeft), (24, 712));
    assert_eq!(at(Corner::BottomRight), (912, 712));
}

#[test]
fn the_fan_always_opens_toward_the_middle_from_a_corner() {
    let dir = |corner| direction_for(corner_rect(AREA, 64, 24, corner), AREA);
    assert_eq!(dir(Corner::TopLeft), Direction { dx: 1, dy: 1 });
    assert_eq!(dir(Corner::BottomRight), Direction { dx: -1, dy: -1 });
}

#[test]
fn the_hint_sits_beside_the_button_toward_the_middle() {
    let tip = (260, 72);
    let right = tip_position(at(10, 300), tip, 10, AREA, Direction { dx: 1, dy: 1 });
    assert_eq!(right, (84, 296));
    let left = tip_position(at(900, 300), tip, 10, AREA, Direction { dx: -1, dy: 1 });
    assert_eq!(left, (630, 296));
}

#[test]
fn the_hint_stays_inside_the_work_area_vertically() {
    let tip = (260, 72);
    let top = tip_position(at(10, 0), tip, 10, AREA, Direction { dx: 1, dy: 1 });
    assert_eq!(top.1, 0);
    let bottom = tip_position(at(10, 790), tip, 10, AREA, Direction { dx: 1, dy: -1 });
    assert_eq!(bottom.1, 800 - 72);
}
