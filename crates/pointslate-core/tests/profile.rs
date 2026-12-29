//! The file format, checked against the kit's schema, examples and expected results in `docs/format`.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;

use pointslate_core::profile::{
    Action, Chord, Color, Icon, Key, Letter, MAX_SIZE, META, Media, Paint, Profile, Reason, Refusal, Rgb, Slot, Span,
};
use serde_json::{Value, json};

fn spec(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/format").join(file)
}

fn parse(file: &str) -> Value {
    serde_json::from_slice(&fs::read(spec(file)).expect("the kit has it")).expect("it is JSON")
}

fn verdict(bytes: &[u8]) -> &'static str {
    Profile::from_json(bytes).map_or_else(|refusal| refusal.reason.code(), |_| "ok")
}

fn refusal(value: &Value) -> Refusal {
    Profile::from_json(value.to_string().as_bytes()).expect_err("this isn't a panel")
}

fn browser() -> Value {
    parse("examples/valid-browser.json")
}

/// The Browser example with one value changed.
fn with(path: &str, value: Value) -> Value {
    let mut panel = browser();
    *panel.pointer_mut(path).expect("the example has it") = value;
    panel
}

fn chord(shift: bool, letter: char) -> Action {
    Action::Chord(Chord::ctrl(shift, Key::Letter(Letter::new(letter).expect("a capital"))))
}

#[test]
fn every_example_gives_the_expected_result() {
    let expected = parse("expected.json");
    let expected = expected.as_object().expect("names and results");
    let examples: BTreeSet<String> = fs::read_dir(spec("examples"))
        .expect("the kit has examples")
        .map(|file| file.expect("it can be listed").file_name().into_string().expect("a plain name"))
        .collect();
    assert_eq!(examples, expected.keys().cloned().collect());
    assert_eq!(expected.len(), 12);
    for (name, want) in expected {
        assert_eq!(verdict(&fs::read(spec("examples").join(name)).expect("it was listed")), want, "{name}");
    }
}

#[test]
fn the_browser_preset_is_the_kits_example() {
    let example = fs::read(spec("examples/valid-browser.json")).expect("the kit has it");
    assert_eq!(Profile::browser(), Profile::from_json(&example).expect("it is valid"));
}

#[test]
fn the_listening_preset_is_the_kits_example() {
    let example = fs::read(spec("examples/valid-listening.json")).expect("the kit has it");
    let listening = Profile::listening();
    assert_eq!(listening, Profile::from_json(&example).expect("it is valid"));
    assert_eq!(listening.name(), "Listening");
    assert!(listening.buttons().iter().all(|button| matches!(button.action, Action::Media(_))));
}

