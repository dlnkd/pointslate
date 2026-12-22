//! Which size fits where, and what the placement file may contain.

use pointslate_core::placement::{Corner, MAX_SIZE, Placement, Shown, Size};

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
fn every_placement_comes_back_from_its_file() {
    for &corner in Corner::ALL {
        for &size in Size::ALL {
            for &shown in Shown::ALL {
                for screen in [None, Some("DP-1".to_owned()), Some("odd \"name\" \\ é".to_owned())] {
                    let placement = Placement { corner, size, shown, screen };
                    assert_eq!(Placement::from_json(placement.to_json().as_bytes()), Some(placement));
                }
            }
        }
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
        changed("\"version\":1", "\"version\":2"),
        changed("\"version\":1", "\"version\":\"1\""),
        changed("bottom-right", "middle"),
        changed("standard", "huge"),
        changed("\"panel\"", "true"),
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
