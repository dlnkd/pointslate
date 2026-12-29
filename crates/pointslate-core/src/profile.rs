//! What is on a panel, and the strict reader for its file format.
//!
//! Version 1 is the one that the project was planned with (`docs/format/panel.schema.json`; "the kit" in the code and the
//! records is that plan): three columns and two rows. Version 3 is the same with as
//! many of both as the panel needs, up to [`MAX_COLUMNS`] and [`MAX_ROWS`]. Version 4 also has the shortcuts beyond
//! Ctrl, Shift and a letter, and the user's own colors. Version 5 has everything about how a panel looks: images, how much
//! shows through, buttons of any width, more pictures and buttons without the line under their name. It also has the button
//! that drags the panel. There is no version 2: the kit's example of a
//! file from a newer PointSlate has that number, and is still refused as one.
//!
//! The types here can't hold anything that the format doesn't allow. The keyboard only takes a [`Chord`], so whatever a
//! file says, no other keys can come out of it.

use std::cell::Cell;
use std::fmt;
use std::io::{self, Read};

mod icons;
pub use icons::Icon;

use serde::Deserializer;
use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};

pub const MAX_COLUMNS: u8 = 16;
pub const MAX_ROWS: u8 = 16;
pub const MAX_BUTTONS: usize = 100;
/// The columns and rows of a file of version 1.
const FIRST_GRID: (u8, u8) = (3, 2);
/// The largest file, in bytes.
pub const MAX_SIZE: usize = 64 * 1024;
/// How many lists and objects may be inside each other.
const MAX_DEPTH: usize = 12;

/// A panel: buttons that don't overlap. A new one has none yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    name: Text<32>,
    /// How many places there are in a row. The rows go on for as long as there are buttons.
    columns: u8,
    buttons: Vec<Button>,
    pub background: Backdrop,
}

/// What is behind something: a color, or an image in its place. The color is said elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backdrop {
    pub image: Option<Image>,
    /// In percent. With less than 100, what is behind it shows through.
    pub opacity: u8,
}

impl Default for Backdrop {
    fn default() -> Self {
        Self { image: None, opacity: 100 }
    }
}

/// The name of an image that PointSlate keeps: 32 digits that are made from what is in it. The panel only has this name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Image(String);

/// The part of the places that the buttons of a panel take up: the smallest rectangle with all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: u8,
    pub top: u8,
    pub columns: u8,
    pub rows: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub id: Id,
    pub slot: Slot,
    pub span: Span,
    pub label: Text<18>,
    pub icon: Icon,
    pub color: Paint,
    pub action: Action,
    /// Whether the line under the name says what the button does.
    pub hint: bool,
    /// The color of its words and its icon. None if PointSlate chooses what can be read best.
    pub ink: Option<Ink>,
    pub fill: Backdrop,
}

/// Everything that a button can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Chord(Chord),
    Media(Media),
    /// Drags the panel, and does nothing else.
    Move,
}

/// A key, and the modifiers that are held with it. None of them has to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub meta: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Letter(Letter),
    /// What is on the key otherwise, without Shift.
    Sign(Sign),
    Named(Named),
}

/// One of A to Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter(char);

/// A visible character that isn't one of A to Z, such as a digit. Letters are small ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sign(char);

/// The color of a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Named(Color),
    Own(Rgb),
}

/// A color that the user made: red, green and blue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb(pub [u8; 3]);

/// A place on the panel. They are in the order that they are read in: along the rows, from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Slot {
    row: u8,
    column: u8,
}

/// How many places a button takes, to the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span(u8);

/// Tells the buttons of one panel apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Id(String);

/// 1 to `MAX` characters, without those that could hide or reorder the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text<const MAX: usize>(String);

/// Declares an enum together with the names that its values have in a file.
macro_rules! named {
    ($name:ident { $($value:ident = $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($value),+ }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$value),+];

            pub const fn name(self) -> &'static str {
                match self { $(Self::$value => $text),+ }
            }
        }
    };
}
pub(crate) use named;

