//! Changing a panel. A draft is a copy: the panel in use stays as it is until the draft is finished and taken over, and
//! nothing here can act.

use crate::profile::{
    Action, Button, Chord, Color, Icon, Id, Key, Letter, MAX_BUTTONS, MAX_COLUMNS, Media, Paint, Profile, Reason, Refusal, Slot, Span, Text,
};

/// An action with a name and a picture, to choose from a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    /// Short enough for a label.
    pub name: &'static str,
    pub icon: Icon,
    pub action: Action,
}

const fn letter(shift: bool, letter: char) -> Action {
    match Letter::new(letter) {
        Some(letter) => Action::Chord(Chord::ctrl(shift, Key::Letter(letter))),
        None => panic!("presets use capital letters"),
    }
}

const fn tab(shift: bool) -> Action {
    Action::Chord(Chord::ctrl(shift, Key::TAB))
}

const fn preset(name: &'static str, icon: Icon, action: Action) -> Preset {
    Preset { name, icon, action }
}

/// What most browsers and many other apps do with these shortcuts. No two have the same action.
pub const PRESETS: &[Preset] = &[
    preset("New tab", Icon::Plus, letter(false, 'T')),
    preset("Close tab", Icon::Keyboard, letter(false, 'W')),
    preset("Reopen tab", Icon::Restore, letter(true, 'T')),
    preset("Next tab", Icon::NextTab, tab(false)),
    preset("Previous tab", Icon::NextTab, tab(true)),
    preset("Find", Icon::Search, letter(false, 'F')),
    preset("Address", Icon::Globe, letter(false, 'L')),
    preset("Reload", Icon::Restore, letter(false, 'R')),
    preset("New window", Icon::Plus, letter(false, 'N')),
    preset("Bookmark", Icon::Star, letter(false, 'D')),
    preset("Undo", Icon::Undo, letter(false, 'Z')),
    preset("Redo", Icon::Redo, letter(true, 'Z')),
    preset("Cut", Icon::Keyboard, letter(false, 'X')),
    preset("Copy", Icon::Keyboard, letter(false, 'C')),
    preset("Paste", Icon::Keyboard, letter(false, 'V')),
    preset("Select all", Icon::Keyboard, letter(false, 'A')),
    preset("Save", Icon::Keyboard, letter(false, 'S')),
    preset("Play / pause", Icon::Play, Action::Media(Media::PlayPause)),
    preset("Next track", Icon::Next, Action::Media(Media::Next)),
    preset("Previous track", Icon::Previous, Action::Media(Media::Previous)),
];

/// Why a button can't go where it was meant to. The draft is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// Another button is there, and the two can't swap. This is its label.
    Taken(String),
    /// A wide button would stick out of its row.
    Edge,
    /// The panel has as many buttons as it can have.
    Full,
}

/// What a new button is when no preset was chosen for it: a shortcut for the user to set. No preset has Ctrl+B.
pub const BLANK: Preset = preset("Shortcut", Icon::Keyboard, letter(false, 'B'));

/// A panel that is being changed. No two of its buttons are ever in the same place, and none sticks out of its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    original: Profile,
    columns: u8,
    buttons: Vec<Button>,
    /// The columns and buttons before each change, oldest first.
    history: Vec<(u8, Vec<Button>)>,
    /// The button whose label the last change was to. Typing a label is one change, however many letters it has.
    typing: Option<usize>,
}

impl Draft {
    pub fn new(profile: &Profile) -> Self {
        let (original, columns, buttons) = (profile.clone(), profile.columns(), profile.buttons().to_vec());
        Self { original, columns, buttons, history: Vec::new(), typing: None }
    }

    pub fn name(&self) -> &str {
        self.original.name()
    }

    pub fn buttons(&self) -> &[Button] {
        &self.buttons
    }

    pub fn is_changed(&self) -> bool {
        !self.is_like(&self.original)
    }

    /// Whether the draft has the same buttons as this panel, in the same places.
    pub fn is_like(&self, panel: &Profile) -> bool {
        self.columns == panel.columns() && self.buttons == panel.buttons()
    }

