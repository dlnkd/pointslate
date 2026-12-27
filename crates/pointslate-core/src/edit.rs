//! Changing a panel. A draft is a copy: the panel in use stays as it is until the draft is finished and taken over, and
//! nothing here can act.

use crate::profile::{
    Action, Backdrop, Button, Chord, Color, Icon, Id, Image, Ink, Key, Letter, MAX_BUTTONS, MAX_COLUMNS, Media, Paint, Profile, Reason,
    Refusal, Slot, Span, Text,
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
    preset("Move", Icon::Move, Action::Move),
];

/// Why a button can't go where it was meant to. The draft is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// Another button is there, and the two can't swap. This is its label.
    Taken(String),
    /// A wide button would stick out of its row, or the row would be wider than a panel can be.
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
    now: Content,
    /// What was there before each change, oldest first.
    history: Vec<Content>,
    /// What the last change was to, if it was one of many small ones: those are one change together.
    going_on: Option<Gradual>,
}

/// All of a panel that a draft can change.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Content {
    columns: u8,
    buttons: Vec<Button>,
    background: Backdrop,
}

/// What changes in many small steps: a label with every letter, and an opacity while its slider is dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gradual {
    Label(usize),
    Opacity(Part),
}

/// Something with a backdrop: one of the buttons, by its place in [`Draft::buttons`], or the panel itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Button(usize),
    Panel,
}

impl Content {
    fn of(panel: &Profile) -> Self {
        Self { columns: panel.columns(), buttons: panel.buttons().to_vec(), background: panel.background.clone() }
    }

    fn backdrop(&mut self, part: Part) -> Option<&mut Backdrop> {
        match part {
            Part::Button(button) => self.buttons.get_mut(button).map(|button| &mut button.fill),
            Part::Panel => Some(&mut self.background),
        }
    }
}

impl Draft {
    pub fn new(profile: &Profile) -> Self {
        Self { original: profile.clone(), now: Content::of(profile), history: Vec::new(), going_on: None }
    }

    pub fn name(&self) -> &str {
        self.original.name()
    }

    pub fn buttons(&self) -> &[Button] {
        &self.now.buttons
    }

    pub fn is_changed(&self) -> bool {
        !self.is_like(&self.original)
    }

    /// Whether the draft has the same buttons as this panel, in the same places, and looks the same.
    pub fn is_like(&self, panel: &Profile) -> bool {
        self.now == Content::of(panel)
    }

    pub fn background(&self) -> &Backdrop {
        &self.now.background
    }

    /// Puts an image behind a button or the panel, or takes it away.
    pub fn set_image(&mut self, part: Part, image: Option<Image>) {
        self.edit(None, |now| {
            if let Some(backdrop) = now.backdrop(part) {
                backdrop.image = image;
            }
        });
    }

    /// In percent. More than 100 is 100.
    pub fn set_opacity(&mut self, part: Part, opacity: u8) {
        self.edit(Some(Gradual::Opacity(part)), |now| {
            if let Some(backdrop) = now.backdrop(part) {
                backdrop.opacity = opacity.min(100);
            }
        });
    }

    /// Makes the words and the icon dark or light, or leaves that to PointSlate.
    pub fn set_ink(&mut self, button: usize, ink: Option<Ink>) {
        self.change(button, |button| button.ink = ink);
    }

    /// Shows or hides the line under the name.
    pub fn set_hint(&mut self, button: usize, hint: bool) {
        self.change(button, |button| button.hint = hint);
    }

    pub fn columns(&self) -> u8 {
        self.now.columns
    }

    /// The rows from the top to the last button.
    pub fn rows(&self) -> u8 {
        self.now.buttons.iter().map(|button| button.slot.row() + 1).max().unwrap_or(0)
    }

    /// Changes how many places there are in a row. The buttons keep their order and fill the rows anew, without gaps. A
    /// button that is wider than a row becomes as wide as that. If that would take too many rows nothing changes, and
    /// this returns false.
    pub fn set_columns(&mut self, columns: u8) -> bool {
        if columns == 0 || columns > MAX_COLUMNS {
            return false;
        }
        if columns == self.now.columns {
            return true;
        }
        let mut order: Vec<usize> = (0..self.now.buttons.len()).collect();
        order.sort_by_key(|&button| self.now.buttons[button].slot);
        let mut buttons = self.now.buttons.clone();
        let (mut column, mut row) = (0, 0);
        for button in order {
            let button = &mut buttons[button];
            button.span = Span::new(columns).filter(|row| row.cells() < button.span.cells()).unwrap_or(button.span);
            if column + button.span.cells() > columns {
                (column, row) = (0, row + 1);
            }
            let Some(slot) = Slot::new(column, row) else { return false };
            button.slot = slot;
            column += button.span.cells();
        }
        self.edit(None, |now| (now.columns, now.buttons) = (columns, buttons));
        true
    }

    /// The preset that does what this button does, by its place in [`PRESETS`].
    pub fn preset(&self, button: usize) -> Option<usize> {
        let action = self.now.buttons.get(button)?.action;
        PRESETS.iter().position(|preset| preset.action == action)
    }

