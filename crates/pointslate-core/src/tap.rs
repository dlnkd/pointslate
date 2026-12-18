//! Decides when pressing on the panel counts as a tap.
//!
//! A tap needs one contact (a finger or the mouse button) that goes down on a tile, never leaves it, and comes up on
//! it. Anything else does nothing. There is no clock here, so however long a tile is held, it acts once, on release.
//!
//! Whether the panel may act at all is up to [`crate::panel`].

/// One finger or mouse button, from when it goes down until it comes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact(pub u64);

/// A tile's slot: 0 to 5, across each row from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile(pub u8);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Run the tile's action, once.
    Activate(Tile),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Every contact that is down, including those that can no longer become a tap. A new tap can't start until all
    /// of them are up.
    down: Vec<Contact>,
    /// The contact that will act if it comes up now, and its tile.
    candidate: Option<(Contact, Tile)>,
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
}

/// Returns the state after `event`, and what to do about it.
pub fn update(mut state: State, event: Event) -> (State, Vec<Effect>) {
    let mut effects = Vec::new();
    match event {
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
            state.down.retain(|&c| c != contact);
            if let Some((_, tile)) = state.candidate.take_if(|&mut (c, _)| c == contact)
                && over == Some(tile)
            {
                effects.push(Effect::Activate(tile));
            }
        }
        Event::Cancel(contact) => {
            state.down.retain(|&c| c != contact);
            state.candidate = state.candidate.filter(|&(c, _)| c != contact);
        }
    }
    (state, effects)
}
