use pointslate_core::tap::{Contact, ECHO, Event, State, Tile, Time};

const MOUSE: Contact = Contact::Mouse;
const A: Contact = Contact::Touch(1);
const B: Contact = Contact::Touch(2);
const REOPEN: Option<Tile> = Some(Tile(2));
const FIND: Option<Tile> = Some(Tile(3));

/// Feeds the events in and returns the tiles they tapped, with the final state.
fn run(events: &[Event]) -> (State, Vec<Tile>) {
    run_at(&events.iter().zip(0..).map(|(&event, n)| (10 * n, event)).collect::<Vec<_>>())
}

/// Like run(), with the time of each event in milliseconds.
fn run_at(events: &[(u32, Event)]) -> (State, Vec<Tile>) {
    let mut all = Vec::new();
    let mut state = State::default();
    for &(now, event) in events {
        let (next, tapped) = pointslate_core::tap::update(state, event, Time(now));
        state = next;
        all.extend(tapped);
    }
    (state, all)
}

/// Whether the next finger can tap, which shows that nothing is still counted as down.
fn idle(state: &State) -> bool {
    update(update(state.clone(), Event::Press(B, FIND)).0, Event::Release(B, FIND)).1 == FIND
}

/// For tests where the time makes no difference.
fn update(state: State, event: Event) -> (State, Option<Tile>) {
    pointslate_core::tap::update(state, event, Time(0))
}

#[test]
fn press_and_release_on_a_tile_acts_once() {
    let (state, taps) = run(&[Event::Press(A, REOPEN), Event::Release(A, REOPEN)]);
    assert_eq!(taps, [Tile(2)]);
    assert_eq!((state.pressed(), idle(&state)), (None, true));
}

#[test]
fn nothing_happens_before_the_release() {
    let (state, taps) = run(&[Event::Press(A, REOPEN)]);
    assert_eq!(taps, []);
    assert_eq!(state.pressed(), REOPEN);
}

#[test]
fn a_long_hold_with_small_movements_acts_once() {
    let mut events = vec![Event::Press(A, REOPEN)];
    events.extend([Event::Move(A, REOPEN); 500]);
    events.push(Event::Release(A, REOPEN));
    assert_eq!(run(&events).1, [Tile(2)]);
}

#[test]
fn two_separate_taps_act_twice() {
    let tap = [Event::Press(A, REOPEN), Event::Release(A, REOPEN)];
    assert_eq!(run(&[tap, tap].concat()).1.len(), 2);
}

