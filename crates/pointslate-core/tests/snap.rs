//! Which edges of other windows a dragged panel goes to.

use pointslate_core::snap::{Area, REACH, snap};

const SIZE: (i32, i32) = (200, 100);
const WINDOW: Area = Area::new(500, 300, 400, 300);

fn to(at: (i32, i32), windows: &[Area]) -> (i32, i32) {
    snap(at, SIZE, windows, REACH)
}

#[test]
fn a_panel_near_an_edge_goes_to_it() {
    // Next to the window, on each side.
    assert_eq!(to((907, 400), &[WINDOW]), (900, 400), "right of it");
    assert_eq!(to((893, 400), &[WINDOW]), (900, 400), "also from the other side of the edge");
    assert_eq!(to((295, 400), &[WINDOW]), (300, 400), "left of it");
    assert_eq!(to((600, 192), &[WINDOW]), (600, 200), "above it");
    assert_eq!(to((600, 609), &[WINDOW]), (600, 600), "below it");
    // In line with it, on the inside.
    assert_eq!(to((506, 400), &[WINDOW]), (500, 400));
    assert_eq!(to((704, 496), &[WINDOW]), (700, 500), "in its corner");
    // Below it, and in line with its left side.
    assert_eq!(to((494, 605), &[WINDOW]), (500, 600));
}

#[test]
fn a_panel_that_is_not_near_stays_where_it_was_dragged() {
    assert_eq!(to((910, 400), &[WINDOW]), (900, 400), "just near enough");
    assert_eq!(to((911, 400), &[WINDOW]), (911, 400), "just too far");
    assert_eq!(to((600, 400), &[WINDOW]), (600, 400), "in the middle of it");
    assert_eq!(to((905, 50), &[WINDOW]), (905, 50), "the edge ends far below it");
    assert_eq!(to((905, 400), &[]), (905, 400), "there is no window");
}

#[test]
fn the_nearest_edge_counts() {
    let other = Area::new(910, 300, 200, 300);
    assert_eq!(to((903, 400), &[WINDOW, other]), (900, 400));
    assert_eq!(to((907, 400), &[WINDOW, other]), (910, 400));
    // Between two windows that leave just enough room, both edges are the same place.
    assert_eq!(to((904, 400), &[WINDOW, Area::new(1100, 0, 100, 900)]), (900, 400));
}

#[test]
fn an_edge_that_is_covered_does_not_count() {
    let over = Area::new(800, 200, 350, 500);
    assert_eq!(to((905, 400), &[over, WINDOW]), (905, 400), "it is behind the other window");
    assert_eq!(to((905, 400), &[WINDOW, over]), (900, 400), "it is in front of it");
    // Part of it can be seen beside the panel.
    let half = Area::new(800, 200, 350, 250);
    assert_eq!(to((905, 400), &[half, WINDOW]), (900, 400));
    // Two that cover it together, in any order.
    let rest = Area::new(850, 440, 300, 300);
    assert_eq!(to((905, 400), &[half, rest, WINDOW]), (905, 400));
    assert_eq!(to((905, 400), &[rest, half, WINDOW]), (905, 400));
    // A window that begins where the other one ends covers nothing of it.
    assert_eq!(to((905, 400), &[Area::new(900, 0, 300, 900), WINDOW]), (900, 400));
}

#[test]
fn numbers_that_no_screen_has_do_no_harm() {
    let huge = [Area::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX), Area::new(i32::MAX, i32::MAX, i32::MAX, i32::MAX)];
    assert_eq!(to((5000, 5000), &huge), (5000, 5000));
    assert_eq!(snap((i32::MIN, i32::MAX), SIZE, &huge[1..], REACH).0, i32::MIN);
}

#[test]
fn what_kwin_sends_is_read_and_nothing_else() {
    assert_eq!(Area::list("500,300,400,300 -1920,0,1920,1080"), [WINDOW, Area::new(-1920, 0, 1920, 1080)]);
    assert_eq!(Area::list(""), []);
    for bad in ["1,2,3", "1,2,3,4,5", "1,2,0,4", "1,2,3,-4", "1.5,2,3,4", "a,b,c,d", ",,,", "99999999999,1,1,1", "NaN,1,1,1"] {
        assert_eq!(Area::list(&format!("{bad} 500,300,400,300")), [WINDOW], "{bad}");
    }
    assert_eq!(Area::list(&"1,2,3,4 ".repeat(5000)).len(), 200);
}
