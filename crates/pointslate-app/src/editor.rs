//! The part of the editor window that changes one button. All it has is a draft: no keyboard and no panel in use. So
//! whatever is pressed here can't reach another app.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use pointslate_core::edit::{Draft, PRESETS};
use pointslate_core::placement::Size;
use pointslate_core::profile::{Action, COLUMNS, Chord, Color, Icon, Key, Letter, Profile, ROWS, Reason};

use crate::icon::{self, Picture};
use crate::tile::{self, TileView, Trouble};

const COLORS: [(Color, &str); 6] = [
    (Color::Mint, "Mint"),
    (Color::Sky, "Sky"),
    (Color::Lilac, "Lilac"),
    (Color::Amber, "Amber"),
    (Color::Rose, "Rose"),
    (Color::Slate, "Slate"),
];
const ICONS: [(Icon, &str); 12] = [
    (Icon::Plus, "Plus"),
    (Icon::NextTab, "Arrow"),
    (Icon::Restore, "Turn back"),
    (Icon::Search, "Magnifier"),
    (Icon::Globe, "Globe"),
    (Icon::Star, "Star"),
    (Icon::Keyboard, "Keyboard"),
    (Icon::Undo, "Undo"),
    (Icon::Redo, "Redo"),
    (Icon::Play, "Play and pause"),
    (Icon::Next, "Next track"),
    (Icon::Previous, "Previous track"),
];
/// The letters, and then Tab.
const TAB: u32 = 26;
/// The key that the controls show for a button without a shortcut. No preset has Ctrl+B, so the list of actions stays
/// on "Custom shortcut" when such a button gets one.
const BLANK: u32 = 1;

fn key_at(place: u32) -> Key {
    let letter = u8::try_from(place).ok().filter(|&place| u32::from(place) < TAB).and_then(|place| Letter::new(char::from(b'A' + place)));
    letter.map_or(Key::Tab, Key::Letter)
}

fn place_of(key: Key) -> u32 {
    match key {
        Key::Letter(letter) => u32::from(letter.upper()) - u32::from('A'),
        Key::Tab => TAB,
    }
}

pub struct TileEditor {
    pub root: gtk::Box,
    draft: RefCell<Draft>,
    selected: Cell<Option<usize>>,
    /// The draft, drawn like the panel. Its tiles are buttons that select.
    picture: gtk::Grid,
    /// Those buttons, in the order of the draft's.
    picks: RefCell<Vec<gtk::ToggleButton>>,
    /// The selected button's label from before anything was typed, for when what is typed can't be a label.
    label_before: RefCell<String>,
    inspector: gtk::Grid,
    heading: gtk::Label,
    label: gtk::Entry,
    preset: gtk::DropDown,
    shift: gtk::CheckButton,
    key: gtk::DropDown,
    /// What the button does, whatever its label says.
    does: gtk::Label,
    colors: Vec<gtk::ToggleButton>,
    icons: Vec<gtk::ToggleButton>,
    problem: gtk::Label,
    /// Why the text in the label field can't be a label, while it can't. The draft keeps the last one that could.
    bad_label: Cell<Option<&'static str>>,
    /// Set while the controls are filled in, which isn't a change.
    showing: Cell<bool>,
    changed: Box<dyn Fn(&Self)>,
}

/// Buttons of which one is pressed, each with a name for screen readers.
fn choices(names: impl Iterator<Item = &'static str>, class: &str) -> Vec<gtk::ToggleButton> {
    let buttons: Vec<_> = names
        .map(|name| {
            let button = gtk::ToggleButton::builder().css_classes([class]).tooltip_text(name).build();
            button.update_property(&[gtk::accessible::Property::Label(name)]);
            button
        })
        .collect();
    for button in &buttons[1..] {
        button.set_group(Some(&buttons[0]));
    }
    buttons
}

fn row_name(text: &str, target: Option<&gtk::Widget>) -> gtk::Label {
    let name = gtk::Label::builder().label(text).use_underline(true).xalign(0.0).build();
    name.set_mnemonic_widget(target);
    name
}

