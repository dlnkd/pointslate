//! Whether the panel may act, and what changes that.
//!
//! Every change of mode spoils a tap that is in progress, and only Ready lets a new one start. P05 adds the rest:
//! permission, sessions, locking and stale events.

use crate::tap::{self, Effect};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Taps do nothing until the user arms the panel.
    #[default]
    Paused,
    /// Taps act.
    Ready,
    /// The editor is open. Taps do nothing, and the panel can't be armed.
    Editing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Tap(tap::Event),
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Panel {
    mode: Mode,
    collapsed: bool,
    tap: tap::State,
}

impl Panel {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed
    }

    /// The tile to draw as pressed.
    pub fn pressed(&self) -> Option<tap::Tile> {
        self.tap.pressed()
    }

    fn switch(&mut self, mode: Mode) {
        self.mode = mode;
        self.tap.spoil();
    }
}

/// Returns the panel after `event`, and what to do about it.
pub fn update(mut panel: Panel, event: Event) -> (Panel, Vec<Effect>) {
    let mut effects = Vec::new();
    match event {
        Event::Tap(event) => {
            (panel.tap, effects) = tap::update(panel.tap, event);
            // Keep track of contacts in every mode, but let none of them become a tap.
            if panel.mode != Mode::Ready {
                panel.tap.spoil();
                effects.clear();
            }
        }
        Event::Arm if panel.mode == Mode::Paused && !panel.collapsed => panel.switch(Mode::Ready),
        Event::Arm => {}
        Event::Pause if panel.mode == Mode::Ready => panel.switch(Mode::Paused),
        Event::Pause => {}
        Event::Collapse => {
            panel.collapsed = true;
            panel.switch(if panel.mode == Mode::Editing { Mode::Editing } else { Mode::Paused });
        }
        Event::Expand => panel.collapsed = false,
        Event::OpenEditor => panel.switch(Mode::Editing),
        Event::CloseEditor => panel.switch(Mode::Paused),
        Event::Unmapped => {
            panel.tap = tap::State::default();
            if panel.mode == Mode::Ready {
                panel.mode = Mode::Paused;
            }
        }
    }
    (panel, effects)
}