    /// Changes nothing if the text can't be a label, and returns why: [`Reason::Label`] if there is nothing to read
    /// in it, and [`Reason::Schema`] for its length or its characters.
    pub fn set_label(&mut self, button: usize, label: &str) -> Result<(), Reason> {
        let label = Text::new(label.to_owned()).ok_or(Reason::Schema)?;
        if label.is_blank() {
            return Err(Reason::Label);
        }
        self.edit(Some(Gradual::Label(button)), |now| {
            if let Some(button) = now.buttons.get_mut(button) {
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
        self.now.buttons.iter().position(|button| meet(button.slot, button.span, slot, Span::ONE))
    }

    /// Moves a button to a free place, or lets it swap with the button there if that one is as wide and starts there.
    pub fn move_to(&mut self, button: usize, to: Slot) -> Result<(), Conflict> {
        let Some(moving) = self.now.buttons.get(button) else { return Ok(()) };
        let (from, span) = (moving.slot, moving.span);
        if to.column() + span.cells() > self.now.columns {
            return Err(Conflict::Edge);
        }
        let mut there = self.now.buttons.iter().enumerate().filter(|&(other, _)| other != button);
        let mut there = there.by_ref().filter(|(_, other)| meet(other.slot, other.span, to, span));
        let swap = match (there.next(), there.next()) {
            (None, _) => None,
            (Some((other, with)), None) if with.slot == to && with.span == span => Some(other),
            (Some((_, other)), _) => return Err(Conflict::Taken(other.label.as_str().to_owned())),
        };
        self.edit(None, |now| {
            now.buttons[button].slot = to;
            if let Some(other) = swap {
                now.buttons[other].slot = from;
            }
        });
        Ok(())
    }

    /// Makes a button as wide as the user wants it. Buttons to its right that are in the way make room, and the panel gets
    /// more columns if its row needs them. Nothing changes if that would be more than a panel can have.
    pub fn set_span(&mut self, button: usize, span: Span) -> Result<(), Conflict> {
        let Some(slot) = self.now.buttons.get(button).map(|button| button.slot) else { return Ok(()) };
        let mut buttons = self.now.buttons.clone();
        buttons[button].span = span;
        let mut right: Vec<usize> = (0..buttons.len()).filter(|&other| buttons[other].slot.row() == slot.row()).collect();
        right.retain(|&other| buttons[other].slot > slot);
        right.sort_by_key(|&other| buttons[other].slot);
        // The first column that is free, after each of them.
        let mut free = slot.column() + span.cells();
        for other in right {
            let other = &mut buttons[other];
            if other.slot.column() < free {
                other.slot = Slot::new(free, slot.row()).ok_or(Conflict::Edge)?;
            }
            free = other.slot.column() + other.span.cells();
        }
        if free > MAX_COLUMNS {
            return Err(Conflict::Edge);
        }
        self.edit(None, |now| (now.columns, now.buttons) = (now.columns.max(free), buttons));
        Ok(())
    }

    /// Takes a button away. Its place stays empty, and the buttons after it move up in [`Self::buttons`].
    pub fn remove(&mut self, button: usize) {
        if button < self.now.buttons.len() {
            self.edit(None, |now| {
                now.buttons.remove(button);
            });
        }
    }

    /// Puts a new button with the preset's action, name and picture in an empty place, and returns where it is in
    /// [`Self::buttons`].
    pub fn add(&mut self, slot: Slot, preset: &Preset) -> Result<usize, Conflict> {
        if let Some(other) = self.at(slot) {
            return Err(Conflict::Taken(self.now.buttons[other].label.as_str().to_owned()));
        }
        if self.now.buttons.len() >= MAX_BUTTONS {
            return Err(Conflict::Full);
        }
        if slot.column() >= self.now.columns {
            return Err(Conflict::Edge);
        }
        let id = (1..).map(|n| format!("button-{n}")).find(|id| self.now.buttons.iter().all(|button| button.id.as_str() != id));
        let id = id.and_then(Id::new).expect("some number is free, and the name is a fine id");
        let label = Text::new(preset.name.to_owned()).expect("a test reads them all");
        let button = Button {
            id,
            slot,
            span: Span::ONE,
            label,
            icon: preset.icon,
            color: Color::Slate.into(),
            action: preset.action,
            hint: true,
            ink: None,
            fill: Backdrop::default(),
        };
        self.edit(None, |now| now.buttons.push(button));
        Ok(self.now.buttons.len() - 1)
    }

    /// Puts another panel's buttons in the place of all of the draft's, as one change that can be taken back.
    pub fn replace(&mut self, panel: &Profile) {
        self.edit(None, |now| *now = Content::of(panel));
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Takes back the last change. Returns false if there is none.
    pub fn undo(&mut self) -> bool {
        self.going_on = None;
        match self.history.pop() {
            Some(before) => {
                self.now = before;
                true
            }
            None => false,
        }
    }

    /// The panel that the draft has become.
    pub fn finish(&self) -> Result<Profile, Refusal> {
        let mut panel = self.original.with_buttons(self.now.columns, self.now.buttons.clone())?;
        panel.background = self.now.background.clone();
        Ok(panel)
    }

    /// Changes one button, if it is there.
    fn change(&mut self, button: usize, change: impl FnOnce(&mut Button)) {
        self.edit(None, |now| {
            if let Some(button) = now.buttons.get_mut(button) {
                change(button);
            }
        });
    }

    /// Makes a change, and remembers how everything was before it if it changed anything. `gradual` says what it was to, if
    /// it was one of many small ones.
    fn edit(&mut self, gradual: Option<Gradual>, change: impl FnOnce(&mut Content)) {
        let before = self.now.clone();
        change(&mut self.now);
        if self.now != before {
            if gradual.is_none() || gradual != self.going_on {
                self.history.push(before);
            }
            self.going_on = gradual;
        }
    }
}

/// Whether two buttons would share a place.
fn meet(a: Slot, wide_a: Span, b: Slot, wide_b: Span) -> bool {
    a.row() == b.row() && a.column() < b.column() + wide_b.cells() && b.column() < a.column() + wide_a.cells()
}