named!(Color { Mint = "mint", Lilac = "lilac", Amber = "amber", Sky = "sky", Rose = "rose", Slate = "slate" });
named!(Named {
    Tab = "Tab",
    Enter = "Enter",
    Escape = "Escape",
    Space = "Space",
    Backspace = "Backspace",
    Delete = "Delete",
    Insert = "Insert",
    Home = "Home",
    End = "End",
    PageUp = "PageUp",
    PageDown = "PageDown",
    Up = "Up",
    Down = "Down",
    Left = "Left",
    Right = "Right",
    Menu = "Menu",
    Print = "Print",
    Pause = "Pause",
    F1 = "F1",
    F2 = "F2",
    F3 = "F3",
    F4 = "F4",
    F5 = "F5",
    F6 = "F6",
    F7 = "F7",
    F8 = "F8",
    F9 = "F9",
    F10 = "F10",
    F11 = "F11",
    F12 = "F12",
});
named!(Ink { Dark = "dark", Light = "light" });
named!(Media { PlayPause = "play_pause", Next = "next", Previous = "previous" });

impl Profile {
    /// The panel that PointSlate starts with: the kit's Browser example.
    pub fn browser() -> Self {
        Self::from_json(include_bytes!("../presets/browser.json")).expect("a test reads it")
    }

    /// The other panel that PointSlate comes with: the kit's Listening example, for a media player.
    pub fn listening() -> Self {
        Self::from_json(include_bytes!("../presets/listening.json")).expect("a test reads it")
    }

    /// A panel without buttons, for the user to put some on it.
    pub fn blank() -> Self {
        let name = Text::new("New slate".to_owned()).expect("it is short");
        Self::new(name, FIRST_GRID.0, Vec::new()).expect("nothing is in the way of anything")
    }

