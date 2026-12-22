//! Changing a panel. A draft is a copy: the panel in use stays as it is until the draft is finished and taken over, and
//! nothing here can act.

use crate::profile::{Action, Button, Chord, Color, Icon, Key, Letter, Media, Profile, Reason, Refusal, Text};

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
        Some(letter) => Action::Chord(Chord { shift, key: Key::Letter(letter) }),
        None => panic!("presets use capital letters"),
    }
}

const fn tab(shift: bool) -> Action {
    Action::Chord(Chord { shift, key: Key::Tab })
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

/// A panel that is being changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    original: Profile,
    /// In the places and with the ids of the original's.
    buttons: Vec<Button>,
}

impl Draft {
    pub fn new(profile: &Profile) -> Self {
        Self { original: profile.clone(), buttons: profile.buttons().to_vec() }
    }

    pub fn name(&self) -> &str {
        self.original.name()
    }

    pub fn buttons(&self) -> &[Button] {
        &self.buttons
    }

    pub fn is_changed(&self) -> bool {
        self.buttons != self.original.buttons()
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
        self.change(button, |button| button.label = label);
        Ok(())
    }

    pub fn set_icon(&mut self, button: usize, icon: Icon) {
        self.change(button, |button| button.icon = icon);
    }

    pub fn set_color(&mut self, button: usize, color: Color) {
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

    /// The panel that the draft has become.
    pub fn finish(&self) -> Result<Profile, Refusal> {
        self.original.with_buttons(self.buttons.clone())
    }

    fn change(&mut self, button: usize, change: impl FnOnce(&mut Button)) {
        if let Some(button) = self.buttons.get_mut(button) {
            change(button);
        }
    }
}