    pub fn columns(&self) -> u8 {
        self.columns
    }

    /// The rows from the top to the last button.
    pub fn rows(&self) -> u8 {
        self.buttons.iter().map(|button| button.slot.row() + 1).max().unwrap_or(0)
    }

    /// Changes how many places there are in a row. The buttons keep their order and fill the rows anew, without gaps. A
    /// wide one becomes a narrow one where there is only one place. If that would take too many rows nothing changes, and
    /// this returns false.
    pub fn set_columns(&mut self, columns: u8) -> bool {
        if columns == 0 || columns > MAX_COLUMNS {
            return false;
        }
        if columns == self.columns {
            return true;
        }
        let mut order: Vec<usize> = (0..self.buttons.len()).collect();
        order.sort_by_key(|&button| self.buttons[button].slot);
        let mut buttons = self.buttons.clone();
        let (mut column, mut row) = (0, 0);
        for button in order {
            let button = &mut buttons[button];
            if columns == 1 {
                button.span = Span::One;
            }
            if column + button.span.cells() > columns {
                (column, row) = (0, row + 1);
            }
            let Some(slot) = Slot::new(column, row) else { return false };
            button.slot = slot;
            column += button.span.cells();
        }
        self.edit(None, |now, all| (*now, *all) = (columns, buttons));
        true
    }

    /// The preset that does what this button does, by its place in [`PRESETS`].
    pub fn preset(&self, button: usize) -> Option<usize> {
        let action = self.buttons.get(button)?.action;
        PRESETS.iter().position(|preset| preset.action == action)
    }

    /// Changes nothing if the text can't be a label, and returns why: [`Reason::Label`] if there is nothing to read
    /// in it, and [`Reason::Schema`] for its length or its characters.
    pub fn set_label(&mut self, button: usize, label: &str) -> Result<(), Reason> {
        let label = Text::new(label.to_owned()).ok_or(Reason::Schema)?;
        if label.is_blank() {
            return Err(Reason::Label);
        }
        self.edit(Some(button), |_, buttons| {
            if let Some(button) = buttons.get_mut(button) {
                button.label = label;
            }
        });
        Ok(())
    }

    pub fn set_icon(&mut self, button: usize, icon: Icon) {
        self.change(button, |button| button.icon = icon);
    }

    pub fn set_color(&mut self, button: usize, color: impl Into<Paint>) {
        let color = color.into();
        self.change(button, |button| button.color = color);
    }

    pub fn set_action(&mut self, button: usize, action: Action) {
        self.change(button, |button| button.action = action);
    }

    /// Gives the button the preset's action, name and picture. Its color stays.
    pub fn apply(&mut self, button: usize, preset: &Preset) {
        let label = Text::new(preset.name.to_owned()).expect("a test reads them all");
        self.change(button, |button| {
            button.label = label;
            button.icon = preset.icon;
            button.action = preset.action;
        });
    }

    /// The button that has this place, or is wide and reaches into it.
    pub fn at(&self, slot: Slot) -> Option<usize> {
        self.buttons.iter().position(|button| meet(button.slot, button.span, slot, Span::One))
    }

    /// Moves a button to a free place, or lets it swap with the button there if that one is as wide and starts there.
    pub fn move_to(&mut self, button: usize, to: Slot) -> Result<(), Conflict> {
        let Some(moving) = self.buttons.get(button) else { return Ok(()) };
        let (from, span) = (moving.slot, moving.span);
        if to.column() + span.cells() > self.columns {
            return Err(Conflict::Edge);
        }
        let mut there = self.buttons.iter().enumerate().filter(|&(other, _)| other != button);
        let mut there = there.by_ref().filter(|(_, other)| meet(other.slot, other.span, to, span));
        let swap = match (there.next(), there.next()) {
            (None, _) => None,
            (Some((other, with)), None) if with.slot == to && with.span == span => Some(other),
            (Some((_, other)), _) => return Err(Conflict::Taken(other.label.as_str().to_owned())),
        };
        self.edit(None, |_, buttons| {
            buttons[button].slot = to;
            if let Some(other) = swap {
                buttons[other].slot = from;
            }
        });
        Ok(())
    }

