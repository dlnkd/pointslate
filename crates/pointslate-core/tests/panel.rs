use pointslate_core::panel::{Effect, Event, Job, Mode, Panel, Session, update};
use pointslate_core::tap::{self, Contact, Tile, Time};

const DOWN: Event = Event::Tap(tap::Event::Press(Contact::Mouse, Some(Tile(0))), Time(0));
const UP: Event = Event::Tap(tap::Event::Release(Contact::Mouse, Some(Tile(0))), Time(0));
const EXPLAIN: Did = Did::Other(Effect::Explain(Tile(0)));

/// The panel's nth request for access, counted from 1.
fn session(n: usize) -> Session {
    let mut panel = Panel::default();
    let mut last = None;
    for _ in 0..n {
        let (next, effects) = update(panel, Event::Enable);
        let [Effect::RequestAccess(session)] = effects[..] else { panic!("{effects:?}") };
        panel = update(next, Event::Refused(session)).0;
        last = Some(session);
    }
    last.expect("n is at least 1")
}

fn request(n: usize) -> Did {
    Did::Other(Effect::RequestAccess(session(n)))
}

fn act(n: usize) -> Did {
    Did::Act(session(n))
}

/// What a tap did, without the action's number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Did {
    Act(Session),
    Other(Effect),
}

/// Feeds the events in, and confirms every action at once. Returns what came of it.
fn feed(mut panel: Panel, events: &[Event]) -> (Panel, Vec<Did>) {
    let mut all = Vec::new();
    for &event in events {
        let (next, effects) = update(panel, event);
        panel = next;
        for effect in effects {
            all.push(match effect {
                Effect::Activate(tile, session, job) => {
                    assert_eq!(tile, Tile(0));
                    panel = update(panel, Event::Done(job)).0;
                    Did::Act(session)
                }
                other => Did::Other(other),
            });
        }
    }
    (panel, all)
}

/// Starts with a panel that has keyboard access and is paused.
fn run(events: &[Event]) -> (Panel, Vec<Did>) {
    let (panel, effects) = feed(Panel::default(), &[Event::Enable, Event::Granted(session(1))]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![request(1)]));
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
    assert_eq!((panel.mode(), effects), (Mode::Requesting, vec![request(1)]));
    assert_eq!(run(&[Event::Enable]).1, [], "there is access already");
}

#[test]
fn after_a_refusal_only_the_user_asks_again() {
    let (panel, effects) = feed(Panel::default(), &[Event::Enable, Event::Refused(session(1)), Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Preview, vec![request(1), EXPLAIN]));
    assert_eq!(feed(panel, &[Event::Enable]).1, [request(2)]);
}

#[test]
fn an_answer_that_nobody_waits_for_gives_nothing() {
    assert_eq!(feed(Panel::default(), &[Event::Granted(session(1))]).0.mode(), Mode::Preview);
    assert_eq!(feed(Panel::default(), &[Event::Enable, Event::Lost(session(1)), Event::Granted(session(1))]).0.mode(), Mode::Preview);
}

#[test]
fn losing_access_stops_everything_until_it_is_granted_and_armed_again() {
    let (panel, effects) = run(&[Event::Arm, DOWN, Event::Lost(session(1)), UP, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Preview, vec![EXPLAIN]));
    let (panel, effects) = feed(panel, &[Event::Enable, Event::Granted(session(2)), DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![request(2)]));
    assert_eq!(feed(panel, &[Event::Arm, DOWN, UP]).1, [act(2)]);
}

#[test]
fn access_can_change_while_the_editor_is_open() {
    let (panel, _) = run(&[Event::OpenEditor, Event::Lost(session(1))]);
    assert_eq!(panel.mode(), Mode::Editing);
    assert_eq!(feed(panel, &[Event::CloseEditor]).0.mode(), Mode::Preview);
    let (panel, _) = feed(Panel::default(), &[Event::Enable, Event::OpenEditor, Event::Granted(session(1))]);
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
    assert_eq!(run(&[Event::Arm, DOWN, UP, DOWN, UP, Event::Pause, DOWN, UP]).1, [act(1), act(1)]);
}

