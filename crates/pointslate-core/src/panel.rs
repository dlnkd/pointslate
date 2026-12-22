//! Whether the panel may act, and what changes that.
//!
//! Every change of mode spoils a tap that is in progress. Only Ready lets a tap reach another app, and the only way
//! there is: the user asks for access, the desktop grants it, and the user arms the panel.
//!
//! News about access can arrive late, so it carries the number of the request it belongs to. News about any other
//! request than the current one is ignored.
//!
//! Only one action is under way at a time. Until the desktop has confirmed it, further taps do nothing. They aren't
//! saved up for later, because the user may have moved on by then.

use crate::tap::{self, Tile, Time};

/// One request for keyboard access, and the access that came of it. Each request has its own number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Session(u64);

/// One action that was started. Each has its own number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Job(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// There is no keyboard access. A tap only explains what it would do.
    Preview,
    /// The desktop is asking the user for access. Taps do nothing.
    Requesting,
    /// There is access, but taps do nothing until the user arms the panel.
    Paused,
    /// Taps act.
    Ready,
    /// The editor is open. Taps do nothing, and the panel can't be armed.
    Editing,
    /// The screen is locked, or the computer is going to sleep. Nothing works until that is over.
    Suspended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Tap(tap::Event, Time),
    /// The user asked for keyboard access.
    Enable,
    /// Whether this desktop can give keyboard access at all, and the panel could use it. Until this says no, the panel
    /// assumes that it can. Without support, [`Event::Enable`] does nothing.
    Support(bool),
    /// The desktop gave access, and a keyboard is ready for use.
    Granted(Session),
    /// The user or the desktop said no, or there was no usable keyboard.
    Refused(Session),
    /// The desktop takes no keys for now. There is still access.
    Stalled(Session),
    /// Another keyboard layout is in use. What a tile would press may have changed since the tap began.
    LayoutChanged(Session),
    /// Access ended: revoked, disconnected or failed.
    Lost(Session),
    /// The media buttons are for another player now, or for none. What a tile would do may have changed since the tap
    /// began.
    PlayerChanged,
    /// The desktop confirmed that it has everything that belongs to this action.
    Done(Job),
    Arm,
    Pause,
    Collapse,
    /// Shows the whole panel again.
    Expand,
    OpenEditor,
    CloseEditor,
    /// The panel has other tiles now, or others in the same places.
    Replaced,
    /// The screen is being locked, or the computer is going to sleep.
    Suspend,
    Resume,
    /// The panel left the screen, so the release of any contact that was down may never arrive.
    Unmapped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Run the tile's action, once, and only with the access from this session. [`Event::Done`] has to follow, or
    /// [`Event::Lost`] if that takes too long.
    Activate(Tile, Session, Job),
    /// Say that the last action is still under way. The tap is forgotten.
    Busy(Tile),
    /// Say what the tile would do. Nothing may be sent.
    Explain(Tile),
    /// Ask the desktop for keyboard access, once.
    RequestAccess(Session),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Access {
    #[default]
    None,
    Requested,
    Granted,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Panel {
    access: Access,
    /// The latest request. News about earlier ones is out of date.
    session: Session,
    /// The action that the desktop hasn't confirmed yet.
    sending: Option<Job>,
    /// The latest action.
    job: Job,
    /// Only ever true with access, outside the editor, while the whole panel shows and the screen isn't locked.
    armed: bool,
    editing: bool,
    suspended: bool,
    collapsed: bool,
    /// See [`Event::Support`].
    unsupported: bool,
    tap: tap::State,
}

impl Panel {
    pub fn mode(&self) -> Mode {
        match self.access {
            _ if self.suspended => Mode::Suspended,
            _ if self.editing => Mode::Editing,
            Access::None => Mode::Preview,
            Access::Requested => Mode::Requesting,
            Access::Granted if self.armed => Mode::Ready,
            Access::Granted => Mode::Paused,
        }
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed
    }

    /// Whether the desktop is asking the user about access now. The mode can be another one then, such as Editing.
    pub fn is_asking(&self) -> bool {
        self.access == Access::Requested
    }

    /// Whether asking for keyboard access makes sense on this desktop.
    pub fn is_supported(&self) -> bool {
        !self.unsupported
    }

    /// Whether this session has access now.
    pub fn has_access(&self, session: Session) -> bool {
        self.access == Access::Granted && self.session == session
    }

    /// Whether the desktop hasn't confirmed this action yet.
    pub fn is_sending(&self, job: Job) -> bool {
        self.sending == Some(job)
    }

    /// The tile to draw as pressed.
    pub fn pressed(&self) -> Option<Tile> {
        self.tap.pressed()
    }
}

/// Returns the panel after `event`, and what to do about it.
pub fn update(mut panel: Panel, event: Event) -> (Panel, Vec<Effect>) {
    let before = panel.mode();
    let mut effects = Vec::new();
    match event {
        Event::Tap(event, now) => {
            let tapped;
            (panel.tap, tapped) = tap::update(panel.tap, event, now);
            match before {
                Mode::Ready => {
                    if let Some(tile) = tapped {
                        effects.push(match panel.sending {
                            Some(_) => Effect::Busy(tile),
                            None => {
                                panel.job.0 += 1;
                                panel.sending = Some(panel.job);
                                Effect::Activate(tile, panel.session, panel.job)
                            }
                        });
                    }
                }
                Mode::Preview => effects.extend(tapped.map(Effect::Explain)),
                // Keep track of contacts in every mode, but let none of them become a tap.
                Mode::Requesting | Mode::Paused | Mode::Editing | Mode::Suspended => panel.tap.spoil(),
            }
        }
        Event::Enable if panel.access == Access::None && !panel.suspended && !panel.unsupported => {
            panel.access = Access::Requested;
            panel.session.0 += 1;
            effects.push(Effect::RequestAccess(panel.session));
        }
        Event::Enable => {}
        Event::Support(supported) => panel.unsupported = !supported,
        Event::Granted(session)
        | Event::Refused(session)
        | Event::Stalled(session)
        | Event::LayoutChanged(session)
        | Event::Lost(session)
            if session != panel.session => {}
        Event::Granted(_) if panel.access == Access::Requested => panel.access = Access::Granted,
        Event::Refused(_) if panel.access == Access::Requested => panel.access = Access::None,
        Event::Granted(_) | Event::Refused(_) => {}
        Event::Stalled(_) => panel.armed = false,
        Event::LayoutChanged(_) | Event::PlayerChanged => panel.tap.spoil(),
        Event::Lost(_) => {
            panel.access = Access::None;
            panel.armed = false;
            panel.sending = None;
        }
        Event::Done(job) if panel.sending == Some(job) => panel.sending = None,
        Event::Done(_) => {}
        Event::Arm => panel.armed = before == Mode::Ready || before == Mode::Paused && !panel.collapsed,
        Event::Pause => panel.armed = false,
        Event::Collapse => {
            panel.collapsed = true;
            panel.armed = false;
            panel.tap.spoil();
        }
        Event::Expand => panel.collapsed = false,
        Event::OpenEditor => {
            panel.editing = true;
            panel.armed = false;
        }
        Event::CloseEditor => panel.editing = false,
        Event::Replaced => {
            panel.armed = false;
            panel.tap.spoil();
        }
        Event::Suspend => {
            panel.suspended = true;
            panel.armed = false;
        }
        Event::Resume => panel.suspended = false,
        Event::Unmapped => {
            panel.armed = false;
            panel.tap = tap::State::default();
        }
    }
    if panel.mode() != before {
        panel.tap.spoil();
    }
    (panel, effects)
}