    /// Makes a button one or two places wide. A wide one needs the place to its right, in the same row.
    pub fn set_span(&mut self, button: usize, span: Span) -> Result<(), Conflict> {
        let Some(slot) = self.buttons.get(button).map(|button| button.slot) else { return Ok(()) };
        if span == Span::Two {
            if slot.column() + 1 >= self.columns {
                return Err(Conflict::Edge);
            }
            let neighbor = Slot::new(slot.column() + 1, slot.row()).and_then(|next| self.at(next)).filter(|&other| other != button);
            if let Some(other) = neighbor {
                return Err(Conflict::Taken(self.buttons[other].label.as_str().to_owned()));
            }
        }
        self.edit(None, |_, buttons| buttons[button].span = span);
        Ok(())
    }

    /// Takes a button away. Its place stays empty, and the buttons after it move up in [`Self::buttons`].
    pub fn remove(&mut self, button: usize) {
        if button < self.buttons.len() {
            self.edit(None, |_, buttons| {
                buttons.remove(button);
            });
        }
    }

    /// Puts a new button with the preset's action, name and picture in an empty place, and returns where it is in
    /// [`Self::buttons`].
    pub fn add(&mut self, slot: Slot, preset: &Preset) -> Result<usize, Conflict> {
        if let Some(other) = self.at(slot) {
            return Err(Conflict::Taken(self.buttons[other].label.as_str().to_owned()));
        }
        if self.buttons.len() >= MAX_BUTTONS {
            return Err(Conflict::Full);
        }
        if slot.column() >= self.columns {
            return Err(Conflict::Edge);
        }
        let id = (1..).map(|n| format!("button-{n}")).find(|id| self.buttons.iter().all(|button| button.id.as_str() != id));
        let id = id.and_then(Id::new).expect("some number is free, and the name is a fine id");
        let label = Text::new(preset.name.to_owned()).expect("a test reads them all");
        let button = Button { id, slot, span: Span::One, label, icon: preset.icon, color: Color::Slate.into(), action: preset.action };
        self.edit(None, |_, buttons| buttons.push(button));
        Ok(self.buttons.len() - 1)
    }

    /// Puts another panel's buttons in the place of all of the draft's, as one change that can be taken back.
    pub fn replace(&mut self, panel: &Profile) {
        self.edit(None, |columns, buttons| (*columns, *buttons) = (panel.columns(), panel.buttons().to_vec()));
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Takes back the last change. Returns false if there is none.
    pub fn undo(&mut self) -> bool {
        self.typing = None;
        match self.history.pop() {
            Some(before) => {
                (self.columns, self.buttons) = before;
                true
            }
            None => false,
        }
    }

    /// The panel that the draft has become. It needs at least one button.
    pub fn finish(&self) -> Result<Profile, Refusal> {
        self.original.with_buttons(self.columns, self.buttons.clone())
    }

    /// Changes one button, if it is there.
    fn change(&mut self, button: usize, change: impl FnOnce(&mut Button)) {
        self.edit(None, |_, buttons| {
            if let Some(button) = buttons.get_mut(button) {
                change(button);
            }
        });
    }

    /// Makes a change, and remembers how the buttons were before it if it changed anything. `typing` says whose label
    /// it was to, if it was to a label.
    fn edit(&mut self, typing: Option<usize>, change: impl FnOnce(&mut u8, &mut Vec<Button>)) {
        let before = (self.columns, self.buttons.clone());
        change(&mut self.columns, &mut self.buttons);
        if (self.columns, &self.buttons) != (before.0, &before.1) {
            if typing.is_none() || typing != self.typing {
                self.history.push(before);
            }
            self.typing = typing;
        }
    }
}

/// Whether two buttons would share a place.
fn meet(a: Slot, wide_a: Span, b: Slot, wide_b: Span) -> bool {
    a.row() == b.row() && a.column() < b.column() + wide_b.cells() && b.column() < a.column() + wide_a.cells()
}
