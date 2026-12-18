//! Whether the panel may act, and what changes that.
//!
//! Every change of mode spoils a tap that is in progress. Only Ready lets a tap reach another app, and the only way
//! there is: the user asks for access, the desktop grants it, and the user arms the panel. P05 and P07 add locking,
//! stale events and interrupted sends.

use crate::tap::{self, Tile};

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Tap(tap::Event),
    /// The user asked for keyboard access.
    Enable,
    /// The desktop gave access, and a keyboard is ready for use.
    Granted,
    /// The user or the desktop said no, or there was no usable keyboard.
    Refused,
    /// Access ended: revoked, disconnected or failed.
    Lost,
    Arm,
    Pause,
    Collapse,
    /// Shows the whole panel again.
    Expand,
    OpenEditor,
    CloseEditor,
    /// The panel left the screen, so the release of any contact that was down may never arrive.
    Unmapped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Run the tile's action, once.
    Activate(Tile),
    /// Say what the tile would do. Nothing may be sent.
    Explain(Tile),
    /// Ask the desktop for keyboard access, once.
    RequestAccess,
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
    /// Only ever true with access, outside the editor and while the whole panel shows.
    armed: bool,
    editing: bool,
    collapsed: bool,
    tap: tap::State,
}

impl Panel {
    pub fn mode(&self) -> Mode {
        match self.access {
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
        Event::Tap(event) => {
            let tapped;
            (panel.tap, tapped) = tap::update(panel.tap, event);
            match before {
                Mode::Ready => effects.extend(tapped.map(Effect::Activate)),
                Mode::Preview => effects.extend(tapped.map(Effect::Explain)),
                // Keep track of contacts in every mode, but let none of them become a tap.
                Mode::Requesting | Mode::Paused | Mode::Editing => panel.tap.spoil(),
            }
        }
        Event::Enable if panel.access == Access::None => {
            panel.access = Access::Requested;
            effects.push(Effect::RequestAccess);
        }
        // An answer that nobody is waiting for any more gives nothing.
        Event::Granted if panel.access == Access::Requested => panel.access = Access::Granted,
        Event::Refused if panel.access == Access::Requested => panel.access = Access::None,
        Event::Enable | Event::Granted | Event::Refused => {}
        Event::Lost => {
            panel.access = Access::None;
            panel.armed = false;
        }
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