    /// Checks what no button can tell by itself.
    pub fn new(name: Text<32>, columns: u8, buttons: Vec<Button>) -> Result<Self, Refusal> {
        if columns == 0 || columns > MAX_COLUMNS {
            return Err(Reason::Schema.at("grid"));
        }
        if buttons.len() > MAX_BUTTONS {
            return Err(Reason::Schema.at("buttons"));
        }
        if name.is_blank() {
            return Err(Reason::Label.at("name"));
        }
        let mut taken = [[false; MAX_COLUMNS as usize]; MAX_ROWS as usize];
        for (index, button) in buttons.iter().enumerate() {
            let refuse = |reason: Reason, field| Err(reason.at(field).on(index));
            if buttons[..index].iter().any(|other| other.id == button.id) {
                return refuse(Reason::DuplicateId, "id");
            }
            if button.label.is_blank() {
                return refuse(Reason::Label, "label");
            }
            if button.slot.column + button.span.cells() > columns {
                return refuse(Reason::RowOverflow, "span");
            }
            for column in button.slot.column..button.slot.column + button.span.cells() {
                if std::mem::replace(&mut taken[usize::from(button.slot.row)][usize::from(column)], true) {
                    return refuse(Reason::Overlap, "slot");
                }
            }
        }
        Ok(Self { name, columns, buttons, background: Backdrop::default() })
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    pub fn buttons(&self) -> &[Button] {
        &self.buttons
    }

    pub fn columns(&self) -> u8 {
        self.columns
    }

    /// Empty places around the buttons aren't in it, and those between them are.
    pub fn area(&self) -> Area {
        let least = |of: fn(&Button) -> u8| self.buttons.iter().map(of).min().unwrap_or(0);
        let most = |of: fn(&Button) -> u8| self.buttons.iter().map(of).max().unwrap_or(1);
        let (left, top) = (least(|button| button.slot.column), least(|button| button.slot.row));
        let columns = most(|button| button.slot.column + button.span.cells()) - left;
        Area { left, top, columns, rows: most(|button| button.slot.row + 1) - top }
    }

    /// The same panel under another name.
    pub fn with_name(&self, name: Text<32>) -> Self {
        Self { name, ..self.clone() }
    }

    /// The same panel with other buttons, if they go together.
    pub fn with_buttons(&self, columns: u8, buttons: Vec<Button>) -> Result<Self, Refusal> {
        Ok(Self { background: self.background.clone(), ..Self::new(self.name.clone(), columns, buttons)? })
    }

    /// Reads a file, but never more of it than one byte over the limit.
    pub fn read(source: impl Read) -> io::Result<Result<Self, Refusal>> {
        let mut bytes = Vec::new();
        source.take(MAX_SIZE as u64 + 1).read_to_end(&mut bytes)?;
        Ok(Self::from_json(&bytes))
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, Refusal> {
        if bytes.len() > MAX_SIZE {
            return Err(Reason::Size.into());
        }
        Self::from_tree(Tree::parse(bytes)?)
    }

    /// One panel, as its own file or as a part of another one.
    pub(crate) fn from_tree(mut tree: Tree) -> Result<Self, Refusal> {
        if !tree.is_clean() {
            return Err(Reason::Schema.into());
        }
        // Before anything else, because a newer version may look different everywhere.
        if tree.version().is_some_and(|version| version > 5 || version == 2) {
            return Err(Reason::Version.at("version"));
        }
        let background = tree.take("background");
        let [version, name, grid, buttons] = tree.fields(["version", "name", "grid", "buttons"]).ok_or(Reason::Schema)?;
        let version = version.int().filter(|version| [1, 3, 4, 5].contains(version)).ok_or(Reason::Schema.at("version"))?;
        let name = name.text().and_then(Text::new).ok_or(Reason::Schema.at("name"))?;
        let grid = grid.fields(["columns", "rows"]).and_then(|[columns, rows]| {
            let count = |number: Tree, most: u8| u8::try_from(number.int()?).ok().filter(|count| (1..=most).contains(count));
            Some((count(columns, MAX_COLUMNS)?, count(rows, MAX_ROWS)?))
        });
        let grid = grid.filter(|&grid| version > 1 || grid == FIRST_GRID).ok_or(Reason::Schema.at("grid"))?;
        let background = match background {
            None => Backdrop::default(),
            // Something in it is said, or it wouldn't be there.
            Some(mut tree) if version >= 5 => Backdrop::take(&mut tree)
                .ok()
                .filter(|backdrop| *backdrop != Backdrop::default() && tree.fields([]).is_some())
                .ok_or(Reason::Schema.at("background"))?,
            Some(_) => return Err(Reason::Schema.into()),
        };
        let Tree::List(buttons) = buttons else { return Err(Reason::Schema.at("buttons")) };
        // Every version only has what it had when it was made: here, a panel without buttons.
        if version < 4 && buttons.is_empty() || version == 1 && buttons.len() > usize::from(FIRST_GRID.0 * FIRST_GRID.1) {
            return Err(Reason::Schema.at("buttons"));
        }
        let read = |(index, button)| {
            let button = Button::from_tree(button, grid).map_err(|e| e.on(index))?;
            match button.newer() {
                Some((needs, field)) if i64::from(needs) > version => Err(Reason::Schema.at(field).on(index)),
                _ => Ok(button),
            }
        };
        let buttons = buttons.into_iter().enumerate().map(read);
        Ok(Self { background, ..Self::new(name, grid.0, buttons.collect::<Result<_, _>>()?)? })
    }

    /// The panel as a file to pass on: [`Self::to_json`] with the buttons in the order of their places, so that a
    /// panel is the same file however it was put together. It has what the format has and nothing else: not which
    /// panel is in use, where the panel is on the screen, which media player was chosen, or anything about this
    /// computer. So it doesn't have images either: those are on this computer, and the file would only have their names.
    pub fn portable(&self) -> String {
        let mut plain = self.clone();
        plain.buttons.sort_by_key(|button| button.slot);
        plain.background.image = None;
        for button in &mut plain.buttons {
            button.fill.image = None;
        }
        plain.to_json()
    }

    /// Every image that is on the panel.
    pub fn images(&self) -> impl Iterator<Item = &Image> {
        self.background.image.iter().chain(self.buttons.iter().filter_map(|button| button.fill.image.as_ref()))
    }

    /// The first version of the format that has everything in this panel.
    pub(crate) fn format(&self) -> u8 {
        let newer = self.buttons.iter().filter_map(Button::newer).map(|(version, _)| version).max();
        if self.background != Backdrop::default() {
            5
        } else if let Some(version) = newer.or(self.buttons.is_empty().then_some(4)) {
            version
        } else if self.columns == FIRST_GRID.0 && self.rows() <= FIRST_GRID.1 {
            1
        } else {
            3
        }
    }

    /// The rows from the top to the last button.
    fn rows(&self) -> u8 {
        let area = self.area();
        area.top + area.rows
    }

    /// The panel as a file, which [`Self::from_json`] reads back as the same panel. It is one of version 1 where that is
    /// possible: PointSlate 0.1.0 can read that too.
    pub fn to_json(&self) -> String {
        let version = self.format();
        let rows = if version == 1 { FIRST_GRID.1 } else { self.rows() };
        let text = |text: &str| serde_json::Value::from(text).to_string();
        let mut json = format!(
            "{{\n  \"version\": {version},\n  \"name\": {},\n  \"grid\": {{\n    \"columns\": {},\n    \"rows\": {rows}\n  }},{}\n  \"buttons\": [",
            text(self.name()),
            self.columns,
            if self.background == Backdrop::default() {
                String::new()
            } else {
                format!("\n  \"background\": {{\n    {}\n  }},", self.background.fields().join(",\n    "))
            }
        );
        for (index, button) in self.buttons.iter().enumerate() {
            let action = match button.action {
                Action::Chord(chord) => {
                    let mut keys: Vec<_> = chord.held().map(text).collect();
                    keys.push(match chord.key {
                        Key::Letter(letter) => text(&letter.upper().to_string()),
                        Key::Sign(sign) => text(&sign.0.to_string()),
                        Key::Named(named) => text(named.name()),
                    });
                    format!("{{\n        \"type\": \"chord\",\n        \"keys\": [{}]\n      }}", keys.join(", "))
                }
                Action::Media(media) => format!("{{\n        \"type\": \"media\",\n        \"command\": \"{}\"\n      }}", media.name()),
                Action::Move => "{\n        \"type\": \"move\"\n      }".to_owned(),
            };
            let hidden = (!button.hint).then(|| "\"hint\": \"hidden\"".to_owned());
            let ink = button.ink.map(|ink| format!("\"text\": \"{}\"", ink.name()));
            let more: String = hidden.into_iter().chain(ink).chain(button.fill.fields()).map(|field| format!("{field},\n      ")).collect();
            json += if index == 0 { "\n" } else { ",\n" };
            json += &format!(
                "    {{\n      \"id\": {},\n      \"slot\": {},\n      \"span\": {},\n      \"label\": {},\n      \"icon\": \"{}\",\n      \"color\": \"{}\",\n      {more}\"action\": {action}\n    }}",
                text(button.id.as_str()),
                button.slot.number(self.columns),
                button.span.cells(),
                text(button.label.as_str()),
                button.icon.name(),
                button.color.name()
            );
        }
        json + "\n  ]\n}\n"
    }
}

impl Button {
    /// A button on a panel with this many columns and rows.
    fn from_tree(mut tree: Tree, (columns, rows): (u8, u8)) -> Result<Self, Refusal> {
        // What is as usual isn't in the file, so that there is one way to write each panel.
        let hint = tree.take("hint");
        let ink = tree.take("text").map(|ink| ink.one_of(Ink::ALL, Ink::name).ok_or(Reason::Schema.at("text"))).transpose();
        let fill = Backdrop::take(&mut tree);
        let [id, slot, span, label, icon, color, action] =
            tree.fields(["id", "slot", "span", "label", "icon", "color", "action"]).ok_or(Reason::Schema)?;
        let bad = |field| Reason::Schema.at(field);
        if hint.as_ref().is_some_and(|hint| hint.as_str() != Some("hidden")) {
            return Err(bad("hint"));
        }
        Ok(Self {
            id: id.text().and_then(Id::new).ok_or(bad("id"))?,
            slot: slot.int().and_then(|slot| Slot::at(slot.try_into().ok()?, columns)).filter(|slot| slot.row < rows).ok_or(bad("slot"))?,
            span: span.int().and_then(|cells| Span::new(cells.try_into().ok()?)).ok_or(bad("span"))?,
            label: label.text().and_then(Text::new).ok_or(bad("label"))?,
            icon: icon.one_of(Icon::ALL, Icon::name).ok_or(bad("icon"))?,
            color: color.as_str().and_then(Paint::new).ok_or(bad("color"))?,
            action: Action::from_tree(action).ok_or(bad("action"))?,
            hint: hint.is_none(),
            ink: ink?,
            fill: fill.map_err(bad)?,
        })
    }

    /// The field with something that only a later version than 3 has, if any, and the first version that has it.
    fn newer(&self) -> Option<(u8, &'static str)> {
        match self {
            Self { span: Span(3..), .. } => Some((5, "span")),
            Self { hint: false, .. } => Some((5, "hint")),
            Self { ink: Some(_), .. } => Some((5, "text")),
            Self { fill: Backdrop { image: Some(_), .. }, .. } => Some((5, "image")),
            Self { fill: Backdrop { opacity: ..100, .. }, .. } => Some((5, "opacity")),
            Self { action: Action::Move, .. } => Some((5, "action")),
            Self { icon, .. } if !icon.is_first() => Some((5, "icon")),
            Self { color: Paint::Own(_), .. } => Some((4, "color")),
            Self { action: Action::Chord(chord), .. } if !chord.is_first() => Some((4, "action")),
            _ => None,
        }
    }
}

impl Action {
    fn from_tree(tree: Tree) -> Option<Self> {
        match tree.get("type")?.as_str()? {
            "chord" => {
                let [_, keys] = tree.fields(["type", "keys"])?;
                let Tree::List(keys) = keys else { return None };
                let keys: Vec<&str> = keys.iter().map(Tree::as_str).collect::<Option<_>>()?;
                let (key, held) = keys.split_last()?;
                let mut chord = Chord { meta: false, ctrl: false, alt: false, shift: false, key: Key::new(key)? };
                // Each at most once, and in this order: a panel is always the same file.
                let mut held = held.iter().peekable();
                for (name, on) in
                    [("Meta", &mut chord.meta), ("Ctrl", &mut chord.ctrl), ("Alt", &mut chord.alt), ("Shift", &mut chord.shift)]
                {
                    *on = held.next_if(|held| **held == name).is_some();
                }
                held.next().is_none().then_some(Self::Chord(chord))
            }
            "media" => {
                let [_, command] = tree.fields(["type", "command"])?;
                command.one_of(Media::ALL, Media::name).map(Self::Media)
            }
            "move" => tree.fields(["type"]).map(|_| Self::Move),
            _ => None,
        }
    }
}

impl Backdrop {
    /// Takes its fields out of an object that may have others. The error is the field with something that can't be there.
    fn take(tree: &mut Tree) -> Result<Self, &'static str> {
        let image = tree.take("image").map(|image| image.text().and_then(Image::new).ok_or("image")).transpose()?;
        let opacity = tree.take("opacity").map(|opacity| opacity.int().filter(|percent| (0..100).contains(percent)).ok_or("opacity"));
        Ok(Self { image, opacity: opacity.transpose()?.map_or(100, |percent| percent as u8) })
    }

    /// Its fields as a file has them.
    fn fields(&self) -> Vec<String> {
        let image = self.image.as_ref().map(|image| format!("\"image\": \"{}\"", image.as_str()));
        let opacity = (self.opacity < 100).then(|| format!("\"opacity\": {}", self.opacity));
        image.into_iter().chain(opacity).collect()
    }
}

impl Image {
    /// Nothing else is taken: this becomes the name of a file.
    pub fn new(name: String) -> Option<Self> {
        (name.len() == 32 && name.bytes().all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))).then_some(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Icon {
    /// Whether every version of the format has it.
    fn is_first(self) -> bool {
        (self as usize) <= Self::Keyboard as usize
    }
}

/// What the key between Ctrl and Alt is called. Files always have "Meta".
pub const META: &str = if cfg!(windows) { "Win" } else { "Meta" };

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for held in self.held() {
            write!(f, "{}+", if held == "Meta" { META } else { held })?;
        }
        write!(f, "{}", self.key)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Letter(letter) => write!(f, "{}", letter.upper()),
            // As it is on the key.
            Self::Sign(sign) => write!(f, "{}", sign.0.to_uppercase()),
            Self::Named(Named::PageUp) => f.write_str("Page Up"),
            Self::Named(Named::PageDown) => f.write_str("Page Down"),
            Self::Named(named) => f.write_str(named.name()),
        }
    }
}

