use super::{Ratios, Rect, from_ratios, to_ratios};

const MIN: (u32, u32) = (200, 150);

fn area() -> Rect {
    // A work area that does not start at the origin (menu bar / second monitor).
    Rect {
        x: 100,
        y: 50,
        width: 2000,
        height: 1000,
    }
}

#[test]
fn a_window_round_trips_through_ratios() {
    let window = Rect {
        x: 600,
        y: 250,
        width: 500,
        height: 400,
    };
    let ratios = to_ratios(window, area());

    assert_eq!(
        ratios,
        Ratios {
            x: 0.25,
            y: 0.2,
            width: 0.25,
            height: 0.4
        }
    );
    assert_eq!(from_ratios(ratios, area(), MIN), window);
}

#[test]
fn the_same_ratios_scale_to_a_different_monitor() {
    let ratios = Ratios {
        x: 0.5,
        y: 0.5,
        width: 0.25,
        height: 0.5,
    };
    let small = Rect {
        x: 0,
        y: 0,
        width: 1000,
        height: 800,
    };

    let placed = from_ratios(ratios, small, MIN);

    assert_eq!(
        placed,
        Rect {
            x: 500,
            y: 400,
            width: 250,
            height: 400
        }
    );
}

#[test]
fn windows_are_pulled_back_inside_the_work_area() {
    // Sticking out to the right/bottom: stored ratios stay within 0..=1.
    let outside = Rect {
        x: 2000,
        y: 1000,
        width: 500,
        height: 400,
    };
    let ratios = to_ratios(outside, area());
    assert!(ratios.x + ratios.width <= 1.0 && ratios.y + ratios.height <= 1.0);

    // Ratios that no longer fit a smaller monitor still land fully inside it.
    let tiny = Rect {
        x: 0,
        y: 0,
        width: 400,
        height: 300,
    };
    let placed = from_ratios(
        Ratios {
            x: 0.9,
            y: 0.9,
            width: 0.5,
            height: 0.5,
        },
        tiny,
        MIN,
    );
    assert!(placed.x >= 0 && placed.x + placed.width as i32 <= 400);
    assert!(placed.y >= 0 && placed.y + placed.height as i32 <= 300);
}

#[test]
fn size_is_kept_between_the_minimum_and_the_work_area() {
    let too_small = from_ratios(
        Ratios {
            x: 0.0,
            y: 0.0,
            width: 0.01,
            height: 0.01,
        },
        area(),
        MIN,
    );
    assert_eq!((too_small.width, too_small.height), MIN);

    let too_big = from_ratios(
        Ratios {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        },
        area(),
        MIN,
    );
    assert_eq!((too_big.width, too_big.height), (2000, 1000));

    // On a monitor smaller than the minimum, the area wins so nothing overflows.
    let cramped = Rect {
        x: 0,
        y: 0,
        width: 150,
        height: 100,
    };
    let fit = from_ratios(
        Ratios {
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 0.5,
        },
        cramped,
        MIN,
    );
    assert_eq!((fit.width, fit.height), (150, 100));
}

#[test]
fn an_empty_work_area_does_not_panic_or_divide_by_zero() {
    let empty = Rect {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
    };
    let ratios = to_ratios(
        Rect {
            x: 5,
            y: 5,
            width: 100,
            height: 100,
        },
        empty,
    );
    assert_eq!(
        ratios,
        Ratios {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0
        }
    );
    assert_eq!(from_ratios(ratios, empty, MIN), empty);
}
