//! Asks KWin whether a modifier is on. Plasma 6.6 doesn't report that on the EI connection, and 6.8 does.
//!
//! This is a Wayland connection of its own, because GTK's only tells about keys while a window has the focus.

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};
use wayland_protocols_plasma::keystate::client::org_kde_kwin_keystate::{Event, Key, OrgKdeKwinKeystate, State};

pub struct Modifiers {
    keystate: OrgKdeKwinKeystate,
    queue: EventQueue<On>,
    on: On,
}

/// The modifiers that are held, latched or locked. Not Caps Lock and the like, which don't change a shortcut.
#[derive(Default)]
struct On(Vec<Key>);

impl Modifiers {
    /// Version 5 of the protocol is the first with Shift, Ctrl, Alt, Meta and AltGr.
    const VERSION: u32 = 5;

    /// Returns None if the desktop can't tell.
    pub fn connect() -> Option<Self> {
        let connection = Connection::connect_to_env().ok()?;
        let (globals, queue) = registry_queue_init(&connection).ok()?;
        let keystate = globals.bind(&queue.handle(), Self::VERSION..=Self::VERSION, ()).ok()?;
        Some(Self { keystate, queue, on: On::default() })
    }

    /// Whether any modifier is on at this moment. This waits for KWin's answer, which takes well under a millisecond.
    /// While KWin doesn't answer, no window on the desktop does anything, so waiting makes nothing worse.
    pub fn any_on(&mut self) -> Option<bool> {
        self.keystate.fetchStates();
        self.queue.roundtrip(&mut self.on).ok()?;
        Some(!self.on.0.is_empty())
    }
}

impl Dispatch<OrgKdeKwinKeystate, ()> for On {
    fn event(on: &mut Self, _: &OrgKdeKwinKeystate, event: Event, (): &(), _: &Connection, _: &QueueHandle<Self>) {
        // A newer desktop may know keys that this doesn't. They aren't needed.
        let Event::StateChanged { key, state } = event else { return };
        let (Ok(key), Ok(state)) = (Key::try_from(key), State::try_from(state)) else { return };
        if matches!(key, Key::Shift | Key::Control | Key::Alt | Key::Meta | Key::Altgr) {
            on.0.retain(|&k| k != key);
            if state != State::Unlocked {
                on.0.push(key);
            }
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for On {
    fn event(_: &mut Self, _: &WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
