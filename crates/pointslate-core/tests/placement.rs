//! Which size fits where, and what the placement file may contain.

use pointslate_core::placement::{Corner, MAX_SIZE, Place, Placement, Size};

#[test]
fn the_sizes_are_those_of_the_spec() {
    assert_eq!(
        Size::ALL.iter().map(|size| (size.tile(), size.gap())).collect::<Vec<_>>(),
        [((100, 72), 6), ((130, 92), 6), ((164, 116), 8)]
    );
    assert_eq!(Size::ALL.iter().map(|size| size.panel()).collect::<Vec<_>>(), [(336, 268), (426, 312), (532, 380)]);
}

#[test]
fn a_panel_that_does_not_fit_steps_down() {
    use Size::{Compact, Large, Standard};
    // The screen of the test VM at 100%, 150% and 200%, and the same turned on its side.
    let cases = [
        ((1280, 800), [Compact, Standard, Large]),
        ((853, 533), [Compact, Standard, Large]),
        ((640, 400), [Compact, Standard, Standard]),
        ((800, 1280), [Compact, Standard, Large]),
        ((400, 640), [Compact, Compact, Compact]),
        // One pixel less than Standard needs, each way.
        ((457, 1000), [Compact, Compact, Compact]),
        ((1000, 399), [Compact, Compact, Compact]),
        // Nothing fits here.
        ((200, 100), [Compact, Compact, Compact]),
        ((0, 0), [Compact, Compact, Compact]),
    ];
    for (screen, want) in cases {
        assert_eq!([Compact, Standard, Large].map(|size| size.fit(screen)), want, "on {screen:?}");
    }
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
        for &size in Size::ALL {
            for screen in [None, Some("DP-1".to_owned()), Some("odd \"name\" \\ é".to_owned())] {
                let placement = Placement { place, size, screen };
                assert_eq!(Placement::from_json(placement.to_json().as_bytes()), Some(placement));
            }
        }
    }
}

#[test]
fn the_file_of_0_1_0_still_counts() {
    for shown in ["panel", "handle"] {
        let file = format!("{{\"version\":1,\"corner\":\"top-left\",\"size\":\"large\",\"shown\":\"{shown}\",\"screen\":\"DP-2\"}}\n");
        let want = Placement { place: Place::Corner(Corner::TopLeft), size: Size::Large, screen: Some("DP-2".to_owned()) };
        assert_eq!(Placement::from_json(file.as_bytes()), Some(want));
        assert_eq!(Placement::from_json(file.replace("\"version\":1", "\"version\":2").as_bytes()), None);
    }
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
        changed("\"version\":2", "\"version\":3"),
        changed("\"version\":2", "\"version\":1"),
        changed("\"version\":2", "\"version\":\"2\""),
        changed("\"corner\":\"bottom-right\"", "\"x\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":-1,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":1.5,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":99999999999,\"y\":1"),
        changed("\"corner\":\"bottom-right\"", "\"x\":1,\"y\":1,\"corner\":\"top-left\""),
        changed("bottom-right", "middle"),
        changed("standard", "huge"),
        changed("\"screen\":\"\"", "\"screen\":null"),
        changed("\"screen\":\"\"", "\"screen\":\"\\u202e\""),
        changed("\"screen\":\"\"", "\"screen\":\"\",\"more\":1"),
        changed("\"screen\":\"\"", "\"screen\":\"\",\"size\":\"large\""),
        changed(",\"screen\":\"\"", ""),
        good.clone() + &" ".repeat(MAX_SIZE),
    ];
    for file in bad {
        assert_eq!(Placement::from_json(file.as_bytes()), None, "{:?}", &file[..file.len().min(120)]);
    }
}
