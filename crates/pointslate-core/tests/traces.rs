//! Compares the panel with a separate description of what counts as a tap, over every short trace and many long ones.

use pointslate_core::panel::{Effect, Event, Mode, Panel, update};
use pointslate_core::tap::{self, Contact, ECHO, Tile, Time};

const MOUSE: Contact = Contact::Mouse;
const FINGERS: [Contact; 2] = [Contact::Touch(1), Contact::Touch(2)];
const PLACES: [Option<Tile>; 3] = [None, Some(Tile(0)), Some(Tile(1))];

/// What was seen at one moment: the event, its time, and the mode before it.
type Step = (Event, u32, Mode);

fn is_touch(contact: Contact) -> bool {
    matches!(contact, Contact::Touch(_))
}

/// Whether the trace's last event completes a tap, and where. It looks back over the whole trace and keeps no state,
/// so that it can't share a mistake with the code it checks.
fn completes_a_tap(trace: &[Step]) -> Option<Tile> {
    use tap::Event::*;
    let (&(Event::Tap(Release(contact, Some(tile)), _), _, _), earlier) = trace.split_last()? else { return None };
    let start = earlier.iter().rposition(|&(event, _, _)| matches!(event, Event::Tap(Press(c, _), _) if c == contact))?;
    // It went down on the same tile, in a mode that lets a tap start, and as the only contact.
    if !matches!(earlier[start].0, Event::Tap(Press(_, over), _) if over == Some(tile))
        || is_echo(&earlier[..=start])
        || anything_down(&earlier[..start])
    {
        return None;
    }
    let mode = earlier[start].2;
    let undisturbed = (start + 1..earlier.len()).all(|i| match earlier[i].0 {
        Event::Tap(Move(c, over), _) => c != contact || over == Some(tile),
        Event::Tap(Release(c, _) | Cancel(c), _) => c != contact,
        Event::Tap(Press(..), _) => is_echo(&earlier[..=i]),
        // Any other event interrupts, unless it changed nothing.
        Event::Arm | Event::Expand | Event::Resume | Event::CloseEditor | Event::Enable => true,
        _ => false,
    }) && trace[start..].iter().all(|&(_, _, m)| m == mode);
    (undisturbed && matches!(mode, Mode::Ready | Mode::Preview)).then_some(tile)
}

/// Whether the trace ends with a mouse press that only repeats a touch.
fn is_echo(trace: &[Step]) -> bool {
    use tap::Event::*;
    let Some((&(Event::Tap(Press(MOUSE, over), _), now, mode), earlier)) = trace.split_last() else { return false };
    let just_touched = since_unmapped(earlier)
        .iter()
        .any(|&(event, then, _)| matches!(event, Event::Tap(Release(c, _) | Cancel(c), _) if is_touch(c)) && now - then < ECHO);
    // Or a finger is on the same tile, and lifting it now would be a tap.
    let lifting = |finger| [earlier, &[(Event::Tap(Release(finger, over), Time(now)), now, mode)]].concat();
    (just_touched || FINGERS.iter().any(|&finger| completes_a_tap(&lifting(finger)).is_some())) && !is_down(earlier, MOUSE)
}

fn since_unmapped(trace: &[Step]) -> &[Step] {
    &trace[trace.iter().rposition(|&(event, _, _)| event == Event::Unmapped).map_or(0, |i| i + 1)..]
}

/// Whether the contact went down and hasn't come up.
fn is_down(trace: &[Step], contact: Contact) -> bool {
    use tap::Event::*;
    let last = trace.iter().enumerate().rev().find_map(|(i, &(event, _, _))| match event {
        Event::Unmapped => Some(false),
        Event::Tap(Release(c, _) | Cancel(c), _) if c == contact => Some(false),
        Event::Tap(Press(c, _), _) if c == contact && !is_echo(&trace[..=i]) => Some(true),
        _ => None,
    });
    last == Some(true)
}

fn anything_down(trace: &[Step]) -> bool {
    [MOUSE, FINGERS[0], FINGERS[1]].iter().any(|&contact| is_down(trace, contact))
}