#[test]
fn leaving_the_tile_cancels_even_after_coming_back() {
    for away in [None, FIND] {
        let (state, taps) = run(&[Event::Press(A, REOPEN), Event::Move(A, away), Event::Move(A, REOPEN), Event::Release(A, REOPEN)]);
        assert_eq!(taps, [], "left to {away:?}");
        assert_eq!((state.pressed(), idle(&state)), (None, true));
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
    let (state, taps) = run(&[Event::Press(A, REOPEN), Event::Cancel(A), Event::Release(A, REOPEN)]);
    assert_eq!(taps, []);
    assert_eq!((state.pressed(), idle(&state)), (None, true));
    assert_eq!(update(update(state, Event::Press(B, FIND)).0, Event::Release(B, FIND)).1, FIND);
}

#[test]
fn a_second_finger_cancels_both_in_either_order() {
    for (first, second) in [(A, B), (B, A)] {
        for over in [REOPEN, FIND, None] {
            let events = [Event::Press(A, REOPEN), Event::Press(B, over), Event::Release(first, REOPEN), Event::Release(second, over)];
            let (state, taps) = run(&events);
            assert_eq!(taps, [], "{events:?}");
            assert_eq!((state.pressed(), idle(&state)), (None, true));
        }
    }
}

#[test]
fn a_new_press_waits_until_every_finger_is_up() {
    // A leaves its tile and stays down, so B can't tap until A is up.
    let blocked = [Event::Press(A, REOPEN), Event::Move(A, None), Event::Press(B, FIND), Event::Release(B, FIND)];
    let (state, taps) = run(&blocked);
    assert_eq!(taps, []);
    let (state, _) = update(state, Event::Release(A, None));
    assert_eq!(update(update(state, Event::Press(B, FIND)).0, Event::Release(B, FIND)).1, FIND);
}

#[test]
fn pressing_beside_the_tiles_and_sliding_onto_one_does_nothing() {
    assert_eq!(run(&[Event::Press(A, None), Event::Move(A, REOPEN), Event::Release(A, REOPEN)]).1, []);
}

#[test]
fn a_release_or_cancel_out_of_nowhere_is_ignored() {
    let (state, taps) = run(&[Event::Release(A, REOPEN), Event::Cancel(B), Event::Move(A, REOPEN)]);
    assert_eq!((idle(&state), taps), (true, vec![]));
}

// T06. A system that replays touches as clicks may do so during the touch or after it.

const TOUCH: [Event; 2] = [Event::Press(A, REOPEN), Event::Release(A, REOPEN)];
const CLICK: [Event; 2] = [Event::Press(MOUSE, REOPEN), Event::Release(MOUSE, REOPEN)];

#[test]
fn a_touch_replayed_as_a_click_acts_once() {
    assert_eq!(run(&[TOUCH, CLICK].concat()).1.len(), 1, "after the touch");
    assert_eq!(run(&[TOUCH[0], CLICK[0], CLICK[1], TOUCH[1]]).1.len(), 1, "during it");
    assert_eq!(run(&[TOUCH[0], CLICK[0], TOUCH[1], CLICK[1]]).1.len(), 1, "overlapping its end");
    assert_eq!(run(&[TOUCH, CLICK, TOUCH, CLICK].concat()).1.len(), 2, "two taps, each replayed");
}

#[test]
fn the_replay_of_a_cancelled_touch_does_nothing() {
    for interrupted in
        [vec![Event::Press(A, REOPEN), Event::Cancel(A)], vec![Event::Press(A, REOPEN), Event::Move(A, None), Event::Release(A, REOPEN)]]
    {
        let (state, taps) = run(&[&interrupted[..], &CLICK].concat());
        assert_eq!((taps, idle(&state)), (vec![], true), "{interrupted:?}");
    }
}

#[test]
fn a_click_well_after_a_touch_is_a_click() {
    let after = |gap| run_at(&[(0, TOUCH[0]), (100, TOUCH[1]), (100 + gap, CLICK[0]), (150 + gap, CLICK[1])]).1.len();
    assert_eq!((after(ECHO - 1), after(ECHO)), (1, 2));
    // The clock may wrap around in between.
    let end = u32::MAX - 100;
    assert_eq!(run_at(&[(end - 50, TOUCH[0]), (end, TOUCH[1]), (200, CLICK[0]), (250, CLICK[1])]).1.len(), 1);
}

#[test]
fn two_deliberate_taps_stay_two() {
    for taps in [[TOUCH, TOUCH], [CLICK, CLICK], [CLICK, TOUCH]] {
        assert_eq!(run(&taps.concat()).1.len(), 2, "{taps:?}");
    }
}

#[test]
fn a_finger_and_a_click_elsewhere_cancel_each_other() {
    for over in [FIND, None] {
        assert_eq!(run(&[TOUCH[0], Event::Press(MOUSE, over), Event::Release(MOUSE, over), TOUCH[1]]).1, []);
    }
}

#[test]
fn a_second_press_of_the_same_button_ends_the_first() {
    // Found by traces.rs: the release got lost, and a stray touch made the second press look like an echo.
    let events = [Event::Press(MOUSE, REOPEN), Event::Release(A, None), Event::Press(MOUSE, None), Event::Release(MOUSE, REOPEN)];
    assert_eq!(run(&events).1, []);
}
