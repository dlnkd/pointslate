//! A panel as a file to pass on: the kit's format and nothing else, and the same file for the same panel.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use pointslate_core::edit::Draft;
use pointslate_core::profile::{MAX_BUTTONS, MAX_SIZE, Profile, Slot};
use serde_json::{Value, json};

fn spec(file: &str) -> Vec<u8> {
    fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/kit/spec").join(file)).expect("the kit has it")
}

fn value(json: &[u8]) -> Value {
    serde_json::from_slice(json).expect("it is JSON")
}

fn keys(value: &Value) -> BTreeSet<&str> {
    value.as_object().expect("an object").keys().map(String::as_str).collect()
}

#[test]
fn both_examples_come_back_as_they_went() {
    for (panel, file) in [(Profile::browser(), "examples/valid-browser.json"), (Profile::listening(), "examples/valid-listening.json")] {
        let exported = panel.portable();
        // The same fields with the same content, and the buttons in the same order, as the kit's own file.
        assert_eq!(value(exported.as_bytes()), value(&spec(file)), "{file}");
        // Read again, it is the same panel: every button is where it was, looks as it did and does what it did.
        let back = Profile::from_json(exported.as_bytes()).expect("what is written can be read");
        assert_eq!(back, panel, "{file}");
        // And a second trip changes nothing, down to the byte.
        assert_eq!(back.portable(), exported, "{file}");
    }
}

#[test]
fn the_same_panel_is_the_same_file_however_it_was_put_together() {
    // New tab and Next tab change places. Inside, the buttons are still in the order they were made in.
    let mut draft = Draft::new(&Profile::browser());
    draft.move_to(0, Slot::at(1, 3).expect("a place")).expect("the two can swap");
    let swapped = draft.finish().expect("a panel");
    assert_eq!(swapped.buttons().iter().map(|button| button.slot.number(3)).collect::<Vec<_>>(), [1, 0, 2, 3, 4, 5]);
    let exported = swapped.portable();
    let slots: Vec<_> =
        value(exported.as_bytes())["buttons"].as_array().expect("a list").iter().map(|button| button["slot"].as_i64()).collect();
    assert_eq!(slots, (0..6).map(Some).collect::<Vec<_>>(), "in the order of their places");
    // The same panel from its file has them in that order inside too. It is the same file.
    let read = Profile::from_json(exported.as_bytes()).expect("what is written can be read");
    assert_ne!(read, swapped, "not the same inside");
    assert_eq!(read.portable(), exported);
    assert_eq!(swapped.portable(), exported, "and the same every time");
    // Nothing about the panel changed by that: each button is as it was.
    for button in swapped.buttons() {
        assert!(read.buttons().contains(button), "{}", button.label.as_str());
    }
    // Swapped back, it is the Browser panel's file again.
    let mut draft = Draft::new(&read);
    draft.move_to(0, Slot::at(1, 3).expect("a place")).expect("the two can swap");
    assert_eq!(draft.finish().expect("a panel").portable(), Profile::browser().portable());
}

#[test]
fn the_file_has_the_fields_of_the_format_and_no_others() {
    let schema = value(&spec("panel.schema.json"));
    for panel in [Profile::browser(), Profile::listening()] {
        let file = value(panel.portable().as_bytes());
        assert_eq!(keys(&file), keys(&schema["properties"]), "what the kit's schema has for a panel");
        assert_eq!(keys(&file), BTreeSet::from(["version", "name", "grid", "buttons"]));
        assert_eq!((&file["version"], keys(&file["grid"])), (&json!(1), BTreeSet::from(["columns", "rows"])));
        for button in file["buttons"].as_array().expect("a list") {
            assert_eq!(keys(button), BTreeSet::from(["id", "slot", "span", "label", "icon", "color", "action"]));
            let action = &button["action"];
            match action["type"].as_str() {
                Some("chord") => assert_eq!(keys(action), BTreeSet::from(["type", "keys"])),
                Some("media") => assert_eq!(keys(action), BTreeSet::from(["type", "command"])),
                other => panic!("{other:?}"),
            }
        }
    }
}

#[test]
fn a_larger_panel_is_a_file_of_version_3() {
    let mut draft = Draft::new(&Profile::browser());
    assert!(draft.set_columns(6));
    let panel = draft.finish().expect("a panel");
    let file = value(panel.portable().as_bytes());
    assert_eq!((&file["version"], &file["grid"]), (&json!(3), &json!({ "columns": 6, "rows": 1 })));
    assert_eq!(Profile::from_json(panel.portable().as_bytes()), Ok(panel));
    // With a third row too.
    let mut draft = Draft::new(&Profile::browser());
    draft.move_to(5, Slot::new(2, 2).expect("a place")).expect("it is empty");
    let file = value(draft.finish().expect("a panel").portable().as_bytes());
    assert_eq!((&file["version"], &file["grid"], &file["buttons"][5]["slot"]), (&json!(3), &json!({ "columns": 3, "rows": 3 }), &json!(8)));
}

#[test]
fn the_longest_names_and_labels_still_make_a_file_that_can_be_read() {
    let mut file = value(&spec("examples/valid-browser.json"));
    file["name"] = json!("🎵".repeat(32));
    for button in file["buttons"].as_array_mut().expect("a list") {
        button["label"] = json!("🎵".repeat(18));
        button["id"] = json!(format!("{}{}", button["id"].as_str().expect("text"), "x".repeat(20)));
    }
    let panel = Profile::from_json(file.to_string().as_bytes()).expect("all of it is allowed");
    let exported = panel.portable();
    assert!(exported.len() <= MAX_SIZE, "{} bytes", exported.len());
    assert_eq!(Profile::from_json(exported.as_bytes()), Ok(panel));
    // And the largest panel.
    let button = file["buttons"][1].clone();
    let many = (0..MAX_BUTTONS).map(|at| {
        let mut button = button.clone();
        button["slot"] = json!(at);
        button["id"] = json!(format!("{}{at:03}", "x".repeat(29)));
        button
    });
    (file["version"], file["grid"], file["buttons"]) = (json!(3), json!({ "columns": 16, "rows": 16 }), many.collect());
    let panel = Profile::from_json(file.to_string().as_bytes()).expect("all of it is allowed");
    assert!(panel.portable().len() <= MAX_SIZE, "{} bytes", panel.portable().len());
}
