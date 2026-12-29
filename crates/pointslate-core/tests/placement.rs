//! How large the panel is and where it fits, and what the placement file may contain.

use pointslate_core::placement::{Corner, Grip, MAX_SIZE, Place, Placement, fit, full_size, size_at};

#[test]
fn the_panel_is_as_large_as_its_buttons_need() {
    assert_eq!([(1, 1), (3, 2), (6, 1), (1, 6)].map(|grid| full_size(grid, 16)), [(162, 124), (434, 222), (842, 124), (162, 614)]);
    assert_eq!([700, 1000, 1010, 3000].map(|scale| size_at(scale, (3, 2), 16)), [(304, 156), (434, 222), (439, 225), (1302, 666)]);
    assert_eq!([1001, 1002, 1003].map(|scale| size_at(scale, (3, 2), 16).0), [435, 435, 436], "no jumps in between");
}

#[test]
fn a_panel_that_does_not_fit_gets_smaller() {
    let screen = (1280, 800);
    assert_eq!([700, 1000, 2940].map(|scale| fit(scale, (3, 2), 16, screen)), [700, 1000, 2940]);
    assert_eq!(fit(3000, (3, 2), 16, screen), 2949, "by its width");
    assert_eq!(fit(1000, (1, 16), 16, screen), 501, "by its height, and below what the user could choose");
    assert_eq!((fit(1000, (3, 2), 16, (100, 50)), fit(1000, (3, 2), 16, (0, 0))), (250, 250), "nothing fits here");
    for grid in [(1, 1), (3, 2), (16, 16), (5, 9)] {
        for scale in 250..=3000 {
            let (width, height) = size_at(fit(scale, grid, 16, screen), grid, 16);
            assert!(width <= screen.0 && height <= screen.1, "{grid:?} at {scale}: {width}x{height}");
        }
    }
}

#[test]
fn only_the_corners_resize() {
    let size = full_size((3, 2), 16);
    let at = |x: i32, y: i32, scale| Grip::at((f64::from(x), f64::from(y)), scale, size_at(scale, (3, 2), 16));
    assert_eq!(at(3, 3, 1000), Some(Grip { left: true, top: true }));
    assert_eq!(at(size.0 - 3, 20, 1000), Some(Grip { left: false, top: true }));
    assert_eq!(at(20, size.1 - 3, 1000), Some(Grip { left: true, top: false }));
    assert_eq!(at(size.0 - 1, size.1 - 1, 1000), Some(Grip { left: false, top: false }));
    // The edges between them drag the panel.
    for (x, y) in [(1, 100), (size.0 - 1, 100), (200, 1), (200, size.1 - 1), (200, 100), (30, 2)] {
        assert_eq!(at(x, y, 1000), None, "{x},{y}");
    }
    assert_eq!((at(30, 30, 2000), at(20, 3, 700)), (Some(Grip { left: true, top: true }), None), "they are as large as the panel is");
    assert_eq!((Grip { left: true, top: false }.cursor(), Grip { left: false, top: false }.cursor()), ("nesw-resize", "nwse-resize"));
}

#[test]
fn pulling_a_corner_keeps_the_opposite_one_where_it_is() {
    let (grid, at, size, screen) = ((3, 2), (400, 300), (434, 222), (1280, 800));
    let pull = |left, top, by| Grip { left, top }.pull(by, (grid, 16), at, size, screen);
    assert_eq!(pull(false, false, (217.0, 111.0)), (1500, at));
    assert_eq!(pull(true, true, (-217.0, -111.0)), (1500, (834 - 651, 522 - 333)));
    assert_eq!(pull(true, false, (-217.0, 111.0)), (1500, (834 - 651, 300)));
    assert_eq!(pull(false, true, (217.0, -111.0)), (1500, (400, 522 - 333)));
    // Not smaller than its words can be read, and not off the screen.
    assert_eq!(pull(false, false, (-900.0, -500.0)), (700, at));
    assert_eq!(pull(true, true, (900.0, 500.0)), (700, (834 - 304, 522 - 156)));
    assert_eq!(pull(false, false, (5000.0, 5000.0)).0, 2027, "880 is what is left to the right");
    assert_eq!(pull(false, false, (0.0, 0.0)), (1000, at), "a click there changes nothing");
    assert_eq!(pull(false, false, (1.0, 1.0)).0, 1003, "it follows every pixel");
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
        for scale in [250, 700, 1000, 1376, 3000] {
            for screen in [None, Some("DP-1".to_owned()), Some("odd \"name\" \\ é".to_owned())] {
                let placement = Placement { place, scale, padding: 16, screen };
                assert_eq!(Placement::from_json(placement.to_json().as_bytes()), Some(placement));
            }
        }
    }
}