#[test]
fn raw_input_is_refused_like_the_kit_does() {
    assert_eq!(verdict(br#"{"version":1,"version":1}"#), "duplicate-key");
    assert_eq!(verdict(&[b'x'; MAX_SIZE + 1]), "size");
    assert_eq!(verdict(br#"{"version":"#), "json");
    assert_eq!(verdict(br#"{"version":1.0}"#), "number");
    assert_eq!(verdict(b"\xff"), "json");
}

#[test]
fn the_browser_example_is_read_correctly() {
    let bytes = fs::read(spec("examples/valid-browser.json")).expect("the kit has it");
    let panel = Profile::from_json(&bytes).expect("it is valid");
    assert_eq!(panel.name(), "Browser");
    let buttons = panel.buttons();
    let labels: Vec<_> = buttons.iter().map(|button| button.label.as_str()).collect();
    assert_eq!(labels, ["New tab", "Next tab", "Reopen tab", "Find", "Address", "Play / pause"]);
    let actions: Vec<_> = buttons.iter().map(|button| button.action).collect();
    let next = Action::Chord(Chord::ctrl(false, Key::TAB));
    assert_eq!(actions, [chord(false, 'T'), next, chord(true, 'T'), chord(false, 'F'), chord(false, 'L'), Action::Media(Media::PlayPause)]);
    let places: Vec<_> = buttons.iter().map(|button| (button.slot.column(), button.slot.row(), button.span)).collect();
    assert_eq!(places, [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)].map(|(column, row)| (column, row, Span::ONE)));
    assert_eq!((buttons[2].id.as_str(), buttons[2].icon, buttons[2].color), ("restore", Icon::Restore, Color::Lilac.into()));
}

#[test]
fn the_types_allow_exactly_what_the_schema_does() {
    let schema = parse("panel.schema.json");
    let list = |path: &str| -> Vec<String> {
        let values = schema.pointer(path).and_then(Value::as_array).expect("the schema has it");
        values.iter().map(|value| value.as_str().expect("a name").to_owned()).collect()
    };
    let button = "/properties/buttons/items/properties";
    assert_eq!(list(&format!("{button}/icon/enum")), Icon::ALL[..12].iter().map(|icon| icon.name()).collect::<Vec<_>>());
    assert_eq!(list(&format!("{button}/color/enum")), Color::ALL.iter().map(|color| color.name()).collect::<Vec<_>>());
    let action = format!("{button}/action/oneOf");
    assert_eq!(list(&format!("{action}/1/properties/command/enum")), Media::ALL.iter().map(|media| media.name()).collect::<Vec<_>>());
    for (keys, at) in [(0, 1), (1, 2)] {
        let allowed = list(&format!("{action}/0/properties/keys/oneOf/{keys}/prefixItems/{at}/enum"));
        let letters = ('A'..='Z').map(String::from).chain(["Tab".to_owned()]);
        assert_eq!(allowed, letters.collect::<Vec<_>>());
        for key in &allowed {
            let keys = if at == 1 { json!(["Ctrl", key]) } else { json!(["Ctrl", "Shift", key]) };
            let want = keys.as_array().expect("a list").iter().map(|key| key.as_str().expect("a name")).collect::<Vec<_>>().join("+");
            let panel = Profile::from_json(with("/buttons/0/action/keys", keys).to_string().as_bytes()).expect("it is valid");
            let Action::Chord(chord) = panel.buttons()[0].action else { panic!("a shortcut") };
            assert_eq!(chord.to_string(), want);
        }
    }
    assert_eq!(schema.pointer("/properties/grid/properties/columns/const"), Some(&json!(3)));
    assert_eq!(schema.pointer("/properties/grid/properties/rows/const"), Some(&json!(2)));
    assert_eq!(schema.pointer(&format!("{button}/slot/maximum")), Some(&json!(5)));
    // And version 3 allows more.
    assert!(Slot::new(15, 15).is_some() && Slot::new(16, 0).is_none() && Slot::new(0, 16).is_none());
}

/// Calls this with the path of every object and list in a value.
fn each_container(value: &Value, path: &str, found: &mut dyn FnMut(&str, &Value)) {
    match value {
        Value::Object(fields) => {
            found(path, value);
            fields.iter().for_each(|(name, value)| each_container(value, &format!("{path}/{name}"), found));
        }
        Value::Array(items) => {
            found(path, value);
            items.iter().enumerate().for_each(|(at, value)| each_container(value, &format!("{path}/{at}"), found));
        }
        _ => {}
    }
}

#[test]
fn an_unknown_or_missing_field_is_refused_everywhere() {
    for example in ["examples/valid-browser.json", "examples/valid-listening.json"] {
        let panel = parse(example);
        let mut tried = 0;
        each_container(&panel, "", &mut |path, value| {
            let Value::Object(fields) = value else { return };
            let mut check = |change: &dyn Fn(&mut serde_json::Map<String, Value>), what: &str| {
                let mut changed = panel.clone();
                change(changed.pointer_mut(path).and_then(Value::as_object_mut).expect("it is there"));
                assert_eq!(verdict(changed.to_string().as_bytes()), "schema", "{path}: {what}");
                tried += 1;
            };
            for extra in ["extra", "Type", "command", "keys", "shell", ""] {
                if !fields.contains_key(extra) {
                    check(&|fields| drop(fields.insert(extra.to_owned(), json!("play_pause"))), extra);
                }
            }
            for name in fields.keys() {
                check(&|fields| drop(fields.remove(name)), name);
                // As many fields as before.
                check(&|fields| drop(fields.remove(name).and_then(|value| fields.insert(format!("{name}2"), value))), name);
            }
        });
        assert!(tried > 80, "{tried}");
    }
}

#[test]
fn a_list_in_the_place_of_an_object_is_refused() {
    // Generated readers accept these.
    let listed = |value: &Value| Value::Array(value.as_object().expect("an object").values().cloned().collect());
    let panel = browser();
    each_container(&panel, "", &mut |path, value| {
        if value.is_object() {
            let mut changed = panel.clone();
            *changed.pointer_mut(path).expect("it is there") = listed(value);
            assert_eq!(verdict(changed.to_string().as_bytes()), "schema", "{path}");
        }
    });
    assert_eq!(verdict(with("/buttons/0/icon", json!({ "plus": null })).to_string().as_bytes()), "schema");
    assert_eq!(verdict(with("/buttons/0/color", json!(["mint"])).to_string().as_bytes()), "schema");
}

#[test]
fn only_the_listed_actions_exist() {
    let refused = [
        json!({ "type": "other" }),
        json!({ "type": "command", "command": "play_pause" }),
        json!({ "type": "Chord", "keys": ["Ctrl", "T"] }),
        json!({ "type": "chord", "command": "next" }),
        json!({ "type": "chord", "keys": ["Ctrl", "T"], "command": "next" }),
        json!({ "type": "chord", "keys": "Ctrl+T" }),
        json!({ "type": "media", "keys": ["Ctrl", "T"] }),
        json!({ "type": "media", "command": "stop" }),
        json!({ "type": ["chord"], "keys": ["Ctrl", "T"] }),
        json!({ "keys": ["Ctrl", "T"] }),
        json!("chord"),
        json!(null),
    ];
    for action in refused {
        let refusal = refusal(&with("/buttons/3/action", action.clone()));
        assert_eq!(refusal, Refusal { reason: Reason::Schema, button: Some(3), field: Some("action") }, "{action}");
    }
    let keys = ["[]", "T", "Ctrl", "Ctrl Shift", "Shift T", "Shift Ctrl T", "Ctrl Ctrl", "Ctrl Alt T", "Ctrl Shift Alt", "Ctrl Meta"];
    let more = [
        "Ctrl T T",
        "Ctrl Shift T T",
        "ctrl T",
        "Ctrl t",
        "Ctrl TAB",
        "Ctrl Tab Tab",
        "Ctrl 1",
        "Ctrl F4",
        "Ctrl Enter",
        "Ctrl É",
        "Ctrl Т",
    ];
    for keys in keys.iter().chain(&more) {
        let list: Vec<_> = keys.split(' ').filter(|key| *key != "[]").collect();
        assert_eq!(verdict(with("/buttons/0/action/keys", json!(list)).to_string().as_bytes()), "schema", "{keys}");
    }
    assert_eq!(verdict(with("/buttons/0/action/keys", json!(["Ctrl", 5])).to_string().as_bytes()), "schema");
}

#[test]
fn version_4_has_every_shortcut_and_color() {
    let read = |version: i64, keys: Value, color: &str| {
        let mut panel = with("/buttons/0/action/keys", keys);
        panel["version"] = json!(version);
        panel["buttons"][0]["color"] = json!(color);
        Profile::from_json(panel.to_string().as_bytes())
    };
    let fine = [
        (json!(["Meta", "Ctrl", "Alt", "Shift", "PageDown"]), "Meta+Ctrl+Alt+Shift+Page Down"),
        (json!(["Alt", "F4"]), "Alt+F4"),
        (json!(["Meta", "D"]), "Meta+D"),
        (json!(["K"]), "K"),
        (json!(["F5"]), "F5"),
        (json!(["Ctrl", "1"]), "Ctrl+1"),
        (json!(["Ctrl", "\""]), "Ctrl+\""),
        (json!(["Ctrl", "é"]), "Ctrl+É"),
        (json!(["Ctrl", "т"]), "Ctrl+Т"),
    ];
    for (keys, shown) in fine {
        let panel = read(4, keys.clone(), "mint").expect("it is valid");
        let Action::Chord(chord) = panel.buttons()[0].action else { panic!("a shortcut") };
        assert_eq!(chord.to_string(), shown.replace("Meta", META));
        assert_eq!(value(&panel)["version"], json!(4));
        assert_eq!(Profile::from_json(panel.to_json().as_bytes()), Ok(panel));
        for older in [1, 3] {
            assert_eq!(read(older, keys.clone(), "mint").expect_err("not in this version").field, Some("action"), "{keys}");
        }
    }
    for bad in
        ["[]", "Ctrl", "Shift Ctrl T", "Ctrl Ctrl T", "Ctrl T T", "ctrl T", "Ctrl t", "Ctrl É", "Ctrl TAB", "Super D", "F13", "Ctrl \u{a0}"]
    {
        let keys: Vec<_> = bad.split(' ').filter(|key| *key != "[]").collect();
        assert_eq!(read(4, json!(keys), "mint").expect_err("it is refused").field, Some("action"), "{bad:?}");
    }
    // No file has this one anywhere, so it is refused before anyone looks at what it is for.
    assert!(read(4, json!(["Ctrl", "\u{202e}"]), "mint").is_err());
    let own = read(4, json!(["Ctrl", "T"]), "#12ab00").expect("it is valid");
    assert_eq!((own.buttons()[0].color, value(&own)["version"].clone()), (Paint::Own(Rgb([0x12, 0xab, 0])), json!(4)));
    assert_eq!(Profile::from_json(own.to_json().as_bytes()), Ok(own));
    for (version, color) in [(3, "#12ab00"), (1, "#12ab00"), (4, "#12AB00"), (4, "12ab00"), (4, "#12ab0"), (4, "red"), (4, "")] {
        assert_eq!(read(version, json!(["Ctrl", "T"]), color).expect_err("it is refused").field, Some("color"), "{version} {color}");
    }
}

fn value(panel: &Profile) -> Value {
    serde_json::from_str(&panel.to_json()).expect("it is JSON")
}

#[test]
fn numbers_are_whole_and_in_range() {
    let try_slot = |raw: &str| {
        let text = with("/buttons/5/slot", json!("HERE")).to_string().replace("\"HERE\"", raw);
        verdict(text.as_bytes())
    };
    assert_eq!(try_slot("5"), "ok");
    for (raw, want) in [("-1", "schema"), ("6", "schema"), ("256", "schema"), ("18446744073709551615", "schema"), ("\"5\"", "schema")] {
        assert_eq!(try_slot(raw), want, "{raw}");
    }
    for raw in ["5.0", "5e0", "0.5", "18446744073709551616"] {
        assert_eq!(try_slot(raw), "number", "{raw}");
    }
    for raw in ["05", "+5", "0x5", "NaN", "Infinity", "1e999", "5,", ""] {
        assert_eq!(try_slot(raw), "json", "{raw}");
    }
    for (path, bad) in [("/version", json!(true)), ("/version", json!(0)), ("/version", json!("1")), ("/version", json!(-2))] {
        assert_eq!(refusal(&with(path, bad)), Refusal { reason: Reason::Schema, button: None, field: Some("version") });
    }
    for bad in [json!(0), json!(3), json!(true)] {
        assert_eq!(refusal(&with("/buttons/0/span", bad)).field, Some("span"));
    }
    for (path, bad) in [("/grid/columns", json!(4)), ("/grid/rows", json!(3)), ("/grid", json!([3, 2]))] {
        assert_eq!(refusal(&with(path, bad)).field, Some("grid"));
    }
}

#[test]
fn a_newer_version_is_named_whatever_else_is_in_it() {
    assert_eq!(verdict(br#"{"version":2}"#), "version");
    assert_eq!(verdict(br#"{"version":6}"#), "version");
    assert_eq!(verdict(br#"{"version":18446744073709551615,"panels":[{"grid":[4,4]}]}"#), "version");
}

#[test]
fn text_has_a_length_and_no_hidden_characters() {
    let label = |text: &str| verdict(with("/buttons/0/label", json!(text)).to_string().as_bytes());
    let name = |text: &str| verdict(with("/name", json!(text)).to_string().as_bytes());
    // Counted in characters, not in bytes.
    for (text, length) in [("ü", 1), ("日", 1), ("🎵", 1), ("e\u{301}", 2)] {
        assert_eq!((label(&text.repeat(18 / length)), label(&text.repeat(18 / length + 1))), ("ok", "schema"), "{text}");
        assert_eq!((name(&text.repeat(32 / length)), name(&text.repeat(32 / length + 1))), ("ok", "schema"), "{text}");
    }
    assert_eq!((label(""), name("")), ("schema", "schema"));
    for blank in [" ", "   ", "\u{a0}", "\u{3000}\u{2003}"] {
        assert_eq!((label(blank), name(blank)), ("label", "label"), "{blank:?}");
    }
    for bad in ['\0', '\n', '\t', '\u{1b}', '\u{7f}', '\u{85}', '\u{9f}', '\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}'] {
        let text = format!("Open{bad}tab");
        assert_eq!((label(&text), name(&text)), ("schema", "schema"), "{bad:?}");
    }
}

#[test]
fn ids_are_short_and_plain() {
    let id = |id: &str| verdict(with("/buttons/0/id", json!(id)).to_string().as_bytes());
    for good in ["a", "a-1_b", &"a".repeat(32)] {
        assert_eq!(id(good), "ok", "{good}");
    }
    for bad in ["", "A", "1a", "-a", "a b", "a.b", "é", "a/../b", "aé", "a\n", &"a".repeat(33)] {
        assert_eq!(id(bad), "schema", "{bad:?}");
    }
}

#[test]
fn buttons_fit_and_dont_overlap() {
    let mut panel = parse("examples/valid-listening.json");
    let button = |at: usize, (slot, span): (u8, u8)| json!({ "id": format!("b{at}"), "slot": slot, "span": span, "label": "x", "icon": "star", "color": "rose", "action": { "type": "media", "command": "next" } });
    let mut check = |buttons: &[(u8, u8)], want: &str| {
        panel["buttons"] = buttons.iter().enumerate().map(|(at, &place)| button(at, place)).collect();
        assert_eq!(verdict(panel.to_string().as_bytes()), want, "{buttons:?}");
    };
    check(&[], "schema");
    check(&[(5, 1)], "ok");
    check(&[(1, 2), (0, 1), (4, 2), (3, 1)], "ok");
    check(&[(5, 1), (4, 1), (3, 1), (2, 1), (1, 1), (0, 1)], "ok");
    check(&[(2, 2)], "row-overflow");
    check(&[(5, 2)], "row-overflow");
    check(&[(0, 2), (1, 2)], "overlap");
    check(&[(1, 1), (0, 2)], "overlap");
    check(&[(4, 1), (3, 2)], "overlap");
    check(&[(0, 2), (2, 1), (4, 1), (1, 1)], "overlap");
    check(&[(0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 1), (0, 1)], "schema");
}

#[test]
fn version_3_has_as_many_columns_and_rows_as_it_says() {
    let panel = |columns: i64, rows: i64, slot: i64, span: i64| {
        let mut panel = parse("examples/valid-browser.json");
        panel["version"] = json!(3);
        panel["grid"] = json!({ "columns": columns, "rows": rows });
        panel["buttons"] = json!([panel["buttons"][0]]);
        panel["buttons"][0]["slot"] = json!(slot);
        panel["buttons"][0]["span"] = json!(span);
        verdict(panel.to_string().as_bytes())
    };
    for (columns, rows, slot, span) in [(1, 1, 0, 1), (16, 16, 255, 1), (16, 16, 254, 2), (5, 1, 3, 2), (3, 2, 5, 1)] {
        assert_eq!(panel(columns, rows, slot, span), "ok", "{columns}x{rows}: {slot}");
    }
    for (columns, rows, slot) in [(0, 1, 0), (1, 0, 0), (17, 1, 0), (1, 17, 0), (-3, 2, 0), (4, 2, 8), (1, 1, 1), (16, 16, 256)] {
        assert_eq!(panel(columns, rows, slot, 1), "schema", "{columns}x{rows}: {slot}");
    }
    assert_eq!((panel(4, 2, 3, 2), panel(1, 5, 2, 2)), ("row-overflow", "row-overflow"));
}

#[test]
fn a_panel_takes_up_what_its_buttons_do() {
    let mut buttons = Profile::browser().buttons().to_vec();
    buttons.truncate(2);
    buttons[0].slot = Slot::new(2, 1).expect("a place");
    buttons[1].slot = Slot::new(3, 3).expect("a place");
    buttons[1].span = Span::TWO;
    let area = Profile::browser().with_buttons(9, buttons).expect("a panel").area();
    assert_eq!((area.left, area.top, area.columns, area.rows), (2, 1, 3, 3));
}

#[test]
fn size_and_depth_have_limits() {
    let mut exact = browser().to_string().into_bytes();
    exact.resize(MAX_SIZE, b' ');
    assert_eq!(verdict(&exact), "ok");
    exact.push(b' ');
    assert_eq!(verdict(&exact), "size");
    let nested = |levels: usize| [vec![b'['; levels], vec![b']'; levels]].concat();
    assert_eq!(verdict(&nested(12)), "schema");
    assert_eq!(verdict(&nested(13)), "depth");
    // It stops there, and doesn't read on to see that nothing is ever closed.
    assert_eq!(verdict(&[b'['; MAX_SIZE]), "depth");
    assert_eq!(verdict(&b"{\"a\":".repeat(1000)), "depth");
}

#[test]
fn nothing_may_follow_the_panel() {
    let panel = browser().to_string();
    assert_eq!(verdict(format!("{panel}\n").as_bytes()), "ok");
    assert_eq!(verdict(format!("{panel}{panel}").as_bytes()), "json");
    assert_eq!(verdict(format!("{panel},").as_bytes()), "json");
    assert_eq!(verdict(format!("\u{feff}{panel}").as_bytes()), "json");
    assert_eq!(verdict(b""), "json");
}

#[test]
fn a_field_may_not_be_there_twice_at_any_level() {
    let panel = browser().to_string();
    for field in ["\"name\":", "\"columns\":", "\"slot\":", "\"type\":", "\"keys\":"] {
        let twice = panel.replacen(field, &format!("{field}1,{field}"), 1);
        assert_eq!(verdict(twice.as_bytes()), "duplicate-key", "{field}");
    }
    // The same name, spelled in another way.
    assert_eq!(verdict(panel.replacen("\"name\":", "\"n\\u0061me\":1,\"name\":", 1).as_bytes()), "duplicate-key");
}

#[test]
fn reading_stops_one_byte_over_the_limit() {
    struct Endless(usize);
    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer.fill(b' ');
            self.0 += buffer.len();
            Ok(buffer.len())
        }
    }
    let mut source = Endless(0);
    let refusal = Profile::read(&mut source).expect("reading works").expect_err("it is too large");
    assert_eq!((refusal.reason, source.0), (Reason::Size, MAX_SIZE + 1));
    let file = fs::File::open(spec("examples/valid-listening.json")).expect("the kit has it");
    assert_eq!(Profile::read(file).expect("reading works").expect("it is valid").name(), "Listening");
}

#[test]
fn a_refusal_says_where_and_why_without_quoting_the_file() {
    let example = |name: &str| refusal(&parse(&format!("examples/{name}.json"))).to_string();
    assert_eq!(example("reject-overlap"), "Button 2 is in the place of another one.");
    assert_eq!(example("reject-row-overflow"), "Button 3 doesn't fit in its row.");
    assert_eq!(example("reject-duplicate-id"), "Button 2 has the same id as another one.");
    assert_eq!(example("reject-unknown-action"), "Button 1 has a value for \"action\" that isn't allowed.");
    assert_eq!(example("reject-extra-field"), "The file has missing or unknown fields, or text that isn't allowed.");
    assert_eq!(example("reject-blank-label"), "Button 1 has an empty label.");
    assert_eq!(example("reject-future"), "The file is for a newer version of PointSlate.");
    assert_eq!(example("reject-long-label"), "Button 1 has a value for \"label\" that isn't allowed.");
}

#[test]
fn a_blank_panel_is_one_place_large() {
    let blank = Profile::blank();
    assert!(blank.buttons().is_empty());
    assert_eq!((blank.area().columns, blank.area().rows, blank.columns()), (1, 1, 3));
    assert_eq!(value(&blank)["version"], json!(4));
    assert_eq!(Profile::from_json(blank.to_json().as_bytes()), Ok(blank.clone()));
    for older in ["1", "3"] {
        let file = blank.to_json().replace("\"version\": 4", &format!("\"version\": {older}")).replace("\"rows\": 1", "\"rows\": 2");
        assert_eq!(Profile::from_json(file.as_bytes()).expect_err("not in this version").field, Some("buttons"), "{older}");
    }
}

#[test]
fn version_5_has_how_a_panel_looks() {
    let image = "0123456789abcdef".repeat(2);
    let with = |version: i64, field: &str, value: Value| {
        let mut panel = browser();
        panel["version"] = json!(version);
        panel["buttons"][0][field] = value;
        panel
    };
    let fine = [
        ("span", json!(3)),
        ("hint", json!("hidden")),
        ("text", json!("dark")),
        ("text", json!("light")),
        ("image", json!(image)),
        ("opacity", json!(0)),
        ("opacity", json!(99)),
        ("action", json!({ "type": "move" })),
        ("icon", json!("volume-2")),
    ];
    for (field, content) in fine {
        let mut file = with(5, field, content.clone());
        // Room for the wide one.
        for other in 1..3 {
            file["buttons"][other]["slot"] = json!(5 + other);
        }
        file["grid"]["rows"] = json!(3);
        let panel = Profile::from_json(file.to_string().as_bytes()).unwrap_or_else(|why| panic!("{field}: {why}"));
        assert_eq!((&value(&panel)["version"], &value(&panel)["buttons"][0][field]), (&json!(5), &content));
        assert_eq!(Profile::from_json(panel.to_json().as_bytes()), Ok(panel), "{field}");
        file["version"] = json!(4);
        assert_eq!(refusal(&file).field, Some(field), "it isn't in version 4");
    }
    let bad = [
        ("hint", json!("shown")),
        ("text", json!("automatic")),
        ("text", json!(1)),
        ("hint", json!(false)),
        ("image", json!("../../../etc/passwd/0123456789ab")),
        ("image", json!(image.to_uppercase())),
        ("image", json!("")),
        ("opacity", json!(100)),
        ("opacity", json!(-1)),
        ("action", json!({ "type": "move", "keys": [] })),
        ("span", json!(17)),
        ("span", json!(0)),
    ];
    for (field, content) in bad {
        assert_eq!(
            refusal(&with(5, field, content.clone())),
            Refusal { reason: Reason::Schema, button: Some(0), field: Some(field) },
            "{content}"
        );
    }
    let behind = |version: i64, background: Value| {
        let mut panel = browser();
        (panel["version"], panel["background"]) = (json!(version), background);
        panel
    };
    for background in [json!({ "image": image }), json!({ "opacity": 30 }), json!({ "image": image, "opacity": 30 })] {
        let panel = Profile::from_json(behind(5, background.clone()).to_string().as_bytes()).expect("a panel");
        assert_eq!((&value(&panel)["version"], &value(&panel)["background"]), (&json!(5), &background));
        assert_eq!(verdict(behind(4, background).to_string().as_bytes()), "schema");
        // Images stay on this computer.
        assert!(!panel.portable().contains("image"));
    }
    for background in [json!({}), json!({ "opacity": 100 }), json!({ "opacity": 30, "color": "mint" }), json!(null), json!("sky")] {
        assert_eq!(refusal(&behind(5, background.clone())).field, Some("background"), "{background}");
    }
}