/// Everything that interrupts a tap and leaves access in place (T05).
fn changes() -> [Event; 7] {
    [Event::Pause, Event::Collapse, Event::OpenEditor, Event::Unmapped, Event::Replaced, Event::Suspend, Event::Stalled(session(1))]
}

#[test]
fn any_change_during_a_press_cancels_it() {
    for change in changes() {
        assert_eq!(run(&[Event::Arm, DOWN, change, UP]).1, [], "{change:?}");
        // Even if the panel is armed again before the finger comes up.
        assert_eq!(run(&[Event::Arm, DOWN, change, Event::Expand, Event::CloseEditor, Event::Resume, Event::Arm, UP]).1, [], "{change:?}");
    }
}

#[test]
fn a_press_that_began_while_paused_does_nothing_after_arming() {
    assert_eq!(run(&[DOWN, Event::Arm, UP]).1, []);
}

#[test]
fn the_panel_works_again_after_each_change() {
    for change in changes() {
        let events = [Event::Arm, DOWN, change, UP, Event::CloseEditor, Event::Expand, Event::Resume, Event::Arm, DOWN, UP];
        assert_eq!(run(&events).1, [act(1)], "{change:?}");
    }
}

#[test]
fn a_release_that_never_arrives_does_not_block_the_panel() {
    assert_eq!(run(&[Event::Arm, DOWN, Event::Unmapped, Event::Arm, DOWN, UP]).1, [act(1)]);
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

#[test]
fn another_layout_cancels_a_tap_but_leaves_the_panel_armed() {
    let change = Event::LayoutChanged(session(1));
    let (panel, effects) = run(&[Event::Arm, DOWN, change, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Ready, vec![]));
    assert_eq!(feed(panel, &[DOWN, UP]).1, [act(1)]);
    assert_eq!(run(&[Event::Arm, DOWN, Event::LayoutChanged(session(2)), UP]).1, [act(1)], "news of another session");
}

#[test]
fn another_media_player_cancels_a_tap_but_leaves_the_panel_armed() {
    let (panel, effects) = run(&[Event::Arm, DOWN, Event::PlayerChanged, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Ready, vec![]));
    assert_eq!(feed(panel, &[DOWN, UP]).1, [act(1)]);
    // In preview too: what the tap would be explained as isn't what was pressed.
    let preview = feed(Panel::default(), &[DOWN, Event::PlayerChanged, UP]);
    assert_eq!((preview.0.mode(), preview.1), (Mode::Preview, vec![]));
}

#[test]
fn old_news_about_access_is_ignored() {
    // The first session ends, and the user allows a second one. Then late news of the first one arrives.
    let (panel, _) = run(&[Event::Lost(session(1)), Event::Enable]);
    for late in [Event::Granted(session(1)), Event::Refused(session(1)), Event::Lost(session(1))] {
        assert_eq!(feed(panel.clone(), &[late]).0.mode(), Mode::Requesting, "{late:?}");
    }
    let (panel, _) = feed(panel, &[Event::Granted(session(2)), Event::Arm, DOWN]);
    for late in [Event::Granted(session(1)), Event::Refused(session(1)), Event::Stalled(session(1)), Event::Lost(session(1))] {
        let (after, effects) = feed(panel.clone(), &[late, UP]);
        assert_eq!((after.mode(), effects), (Mode::Ready, vec![act(2)]), "{late:?}");
    }
    assert!(panel.has_access(session(2)) && !panel.has_access(session(1)));
}

#[test]
fn nothing_works_while_suspended() {
    let (panel, effects) =
        run(&[Event::Arm, Event::Suspend, DOWN, UP, Event::Arm, DOWN, UP, Event::CloseEditor, Event::Expand, Event::Arm, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Suspended, vec![]));
    let (panel, effects) = feed(panel, &[Event::Resume, DOWN, UP]);
    assert_eq!((panel.mode(), effects), (Mode::Paused, vec![]), "it has to be armed again");
    assert_eq!(feed(Panel::default(), &[Event::Suspend, DOWN, UP, Event::Enable]).1, [], "not even an explanation or a request");
}

#[test]
fn access_lost_while_suspended_stays_lost() {
    assert_eq!(run(&[Event::Suspend, Event::Lost(session(1)), Event::Resume]).0.mode(), Mode::Preview);
}

/// An armed panel, and the effects of feeding it these events without confirming anything.
fn unconfirmed(events: &[Event]) -> (Panel, Vec<Effect>) {
    let (mut panel, _) = run(&[Event::Arm]);
    let mut all = Vec::new();
    for &event in events {
        let (next, effects) = update(panel, event);
        panel = next;
        all.extend(effects);
    }
    (panel, all)
}

fn job(effect: Effect) -> Job {
    let Effect::Activate(_, _, job) = effect else { panic!("{effect:?}") };
    job
}

#[test]
fn taps_during_an_action_are_forgotten() {
    let (panel, effects) = unconfirmed(&[DOWN, UP, DOWN, UP, DOWN, UP]);
    assert_eq!(effects[1..], [Effect::Busy(Tile(0)); 2]);
    let (panel, late) = update(panel, Event::Done(job(effects[0])));
    assert_eq!(late, [], "they don't follow later");
    let (_, next) = feed(panel, &[DOWN, UP]);
    assert_eq!(next, [act(1)], "a new tap works");
}

#[test]
fn a_press_during_an_action_may_act_after_it() {
    let (panel, effects) = unconfirmed(&[DOWN, UP, DOWN]);
    let (panel, _) = update(panel, Event::Done(job(effects[0])));
    assert_eq!(feed(panel, &[UP]).1, [act(1)], "it is the release that counts");
}

#[test]
fn an_old_confirmation_is_ignored() {
    let (panel, first) = unconfirmed(&[DOWN, UP]);
    let (panel, _) = update(panel, Event::Done(job(first[0])));
    let (panel, _) = update(panel, DOWN);
    let (panel, second) = update(panel, UP);
    let (panel, _) = update(panel, Event::Done(job(first[0])));
    assert!(panel.is_sending(job(second[0])));
    assert_ne!(job(first[0]), job(second[0]));
}

#[test]
fn an_interrupted_action_never_comes_back() {
    for interruption in [Event::Lost(session(1)), Event::Suspend, Event::OpenEditor, Event::Stalled(session(1))] {
        let (panel, effects) = unconfirmed(&[DOWN, UP, interruption]);
        let recovery =
            [Event::CloseEditor, Event::Resume, Event::Enable, Event::Granted(session(2)), Event::Arm, Event::Done(job(effects[0]))];
        let (panel, after) = feed(panel, &recovery);
        assert!(!after.iter().any(|did| matches!(did, Did::Act(_))), "{interruption:?}: {after:?}");
        assert_eq!(panel.mode(), Mode::Ready, "{interruption:?}");
        assert!(matches!(feed(panel, &[DOWN, UP]).1[..], [Did::Act(_)]), "{interruption:?}: a new tap works");
    }
}

#[test]
fn the_desktops_question_stays_open_behind_another_mode() {
    let (panel, _) = feed(Panel::default(), &[Event::Enable]);
    assert_eq!((panel.mode(), panel.is_asking()), (Mode::Requesting, true));
    let (panel, _) = feed(panel, &[Event::OpenEditor]);
    assert_eq!((panel.mode(), panel.is_asking()), (Mode::Editing, true));
    let (panel, _) = feed(panel, &[Event::Refused(session(1))]);
    assert_eq!((panel.mode(), panel.is_asking()), (Mode::Editing, false));
    assert!(!run(&[]).0.is_asking(), "not once there is access");
}

#[test]
fn a_desktop_that_cannot_give_access_is_never_asked() {
    let (panel, did) = feed(Panel::default(), &[Event::Support(false), Event::Enable, Event::Enable]);
    assert_eq!((panel.mode(), panel.is_supported(), panel.is_asking(), did), (Mode::Preview, false, false, vec![]));
    // Preview goes on, and once the desktop can, asking works.
    let (panel, did) = feed(panel, &[DOWN, UP, Event::Support(true), Event::Enable]);
    assert_eq!((panel.mode(), panel.is_supported(), did), (Mode::Requesting, true, vec![EXPLAIN, request(1)]));
}

#[test]
fn losing_support_takes_no_access_away_and_spoils_no_tap() {
    let (panel, did) = run(&[Event::Arm, DOWN, Event::Support(false), UP]);
    assert_eq!((panel.mode(), did), (Mode::Ready, vec![act(1)]));
}
