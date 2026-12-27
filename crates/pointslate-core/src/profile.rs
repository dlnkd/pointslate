//! What is on a panel, and the strict reader for its file format.
//!
//! Version 1 is the kit's (`docs/kit/spec/panel.schema.json`): three columns and two rows. Version 3 is the same with as
//! many of both as the panel needs, up to [`MAX_COLUMNS`] and [`MAX_ROWS`]. There is no version 2: the kit's example of a
//! file from a newer PointSlate has that number, and is still refused as one.
//!
//! The types here can't hold anything that the format doesn't allow. The keyboard only takes a [`Chord`], so whatever a
//! file says, no other keys can come out of it.

use std::cell::Cell;
use std::fmt;
use std::io::{self, Read};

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

/// A panel: buttons that don't overlap, at least one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    name: Text<32>,
    /// How many places there are in a row. The rows go on for as long as there are buttons.
    columns: u8,
    buttons: Vec<Button>,
}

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
    pub color: Color,
    pub action: Action,
}

/// Everything that a button can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Chord(Chord),
    Media(Media),
}

/// Ctrl, perhaps Shift, and a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub shift: bool,
    pub key: Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Letter(Letter),
    Tab,
}

/// One of A to Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter(char);

/// A place on the panel. They are in the order that they are read in: along the rows, from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Slot {
    row: u8,
    column: u8,
}

/// How many places a button takes, to the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    One,
    Two,
}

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

