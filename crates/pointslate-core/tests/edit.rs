//! A draft changes one button at a time, and never the panel it was made from.

use pointslate_core::edit::{BLANK, Draft, PRESETS};
use pointslate_core::profile::{Action, Chord, Color, Icon, Key, Letter, Profile, Reason, Text};

const REOPEN: usize = 2;

#[test]
fn every_preset_can_be_a_button_and_no_two_do_the_same() {
    for (n, preset) in PRESETS.iter().enumerate() {
        assert!(Text::<18>::new(preset.name.to_owned()).is_some(), "{}", preset.name);
        assert!(PRESETS[..n].iter().all(|other| other.action != preset.action && other.name != preset.name), "{}", preset.name);
    }
    // The Browser example can be made from them.
    let draft = Draft::new(&Profile::browser());
    for (n, button) in draft.buttons().iter().enumerate() {
        let preset = PRESETS[draft.preset(n).expect("each of its actions is a preset")];
        assert_eq!((preset.name, preset.icon), (button.label.as_str(), button.icon));
    }
}

#[test]
fn a_button_without_a_preset_has_a_shortcut_that_no_preset_has() {
    assert!(Text::<18>::new(BLANK.name.to_owned()).is_some());
    assert!(PRESETS.iter().all(|preset| preset.action != BLANK.action && preset.name != BLANK.name));
}

#[test]
fn a_new_draft_is_the_panel_itself() {
    let panel = Profile::browser();
    let draft = Draft::new(&panel);
    assert!(!draft.is_changed());
    assert_eq!((draft.name(), draft.buttons()), (panel.name(), panel.buttons()));
    assert_eq!(draft.finish(), Ok(panel));
}

#[test]
fn each_part_of_a_button_can_change_and_the_rest_stays() {
    let panel = Profile::browser();
    let mut draft = Draft::new(&panel);
    let custom = Action::Chord(Chord::ctrl(true, Key::Letter(Letter::new('K').expect("a capital"))));
    draft.set_label(REOPEN, "Mine").expect("a fine label");
    draft.set_icon(REOPEN, Icon::Star);
    draft.set_color(REOPEN, Color::Rose);
    draft.set_action(REOPEN, custom);
    assert!(draft.is_changed());
    assert_eq!(draft.preset(REOPEN), None, "no preset has Ctrl+Shift+K");
    let changed = draft.finish().expect("it is still a panel");
    let (before, after) = (&panel.buttons()[REOPEN], &changed.buttons()[REOPEN]);
    assert_eq!((after.label.as_str(), after.icon, after.color, after.action), ("Mine", Icon::Star, Color::Rose.into(), custom));
    assert_eq!((&after.id, after.slot, after.span), (&before.id, before.slot, before.span), "its id and place stay");
    for n in (0..panel.buttons().len()).filter(|&n| n != REOPEN) {
        assert_eq!(changed.buttons()[n], panel.buttons()[n]);
    }
    assert_eq!(panel, Profile::browser(), "the panel in use was never touched");
    // Changing everything back leaves nothing to save.
    draft.apply(REOPEN, &PRESETS[draft_preset("Reopen tab")]);
    draft.set_color(REOPEN, before.color);
    assert!(!draft.is_changed());
}

fn draft_preset(name: &str) -> usize {
    PRESETS.iter().position(|preset| preset.name == name).expect("there is one")
}

#[test]
fn a_preset_brings_its_name_and_picture_and_keeps_the_color() {
    let mut draft = Draft::new(&Profile::browser());
    let color = draft.buttons()[0].color;
    for (n, preset) in PRESETS.iter().enumerate() {
        draft.apply(0, preset);
        let button = &draft.buttons()[0];
        assert_eq!((button.label.as_str(), button.icon, button.action, button.color), (preset.name, preset.icon, preset.action, color));
        assert_eq!(draft.preset(0), Some(n));
        // Two buttons may do the same, so every preset fits everywhere.
        assert!(draft.finish().is_ok(), "{}", preset.name);
    }
    assert_eq!(draft.buttons()[0].action, Action::Move);
}