impl Chord {
    /// Ctrl, perhaps Shift, and a key: what most shortcuts are.
    pub const fn ctrl(shift: bool, key: Key) -> Self {
        Self { meta: false, ctrl: true, alt: false, shift, key }
    }

    /// The names of its modifiers, in the order that Plasma has them in.
    fn held(self) -> impl Iterator<Item = &'static str> {
        [("Meta", self.meta), ("Ctrl", self.ctrl), ("Alt", self.alt), ("Shift", self.shift)]
            .into_iter()
            .filter_map(|(name, on)| on.then_some(name))
    }

    /// Whether version 1 of the format has it.
    fn is_first(self) -> bool {
        self.ctrl && !self.meta && !self.alt && matches!(self.key, Key::Letter(_) | Key::TAB)
    }
}

impl Sign {
    /// Takes no space, nothing that can't be seen, and no letter of A to Z. A capital letter counts as the small one.
    pub fn new(sign: char) -> Option<Self> {
        let mut small = sign.to_lowercase();
        let (Some(sign), None) = (small.next(), small.next()) else { return None };
        let fine = !sign.is_ascii_alphabetic() && !sign.is_whitespace() && !is_unsafe(sign) && !is_invisible(sign);
        fine.then_some(Self(sign))
    }

    pub const fn char(self) -> char {
        self.0
    }
}

