//! A draft changes one button at a time, and never the panel it was made from.

use pointslate_core::edit::{Draft, PRESETS};
use pointslate_core::profile::{Action, Chord, Color, Icon, Key, Letter, Media, Profile, Reason, Text};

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
    let custom = Action::Chord(Chord { shift: true, key: Key::Letter(Letter::new('K').expect("a capital")) });
    draft.set_label(REOPEN, "Mine").expect("a fine label");
    draft.set_icon(REOPEN, Icon::Star);
    draft.set_color(REOPEN, Color::Rose);
    draft.set_action(REOPEN, custom);
    assert!(draft.is_changed());
    assert_eq!(draft.preset(REOPEN), None, "no preset has Ctrl+Shift+K");
    let changed = draft.finish().expect("it is still a panel");
    let (before, after) = (&panel.buttons()[REOPEN], &changed.buttons()[REOPEN]);
    assert_eq!((after.label.as_str(), after.icon, after.color, after.action), ("Mine", Icon::Star, Color::Rose, custom));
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
    assert_eq!(draft.buttons()[0].action, Action::Media(Media::Previous));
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