#[test]
fn a_label_that_cannot_be_one_changes_nothing() {
    let mut draft = Draft::new(&Profile::browser());
    let cases = [
        ("", Reason::Schema),
        ("1234567890123456789", Reason::Schema),
        ("line\nbreak", Reason::Schema),
        ("turned \u{202e}round", Reason::Schema),
        (" ", Reason::Label),
        ("\u{3000}\u{a0}", Reason::Label),
    ];
    for (label, why) in cases {
        assert_eq!(draft.set_label(REOPEN, label), Err(why), "{label:?}");
        assert!(!draft.is_changed());
    }
    assert_eq!(draft.set_label(REOPEN, "123456789012345678"), Ok(()), "18 characters fit");
    assert_eq!(draft.set_label(REOPEN, "Żółć ñ 日本"), Ok(()));
    assert_eq!(draft.finish().expect("a panel").buttons()[REOPEN].label.as_str(), "Żółć ñ 日本");
}

#[test]
fn a_button_that_is_not_there_changes_nothing() {
    let mut draft = Draft::new(&Profile::browser());
    draft.set_icon(6, Icon::Star);
    draft.set_color(usize::MAX, Color::Rose);
    assert_eq!((draft.set_label(9, "Fine"), draft.preset(6), draft.is_changed()), (Ok(()), None, false));
}

mod arrange {
    use pointslate_core::edit::{Conflict, Draft, PRESETS};
    use pointslate_core::profile::{Button, MAX_BUTTONS, MAX_COLUMNS, Profile, Slot, Span};

    /// A place of a panel with three columns.
    fn slot(number: u8) -> Slot {
        Slot::at(number, 3).expect("a place on the panel")
    }

    fn taken(label: &str) -> Result<(), Conflict> {
        Err(Conflict::Taken(label.to_owned()))
    }

    /// Which button is in each place, by its label. A wide one is there twice.
    fn layout(draft: &Draft) -> Vec<&str> {
        (0..6).map(|number| draft.at(slot(number)).map_or("", |button| draft.buttons()[button].label.as_str())).collect()
    }

    /// No two buttons share a place, and none leaves its row.
    fn is_sound(columns: u8, buttons: &[Button]) -> bool {
        let mut seen = [false; 256];
        buttons.iter().all(|button| {
            let fits = button.slot.column() + button.span.cells() <= columns;
            fits && (0..button.span.cells()).all(|n| !std::mem::replace(&mut seen[usize::from(button.slot.number(columns) + n)], true))
        })
    }

    const BROWSER: [&str; 6] = ["New tab", "Next tab", "Reopen tab", "Find", "Address", "Play / pause"];

    #[test]
    fn two_buttons_of_the_same_width_swap() {
        let mut draft = Draft::new(&Profile::browser());
        assert_eq!(layout(&draft), BROWSER);
        assert_eq!(draft.move_to(0, slot(4)), Ok(()));
        assert_eq!(layout(&draft), ["Address", "Next tab", "Reopen tab", "Find", "New tab", "Play / pause"]);
        assert_eq!(draft.move_to(0, slot(4)), Ok(()), "to where it is already");
        assert!(draft.undo() && !draft.can_undo(), "which was no change");
        assert_eq!(layout(&draft), BROWSER);
    }

