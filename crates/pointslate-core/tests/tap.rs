use pointslate_core::tap::{Contact, Effect, Event, State, Tile, update};

const A: Contact = Contact(1);
const B: Contact = Contact(2);
const REOPEN: Option<Tile> = Some(Tile(2));
const FIND: Option<Tile> = Some(Tile(3));

/// Feeds the events in and returns everything they caused, with the final state.
fn run(events: &[Event]) -> (State, Vec<Effect>) {
    let mut all = Vec::new();
    let mut state = State::default();
    for &event in events {
        let (next, effects) = update(state, event);
        state = next;
        all.extend(effects);
    }
    (state, all)
}

#[test]
fn press_and_release_on_a_tile_acts_once() {
    let (state, effects) = run(&[Event::Press(A, REOPEN), Event::Release(A, REOPEN)]);
    assert_eq!(effects, [Effect::Activate(Tile(2))]);
    assert_eq!(state, State::default());
}

#[test]
fn nothing_happens_before_the_release() {
    let (state, effects) = run(&[Event::Press(A, REOPEN)]);
    assert_eq!(effects, []);
    assert_eq!(state.pressed(), REOPEN);
}

#[test]
fn a_long_hold_with_small_movements_acts_once() {
    let mut events = vec![Event::Press(A, REOPEN)];
    events.extend([Event::Move(A, REOPEN); 500]);
    events.push(Event::Release(A, REOPEN));
    assert_eq!(run(&events).1, [Effect::Activate(Tile(2))]);
}

#[test]
fn two_separate_taps_act_twice() {
    let tap = [Event::Press(A, REOPEN), Event::Release(A, REOPEN)];
    assert_eq!(run(&[tap, tap].concat()).1.len(), 2);
}

#[test]
fn leaving_the_tile_cancels_even_after_coming_back() {
    for away in [None, FIND] {
        let (state, effects) = run(&[Event::Press(A, REOPEN), Event::Move(A, away), Event::Move(A, REOPEN), Event::Release(A, REOPEN)]);
        assert_eq!(effects, [], "left to {away:?}");
        assert_eq!(state, State::default());
    }
}

#[test]
fn releasing_elsewhere_does_nothing_even_without_a_move() {
    for over in [None, FIND] {
        assert_eq!(run(&[Event::Press(A, REOPEN), Event::Release(A, over)]).1, []);
    }
}

#[test]
fn a_cancelled_touch_does_nothing_and_the_next_one_works() {
    let (state, effects) = run(&[Event::Press(A, REOPEN), Event::Cancel(A), Event::Release(A, REOPEN)]);
    assert_eq!(effects, []);
    assert_eq!(state, State::default());
    assert_eq!(update(update(state, Event::Press(B, FIND)).0, Event::Release(B, FIND)).1, [Effect::Activate(Tile(3))]);
}

#[test]
fn a_second_finger_cancels_both_in_either_order() {
    for (first, second) in [(A, B), (B, A)] {
        for over in [REOPEN, FIND, None] {
            let events = [Event::Press(A, REOPEN), Event::Press(B, over), Event::Release(first, REOPEN), Event::Release(second, over)];
            let (state, effects) = run(&events);
            assert_eq!(effects, [], "{events:?}");
            assert_eq!(state, State::default());
        }
    }
}

#[test]
fn a_new_press_waits_until_every_finger_is_up() {
    // A leaves its tile and stays down, so B can't tap until A is up.
    let blocked = [Event::Press(A, REOPEN), Event::Move(A, None), Event::Press(B, FIND), Event::Release(B, FIND)];
    let (state, effects) = run(&blocked);
    assert_eq!(effects, []);
    let (state, _) = update(state, Event::Release(A, None));
    assert_eq!(update(update(state, Event::Press(B, FIND)).0, Event::Release(B, FIND)).1, [Effect::Activate(Tile(3))]);
}

#[test]
fn pressing_beside_the_tiles_and_sliding_onto_one_does_nothing() {
    assert_eq!(run(&[Event::Press(A, None), Event::Move(A, REOPEN), Event::Release(A, REOPEN)]).1, []);
}

#[test]
fn a_release_or_cancel_out_of_nowhere_is_ignored() {
    assert_eq!(run(&[Event::Release(A, REOPEN), Event::Cancel(B), Event::Move(A, REOPEN)]), (State::default(), vec![]));
}