#[test]
fn older_files_still_count() {
    for shown in ["panel", "handle"] {
        let file = format!("{{\"version\":1,\"corner\":\"top-left\",\"size\":\"large\",\"shown\":\"{shown}\",\"screen\":\"DP-2\"}}\n");
        let want = Placement { place: Place::Corner(Corner::TopLeft), scale: 1260, padding: 16, screen: Some("DP-2".to_owned()) };
        assert_eq!(Placement::from_json(file.as_bytes()), Some(want));
        assert_eq!(Placement::from_json(file.replace("\"version\":1", "\"version\":2").as_bytes()), None);
    }
    let file = "{\"version\":2,\"x\":627,\"y\":140,\"size\":\"standard\",\"screen\":\"\"}\n";
    assert_eq!(
        Placement::from_json(file.as_bytes()),
        Some(Placement { place: Place::At(627, 140), scale: 1000, padding: 16, screen: None })
    );
    let file = file.replace("\"x\":627,\"y\":140", "\"corner\":\"bottom-right\"").replace("standard", "compact");
    assert_eq!(Placement::from_json(file.as_bytes()), Some(Placement { scale: 770, ..Placement::default() }));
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
        changed("\"version\":5", "\"version\":6"),
        changed("\"version\":5", "\"version\":3"),
        changed("\"version\":5", "\"version\":\"5\""),
        changed("\"corner\":\"bottom-right\"", "\"x\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":-1,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":1.5,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":99999999999,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":1,\"y\":1,\"corner\":\"top-left\""),
        changed("bottom-right", "middle"),
        changed("\"scale\":1000", "\"scale\":249"),
        changed("\"scale\":1000", "\"scale\":3001"),
        changed("\"scale\":1000", "\"scale\":\"large\""),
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

#[test]
fn the_space_around_the_buttons_is_the_users_choice() {
    assert_eq!([4, 16, 80].map(|padding| full_size((3, 2), padding)), [(410, 198), (434, 222), (562, 350)]);
    assert_eq!(size_at(500, (3, 2), 80), (281, 175), "it gets smaller with the rest");
    let wide = Placement { padding: 40, scale: 900, place: Place::At(5, 6), screen: None };
    assert_eq!(wide.to_json(), "{\"version\":5,\"x\":5,\"y\":6,\"scale\":900,\"padding\":40,\"screen\":\"\"}\n");
    assert_eq!(Placement::from_json(wide.to_json().as_bytes()), Some(wide.clone()));
    for bad in ["3", "81", "-4", "4.5", "\"16\""] {
        let file = wide.to_json().replace("\"padding\":40", &format!("\"padding\":{bad}"));
        assert_eq!(Placement::from_json(file.as_bytes()), None, "{bad}");
    }
    let before = Placement::from_json(br#"{"version":3,"x":5,"y":6,"scale":90,"screen":""}"#);
    assert_eq!(before, Some(Placement { padding: 16, ..wide }), "from before there was a choice");
}

#[test]
fn the_file_has_the_size_exactly_as_the_user_left_it() {
    for scale in [250, 1003, 2949, 3000] {
        for place in [Place::At(7, 8), Place::Corner(Corner::TopRight)] {
            let left = Placement { scale, place, ..Placement::default() };
            assert_eq!(Placement::from_json(left.to_json().as_bytes()), Some(left));
        }
    }
}

#[test]
fn the_whole_percents_of_version_4_still_count() {
    let file = br#"{"version":4,"x":5,"y":6,"scale":90,"padding":40,"screen":""}"#;
    assert_eq!(Placement::from_json(file), Some(Placement { padding: 40, scale: 900, place: Place::At(5, 6), screen: None }));
    let file = br#"{"version":4,"corner":"bottom-right","scale":300,"padding":16,"screen":""}"#;
    assert_eq!(Placement::from_json(file), Some(Placement { scale: 3000, ..Placement::default() }));
    for bad in [
        r#"{"version":4,"x":5,"y":6,"scale":900,"padding":40,"screen":""}"#,
        r#"{"version":5,"x":5,"y":6,"scale":90,"padding":40,"screen":""}"#,
    ] {
        assert_eq!(Placement::from_json(bad.as_bytes()), None, "the one's unit in the other's file");
    }
}