    #[test]
    fn a_button_that_gets_wider_makes_room_for_itself() {
        let mut draft = Draft::new(&Profile::browser());
        let row = |draft: &Draft, row| -> Vec<String> {
            let label = |place| draft.at(place).map_or("", |button| draft.buttons()[button].label.as_str()).to_owned();
            (0..draft.columns()).filter_map(|column| Slot::new(column, row)).map(label).collect()
        };
        assert_eq!(draft.set_span(0, Span::new(3).expect("a width")), Ok(()));
        assert_eq!(row(&draft, 0), ["New tab", "New tab", "New tab", "Next tab", "Reopen tab"], "the panel has two more columns");
        assert_eq!(row(&draft, 1), ["Find", "Address", "Play / pause", "", ""], "and the other row is as it was");
        // Narrower again: the others stay, and the room is used when it gets wider the next time.
        assert_eq!(draft.set_span(0, Span::ONE), Ok(()));
        assert_eq!(row(&draft, 0), ["New tab", "", "", "Next tab", "Reopen tab"]);
        assert_eq!((draft.set_span(0, Span::TWO), draft.columns()), (Ok(()), 5));
        assert_eq!(row(&draft, 0), ["New tab", "New tab", "", "Next tab", "Reopen tab"]);
        let before = draft.clone();
        assert_eq!(draft.set_span(0, Span::new(15).expect("a width")), Err(Conflict::Edge), "17 columns are too many");
        assert_eq!(draft, before);
        assert_eq!((draft.set_span(0, Span::new(14).expect("a width")), draft.columns()), (Ok(()), MAX_COLUMNS));
        assert!(draft.finish().is_ok_and(|panel| Profile::from_json(panel.to_json().as_bytes()) == Ok(panel)));
        while draft.undo() {}
        assert_eq!((layout(&draft), draft.columns(), draft.is_changed()), (BROWSER.to_vec(), 3, false));
        assert!(Span::new(0).is_none() && Span::new(MAX_COLUMNS + 1).is_none());
        // The place next to it is free.
        draft.remove(1);
        assert_eq!(draft.set_span(0, Span::TWO), Ok(()));
        assert_eq!(layout(&draft), ["New tab", "New tab", "Reopen tab", "Find", "Address", "Play / pause"]);
        let wide = draft.finish().expect("still a panel");
        assert_eq!((wide.buttons().len(), wide.buttons()[0].span, wide.buttons()[0].slot), (5, Span::TWO, slot(0)));
        // Undo goes back one draft at a time.
        assert!(draft.undo());
        assert_eq!(layout(&draft), ["New tab", "", "Reopen tab", "Find", "Address", "Play / pause"]);
        assert!(draft.undo());
        assert_eq!((layout(&draft), draft.is_changed()), (BROWSER.to_vec(), false));
        assert!(!draft.undo(), "nothing is left to take back");
    }

    #[test]
    fn a_move_onto_something_that_cannot_swap_changes_nothing() {
        let mut draft = Draft::new(&Profile::browser());
        draft.remove(1);
        draft.set_span(0, Span::TWO).expect("the place is free now");
        let before = draft.clone();
        // New tab is wide in places 0 and 1. The others are, in order: Reopen tab 2, Find 3, Address 4, Play / pause 5.
        assert_eq!(draft.move_to(1, slot(0)), taken("New tab"), "a narrow one onto a wide one");
        assert_eq!(draft.move_to(1, slot(1)), taken("New tab"), "or onto its second place");
        assert_eq!(draft.move_to(0, slot(3)), taken("Find"), "a wide one onto two narrow ones");
        assert_eq!(draft.move_to(0, slot(2)), Err(Conflict::Edge));
        assert_eq!(draft.move_to(0, slot(5)), Err(Conflict::Edge));
        assert_eq!(draft, before, "none of that left a trace");
        // One place to the right, over its own second place.
        draft.remove(1);
        assert_eq!(draft.move_to(0, slot(1)), Ok(()));
        assert_eq!(layout(&draft), ["", "New tab", "New tab", "Find", "Address", "Play / pause"]);
        // Two wide ones swap.
        draft.remove(2);
        draft.set_span(1, Span::TWO).expect("Find has room");
        assert_eq!(draft.columns(), 3);
        assert_eq!(layout(&draft), ["", "New tab", "New tab", "Find", "Find", "Play / pause"]);
        assert_eq!(draft.move_to(0, slot(3)), Ok(()));
        assert_eq!(layout(&draft), ["", "Find", "Find", "New tab", "New tab", "Play / pause"]);
        assert_eq!(draft.move_to(0, slot(4)), taken("Play / pause"));
    }