/// Feeds one event to the panel, and checks what came of it.
fn step(panel: Panel, trace: &mut Vec<Step>, event: Event, now: u32) -> Panel {
    trace.push((event, now, panel.mode()));
    let mode = panel.mode();
    let (panel, effects) = update(panel, event);
    let acts: Vec<_> = effects
        .iter()
        .filter_map(|effect| match *effect {
            Effect::Activate(tile, ..) | Effect::Explain(tile) => Some(tile),
            Effect::RequestAccess(_) | Effect::Busy(_) => None,
        })
        .collect();
    let expected: Vec<_> = completes_a_tap(trace).into_iter().collect();
    assert!(
        acts == expected,
        "the panel did {acts:?}, not {expected:?}, after:\n{}",
        trace.iter().map(|(event, now, mode)| format!("  {now:>5} ms, {mode:?}: {event:?}\n")).collect::<String>()
    );
    assert!(effects.iter().all(|effect| match effect {
        Effect::Activate(..) => mode == Mode::Ready,
        Effect::Explain(_) => mode == Mode::Preview,
        Effect::RequestAccess(_) => true,
        Effect::Busy(_) => false,
    }));
    // The desktop confirms everything at once here.
    effects.iter().fold(panel, |panel, effect| match *effect {
        Effect::Activate(_, _, job) => update(panel, Event::Done(job)).0,
        _ => panel,
    })
}

/// Every event that a contact can cause.
fn contact_events() -> Vec<tap::Event> {
    let mut events = Vec::new();
    for contact in [MOUSE, FINGERS[0], FINGERS[1]] {
        for over in PLACES {
            events.extend([tap::Event::Press(contact, over), tap::Event::Move(contact, over), tap::Event::Release(contact, over)]);
        }
        events.push(tap::Event::Cancel(contact));
    }
    events
}

/// Everything else that can happen while there is access.
const OTHERS: [Event; 10] = [
    Event::Arm,
    Event::Pause,
    Event::Collapse,
    Event::Expand,
    Event::OpenEditor,
    Event::CloseEditor,
    Event::Replaced,
    Event::Suspend,
    Event::Resume,
    Event::Unmapped,
];

fn ready() -> Panel {
    let (panel, effects) = update(Panel::default(), Event::Enable);
    let [Effect::RequestAccess(session)] = effects[..] else { panic!("{effects:?}") };
    update(update(panel, Event::Granted(session)).0, Event::Arm).0
}

#[test]
fn every_short_trace() {
    const LENGTH: u32 = 4;
    fn explore(panel: &Panel, trace: &mut Vec<Step>, left: u32, count: &mut u64) {
        *count += 1;
        if left == 0 {
            return;
        }
        let now = 10 * trace.len() as u32;
        let taps = contact_events().into_iter().map(|event| Event::Tap(event, Time(now)));
        for event in taps.chain(OTHERS) {
            let next = step(panel.clone(), trace, event, now);
            explore(&next, trace, left - 1, count);
            trace.pop();
        }
    }
    let mut count = 0;
    // The shortest first, so that a failure shows the simplest case.
    for length in 1..=LENGTH {
        explore(&ready(), &mut Vec::new(), length, &mut count);
    }
    println!("{count} traces");
    assert!(count > 2_000_000);
}

#[test]
fn many_long_traces() {
    // A small generator with a fixed seed, so that a failure can be repeated.
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below as u64) as usize
    };
    let contacts = contact_events();
    let mut taps = 0;
    for _ in 0..40_000 {
        let (mut panel, mut trace, mut now) = (ready(), Vec::new(), 0);
        for _ in 0..40 {
            now += [1, 10, 60, 300, 600][random(5)];
            // Arm more often than the events that disarm, and often lift what was just pressed.
            let event = match (random(12), trace.last()) {
                (0, _) => OTHERS[random(OTHERS.len())],
                (1 | 2, _) => Event::Arm,
                (3..=7, Some(&(Event::Tap(tap::Event::Press(contact, over), _), _, _))) => {
                    Event::Tap(tap::Event::Release(contact, over), Time(now))
                }
                _ => Event::Tap(contacts[random(contacts.len())], Time(now)),
            };
            panel = step(panel, &mut trace, event, now);
            taps += usize::from(completes_a_tap(&trace).is_some());
        }
    }
    println!("{taps} taps");
    assert!(taps > 10_000, "only {taps} taps: the traces don't test much");
}