named!(Icon {
    Plus = "plus",
    NextTab = "next-tab",
    Restore = "restore",
    Search = "search",
    Globe = "globe",
    Play = "play",
    Next = "next",
    Previous = "previous",
    Undo = "undo",
    Redo = "redo",
    Star = "star",
    Keyboard = "keyboard",
});
named!(Color { Mint = "mint", Lilac = "lilac", Amber = "amber", Sky = "sky", Rose = "rose", Slate = "slate" });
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

    /// Checks what no button can tell by itself.
    pub fn new(name: Text<32>, columns: u8, buttons: Vec<Button>) -> Result<Self, Refusal> {
        if columns == 0 || columns > MAX_COLUMNS {
            return Err(Reason::Schema.at("grid"));
        }
        if buttons.is_empty() || buttons.len() > MAX_BUTTONS {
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
        Ok(Self { name, columns, buttons })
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
        Self::new(self.name.clone(), columns, buttons)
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
    pub(crate) fn from_tree(tree: Tree) -> Result<Self, Refusal> {
        if !tree.is_clean() {
            return Err(Reason::Schema.into());
        }
        // Before anything else, because a newer version may look different everywhere.
        if tree.version().is_some_and(|version| version > 3 || version == 2) {
            return Err(Reason::Version.at("version"));
        }
        let [version, name, grid, buttons] = tree.fields(["version", "name", "grid", "buttons"]).ok_or(Reason::Schema)?;
        let version = version.int().filter(|version| [1, 3].contains(version)).ok_or(Reason::Schema.at("version"))?;
        let name = name.text().and_then(Text::new).ok_or(Reason::Schema.at("name"))?;
        let grid = grid.fields(["columns", "rows"]).and_then(|[columns, rows]| {
            let count = |number: Tree, most: u8| u8::try_from(number.int()?).ok().filter(|count| (1..=most).contains(count));
            Some((count(columns, MAX_COLUMNS)?, count(rows, MAX_ROWS)?))
        });
        let grid = grid.filter(|&grid| version == 3 || grid == FIRST_GRID).ok_or(Reason::Schema.at("grid"))?;
        let Tree::List(buttons) = buttons else { return Err(Reason::Schema.at("buttons")) };
        if version == 1 && buttons.len() > usize::from(FIRST_GRID.0 * FIRST_GRID.1) {
            return Err(Reason::Schema.at("buttons"));
        }
        let buttons = buttons.into_iter().enumerate().map(|(index, button)| Button::from_tree(button, grid).map_err(|e| e.on(index)));
        Self::new(name, grid.0, buttons.collect::<Result<_, _>>()?)
    }

    /// The panel as a file to pass on: [`Self::to_json`] with the buttons in the order of their places, so that a
    /// panel is the same file however it was put together. It has what the format has and nothing else: not which
    /// panel is in use, where the panel is on the screen, which media player was chosen, or anything about this
    /// computer.
    pub fn portable(&self) -> String {
        let mut buttons = self.buttons.clone();
        buttons.sort_by_key(|button| button.slot);
        Self { buttons, ..self.clone() }.to_json()
    }

    /// Whether the panel fits in a file of version 1.
    pub(crate) fn is_first(&self) -> bool {
        self.columns == FIRST_GRID.0 && self.rows() <= FIRST_GRID.1
    }

    /// The rows from the top to the last button.
    fn rows(&self) -> u8 {
        let area = self.area();
        area.top + area.rows
    }

    /// The panel as a file, which [`Self::from_json`] reads back as the same panel. It is one of version 1 where that is
    /// possible: PointSlate 0.1.0 can read that too.
    pub fn to_json(&self) -> String {
        let (version, rows) = if self.is_first() { (1, FIRST_GRID.1) } else { (3, self.rows()) };
        let text = |text: &str| serde_json::Value::from(text).to_string();
        let mut json = format!(
            "{{\n  \"version\": {version},\n  \"name\": {},\n  \"grid\": {{\n    \"columns\": {},\n    \"rows\": {rows}\n  }},\n  \"buttons\": [",
            text(self.name()),
            self.columns
        );
        for (index, button) in self.buttons.iter().enumerate() {
            let action = match button.action {
                Action::Chord(chord) => {
                    let key = match chord.key {
                        Key::Letter(letter) => letter.upper().to_string(),
                        Key::Tab => "Tab".to_owned(),
                    };
                    let shift = if chord.shift { "\"Shift\", " } else { "" };
                    format!("{{\n        \"type\": \"chord\",\n        \"keys\": [\"Ctrl\", {shift}\"{key}\"]\n      }}")
                }
                Action::Media(media) => format!("{{\n        \"type\": \"media\",\n        \"command\": \"{}\"\n      }}", media.name()),
            };
            json += if index == 0 { "\n" } else { ",\n" };
            json += &format!(
                "    {{\n      \"id\": {},\n      \"slot\": {},\n      \"span\": {},\n      \"label\": {},\n      \"icon\": \"{}\",\n      \"color\": \"{}\",\n      \"action\": {action}\n    }}",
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
    fn from_tree(tree: Tree, (columns, rows): (u8, u8)) -> Result<Self, Refusal> {
        let [id, slot, span, label, icon, color, action] =
            tree.fields(["id", "slot", "span", "label", "icon", "color", "action"]).ok_or(Reason::Schema)?;
        let bad = |field| Reason::Schema.at(field);
        Ok(Self {
            id: id.text().and_then(Id::new).ok_or(bad("id"))?,
            slot: slot.int().and_then(|slot| Slot::at(slot.try_into().ok()?, columns)).filter(|slot| slot.row < rows).ok_or(bad("slot"))?,
            span: span.int().and_then(Span::new).ok_or(bad("span"))?,
            label: label.text().and_then(Text::new).ok_or(bad("label"))?,
            icon: icon.one_of(Icon::ALL, Icon::name).ok_or(bad("icon"))?,
            color: color.one_of(Color::ALL, Color::name).ok_or(bad("color"))?,
            action: Action::from_tree(action).ok_or(bad("action"))?,
        })
    }
}

impl Action {
    fn from_tree(tree: Tree) -> Option<Self> {
        match tree.get("type")?.as_str()? {
            "chord" => {
                let [_, keys] = tree.fields(["type", "keys"])?;
                let Tree::List(keys) = keys else { return None };
                let keys: Vec<&str> = keys.iter().map(Tree::as_str).collect::<Option<_>>()?;
                let (shift, key) = match keys[..] {
                    ["Ctrl", key] => (false, key),
                    ["Ctrl", "Shift", key] => (true, key),
                    _ => return None,
                };
                Some(Self::Chord(Chord { shift, key: Key::new(key)? }))
            }
            "media" => {
                let [_, command] = tree.fields(["type", "command"])?;
                command.one_of(Media::ALL, Media::name).map(Self::Media)
            }
            _ => None,
        }
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if self.shift { "Ctrl+Shift+" } else { "Ctrl+" })?;
        match self.key {
            Key::Letter(letter) => write!(f, "{}", letter.upper()),
            Key::Tab => f.write_str("Tab"),
        }
    }
}

impl Key {
    fn new(name: &str) -> Option<Self> {
        let mut chars = name.chars();
        match (chars.next(), chars.next()) {
            (Some(letter), None) => Letter::new(letter).map(Self::Letter),
            _ => (name == "Tab").then_some(Self::Tab),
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
    const fn new(cells: i64) -> Option<Self> {
        match cells {
            1 => Some(Self::One),
            2 => Some(Self::Two),
            _ => None,
        }
    }

    pub const fn cells(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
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
