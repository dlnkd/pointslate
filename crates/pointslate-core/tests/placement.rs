//! How large the panel is and where it fits, and what the placement file may contain.

use pointslate_core::placement::{Corner, Edges, MAX_SIZE, Place, Placement, fit, full_size, size_at};

#[test]
fn the_panel_is_as_large_as_its_buttons_need() {
    assert_eq!([(1, 1), (3, 2), (6, 1), (1, 6)].map(full_size), [(162, 124), (434, 222), (842, 124), (162, 614)]);
    assert_eq!([70, 100, 101, 300].map(|scale| size_at(scale, (3, 2))), [(304, 156), (434, 222), (439, 225), (1302, 666)]);
}

#[test]
fn a_panel_that_does_not_fit_gets_smaller() {
    let screen = (1280, 800);
    assert_eq!([70, 100, 294].map(|scale| fit(scale, (3, 2), screen)), [70, 100, 294]);
    assert_eq!(fit(300, (3, 2), screen), 294, "by its width");
    assert_eq!(fit(100, (1, 16), screen), 50, "by its height, and below what the user could choose");
    assert_eq!((fit(100, (3, 2), (100, 50)), fit(100, (3, 2), (0, 0))), (25, 25), "nothing fits here");
    for grid in [(1, 1), (3, 2), (16, 16), (5, 9)] {
        for scale in 25..=300 {
            let (width, height) = size_at(fit(scale, grid, screen), grid);
            assert!(width <= screen.0 && height <= screen.1, "{grid:?} at {scale}: {width}x{height}");
        }
    }
}

const PULL: Edges = Edges { left: false, right: false, top: false, bottom: false };

#[test]
fn every_edge_and_corner_can_be_taken_hold_of() {
    let size = full_size((3, 2));
    let at = |x: i32, y: i32, scale| Edges::at((f64::from(x), f64::from(y)), scale, size_at(scale, (3, 2)));
    assert_eq!(at(3, 100, 100), Some(Edges { left: true, ..PULL }));
    assert_eq!(at(size.0 - 3, 100, 100), Some(Edges { right: true, ..PULL }));
    assert_eq!(at(200, 3, 100), Some(Edges { top: true, ..PULL }));
    assert_eq!(at(200, size.1 - 3, 100), Some(Edges { bottom: true, ..PULL }));
    assert_eq!(at(3, 15, 100), Some(Edges { left: true, top: true, ..PULL }), "along the edge, near the corner");
    assert_eq!(at(size.0 - 15, size.1 - 3, 100), Some(Edges { right: true, bottom: true, ..PULL }));
    // Further in, the space around the buttons drags the panel. The buttons begin at 16.
    assert_eq!((at(10, 100, 100), at(12, 12, 100), at(200, 100, 100)), (None, None, None));
    assert_eq!((at(10, 100, 200), at(6, 100, 70)), (Some(Edges { left: true, ..PULL }), None), "it is as deep as the panel is large");
    assert_eq!(Edges { left: true, bottom: true, ..PULL }.cursor(), "nesw-resize");
}

#[test]
fn pulling_an_edge_keeps_the_other_side_where_it_is() {
    let (grid, at, size, screen) = ((3, 2), (400, 300), (434, 222), (1280, 800));
    let pull = |edges: Edges, by| edges.pull(by, grid, at, size, screen);
    assert_eq!(pull(Edges { right: true, ..PULL }, (434.0, 9.0)), (200, at));
    assert_eq!(pull(Edges { bottom: true, ..PULL }, (9.0, 111.0)), (150, at));
    assert_eq!(pull(Edges { right: true, bottom: true, ..PULL }, (217.0, 111.0)), (150, at));
    let (scale, to) = pull(Edges { left: true, ..PULL }, (-217.0, 0.0));
    assert_eq!((scale, to), (150, (834 - 651, 300)));
    let (scale, to) = pull(Edges { top: true, left: true, ..PULL }, (-217.0, -111.0));
    assert_eq!((scale, to), (150, (834 - 651, 522 - 333)));
    // Not smaller than its words can be read, and not off the screen.
    assert_eq!(pull(Edges { right: true, ..PULL }, (-900.0, 0.0)), (70, at));
    assert_eq!(pull(Edges { left: true, ..PULL }, (900.0, 0.0)), (70, (834 - 304, 300)));
    assert_eq!(pull(Edges { right: true, ..PULL }, (5000.0, 0.0)).0, 202, "880 is what is left to the right");
    let (_, to) = pull(Edges { left: true, ..PULL }, (-5000.0, 0.0));
    assert!((0..5).contains(&to.0) && to.1 == 300, "{to:?}");
    assert_eq!(pull(Edges { right: true, ..PULL }, (0.0, 0.0)), (100, at), "a click there changes nothing");
}