impl From<Color> for Paint {
    fn from(color: Color) -> Self {
        Self::Named(color)
    }
}

impl Paint {
    fn new(name: &str) -> Option<Self> {
        let named = Color::ALL.iter().find(|color| color.name() == name).map(|&color| Self::Named(color));
        named.or_else(|| Rgb::new(name).map(Self::Own))
    }

    /// As files have it.
    pub fn name(self) -> String {
        match self {
            Self::Named(color) => color.name().to_owned(),
            Self::Own(color) => color.to_string(),
        }
    }
}

impl Rgb {
    /// Reads what [`fmt::Display`] writes, such as `#9ceacd`.
    pub fn new(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?.as_bytes();
        let digit = |at: usize| match *digits.get(at)? {
            digit @ b'0'..=b'9' => Some(digit - b'0'),
            digit @ b'a'..=b'f' => Some(digit - b'a' + 10),
            _ => None,
        };
        let part = |at: usize| Some(digit(at)? * 16 + digit(at + 1)?);
        if digits.len() == 6 { Some(Self([part(0)?, part(2)?, part(4)?])) } else { None }
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let [red, green, blue] = self.0;
        write!(f, "#{red:02x}{green:02x}{blue:02x}")
    }
}

impl Key {
    pub const TAB: Self = Self::Named(Named::Tab);