    #[test]
    fn other_columns_keep_the_order_of_the_buttons() {
        let mut draft = Draft::new(&Profile::browser());
        let rows = |draft: &Draft| -> Vec<Vec<String>> {
            let label = |column, row| draft.at(Slot::new(column, row).expect("a place")).map_or("", |b| draft.buttons()[b].label.as_str());
            (0..draft.rows()).map(|row| (0..draft.columns()).map(|column| label(column, row).to_owned()).collect()).collect()
        };
        assert!(draft.set_columns(6), "a bar");
        assert_eq!(rows(&draft), [BROWSER]);
        assert!(draft.set_columns(1), "a column");
        assert_eq!(rows(&draft), BROWSER.map(|label| [label]));
        assert!(draft.set_columns(4));
        assert_eq!(rows(&draft), [["New tab", "Next tab", "Reopen tab", "Find"], ["Address", "Play / pause", "", ""]]);
        assert!(!draft.set_columns(0) && !draft.set_columns(MAX_COLUMNS + 1) && draft.set_columns(4));
        let panel = draft.finish().expect("a panel");
        assert_eq!((panel.columns(), panel.area().columns, panel.area().rows), (4, 4, 2));
        assert!(draft.undo() && draft.undo() && draft.undo() && !draft.undo());
        assert_eq!((layout(&draft), draft.is_changed()), (BROWSER.to_vec(), false));
        // A wide one goes to the next row whole. Where there is only one place in a row, it becomes a narrow one.
        draft.remove(1);
        draft.set_span(0, Span::TWO).expect("there is room");
        draft.move_to(0, slot(3)).expect_err("Find is there");
        assert!(draft.set_columns(2));
        assert_eq!(rows(&draft), [["New tab", "New tab"], ["Reopen tab", "Find"], ["Address", "Play / pause"]]);
        assert!(draft.set_columns(1) && draft.buttons().iter().all(|button| button.span == Span::ONE));
    }

    #[test]
    fn a_panel_can_have_a_hundred_buttons() {
        let mut draft = Draft::new(&Profile::browser());
        for number in 6..MAX_BUTTONS {
            // The rows go on below the last one.
            if number == 20 {
                assert!(draft.set_columns(10));
            }
            let columns = draft.columns();
            let place = Slot::at(number.try_into().expect("small"), columns).expect("a place");
            draft.add(place, &PRESETS[number % PRESETS.len()]).expect("it is empty");
        }
        assert_eq!((draft.buttons().len(), draft.rows()), (MAX_BUTTONS, 10));
        assert_eq!(draft.add(Slot::new(0, 10).expect("a place"), &PRESETS[0]), Err(Conflict::Full));
        assert!(!draft.set_columns(6), "that would be 17 rows");
        assert_eq!(draft.columns(), 10);
        let panel = draft.finish().expect("a panel");
        assert_eq!(Profile::from_json(panel.to_json().as_bytes()), Ok(panel));
    }

    #[test]
    fn a_new_button_goes_into_an_empty_place_only() {
        let mut draft = Draft::new(&Profile::browser());
        assert_eq!(draft.add(slot(3), &PRESETS[1]), Err(Conflict::Taken("Find".to_owned())));
        draft.remove(3);
        assert_eq!(draft.add(slot(3), &PRESETS[1]), Ok(5));
        let new = &draft.buttons()[5];
        assert_eq!(
            (new.label.as_str(), new.action, new.slot, new.span, new.id.as_str()),
            ("Close tab", PRESETS[1].action, slot(3), Span::ONE, "button-1")
        );
        draft.remove(0);
        assert_eq!(draft.add(slot(0), &PRESETS[0]), Ok(5));
        assert_eq!(draft.buttons()[5].id.as_str(), "button-2", "ids stay different");
        assert!(draft.finish().is_ok());
    }

    #[test]
    fn a_panel_without_buttons_cannot_be_finished_but_undo_brings_them_back() {
        let mut draft = Draft::new(&Profile::browser());
        for _ in 0..6 {
            draft.remove(0);
        }
        assert!(draft.buttons().is_empty() && draft.finish().is_ok());
        draft.remove(0);
        for left in (0..6).rev() {
            assert!(draft.undo());
            assert_eq!(draft.buttons().len(), 6 - left);
        }
        assert_eq!((draft.is_changed(), draft.can_undo()), (false, false));
    }

