//! Decides when pressing on the panel counts as a tap.
//!
//! A tap needs one contact (a finger or the mouse button) that goes down on a tile, never leaves it, and comes up on
//! it. Anything else does nothing. However long a tile is held, it acts once, on release.
//!
//! Some systems replay a touch as a mouse click. Such an echo must neither act again nor cancel the touch.
//!
//! Whether the panel may act at all is up to [`crate::panel`].

/// What presses on the panel, from when it goes down until it comes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contact {
    /// The main mouse button.
    Mouse,
    /// One finger. The number is only its own while it is down.
    Touch(u64),
}

/// A tile's slot: 0 to 5, across each row from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile(pub u8);

/// Milliseconds on any clock that doesn't jump. It may wrap around.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The contact went down, over a tile or over nothing.
    Press(Contact, Option<Tile>),
    /// The contact moved, and is now over this.
    Move(Contact, Option<Tile>),
    /// The contact came up over this.
    Release(Contact, Option<Tile>),
    /// The desktop took the contact away.
    Cancel(Contact),
}

impl Event {
    pub fn contact(self) -> Contact {
        match self {
            Self::Press(contact, _) | Self::Move(contact, _) | Self::Release(contact, _) | Self::Cancel(contact) => contact,
        }
    }
}

/// For how long after a touch a mouse press is taken for its echo.
pub const ECHO: u32 = 500;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Every contact that is down, including those that can no longer become a tap. A new tap can't start until all
    /// of them are up.
    down: Vec<Contact>,
    /// The contact that will act if it comes up now, and its tile.
    candidate: Option<(Contact, Tile)>,
    /// When a finger last came up.
    touched: Option<Time>,
}

impl State {
    /// The tile to draw as pressed.
    pub fn pressed(&self) -> Option<Tile> {
        self.candidate.map(|(_, tile)| tile)
    }

    /// Makes sure that no contact that is down now can act. They are still tracked, so that their release is harmless.
    pub fn spoil(&mut self) {
        self.candidate = None;
    }

    /// Whether a mouse press over this is the echo of a touch: of one that just ended, or of the one that is pressing
    /// the same tile now. While the button is down already, another press means that its release got lost, and the
    /// first press must not act any more.
    fn is_echo(&self, over: Option<Tile>, now: Time) -> bool {
        let just_touched = self.touched.is_some_and(|then| now.0.wrapping_sub(then.0) < ECHO);
        let touching = matches!(self.candidate, Some((Contact::Touch(_), tile)) if over == Some(tile));
        (just_touched || touching) && !self.down.contains(&Contact::Mouse)
    }

    fn lift(&mut self, contact: Contact, now: Time) {
        self.down.retain(|&c| c != contact);
        if matches!(contact, Contact::Touch(_)) {
            self.touched = Some(now);
        }
    }
}

/// Returns the state after `event`, and the tile that it completed a tap on.
pub fn update(mut state: State, event: Event, now: Time) -> (State, Option<Tile>) {
    let mut tapped = None;
    match event {
        // Not tracked either, so it can't get in the way of the next tap.
        Event::Press(Contact::Mouse, over) if state.is_echo(over, now) => {}
        Event::Press(contact, over) => {
            // A second contact spoils the first one, and isn't a tap itself.
            state.candidate = if state.down.is_empty() { over.map(|tile| (contact, tile)) } else { None };
            if !state.down.contains(&contact) {
                state.down.push(contact);
            }
        }
        Event::Move(contact, over) => {
            // Coming back doesn't undo this: the candidate is gone until the next press.
            state.candidate = state.candidate.filter(|&(c, tile)| c != contact || over == Some(tile));
        }
        Event::Release(contact, over) => {
            state.lift(contact, now);
            if let Some((_, tile)) = state.candidate.take_if(|&mut (c, _)| c == contact)
                && over == Some(tile)
            {
                tapped = Some(tile);
            }
        }
        Event::Cancel(contact) => {
            state.lift(contact, now);
            state.candidate = state.candidate.filter(|&(c, _)| c != contact);
        }
    }
    (state, tapped)
}