    fn new(name: &str) -> Option<Self> {
        let mut chars = name.chars();
        match (chars.next(), chars.next()) {
            // As it is written, so that there is one way to write each.
            (Some(key), None) => Letter::new(key).map(Self::Letter).or_else(|| Sign::new(key).filter(|sign| sign.0 == key).map(Self::Sign)),
            _ => Named::ALL.iter().find(|named| named.name() == name).map(|&named| Self::Named(named)),
        }
    }
}

impl Letter {
    /// Takes a capital, as files have them.
    pub const fn new(letter: char) -> Option<Self> {
        if letter.is_ascii_uppercase() { Some(Self(letter)) } else { None }
    }

    pub const fn upper(self) -> char {
        self.0
    }

    pub const fn lower(self) -> char {
        self.0.to_ascii_lowercase()
    }
}

impl Slot {
    pub const fn new(column: u8, row: u8) -> Option<Self> {
        if column < MAX_COLUMNS && row < MAX_ROWS { Some(Self { row, column }) } else { None }
    }

    /// The place with this number on a panel with this many columns.
    pub const fn at(number: u8, columns: u8) -> Option<Self> {
        if columns == 0 { None } else { Self::new(number % columns, number / columns) }
    }

    /// Its number, counted along the rows from 0, on a panel with this many columns.
    pub const fn number(self, columns: u8) -> u8 {
        // 255 is the largest: 16 rows of 16.
        self.row * columns + self.column
    }

    pub const fn column(self) -> u8 {
        self.column
    }

    pub const fn row(self) -> u8 {
        self.row
    }
}

impl Span {
    pub const ONE: Self = Self(1);
    pub const TWO: Self = Self(2);

    /// At most a whole row of the widest panel.
    pub const fn new(cells: u8) -> Option<Self> {
        if cells > 0 && cells <= MAX_COLUMNS { Some(Self(cells)) } else { None }
    }

