use pointslate_core::panel::{Effect, Event, Mode, Panel, update};
use pointslate_core::tap::{self, Contact, Tile};

const DOWN: Event = Event::Tap(tap::Event::Press(Contact(1), Some(Tile(0))));
const UP: Event = Event::Tap(tap::Event::Release(Contact(1), Some(Tile(0))));
const ACT: Effect = Effect::Activate(Tile(0));
const EXPLAIN: Effect = Effect::Explain(Tile(0));

fn feed(mut panel: Panel, events: &[Event]) -> (Panel, Vec<Effect>) {
    let mut all = Vec::new();
    for &event in events {
        let (next, effects) = update(panel, event);
        panel = next;
        all.extend(effects);
    }
    (panel, all)
}

/// Starts with a panel that has keyboard access and is paused.
fn run(events: &[Event]) -> (Panel, Vec<Effect>) {
    let (panel, effects) = feed(Panel::default(), &[Event::Enable, Event::Granted]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![Effect::RequestAccess]));
    feed(panel, events)
}

#[test]
fn a_new_panel_only_explains() {
    let (panel, effects) = feed(Panel::default(), &[DOWN, UP, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Preview, vec![EXPLAIN, EXPLAIN]));
}

#[test]
fn each_request_asks_the_desktop_once() {
    let (panel, effects) = feed(Panel::default(), &[Event::Enable, Event::Enable, DOWN, UP, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Requesting, vec![Effect::RequestAccess]));
    assert_eq!(run(&[Event::Enable]).1, [], "there is access already");
}

#[test]
fn after_a_refusal_only_the_user_asks_again() {
    let (panel, effects) = feed(Panel::default(), &[Event::Enable, Event::Refused, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Preview, vec![Effect::RequestAccess, EXPLAIN]));
    assert_eq!(feed(panel, &[Event::Enable]).1, [Effect::RequestAccess]);
}

#[test]
fn an_answer_that_nobody_waits_for_gives_nothing() {
    assert_eq!(feed(Panel::default(), &[Event::Granted]).0.mode(), Mode::Preview);
    assert_eq!(feed(Panel::default(), &[Event::Enable, Event::Lost, Event::Granted]).0.mode(), Mode::Preview);
}

#[test]
fn losing_access_stops_everything_until_it_is_granted_and_armed_again() {
    let (panel, effects) = run(&[Event::Arm, DOWN, Event::Lost, UP, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Preview, vec![EXPLAIN]));
    let (panel, effects) = feed(panel, &[Event::Enable, Event::Granted, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![Effect::RequestAccess]));
    assert_eq!(feed(panel, &[Event::Arm, DOWN, UP]).1, [ACT]);
}

#[test]
fn access_can_change_while_the_editor_is_open() {
    let (panel, _) = run(&[Event::OpenEditor, Event::Lost]);
    assert_eq!(panel.mode(), Mode::Editing);
    assert_eq!(feed(panel, &[Event::CloseEditor]).0.mode(), Mode::Preview);
    let (panel, _) = feed(Panel::default(), &[Event::Enable, Event::OpenEditor, Event::Granted]);
    assert_eq!(panel.mode(), Mode::Editing);
    assert_eq!(feed(panel, &[Event::CloseEditor]).0.mode(), Mode::Paused);
}

#[test]
fn a_paused_panel_does_nothing() {
    let (panel, effects) = run(&[DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![]));
    assert_eq!(run(&[DOWN]).0.pressed(), None);
}

#[test]
fn an_armed_panel_acts_until_it_is_paused() {
    assert_eq!(run(&[Event::Arm, DOWN, UP, DOWN, UP, Event::Pause, DOWN, UP]).1, [ACT, ACT]);
}

#[test]
fn any_change_during_a_press_cancels_it() {
    for change in [Event::Pause, Event::Collapse, Event::OpenEditor, Event::Unmapped] {
        assert_eq!(run(&[Event::Arm, DOWN, change, UP]).1, [], "{change:?}");
        // Even if the panel is armed again before the finger comes up.
        assert_eq!(run(&[Event::Arm, DOWN, change, Event::Expand, Event::CloseEditor, Event::Arm, UP]).1, [], "{change:?}");
    }
}

#[test]
fn a_press_that_began_while_paused_does_nothing_after_arming() {
    assert_eq!(run(&[DOWN, Event::Arm, UP]).1, []);
}

#[test]
fn the_panel_works_again_after_each_change() {
    for change in [Event::Pause, Event::Collapse, Event::OpenEditor, Event::Unmapped] {
        let events = [Event::Arm, DOWN, change, UP, Event::CloseEditor, Event::Expand, Event::Arm, DOWN, UP];
        assert_eq!(run(&events).1, [ACT], "{change:?}");
    }
}

#[test]
fn a_release_that_never_arrives_does_not_block_the_panel() {
    assert_eq!(run(&[Event::Arm, DOWN, Event::Unmapped, Event::Arm, DOWN, UP]).1, [ACT]);
}

#[test]
fn the_editor_keeps_taps_off_until_it_closes_and_the_panel_is_armed() {
    let (panel, effects) = run(&[Event::Arm, Event::OpenEditor, DOWN, UP, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Editing, vec![]));
    let (panel, effects) = run(&[Event::Arm, Event::OpenEditor, Event::CloseEditor, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![]));
}

#[test]
fn collapsing_pauses_and_the_handle_comes_back_paused() {
    let (panel, _) = run(&[Event::Arm, Event::Collapse]);
    assert_eq!((panel.mode(), panel.collapsed()), (Mode::Paused, true));
    assert_eq!(run(&[Event::Collapse, Event::Arm]).0.mode(), Mode::Paused, "a collapsed panel can't be armed");
    let (panel, _) = run(&[Event::Arm, Event::Collapse, Event::Expand]);
    assert_eq!((panel.mode(), panel.collapsed()), (Mode::Paused, false));
}

#[test]
fn collapsing_does_not_end_editing() {
    assert_eq!(run(&[Event::OpenEditor, Event::Collapse, Event::Expand, Event::Arm]).0.mode(), Mode::Editing);
}