#[test]
fn all_of_the_panel_is_on_the_screen_wherever_it_was_put() {
    let (screen, panel) = ((1280, 800), (426, 312));
    assert_eq!(Place::At(100, 50).on(screen, panel), (100, 50), "where it was dragged to");
    assert_eq!(Place::At(0, 0).on(screen, panel), (0, 0), "right in the corner");
    assert_eq!(Place::At(5000, 5000).on(screen, panel), (854, 488), "from a larger screen");
    assert_eq!(Place::At(-9, -9).on(screen, panel), (0, 0), "dragged past the edge");
    assert_eq!(Place::At(300, 300).on((200, 100), panel), (0, 0), "a screen that is too small shows its top left");
    let corners = Corner::ALL.iter().map(|&corner| Place::Corner(corner).on(screen, panel));
    // Above the desktop's own panel at the bottom.
    assert_eq!(corners.collect::<Vec<_>>(), [(16, 16), (838, 16), (16, 416), (838, 416)]);
}

#[test]
fn every_placement_comes_back_from_its_file() {
    let corners = Corner::ALL.iter().map(|&corner| Place::Corner(corner));
    for place in corners.chain([Place::At(0, 0), Place::At(3014, 1128)]) {
        for scale in [25, 70, 100, 137, 300] {
            for screen in [None, Some("DP-1".to_owned()), Some("odd \"name\" \\ é".to_owned())] {
                let placement = Placement { place, scale, screen };
                assert_eq!(Placement::from_json(placement.to_json().as_bytes()), Some(placement));
            }
        }
    }
}

#[test]
fn older_files_still_count() {
    for shown in ["panel", "handle"] {
        let file = format!("{{\"version\":1,\"corner\":\"top-left\",\"size\":\"large\",\"shown\":\"{shown}\",\"screen\":\"DP-2\"}}\n");
        let want = Placement { place: Place::Corner(Corner::TopLeft), scale: 126, screen: Some("DP-2".to_owned()) };
        assert_eq!(Placement::from_json(file.as_bytes()), Some(want));
        assert_eq!(Placement::from_json(file.replace("\"version\":1", "\"version\":2").as_bytes()), None);
    }
    let file = "{\"version\":2,\"x\":627,\"y\":140,\"size\":\"standard\",\"screen\":\"\"}\n";
    assert_eq!(Placement::from_json(file.as_bytes()), Some(Placement { place: Place::At(627, 140), scale: 100, screen: None }));
    let file = file.replace("\"x\":627,\"y\":140", "\"corner\":\"bottom-right\"").replace("standard", "compact");
    assert_eq!(Placement::from_json(file.as_bytes()), Some(Placement { scale: 77, ..Placement::default() }));
}

#[test]
fn anything_else_is_refused() {
    let good = Placement::default().to_json();
    let changed = |from: &str, to: &str| {
        assert!(good.contains(from), "{from} is in the file");
        good.replace(from, to)
    };
    let bad = [
        String::new(),
        good[..good.len() / 2].to_owned(),
        good.clone() + "{}",
        "[]".to_owned(),
        "\0".repeat(good.len()),
        changed("\"version\":3", "\"version\":4"),
        changed("\"version\":3", "\"version\":2"),
        changed("\"version\":3", "\"version\":\"3\""),
        changed("\"corner\":\"bottom-right\"", "\"x\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":-1,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":1.5,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":99999999999,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":1,\"y\":1,\"corner\":\"top-left\""),
        changed("bottom-right", "middle"),
        changed("\"scale\":100", "\"scale\":24"),
        changed("\"scale\":100", "\"scale\":301"),
        changed("\"scale\":100", "\"scale\":\"large\""),
        changed("\"screen\":\"\"", "\"screen\":null"),
        changed("\"screen\":\"\"", "\"screen\":\"\\u202e\""),
        changed("\"screen\":\"\"", "\"screen\":\"\",\"more\":1"),
        changed("\"screen\":\"\"", "\"screen\":\"\",\"scale\":100"),
        changed(",\"screen\":\"\"", ""),
        good.clone() + &" ".repeat(MAX_SIZE),
    ];
    for file in bad {
        assert_eq!(Placement::from_json(file.as_bytes()), None, "{:?}", &file[..file.len().min(120)]);
    }
}