    pub const fn cells(self) -> u8 {
        self.0
    }
}

impl Id {
    pub fn new(id: String) -> Option<Self> {
        let rest = id.strip_prefix(|c: char| c.is_ascii_lowercase())?;
        let fine = rest.len() < 32 && rest.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-'));
        fine.then_some(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<const MAX: usize> Text<MAX> {
    pub fn new(text: String) -> Option<Self> {
        ((1..=MAX).contains(&text.chars().count()) && is_clean(&text)).then_some(Self(text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// [`Profile::new`] doesn't accept this.
    pub(crate) fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }
}

/// No control characters, and none that change the direction of the text around them.
fn is_clean(text: &str) -> bool {
    !text.chars().any(is_unsafe)
}

/// A control character, or one that changes the direction of the text around it. This is the kit's rule, no more and
/// no less: `tools/compare_checkers.py` holds the two against each other.
pub(crate) fn is_unsafe(c: char) -> bool {
    c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Characters that take no room, which could make a name look empty or like another one.
pub(crate) const fn is_invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
}

/// Why a file isn't a panel, and where the problem is. It never quotes the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub reason: Reason,
    /// Counted from 0.
    pub button: Option<usize>,
    pub field: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Size,
    Json,
    Number,
    DuplicateKey,
    Depth,
    Version,
    Schema,
    Label,
    DuplicateId,
    RowOverflow,
    Overlap,
}

impl Reason {
    /// The name that the kit's checker uses.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Size => "size",
            Self::Json => "json",
            Self::Number => "number",
            Self::DuplicateKey => "duplicate-key",
            Self::Depth => "depth",
            Self::Version => "version",
            Self::Schema => "schema",
            Self::Label => "label",
            Self::DuplicateId => "duplicate-id",
            Self::RowOverflow => "row-overflow",
            Self::Overlap => "overlap",
        }
    }

    const fn at(self, field: &'static str) -> Refusal {
        Refusal { reason: self, button: None, field: Some(field) }
    }
}

impl From<Reason> for Refusal {
    fn from(reason: Reason) -> Self {
        Self { reason, button: None, field: None }
    }
}

impl Refusal {
    fn on(self, button: usize) -> Self {
        Self { button: Some(button), ..self }
    }
}

/// A whole sentence.
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.button {
            Some(button) => write!(f, "Button {}", button + 1)?,
            None => f.write_str("The file")?,
        }
        match (self.reason, self.field) {
            (Reason::Size, _) => f.write_str(" is larger than 64 KiB."),
            (Reason::Json, _) => f.write_str(" isn't complete, valid JSON."),
            (Reason::Number, _) => f.write_str(" has a number that isn't a whole number."),
            (Reason::DuplicateKey, _) => f.write_str(" has the same field twice."),
            (Reason::Depth, _) => f.write_str(" is nested too deeply."),
            (Reason::Version, _) => f.write_str(" is for a newer version of PointSlate."),
            (Reason::Schema, None) => f.write_str(" has missing or unknown fields, or text that isn't allowed."),
            (Reason::Schema, Some(field)) => write!(f, " has a value for \"{field}\" that isn't allowed."),
            (Reason::Label, field) => write!(f, " has an empty {}.", field.unwrap_or("label")),
            (Reason::DuplicateId, _) => f.write_str(" has the same id as another one."),
            (Reason::RowOverflow, _) => f.write_str(" doesn't fit in its row."),
            (Reason::Overlap, _) => f.write_str(" is in the place of another one."),
        }
    }
}

/// JSON with all that matters for the checks. Generated readers are more lenient than the format: they also take a list
/// in the place of an object, for example.
pub(crate) enum Tree {
    Int(i64),
    Text(String),
    List(Vec<Tree>),
    /// No field is there twice.
    Object(Vec<(String, Tree)>),
    /// True, false or null, which the format doesn't have.
    Other,
}

impl Tree {
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, Reason> {
        let reason = Cell::new(Reason::Json);
        let mut json = serde_json::Deserializer::from_slice(bytes);
        let tree = Strict { depth: 0, reason: &reason }.deserialize(&mut json).map_err(|_| reason.get())?;
        json.end().map_err(|_| Reason::Json)?;
        Ok(tree)
    }