impl TileEditor {
    /// `changed` runs after every change, also of what is selected.
    pub fn new(profile: &Profile, changed: impl Fn(&Self) + 'static) -> Rc<Self> {
        let draft = Draft::new(profile);
        let name = gtk::Label::builder()
            .label(draft.name())
            .css_classes(["title"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .hexpand(true)
            .xalign(0.0)
            .build();
        let badge = gtk::Label::builder().label("Draft").css_classes(["badge"]).build();
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        header.append(&name);
        header.append(&badge);
        let picture = gtk::Grid::builder().row_spacing(6).column_spacing(6).column_homogeneous(true).row_homogeneous(true).build();
        let slate = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .css_classes(["slate", "compact"])
            .halign(gtk::Align::Center)
            .build();
        slate.append(&header);
        slate.append(&picture);

        let heading = gtk::Label::builder().xalign(0.0).css_classes(["heading"]).build();
        let label = gtk::Entry::builder().max_length(18).width_chars(18).hexpand(true).build();
        let mut presets = vec!["Custom shortcut".to_owned()];
        presets.extend(PRESETS.iter().map(|preset| match preset.action {
            Action::Chord(chord) => format!("{} · {chord}", preset.name),
            Action::Media(_) => format!("{} · Media", preset.name),
        }));
        let presets: Vec<_> = presets.iter().map(String::as_str).collect();
        let preset = gtk::DropDown::from_strings(&presets);
        let shift = gtk::CheckButton::with_mnemonic("S_hift +");
        let keys: Vec<String> =
            (0..=TAB).map(|place| Chord { shift: false, key: key_at(place) }.to_string().replace("Ctrl+", "")).collect();
        let keys: Vec<_> = keys.iter().map(String::as_str).collect();
        let key = gtk::DropDown::from_strings(&keys);
        key.update_property(&[gtk::accessible::Property::Label("Key")]);
        let chord = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        chord.append(&gtk::Label::new(Some("Ctrl +")));
        chord.append(&shift);
        chord.append(&key);
        let does = gtk::Label::builder().wrap(true).xalign(0.0).max_width_chars(36).build();
        let colors = choices(COLORS.iter().map(|&(_, name)| name), "swatch");
        let color_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        for (button, (color, _)) in colors.iter().zip(COLORS) {
            button.add_css_class(&format!("color-{}", color.name()));
            color_row.append(button);
        }
        let icons = choices(ICONS.iter().map(|&(_, name)| name), "glyph");
        let icon_rows = gtk::Grid::builder().row_spacing(4).column_spacing(4).build();
        for (place, (button, (drawing, _))) in icons.iter().zip(ICONS).enumerate() {
            button.set_child(Some(&Picture::new(20, icon::of(drawing)).area));
            icon_rows.attach(button, (place % 6) as i32, (place / 6) as i32, 1, 1);
        }
        let problem = gtk::Label::builder().wrap(true).xalign(0.0).max_width_chars(36).css_classes(["error"]).build();

        let inspector = gtk::Grid::builder().row_spacing(8).column_spacing(12).build();
        let (color_name, icon_name) = (row_name("Color", None), row_name("Icon", None));
        inspector.attach(&heading, 0, 0, 2, 1);
        inspector.attach(&row_name("_Label", Some(label.upcast_ref())), 0, 1, 1, 1);
        inspector.attach(&label, 1, 1, 1, 1);
        inspector.attach(&row_name("_Action", Some(preset.upcast_ref())), 0, 2, 1, 1);
        inspector.attach(&preset, 1, 2, 1, 1);
        inspector.attach(&row_name("Shor_tcut", Some(key.upcast_ref())), 0, 3, 1, 1);
        inspector.attach(&chord, 1, 3, 1, 1);
        inspector.attach(&does, 1, 4, 1, 1);
        inspector.attach(&color_name, 0, 5, 1, 1);
        inspector.attach(&color_row, 1, 5, 1, 1);
        inspector.attach(&icon_name, 0, 6, 1, 1);
        inspector.attach(&icon_rows, 1, 6, 1, 1);
        inspector.attach(&problem, 0, 7, 2, 1);
        color_row.update_relation(&[gtk::accessible::Relation::LabelledBy(&[color_name.upcast_ref()])]);
        icon_rows.update_relation(&[gtk::accessible::Relation::LabelledBy(&[icon_name.upcast_ref()])]);

        // One above the other: the window stays narrow enough to stand next to the panel on a small screen.
        let root = gtk::Box::new(gtk::Orientation::Vertical, 16);
        root.append(&slate);
        root.append(&inspector);
        let editor = Rc::new(Self {
            root,
            draft: RefCell::new(draft),
            selected: Cell::default(),
            picture,
            picks: RefCell::default(),
            label_before: RefCell::default(),
            inspector,
            heading,
            label,
            preset,
            shift,
            key,
            does,
            colors,
            icons,
            problem,
            bad_label: Cell::default(),
            showing: Cell::default(),
            changed: Box::new(changed),
        });

        // Each control changes the selected button, unless it is only being filled in.
        let on = |act: fn(&Self, usize)| {
            let editor = Rc::downgrade(&editor);
            move || {
                let Some(editor) = editor.upgrade() else { return };
                if let Some(button) = editor.selected.get().filter(|_| !editor.showing.get()) {
                    act(&editor, button);
                    editor.show();
                    editor.draw_picture();
                    (editor.changed)(&editor);
                }
            }
        };
        let act = on(Self::read_label);
        editor.label.connect_changed(move |_| act());
        let act = on(Self::read_preset);
        editor.preset.connect_selected_notify(move |_| act());
        let act = on(Self::read_chord);
        editor.shift.connect_toggled(move |_| act());
        let act = on(Self::read_chord);
        editor.key.connect_selected_notify(move |_| act());
        for button in &editor.colors {
            let act = on(Self::read_color);
            button.connect_toggled(move |button| {
                if button.is_active() {
                    act();
                }
            });
        }
        for button in &editor.icons {
            let act = on(Self::read_icon);
            button.connect_toggled(move |button| {
                if button.is_active() {
                    act();
                }
            });
        }
        editor.show();
        editor.draw_picture();
        editor
    }

    pub fn is_changed(&self) -> bool {
        self.draft.borrow().is_changed()
    }

    /// The panel as changed here, unless something in the window isn't finished.
    pub fn result(&self) -> Option<Profile> {
        if self.bad_label.get().is_some() { None } else { self.draft.borrow().finish().ok() }
    }

    fn read_label(&self, button: usize) {
        let mut draft = self.draft.borrow_mut();
        let result = draft.set_label(button, &self.label.text());
        if result.is_err() {
            // Not the last part of it that still was one: nobody chose that.
            let _ = draft.set_label(button, &self.label_before.borrow());
        }
        self.bad_label.set(match result {
            Ok(()) => None,
            Err(Reason::Label) => Some("A label needs something to read."),
            Err(_) => Some("A label has 1 to 18 characters, without line breaks or direction marks."),
        });
    }

    fn read_preset(&self, button: usize) {
        let mut draft = self.draft.borrow_mut();
        match (self.preset.selected() as usize).checked_sub(1).and_then(|place| PRESETS.get(place)) {
            Some(preset) => {
                draft.apply(button, preset);
                // The label field gets the preset's name.
                self.bad_label.set(None);
                self.label_before.replace(preset.name.to_owned());
            }
            // "Custom shortcut" keeps a shortcut as it is, and gives a media button the one in the controls.
            None if matches!(draft.buttons()[button].action, Action::Media(_)) => draft.set_action(button, self.chord()),
            None => {}
        }
    }

    fn read_chord(&self, button: usize) {
        self.draft.borrow_mut().set_action(button, self.chord());
    }

    fn read_color(&self, button: usize) {
        if let Some((color, _)) = self.colors.iter().zip(COLORS).find(|(choice, _)| choice.is_active()).map(|(_, color)| color) {
            self.draft.borrow_mut().set_color(button, color);
        }
    }

    fn read_icon(&self, button: usize) {
        if let Some((icon, _)) = self.icons.iter().zip(ICONS).find(|(choice, _)| choice.is_active()).map(|(_, icon)| icon) {
            self.draft.borrow_mut().set_icon(button, icon);
        }
    }

    /// The shortcut that the controls show.
    fn chord(&self) -> Action {
        Action::Chord(Chord { shift: self.shift.is_active(), key: key_at(self.key.selected()) })
    }

    fn select(&self, button: usize) {
        if self.selected.replace(Some(button)) != Some(button) {
            self.bad_label.set(None);
            let label = self.draft.borrow().buttons().get(button).map(|button| button.label.as_str().to_owned());
            self.label_before.replace(label.unwrap_or_default());
            self.show();
            (self.changed)(self);
        }
    }

    /// Fills in the controls from the draft.
    fn show(&self) {
        self.showing.set(true);
        let draft = self.draft.borrow();
        let selected = self.selected.get().and_then(|place| Some((place, draft.buttons().get(place)?)));
        self.inspector.set_sensitive(selected.is_some());
        match selected {
            None => {
                self.heading.set_label("Select a button to change it.");
                self.does.set_label("This is a draft. Nothing here is sent to other apps.");
            }
            Some((place, button)) => {
                self.heading.set_label(&format!("Button {}", place + 1));
                // Not while the field has something that isn't a label: the user is still typing.
                if self.bad_label.get().is_none() && self.label.text() != button.label.as_str() {
                    self.label.set_text(button.label.as_str());
                }
                self.preset.set_selected(draft.preset(place).map_or(0, |preset| preset as u32 + 1));
                let is_chord = matches!(button.action, Action::Chord(_));
                self.shift.set_sensitive(is_chord);
                self.key.set_sensitive(is_chord);
                match button.action {
                    Action::Chord(chord) => {
                        self.shift.set_active(chord.shift);
                        self.key.set_selected(place_of(chord.key));
                        self.does.set_label(&format!("Sends {chord} to the window that has the keyboard."));
                    }
                    Action::Media(_) => {
                        // Not what another button had: "Custom shortcut" starts from here.
                        self.shift.set_active(false);
                        self.key.set_selected(BLANK);
                        self.does.set_label("Controls a media player. PointSlate can't do that yet, so this button does nothing.");
                    }
                }
                for (choice, (color, _)) in self.colors.iter().zip(COLORS) {
                    choice.set_active(color == button.color);
                }
                for (choice, (icon, _)) in self.icons.iter().zip(ICONS) {
                    choice.set_active(icon == button.icon);
                }
            }
        }
        self.problem.set_label(self.bad_label.get().unwrap_or_default());
        self.showing.set(false);
    }

    /// Draws the draft again. Its tiles are made new, because a tile doesn't change once it is made.
    fn draw_picture(self: &Rc<Self>) {
        // The keyboard focus stays on the tile that had it.
        let focused = self.picks.borrow().iter().position(|pick| pick.has_focus());
        while let Some(child) = self.picture.first_child() {
            self.picture.remove(&child);
        }
        let mut picks = Vec::new();
        let draft = self.draft.borrow();
        let mut free: Vec<_> = (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| (column, row))).collect();
        let mut first: Option<gtk::ToggleButton> = None;
        for (place, button) in draft.buttons().iter().enumerate() {
            let (column, row, cells) = (button.slot.column(), button.slot.row(), button.span.cells());
            free.retain(|&(x, y)| y != row || !(column..column + cells).contains(&x));
            // The button around it speaks for it.
            let tile = TileView::with_role(button, gtk::AccessibleRole::Presentation);
            tile.resize(Size::Compact);
            let trouble = matches!(button.action, Action::Media(_)).then_some(Trouble::Unavailable);
            tile.draw(button, false, false, trouble.as_ref(), Size::Compact);
            let pick =
                gtk::ToggleButton::builder().child(&tile.root).css_classes(["pick"]).active(self.selected.get() == Some(place)).build();
            let spoken = format!("Button {}, {}", place + 1, tile::spoken(button, trouble.as_ref()));
            pick.update_property(&[gtk::accessible::Property::Label(&spoken)]);
            match &first {
                Some(first) => pick.set_group(Some(first)),
                None => first = Some(pick.clone()),
            }
            let editor = Rc::downgrade(self);
            pick.connect_toggled(move |pick| {
                if let Some(editor) = editor.upgrade().filter(|_| pick.is_active()) {
                    editor.select(place);
                }
            });
            self.picture.attach(&pick, column.into(), row.into(), cells.into(), 1);
            picks.push(pick);
        }
        if let Some(pick) = focused.and_then(|place| picks.get(place)) {
            pick.grab_focus();
        }
        self.picks.replace(picks);
        for (column, row) in free {
            self.picture.attach(&gtk::Box::builder().css_classes(["free"]).build(), column.into(), row.into(), 1, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_its_place_in_the_list() {
        for place in 0..=TAB {
            assert_eq!(place_of(key_at(place)), place);
        }
        assert_eq!(
            (key_at(0), key_at(25), key_at(TAB), key_at(u32::MAX)),
            (Key::Letter(Letter::new('A').unwrap()), Key::Letter(Letter::new('Z').unwrap()), Key::Tab, Key::Tab)
        );
    }

    #[test]
    fn every_color_and_icon_can_be_chosen_once() {
        for &color in Color::ALL {
            assert_eq!(COLORS.iter().filter(|(choice, _)| *choice == color).count(), 1);
        }
        for &icon in Icon::ALL {
            assert_eq!(ICONS.iter().filter(|(choice, _)| *choice == icon).count(), 1);
        }
    }
}