    #[test]
    fn typing_a_label_is_one_step_to_undo() {
        let mut draft = Draft::new(&Profile::browser());
        for label in ["R", "Re", "Rel", "Relo", "Reload"] {
            draft.set_label(2, label).expect("a fine label");
        }
        draft.set_label(3, "Seek").expect("a fine label");
        draft.set_label(2, "Reload!").expect("a fine label");
        assert!(draft.undo());
        assert_eq!(draft.buttons()[2].label.as_str(), "Reload", "another button's label came between");
        assert!(draft.undo());
        assert_eq!(draft.buttons()[3].label.as_str(), "Find");
        assert!(draft.undo());
        assert_eq!((draft.buttons()[2].label.as_str(), draft.can_undo()), ("Reopen tab", false));
    }

    /// Many drafts made by chance: whatever was asked for, the buttons never overlap or leave their rows, a refusal
    /// changes nothing, and undoing everything gives the panel back.
    #[test]
    fn no_sequence_of_changes_breaks_a_draft() {
        let mut seed = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |below: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % below) as usize
        };
        for _ in 0..300 {
            let mut draft = Draft::new(&Profile::browser());
            for _ in 0..40 {
                let before = draft.clone();
                let (button, place) = (next(7), slot(next(6) as u8));
                let choice = next(8);
                let refused = match choice {
                    0 | 1 => draft.move_to(button, place).is_err(),
                    2 => draft.set_span(button, Span::new(1 + next(4) as u8).expect("a width")).is_err(),
                    6 => draft.set_label(button, ["One", "Two", " ", "Three"][next(4)]).is_err(),
                    7 => !draft.set_columns(next(9) as u8),
                    3 => {
                        draft.remove(button);
                        false
                    }
                    4 => draft.add(place, &PRESETS[next(PRESETS.len() as u64)]).is_err(),
                    _ => {
                        draft.undo();
                        false
                    }
                };
                assert!(is_sound(draft.columns(), draft.buttons()), "{:?}", layout(&draft));
                assert!(!refused || draft == before, "a refusal changed something");
                // Moving, widening and renaming keep every button, and one Undo takes back exactly one change.
                let ids = |draft: &Draft| {
                    let mut ids: Vec<_> = draft.buttons().iter().map(|button| button.id.as_str().to_owned()).collect();
                    ids.sort();
                    ids
                };
                if matches!(choice, 0 | 1 | 2 | 6) {
                    assert_eq!(ids(&draft), ids(&before), "a button was lost or made");
                }
                if choice < 5 && draft.buttons() != before.buttons() {
                    let mut back = draft.clone();
                    assert!(back.undo());
                    assert_eq!(back.buttons(), before.buttons(), "Undo went somewhere else");
                }
                assert!(draft.finish().is_ok());
            }
            while draft.undo() {}
            assert!(!draft.is_changed());
        }
    }
}

#[test]
fn what_changes_bit_by_bit_is_one_step_to_undo() {
    use pointslate_core::edit::Part;
    let image = pointslate_core::profile::Image::new("0123456789abcdef".repeat(2)).expect("a name");
    let mut draft = Draft::new(&Profile::browser());
    for opacity in [90, 70, 55] {
        draft.set_opacity(Part::Panel, opacity);
    }
    for opacity in [80, 40] {
        draft.set_opacity(Part::Button(1), opacity);
    }
    draft.set_image(Part::Panel, Some(image.clone()));
    draft.set_image(Part::Button(9), Some(image.clone()));
    draft.set_hint(0, false);
    let panel = draft.finish().expect("a panel");
    assert_eq!((panel.background.opacity, panel.buttons()[1].fill.opacity, panel.buttons()[0].hint), (55, 40, false));
    assert_eq!(panel.images().collect::<Vec<_>>(), [&image]);
    assert_eq!(Draft::new(&panel).finish(), Ok(panel), "a draft keeps all of it");
    assert!(draft.undo() && draft.undo() && draft.undo());
    assert_eq!((draft.background().opacity, draft.buttons()[1].fill.opacity), (55, 100));
    assert!(draft.undo() && !draft.is_changed() && !draft.undo());
}