    pub(crate) fn is_clean(&self) -> bool {
        match self {
            Self::Text(text) => is_clean(text),
            Self::List(items) => items.iter().all(Self::is_clean),
            Self::Object(fields) => fields.iter().all(|(_, value)| value.is_clean()),
            Self::Int(_) | Self::Other => true,
        }
    }

    pub(crate) fn version(&self) -> Option<i64> {
        self.get("version")?.int()
    }

    fn get(&self, name: &str) -> Option<&Self> {
        let Self::Object(fields) = self else { return None };
        fields.iter().find_map(|(field, value)| (field == name).then_some(value))
    }

    /// Takes a field out of an object, if it is there.
    fn take(&mut self, name: &str) -> Option<Self> {
        let Self::Object(fields) = self else { return None };
        let at = fields.iter().position(|(field, _)| field == name)?;
        Some(fields.remove(at).1)
    }

    /// The values of an object that has these fields and no others.
    pub(crate) fn fields<const N: usize>(self, names: [&str; N]) -> Option<[Self; N]> {
        let Self::Object(mut fields) = self else { return None };
        if fields.len() != N {
            return None;
        }
        let values = names.iter().map(|name| {
            let at = fields.iter().position(|(field, _)| field == name)?;
            Some(fields.swap_remove(at).1)
        });
        values.collect::<Option<Vec<_>>>()?.try_into().ok()
    }

    pub(crate) fn int(&self) -> Option<i64> {
        if let Self::Int(number) = self { Some(*number) } else { None }
    }

    pub(crate) fn as_str(&self) -> Option<&str> {
        if let Self::Text(text) = self { Some(text) } else { None }
    }

    pub(crate) fn text(self) -> Option<String> {
        if let Self::Text(text) = self { Some(text) } else { None }
    }

    pub(crate) fn one_of<T: Copy>(&self, all: &[T], name: fn(T) -> &'static str) -> Option<T> {
        let text = self.as_str()?;
        all.iter().copied().find(|&value| name(value) == text)
    }
}

/// Builds a [`Tree`], and stops at the first thing that no panel may have.
#[derive(Clone, Copy)]
struct Strict<'a> {
    depth: usize,
    /// Set before an error that isn't one of JSON itself.
    reason: &'a Cell<Reason>,
}

impl Strict<'_> {
    fn refuse<E: Error>(self, reason: Reason) -> E {
        self.reason.set(reason);
        E::custom(reason.code())
    }

    fn deeper<E: Error>(self) -> Result<Self, E> {
        if self.depth < MAX_DEPTH { Ok(Self { depth: self.depth + 1, ..self }) } else { Err(self.refuse(Reason::Depth)) }
    }
}

impl<'de> DeserializeSeed<'de> for Strict<'_> {
    type Value = Tree;

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<Tree, D::Error> {
        json.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Strict<'_> {
    type Value = Tree;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("JSON")
    }

    fn visit_unit<E>(self) -> Result<Tree, E> {
        Ok(Tree::Other)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Tree, E> {
        Ok(Tree::Other)
    }

    fn visit_i64<E>(self, number: i64) -> Result<Tree, E> {
        Ok(Tree::Int(number))
    }

    fn visit_u64<E>(self, number: u64) -> Result<Tree, E> {
        // All that matters about a number this large is that it is too large.
        Ok(Tree::Int(number.try_into().unwrap_or(i64::MAX)))
    }

    fn visit_f64<E: Error>(self, _: f64) -> Result<Tree, E> {
        Err(self.refuse(Reason::Number))
    }

    fn visit_str<E>(self, text: &str) -> Result<Tree, E> {
        Ok(Tree::Text(text.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut json: A) -> Result<Tree, A::Error> {
        let inside = self.deeper()?;
        let mut items = Vec::new();
        while let Some(item) = json.next_element_seed(inside)? {
            items.push(item);
        }
        Ok(Tree::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut json: A) -> Result<Tree, A::Error> {
        let inside = self.deeper()?;
        let mut fields: Vec<(String, Tree)> = Vec::new();
        while let Some(name) = json.next_key::<String>()? {
            if fields.iter().any(|(field, _)| *field == name) {
                return Err(self.refuse(Reason::DuplicateKey));
            }
            fields.push((name, json.next_value_seed(inside)?));
        }
        Ok(Tree::Object(fields))
    }
}
