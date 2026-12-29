//! The part of the editor window that changes one button. All it has is a draft: no keyboard and no panel in use. So
//! whatever is pressed here can't reach another app.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};
use pointslate_core::edit::{BLANK, Conflict, Draft, PRESETS, Part};
use pointslate_core::palette::{MOST, Palette};
use pointslate_core::placement::{GAP, PADDING};
use pointslate_core::profile::{
    Action, Backdrop, Chord, Color, Icon, Id, Image, Ink, Key, Letter, MAX_COLUMNS, MAX_ROWS, META, Named, Paint, Profile, Reason, Rgb,
    Sign, Slot, Span,
};
#[cfg(windows)]
use pointslate_windows::keys::{Catch, Code, Held};

use crate::aloud;
use crate::chord;
use crate::icon::{self, Picture};
use crate::paint;
use crate::panels::Folder;
use crate::tile::{self, Scaled, TileView};

const COLORS: [(Color, &str); 6] = [
    (Color::Mint, "Mint"),
    (Color::Sky, "Sky"),
    (Color::Lilac, "Lilac"),
    (Color::Amber, "Amber"),
    (Color::Rose, "Rose"),
    (Color::Slate, "Dark blue"),
];
/// How many icons are at least next to each other, how many rows are in sight at least and if there is room, and how much
/// room each one takes. In a larger window there are more of both.
const ICONS_ACROSS: usize = 10;
const ICONS_DOWN: (i32, i32) = (3, 7);
const ICON_PLACE: i32 = ICON_SIDE + ICON_GAP;
const ICON_SIDE: i32 = 36;
const ICON_GAP: i32 = 4;
/// The key that the controls show for a button without a shortcut. No preset has Ctrl+B, so the list of actions stays
/// on "Custom shortcut" when such a button gets one.
const BLANK_KEY: u32 = 1;
const BLANK_CHORD: Chord = match Letter::new('B') {
    Some(letter) => Chord::ctrl(false, Key::Letter(letter)),
    None => panic!("it is a capital"),
};

/// The keys in the list: the letters first. Others can be recorded.
fn listed_keys() -> Vec<Key> {
    let letters = ('A'..='Z').filter_map(Letter::new).map(Key::Letter);
    let signs = "0123456789-=[];',./\\`".chars().filter_map(Sign::new).map(Key::Sign);
    letters.chain(Named::ALL.iter().map(|&named| Key::Named(named))).chain(signs).collect()
}

/// A shortcut that is being recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Recording {
    #[default]
    Off,
    /// The next key is the one.
    On,
    /// It was pressed, and the desktop's own shortcuts stay off until it comes up.
    Ending,
}

/// How many colors are next to each other.
const SWATCHES: usize = 6;
/// How wide and high one is, with its border. The sizes in style.css are these too.
const SWATCH: i32 = 34;

/// One place of the picture, or two for a wide button.
struct Pick {
    button: gtk::ToggleButton,
    /// The first place it covers, and how many.
    slot: Slot,
    cells: u8,
}

/// What an image was asked for.
pub enum Behind {
    /// A button may be somewhere else by the time that the image is there.
    Button(Id),
    Slate,
}

/// The controls for what is behind a button, or behind all of them: an image, and how much shows through.
struct BackdropControls {
    choose: gtk::Button,
    remove: gtk::Button,
    opacity: gtk::Scale,
    opacity_name: gtk::Label,
}

impl BackdropControls {
    /// `whose` is what a screen reader says it is for.
    fn new(whose: &str, tip: &str) -> Self {
        // With a label of its own a button is called what that says, and nothing else. Then there would be two of each.
        let button = |text: &str, spoken: String| {
            let button = gtk::Button::builder().child(&gtk::Label::new(Some(text))).css_classes(["text-button"]).build();
            button.update_property(&[gtk::accessible::Property::Label(&spoken)]);
            button
        };
        let choose = button("Choose…", format!("Choose image for the {whose}"));
        choose.set_tooltip_text(Some(tip));
        let remove = button("No image", format!("No image for the {whose}"));
        let opacity = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 5.0);
        opacity.set_hexpand(true);
        opacity.set_draw_value(true);
        opacity.set_value_pos(gtk::PositionType::Right);
        opacity.set_format_value_func(|_, value| format!("{value:.0}%"));
        opacity.set_tooltip_text(Some("With less, more of what is behind it shows through. Words and icons stay as they are"));
        opacity.update_property(&[gtk::accessible::Property::Label(&format!("Opacity of the {whose}"))]);
        let opacity_name = row_name("Opacity", None);
        Self { choose, remove, opacity, opacity_name }
    }

    /// None if there is nothing that it could be about.
    fn show(&self, backdrop: Option<&Backdrop>) {
        self.choose.set_sensitive(backdrop.is_some());
        self.remove.set_sensitive(backdrop.is_some_and(|backdrop| backdrop.image.is_some()));
        self.opacity.set_sensitive(backdrop.is_some());
        self.opacity.set_value(backdrop.map_or(100, |backdrop| backdrop.opacity).into());
    }

    fn percent(&self) -> u8 {
        self.opacity.value().round().clamp(0.0, 100.0) as u8
    }
}

pub struct TileEditor {
    pub root: gtk::Box,
    /// The free space under the picture, for whatever else the window has.
    pub below: gtk::Box,
    draft: RefCell<Draft>,
    /// The panel from before the last save, if there is one.
    backup: Option<Profile>,
    /// The button that the controls are about, by its place in the draft's list.
    selected: Cell<Option<usize>>,
    /// While a button is being moved: the place it would go to if the user confirmed now.
    moving: Cell<Option<Slot>>,
    /// The draft, drawn like the panel. Its tiles and empty places are buttons that select.
    picture: gtk::Grid,
    /// What the picture is in, which makes it as small as it has to be.
    scaled: Scaled,
    columns: gtk::SpinButton,
    picks: RefCell<Vec<Pick>>,
    /// The selected button's label from before anything was typed, for when what is typed can't be a label.
    label_before: RefCell<String>,
    heading: gtk::Label,
    undo: gtk::Button,
    inspector: gtk::Grid,
    label: gtk::Entry,
    preset: gtk::DropDown,
    /// Meta (or Win), Ctrl, Alt and Shift.
    held: [gtk::CheckButton; 4],
    key: gtk::DropDown,
    /// What the list of keys has: more once a button has a key that isn't in it.
    keys: RefCell<Vec<Key>>,
    record: gtk::ToggleButton,
    recording: Cell<Recording>,
    /// What keeps Windows from acting on a shortcut while one is being recorded.
    #[cfg(windows)]
    catch: RefCell<Option<Catch>>,
    /// The keys that are down now, by their place on the keyboard, with what they gave.
    down: RefCell<HashMap<u32, gdk::Key>>,
    /// What the button does, whatever its label says.
    does: gtk::Label,
    colors: Vec<gtk::ToggleButton>,
    /// The button's own color, while it has one that isn't saved.
    own: gtk::ToggleButton,
    own_class: RefCell<String>,
    custom: gtk::Button,
    palette: RefCell<Palette>,
    saved: RefCell<Vec<(Rgb, gtk::ToggleButton)>>,
    saved_rows: gtk::Grid,
    none_saved: gtk::Label,
    /// Saves the button's own color, or takes it out of the saved ones.
    keep: gtk::Button,
    /// Every icon, with its button and what it is found by.
    icons: Vec<(Icon, gtk::ToggleButton, String)>,
    search: gtk::SearchEntry,
    icon_rows: gtk::Grid,
    icon_view: gtk::ScrolledWindow,
    /// How many icons are next to each other now.
    across: Cell<usize>,
    no_icons: gtk::Label,
    /// The icon that was brought into sight last.
    icon_seen: Cell<Option<Icon>>,
    fill: BackdropControls,
    background: BackdropControls,
    mover: gtk::ToggleButton,
    width: gtk::SpinButton,
    hint: gtk::CheckButton,
    /// Whose choice the color of the words is: PointSlate's, or dark, or light.
    ink: gtk::DropDown,
    remove: gtk::Button,
    problem: gtk::Label,
    /// Why the text in the label field can't be a label, while it can't. The draft keeps the label from before.
    bad_label: Cell<Option<&'static str>>,
    /// What the last thing the user did led to, if that needs saying: why a button couldn't go somewhere, or how to move.
    note: RefCell<Option<String>>,
    /// Set when there is something to say that a screen reader should say even if the same words are still there from
    /// the time before.
    fresh: Cell<bool>,
    /// The place that the keyboard goes to once the picture is drawn again, if it is on the picture: where a button
    /// went that was moved.
    focus_next: Cell<Option<Slot>>,
    /// The place that it goes to if the control that had it is switched off by then: where a button was.
    focus_if_lost: Cell<Option<Slot>>,
    /// Set while the controls are filled in, which isn't a change.
    showing: Cell<bool>,
    changed: Box<dyn Fn(&Self)>,
    /// Asks the user for an image.
    choose: Box<dyn Fn(Behind)>,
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

fn slot(column: u8, row: u8) -> Slot {
    Slot::new(column, row).expect("inside the panel")
}

const FULL: &str = "This slate has 100 buttons, which is the most it can have.";

/// What to say when a button can't move to where the user wanted.
fn move_problem(conflict: &Conflict) -> String {
    match conflict {
        Conflict::Taken(name) => format!("“{name}” is in the way, and the two can't swap places there. Nothing was moved."),
        Conflict::Edge => "A wide button doesn't fit there: it would leave its row. Nothing was moved.".to_owned(),
        Conflict::Full => FULL.to_owned(),
    }
}

/// What to say when a button can't be made that wide.
fn wide_problem(conflict: &Conflict) -> String {
    match conflict {
        Conflict::Taken(name) => format!("“{name}” is in the way. Move or remove it first."),
        Conflict::Edge => format!("That would make this row wider than {MAX_COLUMNS} columns, which is the most that a slate can have."),
        Conflict::Full => FULL.to_owned(),
    }
}

/// A place in words, or all the places of a wide button.
fn place_words(start: Slot, cells: u8) -> String {
    let (row, column) = (start.row() + 1, start.column() + 1);
    match cells {
        1 => format!("Row {row}, column {column}"),
        2 => format!("Row {row}, columns {column} and {}", column + 1),
        _ => format!("Row {row}, columns {column} to {}", column + cells - 1),
    }
}

/// What a screen reader says for the place that a button being moved would go to: where it is, and what is there now.
/// `start` is where the button would begin.
fn target_words(draft: &Draft, moving: usize, start: Slot) -> String {
    let Some(button) = draft.buttons().get(moving) else { return String::new() };
    let cells = button.span.cells();
    let mut there: Vec<usize> = (start.column()..start.column() + cells)
        .filter_map(|column| Slot::new(column, start.row()))
        .filter_map(|cell| draft.at(cell))
        .filter(|&other| other != moving)
        .collect();
    there.dedup();
    let labels: Vec<_> = there.iter().filter_map(|&other| draft.buttons().get(other)).map(|other| other.label.as_str()).collect();
    let what = match labels.as_slice() {
        [] if start == button.slot => "This is where it is.".to_owned(),
        [] => "Empty.".to_owned(),
        [one] => format!("\u{201c}{one}\u{201d} is there."),
        _ => format!("\u{201c}{}\u{201d} are there.", labels.join("\u{201d} and \u{201c}")),
    };
    format!("{}. {what}", place_words(start, cells))
}

const HOW_TO_MOVE: &str = "Press the place it should go to. Or use the arrow keys and Enter. Escape leaves it where it is.";

const RECORD: &str = "Recor_d shortcut";
const HOW_TO_RECORD: &str = "Hold the modifiers and press the key. Escape leaves the shortcut as it is.";

/// Windows knows a key by its number, on every layout.
#[cfg(windows)]
fn plain(event: &gdk::KeyEvent) -> Option<u32> {
    Some(event.keycode())
}

/// What is on the key of an event without any modifier, on the layout in use.
#[cfg(target_os = "linux")]
fn plain(event: &gdk::KeyEvent) -> Option<u32> {
    use gtk::glib::translate::IntoGlib;
    // The number pad's digits depend on Num Lock, so they are what the key gave.
    let given = event.keyval();
    if given.to_unicode().is_some() && given.name().is_some_and(|name| name.starts_with("KP_")) {
        return Some(given.into_glib());
    }
    let on_key = event.display()?.map_keycode(event.keycode())?;
    let first = |group: i32| on_key.iter().find(|(place, _)| place.group() == group && place.level() == 0).map(|(_, key)| key.into_glib());
    // Keys like Tab are the same on every layout, and may only be on the first.
    first(event.layout() as i32).or_else(|| first(0))
}

impl TileEditor {
    /// `changed` runs after every change, also of what is selected.
    /// `choose` asks for an image, for [`Self::set_image`].
    pub fn new(
        profile: &Profile,
        backup: Option<Profile>,
        choose: impl Fn(Behind) + 'static,
        changed: impl Fn(&Self) + 'static,
    ) -> Rc<Self> {
        let draft = Draft::new(profile);
        let name = gtk::Label::builder()
            .label("Draft")
            .css_classes(["heading"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .hexpand(true)
            .xalign(0.0)
            .build();
        let columns = gtk::SpinButton::with_range(1.0, MAX_COLUMNS.into(), 1.0);
        columns.set_numeric(true);
        columns.set_tooltip_text(Some("How many buttons are next to each other. They keep their order"));
        let columns_name = row_name("Columns", None);
        columns.update_relation(&[gtk::accessible::Relation::LabelledBy(&[columns_name.upcast_ref()])]);
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        header.append(&name);
        header.append(&columns_name);
        header.append(&columns);
        let picture = gtk::Grid::builder()
            .row_spacing(GAP)
            .column_spacing(GAP)
            .column_homogeneous(true)
            .row_homogeneous(true)
            .accessible_role(gtk::AccessibleRole::Group)
            .build();
        // Said when the keyboard comes to it, before the button that it is on.
        picture.update_property(&[gtk::accessible::Property::Label("Draft of the slate")]);
        let scaled = Scaled::new(&picture, gtk::AccessibleRole::Generic);
        let frame = tile::picture_frame(&scaled);
        // Always as large, so that the window doesn't change its size with the number of buttons.
        frame.set_min_content_width(tile::PICTURE.0);
        frame.set_min_content_height(tile::PICTURE.1);
        scaled.root.set_halign(gtk::Align::Center);
        scaled.root.set_valign(gtk::Align::Start);

        // The heading, and what is done to a button as a whole.
        // It gets the room that the buttons next to it leave, and asks for none itself: the window must not change its
        // width between "No button" and "Button 3". The text below is wide enough to leave it that room, also in
        // themes with wide buttons.
        let heading = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .css_classes(["heading"])
            .build();
        let mover = gtk::ToggleButton::with_mnemonic("_Move");
        let remove = gtk::Button::with_mnemonic("_Remove");
        let undo = gtk::Button::with_mnemonic("_Undo");
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        top.append(&heading);
        top.append(&mover);
        top.append(&remove);
        top.append(&undo);

        let label = gtk::Entry::builder().max_length(18).width_chars(14).hexpand(true).build();
        let mut presets = vec!["Custom shortcut".to_owned()];
        presets.extend(PRESETS.iter().map(|preset| match preset.action {
            Action::Chord(chord) => format!("{} · {chord}", preset.name),
            Action::Media(_) => format!("{} · Media", preset.name),
            Action::Move => format!("{} · Drags the slate", preset.name),
        }));
        let presets: Vec<_> = presets.iter().map(String::as_str).collect();
        let preset = gtk::DropDown::from_strings(&presets);
        let held = [META, "Ctrl", "Alt", "S_hift"].map(gtk::CheckButton::with_mnemonic);
        let keys = listed_keys();
        let names: Vec<_> = keys.iter().map(Key::to_string).collect();
        let key = gtk::DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());
        key.update_property(&[gtk::accessible::Property::Label("Key")]);
        let chord = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        for (held, name) in held.iter().zip([META, "Ctrl", "Alt", "Shift"]) {
            // GTK would tell a screen reader the underscore too.
            held.update_property(&[gtk::accessible::Property::Label(name)]);
            chord.append(held);
        }
        key.set_hexpand(true);
        chord.append(&key);
        let record = gtk::ToggleButton::with_mnemonic(RECORD);
        record.set_tooltip_text(Some("Press the shortcut on your keyboard instead of choosing its keys here"));
        // Always as wide as its longest text and two lines high. The window is as large as what is in it, and would
        // change its size with every button that is selected otherwise.
        let does =
            gtk::Label::builder().wrap(true).xalign(0.0).yalign(0.0).width_chars(45).max_width_chars(45).css_classes(["two-lines"]).build();
        let colors = choices(COLORS.iter().map(|&(_, name)| name), "swatch");
        let color_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        for (button, (color, _)) in colors.iter().zip(COLORS) {
            button.add_css_class(&format!("color-{}", color.name()));
            color_row.append(button);
        }
        let own = gtk::ToggleButton::builder().css_classes(["swatch"]).group(&colors[0]).visible(false).build();
        let custom = gtk::Button::builder().label("Custom…").tooltip_text("Choose any color").hexpand(true).halign(gtk::Align::End).build();
        // The room for it is always there, so that nothing moves when it comes and goes. The same goes for every color that
        // can be saved, below.
        let own_place = gtk::Box::builder().width_request(SWATCH).height_request(SWATCH).build();
        own_place.append(&own);
        color_row.append(&own_place);
        color_row.append(&custom);
        let none_saved =
            gtk::Label::builder().label("None yet").xalign(0.0).valign(gtk::Align::Start).margin_top(7).css_classes(["dim-label"]).build();
        let saved_rows = gtk::Grid::builder().row_spacing(8).column_spacing(10).valign(gtk::Align::Start).build();
        saved_rows.set_accessible_role(gtk::AccessibleRole::Group);
        let keep = gtk::Button::builder().use_underline(true).hexpand(true).valign(gtk::Align::Start).build();
        let saved_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let (across, down) = (SWATCHES as i32, MOST.div_ceil(SWATCHES) as i32);
        let saved_place = gtk::Box::builder().width_request(across * (SWATCH + 10) - 10).height_request(down * (SWATCH + 8) - 8).build();
        saved_place.append(&none_saved);
        saved_place.append(&saved_rows);
        saved_row.append(&saved_place);
        keep.set_hexpand(true);
        keep.set_halign(gtk::Align::End);
        saved_row.append(&keep);
        let buttons = choices(icon::all().map(|(_, name, _)| name), "glyph");
        let icons: Vec<_> = buttons
            .into_iter()
            .zip(icon::all())
            .map(|(button, (icon, name, drawing))| {
                button.set_child(Some(&Picture::new(20, drawing).area));
                (icon, button, format!("{} {}", name.to_lowercase(), icon.name().replace('-', " ")))
            })
            .collect();
        let gap = ICON_GAP;
        let icon_rows =
            gtk::Grid::builder().row_spacing(gap).column_spacing(gap).halign(gtk::Align::Start).valign(gtk::Align::Start).build();
        icon_rows.set_accessible_role(gtk::AccessibleRole::Group);
        let no_icons = gtk::Label::builder().label("No icon has that name.").css_classes(["dim-label"]).visible(false).build();
        let icon_list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        icon_list.append(&icon_rows);
        icon_list.append(&no_icons);
        // Whatever is searched for doesn't change its size. A part of one more row says that it scrolls.
        let icon_view = gtk::ScrolledWindow::builder()
            .child(&icon_list)
            // It never scrolls sideways: the rows get longer or shorter. With this the window can also get narrower again.
            .hscrollbar_policy(gtk::PolicyType::External)
            .overlay_scrolling(false)
            .propagate_natural_height(true)
            .min_content_height(ICONS_DOWN.0 * ICON_PLACE + ICON_PLACE / 3)
            .max_content_height(ICONS_DOWN.1 * ICON_PLACE + ICON_PLACE / 3)
            .vexpand(true)
            .width_request(ICONS_ACROSS as i32 * ICON_PLACE + 16)
            .build();
        let search = gtk::SearchEntry::builder().placeholder_text("Find an icon").build();
        search.update_property(&[gtk::accessible::Property::Label("Find an icon")]);
        let icon_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
        icon_box.append(&search);
        icon_box.append(&icon_view);

        let width = gtk::SpinButton::with_range(1.0, MAX_COLUMNS.into(), 1.0);
        width.set_numeric(true);
        width.set_tooltip_text(Some("How many columns wide the button is. Buttons to its right make room"));
        let hint = gtk::CheckButton::with_label("Show shortcut text");
        hint.set_tooltip_text(Some("The line under the label. If the button can't work, that is always shown there"));
        let label_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        label_row.append(&label);
        let width_name = row_name("_Width", Some(width.upcast_ref()));
        width_name.set_margin_start(8);
        label_row.append(&width_name);
        label_row.append(&width);
        record.set_hexpand(true);
        let record_row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        record_row.append(&record);
        let ink = gtk::DropDown::from_strings(&["Automatic", "Dark", "Light"]);
        ink.set_tooltip_text(Some("The color of the words and the icon on the button"));
        ink.set_hexpand(true);
        let text_row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        text_row.append(&ink);
        text_row.append(&hint);
        let fill = BackdropControls::new("button", "Puts an image on the button, in the place of its color");
        let background = BackdropControls::new("slate", "Puts an image behind all the buttons");
        let fill_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        fill_row.append(&fill.choose);
        fill_row.append(&fill.remove);
        fill.opacity_name.set_margin_start(8);
        fill_row.append(&fill.opacity_name);
        fill_row.append(&fill.opacity);
        let back_rows = gtk::Grid::builder().row_spacing(4).column_spacing(12).build();
        back_rows.attach(&row_name("Background", None), 0, 0, 1, 1);
        back_rows.attach(&background.choose, 1, 0, 1, 1);
        back_rows.attach(&background.remove, 2, 0, 1, 1);
        back_rows.attach(&background.opacity_name, 0, 1, 1, 1);
        back_rows.attach(&background.opacity, 1, 1, 2, 1);
        // Always two lines high, so that the window doesn't grow when there is something to say.
        let problem =
            gtk::Label::builder().wrap(true).xalign(0.0).yalign(0.0).max_width_chars(36).css_classes(["error", "two-lines"]).build();

        let inspector = gtk::Grid::builder().row_spacing(8).column_spacing(12).build();
        let (color_name, icon_name) = (row_name("Color", None), row_name("Icon", Some(search.upcast_ref())));
        icon_name.set_valign(gtk::Align::Start);
        icon_name.set_margin_top(7);
        inspector.attach(&row_name("_Label", Some(label.upcast_ref())), 0, 1, 1, 1);
        inspector.attach(&label_row, 1, 1, 1, 1);
        inspector.attach(&row_name("_Action", Some(preset.upcast_ref())), 0, 2, 1, 1);
        inspector.attach(&preset, 1, 2, 1, 1);
        inspector.attach(&row_name("Shor_tcut", Some(key.upcast_ref())), 0, 3, 1, 1);
        inspector.attach(&chord, 1, 3, 1, 1);
        inspector.attach(&record_row, 1, 4, 1, 1);
        inspector.attach(&does, 1, 5, 1, 1);
        let saved_name = row_name("Saved", None);
        saved_name.set_valign(gtk::Align::Start);
        saved_name.set_margin_top(7);
        inspector.attach(&row_name("Text color", Some(ink.upcast_ref())), 0, 6, 1, 1);
        inspector.attach(&text_row, 1, 6, 1, 1);
        inspector.attach(&color_name, 0, 7, 1, 1);
        inspector.attach(&color_row, 1, 7, 1, 1);
        inspector.attach(&saved_name, 0, 8, 1, 1);
        inspector.attach(&saved_row, 1, 8, 1, 1);
        inspector.attach(&row_name("Image", None), 0, 9, 1, 1);
        inspector.attach(&fill_row, 1, 9, 1, 1);
        inspector.attach(&icon_name, 0, 10, 1, 1);
        inspector.attach(&icon_box, 1, 10, 1, 1);
        saved_rows.update_relation(&[gtk::accessible::Relation::LabelledBy(&[saved_name.upcast_ref()])]);
        color_row.update_relation(&[gtk::accessible::Relation::LabelledBy(&[color_name.upcast_ref()])]);
        icon_rows.update_relation(&[gtk::accessible::Relation::LabelledBy(&[icon_name.upcast_ref()])]);

        // The picture on the left, and what can be done with the selected place on the right.
        let right = gtk::Box::new(gtk::Orientation::Vertical, 10);
        right.append(&top);
        right.append(&inspector);
        let halves = gtk::Box::new(gtk::Orientation::Horizontal, 24);
        let below = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let left = gtk::Box::new(gtk::Orientation::Vertical, 12);
        left.append(&header);
        left.append(&frame);
        left.append(&back_rows);
        left.append(&below);
        // Here is room for it, and the list of icons gets all of the height.
        left.append(&problem);
        // More width is for the controls.
        left.set_hexpand(false);
        halves.append(&left);
        halves.append(&right);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
        root.append(&halves);
        let editor = Rc::new(Self {
            root,
            below,
            draft: RefCell::new(draft),
            backup,
            selected: Cell::default(),
            moving: Cell::default(),
            picture,
            scaled,
            columns,
            picks: RefCell::default(),
            label_before: RefCell::default(),
            heading,
            undo,
            inspector,
            label,
            preset,
            held,
            key,
            keys: RefCell::new(keys),
            record,
            recording: Cell::default(),
            #[cfg(windows)]
            catch: RefCell::default(),
            down: RefCell::default(),
            does,
            colors,
            own,
            own_class: RefCell::default(),
            custom,
            palette: RefCell::new(paint::load(&Folder::of_the_app())),
            saved: RefCell::default(),
            saved_rows,
            none_saved,
            keep,
            icons,
            search,
            icon_rows,
            icon_view,
            across: Cell::new(ICONS_ACROSS),
            no_icons,
            icon_seen: Cell::default(),
            fill,
            background,
            mover,
            width,
            hint,
            ink,
            remove,
            problem,
            bad_label: Cell::default(),
            note: RefCell::default(),
            fresh: Cell::default(),
            focus_next: Cell::default(),
            focus_if_lost: Cell::default(),
            showing: Cell::default(),
            changed: Box::new(changed),
            choose: Box::new(choose),
        });

        // Each control acts on what is selected, unless it is only being filled in.
        let on = |act: fn(&Self, usize)| {
            let editor = Rc::downgrade(&editor);
            move || {
                let Some(editor) = editor.upgrade() else { return };
                if let Some(selected) = editor.selected.get().filter(|_| !editor.showing.get()) {
                    editor.note.take();
                    // Using anything but Move itself, which says so again, ends moving.
                    editor.moving.set(None);
                    editor.stop_recording();
                    act(&editor, selected);
                    editor.refresh();
                }
            }
        };
        let weak = Rc::downgrade(&editor);
        editor.columns.connect_value_changed(move |_| {
            if let Some(editor) = weak.upgrade().filter(|editor| !editor.showing.get()) {
                editor.read_columns();
            }
        });
        let act = on(Self::read_label);
        editor.label.connect_changed(move |_| act());
        let act = on(Self::read_preset);
        editor.preset.connect_selected_notify(move |_| act());
        for held in &editor.held {
            let act = on(Self::read_chord);
            held.connect_toggled(move |_| act());
        }
        let weak = Rc::downgrade(&editor);
        editor.record.connect_toggled(move |record| {
            if let Some(editor) = weak.upgrade().filter(|editor| !editor.showing.get()) {
                if record.is_active() { editor.start_recording() } else { editor.stop_recording() }
            }
        });
        let weak = Rc::downgrade(&editor);
        editor.custom.connect_clicked(move |_| {
            if let Some(editor) = weak.upgrade() {
                editor.ask_color();
            }
        });
        let weak = Rc::downgrade(&editor);
        editor.keep.connect_clicked(move |_| {
            if let Some(editor) = weak.upgrade() {
                editor.stop_recording();
                editor.note.take();
                editor.keep_color();
                editor.refresh();
            }
        });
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
        for (_, button, _) in &editor.icons {
            let act = on(Self::read_icon);
            button.connect_toggled(move |button| {
                if button.is_active() {
                    act();
                }
            });
            // A click doesn't put the keyboard on an icon that isn't the list's stop yet.
            let weak = Rc::downgrade(&editor);
            button.connect_clicked(move |button| {
                if let Some(editor) = weak.upgrade() {
                    editor.go_to_icon(button);
                }
            });
        }
        let icon_keys = gtk::EventControllerKey::new();
        icon_keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&editor);
        icon_keys.connect_key_pressed(move |_, key, _, held| match weak.upgrade() {
            Some(editor) if editor.icon_key(key, held) => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        editor.icon_rows.add_controller(icon_keys);
        let icon_focus = gtk::EventControllerFocus::new();
        let weak = Rc::downgrade(&editor);
        icon_focus.connect_leave(move |_| {
            // Not while GTK is still moving the keyboard.
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                if let Some(editor) = weak.upgrade() {
                    editor.set_icon_stop();
                }
            });
        });
        editor.icon_rows.add_controller(icon_focus);
        let act = on(Self::read_mover);
        editor.mover.connect_toggled(move |_| act());
        let act = on(Self::read_width);
        editor.width.connect_value_changed(move |_| act());
        let act = on(|editor, button| editor.draft.borrow_mut().set_hint(button, editor.hint.is_active()));
        editor.hint.connect_toggled(move |_| act());
        let act = on(|editor, button| {
            let ink = (editor.ink.selected() as usize).checked_sub(1).and_then(|place| Ink::ALL.get(place)).copied();
            editor.draft.borrow_mut().set_ink(button, ink);
        });
        editor.ink.connect_selected_notify(move |_| act());
        let weak = Rc::downgrade(&editor);
        editor.icon_view.hadjustment().connect_page_size_notify(move |_| {
            // Not while GTK is still giving everything its place.
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                if let Some(editor) = weak.upgrade() {
                    editor.fit_icons();
                }
            });
        });
        let act = on(|editor, button| editor.draft.borrow_mut().set_opacity(Part::Button(button), editor.fill.percent()));
        editor.fill.opacity.connect_value_changed(move |_| act());
        let act = on(|editor, button| editor.draft.borrow_mut().set_image(Part::Button(button), None));
        editor.fill.remove.connect_clicked(move |_| act());
        let act = on(|editor, button| {
            let id = editor.draft.borrow().buttons().get(button).map(|button| button.id.clone());
            if let Some(id) = id {
                (editor.choose)(Behind::Button(id));
            }
        });
        editor.fill.choose.connect_clicked(move |_| act());
        // These are about the slate, whether a button is selected or not.
        let on_slate = |act: fn(&Self)| {
            let editor = Rc::downgrade(&editor);
            move || {
                if let Some(editor) = editor.upgrade().filter(|editor| !editor.showing.get()) {
                    editor.note.take();
                    editor.moving.set(None);
                    editor.stop_recording();
                    act(&editor);
                    editor.refresh();
                }
            }
        };
        let act = on_slate(|editor| editor.draft.borrow_mut().set_opacity(Part::Panel, editor.background.percent()));
        editor.background.opacity.connect_value_changed(move |_| act());
        let act = on_slate(|editor| editor.draft.borrow_mut().set_image(Part::Panel, None));
        editor.background.remove.connect_clicked(move |_| act());
        let act = on_slate(|editor| (editor.choose)(Behind::Slate));
        editor.background.choose.connect_clicked(move |_| act());
        let weak = Rc::downgrade(&editor);
        editor.search.connect_search_changed(move |_| {
            if let Some(editor) = weak.upgrade() {
                editor.fill_icons();
            }
        });
        let act = on(Self::read_remove);
        editor.remove.connect_clicked(move |_| act());
        let weak = Rc::downgrade(&editor);
        editor.undo.connect_clicked(move |_| {
            if let Some(editor) = weak.upgrade() {
                editor.take_back();
            }
        });
        // Before the window's own keys: while a button is being moved, the arrow keys choose its place.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&editor);
        keys.connect_key_pressed(move |_, key, _, _| match weak.upgrade() {
            Some(editor) if editor.move_key(key) => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        editor.root.add_controller(keys);
        editor.fill_icons();
        editor.fill_saved();
        editor.refresh();
        editor
    }

    pub fn is_changed(&self) -> bool {
        self.draft.borrow().is_changed()
    }

    /// Says something in the place for problems, until the next change.
    pub fn say(&self, text: &str) {
        self.tell(Some(text.to_owned()));
        self.show();
    }

    /// What is in the place for problems now.
    pub fn says(&self) -> String {
        self.problem.text().into()
    }

    /// Keeps what the last action led to, for the place for problems. A screen reader says it, also if the action
    /// before led to the same.
    fn tell(&self, text: Option<String>) {
        self.fresh.set(text.is_some());
        self.note.replace(text);
    }

    /// Whether the panel from before the last save is another one than the draft.
    pub fn can_restore(&self) -> bool {
        self.backup.as_ref().is_some_and(|backup| !self.draft.borrow().is_like(backup))
    }

    /// Puts the panel from before the last save into the draft, as one change that Undo takes back.
    pub fn restore(self: &Rc<Self>) {
        let Some(backup) = &self.backup else { return };
        self.draft.borrow_mut().replace(backup);
        self.selected.set(None);
        self.moving.set(None);
        self.bad_label.set(None);
        self.tell(Some("This is the slate from before the last save. Save slate keeps it, and Undo brings back the other one.".to_owned()));
        self.remember_label();
        self.refresh();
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
        let preset = (self.preset.selected() as usize).checked_sub(1).and_then(|place| PRESETS.get(place));
        if let Some(preset) = preset {
            draft.apply(button, preset);
            // The label field gets the preset's name.
            self.bad_label.set(None);
            self.label_before.replace(preset.name.to_owned());
        } else if draft.buttons().get(button).is_some_and(|button| !matches!(button.action, Action::Chord(_))) {
            // "Custom shortcut" keeps a shortcut as it is, and gives another button the one in the controls.
            draft.set_action(button, self.chord());
        }
    }

    fn read_chord(&self, button: usize) {
        self.draft.borrow_mut().set_action(button, self.chord());
    }

    fn read_color(&self, button: usize) {
        let chosen = self.colors.iter().zip(COLORS).find(|(choice, _)| choice.is_active()).map(|(_, (color, _))| color);
        if let Some(color) = chosen {
            self.draft.borrow_mut().set_color(button, color);
        }
    }

    /// The color of the selected button, if it is one that the user made.
    fn own_color(&self) -> Option<Rgb> {
        let button = self.selected.get()?;
        match self.draft.borrow().buttons().get(button)?.color {
            Paint::Own(color) => Some(color),
            Paint::Named(_) => None,
        }
    }

    /// Gives the selected button a color that the user made.
    fn choose_own(self: &Rc<Self>, color: Rgb) {
        let Some(button) = self.selected.get() else { return };
        self.note.take();
        self.moving.set(None);
        self.stop_recording();
        self.draft.borrow_mut().set_color(button, Paint::Own(color));
        self.refresh();
    }

    /// Lets the user make a color, starting from the one that the button has.
    fn ask_color(self: &Rc<Self>) {
        let Some(button) = self.selected.get() else { return };
        self.stop_recording();
        let now = match self.draft.borrow().buttons().get(button).map(|button| button.color) {
            Some(Paint::Own(color)) => color.to_string(),
            Some(Paint::Named(color)) => paint::code(color).to_owned(),
            None => return,
        };
        let window = self.root.root().and_downcast::<gtk::Window>();
        let dialog = gtk::ColorDialog::builder().title("Color of the button").modal(true).with_alpha(false).build();
        let editor = Rc::downgrade(self);
        dialog.choose_rgba(window.as_ref(), gdk::RGBA::parse(now).ok().as_ref(), gtk::gio::Cancellable::NONE, move |answer| {
            // An error is how it says that the user closed it.
            if let (Some(editor), Ok(color)) = (editor.upgrade(), answer) {
                let part = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
                editor.choose_own(Rgb([part(color.red()), part(color.green()), part(color.blue())]));
            }
        });
    }

    /// Saves the button's own color for other buttons, or forgets it. Buttons that have it keep it.
    fn keep_color(self: &Rc<Self>) {
        let Some(color) = self.own_color() else { return };
        let mut palette = self.palette.borrow().clone();
        let forget = palette.colors().contains(&color);
        if forget {
            palette.forget(color);
        } else if !palette.save(color) {
            self.tell(Some(format!(
                "{MOST} colors are saved, which is the most there can be. Choose one of them and press Forget color first."
            )));
            return;
        }
        if let Err(error) = paint::save(&Folder::of_the_app(), &palette) {
            self.tell(Some(format!("The colors couldn't be saved: {error}")));
            return;
        }
        println!("colors: {} saved", palette.colors().len());
        self.palette.replace(palette);
        aloud::say(&self.picture, if forget { "The color isn't saved any more." } else { "The color was saved." });
        self.fill_saved();
    }

    /// Makes the swatches of the saved colors.
    fn fill_saved(self: &Rc<Self>) {
        while let Some(child) = self.saved_rows.first_child() {
            self.saved_rows.remove(&child);
        }
        let swatch = |(place, &color): (usize, &Rgb)| {
            let button = gtk::ToggleButton::builder().css_classes(["swatch"]).tooltip_text(color.to_string()).build();
            button.add_css_class(&paint::class(Paint::Own(color)));
            button.update_property(&[gtk::accessible::Property::Label(&format!("Saved color {}, {color}", place + 1))]);
            button.set_group(Some(&self.colors[0]));
            let editor = Rc::downgrade(self);
            button.connect_toggled(move |button| {
                if let Some(editor) = editor.upgrade().filter(|editor| button.is_active() && !editor.showing.get()) {
                    editor.choose_own(color);
                }
            });
            self.saved_rows.attach(&button, (place % SWATCHES) as i32, (place / SWATCHES) as i32, 1, 1);
            (color, button)
        };
        let saved: Vec<_> = self.palette.borrow().colors().iter().enumerate().map(swatch).collect();
        self.none_saved.set_visible(saved.is_empty());
        self.saved_rows.set_visible(!saved.is_empty());
        self.saved.replace(saved);
    }

    /// Shows which color the button has. Every swatch is one of a group, so choosing one lets go of the others.
    fn show_color(&self, paint: Option<Paint>) {
        let own = match paint {
            Some(Paint::Own(color)) => Some(color),
            _ => None,
        };
        let saved = own.is_some_and(|own| self.palette.borrow().colors().contains(&own));
        for (color, choice) in &*self.saved.borrow() {
            choice.set_sensitive(paint.is_some());
            choice.set_active(own == Some(*color));
        }
        let unsaved = own.filter(|_| !saved);
        self.own.set_visible(unsaved.is_some());
        self.own.set_active(unsaved.is_some());
        if let Some(color) = unsaved {
            let class = paint::class(Paint::Own(color));
            let before = self.own_class.replace(class.clone());
            if !before.is_empty() {
                self.own.remove_css_class(&before);
            }
            self.own.add_css_class(&class);
            self.own.set_tooltip_text(Some(&color.to_string()));
            self.own.update_property(&[gtk::accessible::Property::Label(&format!("This button's own color, {color}"))]);
        }
        self.custom.set_sensitive(paint.is_some());
        self.keep.set_sensitive(own.is_some());
        self.keep.set_label(if saved { "Forget color" } else { "Sa_ve color" });
        self.keep.set_tooltip_text(Some(if saved {
            "Takes this color out of the saved ones. Buttons that have it keep it"
        } else {
            "Keeps this button's custom color here, to use it again"
        }));
    }

    /// The next key that is pressed becomes the button's shortcut, with the modifiers that are held then. Until it comes
    /// up, the desktop leaves its own shortcuts alone, so that those can be recorded too.
    fn start_recording(self: &Rc<Self>) {
        if self.selected.get().is_none() {
            self.show();
            return;
        }
        self.moving.set(None);
        self.note.take();
        self.recording.set(Recording::On);
        #[cfg(target_os = "linux")]
        if let Some(top) = self.toplevel() {
            top.inhibit_system_shortcuts(None::<&gdk::Event>);
        }
        #[cfg(windows)]
        {
            let editor = Rc::downgrade(self);
            let caught = move |key: Code, held: Held| {
                if let Some(editor) = editor.upgrade().filter(|editor| editor.recording.get() == Recording::On) {
                    editor.record(chord::recorded(key.number()), (held.win, held.ctrl, held.alt, held.shift));
                    // The window isn't told when these keys come up.
                    editor.stop_recording();
                }
            };
            self.catch.replace(Catch::new(caught));
        }
        self.record.grab_focus();
        self.refresh();
        aloud::say(&self.does, HOW_TO_RECORD);
    }

    /// Ends recording, if it goes on, and changes nothing.
    pub fn stop_recording(&self) {
        if self.recording.replace(Recording::Off) == Recording::Off {
            return;
        }
        #[cfg(target_os = "linux")]
        if let Some(top) = self.toplevel() {
            top.restore_system_shortcuts();
        }
        #[cfg(windows)]
        self.catch.take();
        self.show();
    }

    /// The window doesn't have the keyboard any more, so it isn't told when keys come up.
    pub fn lost_keyboard(&self) {
        self.stop_recording();
        self.down.borrow_mut().clear();
    }

    #[cfg(target_os = "linux")]
    fn toplevel(&self) -> Option<gdk::Toplevel> {
        self.root.root()?.surface()?.downcast().ok()
    }

    /// Takes in a key that was pressed in the window, if a shortcut is being recorded. Returns whether it was meant for
    /// that, and so for nothing else.
    pub fn record_key(self: &Rc<Self>, keys: &gtk::EventControllerKey) -> bool {
        let Some(event) = keys.current_event().and_then(|event| event.downcast::<gdk::KeyEvent>().ok()) else { return false };
        let code = event.keycode();
        // A key that is held is pressed again and again, also the one that began this.
        let again = self.down.borrow_mut().insert(code, event.keyval()).is_some();
        match self.recording.get() {
            Recording::Off => return false,
            Recording::Ending => return true,
            Recording::On if again || event.is_modifier() => return true,
            Recording::On => {}
        }
        let on = event.modifier_state();
        let held = |modifier| on.contains(modifier);
        let (meta, ctrl) =
            (held(gdk::ModifierType::SUPER_MASK) || held(gdk::ModifierType::META_MASK), held(gdk::ModifierType::CONTROL_MASK));
        let (alt, shift) = (held(gdk::ModifierType::ALT_MASK), held(gdk::ModifierType::SHIFT_MASK));
        if event.keyval() == gdk::Key::Escape && !(meta || ctrl || alt || shift) {
            // While it is down it closes nothing either.
            self.recording.set(Recording::Ending);
            self.show();
            return true;
        }
        if self.down.borrow().values().any(|&key| key == gdk::Key::ISO_Level3_Shift) {
            self.say("A shortcut can't have AltGr. Press another one.");
            return true;
        }
        self.record(plain(&event).and_then(chord::recorded), (meta, ctrl, alt, shift));
        true
    }

    /// Gives the button this shortcut, if it is one.
    fn record(self: &Rc<Self>, key: Option<Key>, (meta, ctrl, alt, shift): (bool, bool, bool, bool)) {
        let Some(key) = key else {
            self.say("A shortcut can't have that key. Press another one.");
            return;
        };
        let Some(button) = self.selected.get() else { return };
        self.recording.set(Recording::Ending);
        self.note.take();
        let chord = Chord { meta, ctrl, alt, shift, key };
        self.draft.borrow_mut().set_action(button, Action::Chord(chord));
        aloud::say(&self.picture, &format!("Recorded {chord}."));
        self.refresh();
    }

    /// Once every key is up after a shortcut was recorded, the desktop has its own shortcuts again.
    pub fn key_released(&self, keys: &gtk::EventControllerKey) {
        let Some(event) = keys.current_event().and_then(|event| event.downcast::<gdk::KeyEvent>().ok()) else { return };
        self.down.borrow_mut().remove(&event.keycode());
        if self.recording.get() == Recording::Ending && self.down.borrow().is_empty() {
            self.stop_recording();
        }
    }

    fn read_icon(&self, button: usize) {
        let chosen = self.icons.iter().find(|(_, choice, _)| choice.is_active()).map(|&(icon, _, _)| icon);
        if let Some(icon) = chosen {
            // It is in sight already.
            self.icon_seen.set(Some(icon));
            self.draft.borrow_mut().set_icon(button, icon);
        }
    }

    /// Another number of columns. The selected button stays selected, wherever it is now.
    fn read_columns(self: &Rc<Self>) {
        self.moving.set(None);
        self.note.take();
        let columns = self.columns.value_as_int().try_into().unwrap_or(1);
        if self.draft.borrow_mut().set_columns(columns) {
            let draft = self.draft.borrow();
            aloud::say(&self.picture, &format!("The buttons are in {} rows now.", draft.rows()));
        } else {
            self.tell(Some(format!("A slate has at most {MAX_ROWS} rows. This one has too many buttons for so few columns.")));
        }
        self.refresh_soon();
    }

    /// Move was switched on or off. On, the next place that is pressed is where the button goes.
    fn read_mover(&self, button: usize) {
        let from = self.draft.borrow().buttons().get(button).map(|button| button.slot);
        let moving = from.filter(|_| self.mover.is_active());
        self.moving.set(moving);
    }

    /// Puts the icons into the list that have all the words of the search in their names.
    fn fill_icons(&self) {
        while let Some(child) = self.icon_rows.first_child() {
            self.icon_rows.remove(&child);
        }
        let text = self.search.text().to_lowercase();
        let found = self.icons.iter().filter(|(_, _, names)| text.split_whitespace().all(|word| names.contains(word)));
        let (across, mut count) = (self.across.get(), 0);
        for (place, (_, button, _)) in found.enumerate() {
            self.icon_rows.attach(button, (place % across) as i32, (place / across) as i32, 1, 1);
            count += 1;
        }
        self.no_icons.set_visible(count == 0);
        self.icon_view.vadjustment().set_value(0.0);
        self.set_icon_stop();
    }

    /// The icons that are in the list now, in its order.
    fn shown_icons(&self) -> Vec<&gtk::ToggleButton> {
        self.icons.iter().map(|(_, button, _)| button).filter(|button| button.parent().is_some()).collect()
    }

    /// The list of icons is one stop for Tab, not one for each: the icon that has the keyboard, or else the chosen one,
    /// or else the first. From there the arrow keys go to the others.
    fn set_icon_stop(&self) {
        let shown = self.shown_icons();
        let stop = shown.iter().find(|button| button.is_focus()).or_else(|| shown.iter().find(|button| button.is_active()));
        if let Some(stop) = stop.or(shown.first()) {
            // This one first, so that there is always one.
            stop.set_focusable(true);
            for button in shown.iter().filter(|button| *button != stop) {
                button.set_focusable(false);
            }
        }
    }

    /// Puts the keyboard on an icon, which also scrolls to it.
    fn go_to_icon(&self, button: &gtk::ToggleButton) {
        button.set_focusable(true);
        button.grab_focus();
        self.set_icon_stop();
    }

    /// The arrow keys, Home and End in the list of icons. Says whether it was one of them. They only go to an icon:
    /// Space chooses it.
    fn icon_key(&self, key: gdk::Key, held: gdk::ModifierType) -> bool {
        let others =
            gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK | gdk::ModifierType::SHIFT_MASK;
        if held.intersects(others) {
            return false;
        }
        let shown = self.shown_icons();
        let Some(at) = shown.iter().position(|button| button.is_focus()) else { return false };
        let (across, last) = (self.across.get(), shown.len() - 1);
        let to = match key {
            gdk::Key::Left | gdk::Key::KP_Left => at.saturating_sub(1),
            gdk::Key::Right | gdk::Key::KP_Right => (at + 1).min(last),
            gdk::Key::Up | gdk::Key::KP_Up => at.checked_sub(across).unwrap_or(at),
            gdk::Key::Down | gdk::Key::KP_Down if at + across <= last => at + across,
            // The last row can be shorter than the one above it.
            gdk::Key::Down | gdk::Key::KP_Down if at / across < last / across => last,
            gdk::Key::Down | gdk::Key::KP_Down => at,
            gdk::Key::Home | gdk::Key::KP_Home => 0,
            gdk::Key::End | gdk::Key::KP_End => last,
            _ => return false,
        };
        self.go_to_icon(shown[to]);
        true
    }

    /// Puts as many icons next to each other as there is room for.
    fn fit_icons(&self) {
        // The last one needs no gap after it.
        let across = (self.icon_view.hadjustment().page_size() as i32 + ICON_GAP) / ICON_PLACE;
        let across = usize::try_from(across).unwrap_or(0).max(ICONS_ACROSS);
        if self.across.replace(across) != across {
            self.fill_icons();
            if let Some(icon) = self.icon_seen.take() {
                self.find_icon(icon);
            }
        }
    }

    /// Scrolls to the icon of a button that was just selected.
    fn find_icon(&self, icon: Icon) {
        if self.icon_seen.replace(Some(icon)) == Some(icon) || !self.search.text().is_empty() {
            return;
        }
        let place = self.icons.iter().position(|&(other, _, _)| other == icon).unwrap_or(0);
        let (row, view) = ((place / self.across.get()) as i32, self.icon_view.clone());
        // Once it has its size, for the first one.
        glib::idle_add_local_once(move || {
            let list = view.vadjustment();
            let top = f64::from(row * ICON_PLACE);
            if top < list.value() || top + f64::from(ICON_PLACE) > list.value() + list.page_size() {
                list.set_value(top);
            }
        });
    }

    /// Puts an image behind what it was asked for, if that is still there.
    pub fn set_image(self: &Rc<Self>, behind: &Behind, image: Option<Image>) {
        let part = match behind {
            Behind::Slate => Some(Part::Panel),
            Behind::Button(id) => self.draft.borrow().buttons().iter().position(|button| button.id == *id).map(Part::Button),
        };
        let Some(part) = part else { return };
        self.note.take();
        self.draft.borrow_mut().set_image(part, image);
        aloud::say(&self.picture, "The image is in the draft now.");
        self.refresh();
    }

    /// The selected button, by what it is called in every draft of this slate.
    pub fn selected_id(&self) -> Option<String> {
        let button = self.selected.get()?;
        Some(self.draft.borrow().buttons().get(button)?.id.as_str().to_owned())
    }

    fn read_width(&self, button: usize) {
        let span = u8::try_from(self.width.value_as_int()).ok().and_then(Span::new).unwrap_or(Span::ONE);
        let result = self.draft.borrow_mut().set_span(button, span);
        if let (Ok(()), Some(place)) = (&result, self.draft.borrow().buttons().get(button).map(|button| button.slot)) {
            aloud::say(&self.picture, &format!("It is in {} now.", place_words(place, span.cells()).to_lowercase()));
        }
        self.tell(result.err().map(|conflict| wide_problem(&conflict)));
    }

    fn read_remove(&self, button: usize) {
        let mut draft = self.draft.borrow_mut();
        let gone = draft.buttons().get(button).map(|button| (button.slot, button.label.as_str().to_owned()));
        draft.remove(button);
        self.selected.set(None);
        // What its label field had doesn't matter any more.
        self.bad_label.set(None);
        if let Some((slot, label)) = gone {
            // The keyboard goes to the place that is empty now, if the control that had it is switched off.
            self.focus_if_lost.set(Some(slot));
            aloud::say(&self.picture, &format!("\u{201c}{label}\u{201d} was removed. Its place is empty now."));
        }
    }

    /// Puts a new button into an empty place, for the user to say what it does.
    fn add(self: &Rc<Self>, place: Slot) {
        self.stop_recording();
        self.bad_label.set(None);
        self.note.take();
        let added = self.draft.borrow_mut().add(place, &BLANK);
        match added {
            Ok(button) => {
                self.selected.set(Some(button));
                self.say_added(&self.draft.borrow(), button);
            }
            Err(conflict) => self.tell(Some(move_problem(&conflict))),
        }
        self.remember_label();
        self.refresh_soon();
    }

    /// Tells a screen reader about a button that was just put into an empty place.
    fn say_added(&self, draft: &Draft, button: usize) {
        if let Some(button) = draft.buttons().get(button) {
            aloud::say(
                &self.picture,
                &format!("Button {} was added: {}.", button.slot.number(draft.columns()) + 1, tile::spoken(button, None, None)),
            );
        }
    }

    fn take_back(self: &Rc<Self>) {
        // The selected button may be gone afterwards, or at another place in the list: its id says which one it is.
        let selected = {
            let mut draft = self.draft.borrow_mut();
            let id = match self.selected.get() {
                Some(button) => draft.buttons().get(button).map(|button| button.id.clone()),
                _ => None,
            };
            draft.undo();
            id.and_then(|id| draft.buttons().iter().position(|button| button.id == id))
        };
        self.selected.set(selected);
        self.moving.set(None);
        self.bad_label.set(None);
        self.note.take();
        self.remember_label();
        aloud::say(&self.picture, "The last change was taken back.");
        self.refresh();
    }

    /// The shortcut that the controls show.
    fn chord(&self) -> Action {
        let [meta, ctrl, alt, shift] = self.held.each_ref().map(gtk::CheckButton::is_active);
        let keys = self.keys.borrow();
        let key = keys.get(self.key.selected() as usize).copied().unwrap_or(keys[BLANK_KEY as usize]);
        Action::Chord(Chord { meta, ctrl, alt, shift, key })
    }

    /// Puts a shortcut into the controls.
    fn show_chord(&self, chord: Chord) {
        for (held, on) in self.held.iter().zip([chord.meta, chord.ctrl, chord.alt, chord.shift]) {
            held.set_active(on);
        }
        let mut keys = self.keys.borrow_mut();
        let place = keys.iter().position(|&key| key == chord.key).unwrap_or_else(|| {
            keys.push(chord.key);
            if let Some(list) = self.key.model().and_downcast::<gtk::StringList>() {
                list.append(&chord.key.to_string());
            }
            keys.len() - 1
        });
        // It may ask for the keys again when it changes.
        drop(keys);
        self.key.set_selected(place as u32);
    }

    /// A place in the picture was pressed.
    fn pressed(self: &Rc<Self>, place: Slot) {
        if self.moving.get().is_some() {
            self.finish_move(Some(place));
            return;
        }
        let there = self.draft.borrow().at(place);
        let Some(selected) = there else {
            self.add(place);
            return;
        };
        if self.selected.replace(Some(selected)) != Some(selected) {
            self.stop_recording();
            self.bad_label.set(None);
            self.note.take();
            self.remember_label();
            self.show();
            (self.changed)(self);
        }
    }

    /// Selects the button with this id, if the draft still has it and isn't waiting for a place to move one to.
    pub fn select(self: &Rc<Self>, id: &str) {
        let button = self.draft.borrow().buttons().iter().position(|button| button.id.as_str() == id);
        if button.is_none() || self.moving.get().is_some() || self.selected.get() == button {
            return;
        }
        self.stop_recording();
        self.selected.set(button);
        self.bad_label.set(None);
        self.note.take();
        self.remember_label();
        self.refresh();
    }

    fn remember_label(&self) {
        let draft = self.draft.borrow();
        let label = match self.selected.get() {
            Some(button) => draft.buttons().get(button).map(|button| button.label.as_str().to_owned()),
            _ => None,
        };
        self.label_before.replace(label.unwrap_or_default());
    }

    /// Ends a move without moving, if one is under way, and returns whether one was. Escape does this wherever the
    /// keyboard is in the window, as the line about moving says. Except in a list that is open: that closes first.
    pub fn give_up_move(self: &Rc<Self>) -> bool {
        if self.moving.get().is_none() {
            return false;
        }
        let window = self.root.root().and_downcast::<gtk::Window>();
        let focus = window.and_then(|window| gtk::prelude::GtkWindowExt::focus(&window));
        if focus.is_some_and(|focus| focus.ancestor(gtk::Popover::static_type()).is_some()) {
            return false;
        }
        self.finish_move(None);
        true
    }

    /// While a button is being moved, the arrow keys choose its place, Enter confirms, and Escape gives up. Returns
    /// whether the key was one of these.
    fn move_key(self: &Rc<Self>, key: gdk::Key) -> bool {
        let Some(target) = self.moving.get() else { return false };
        if key == gdk::Key::Escape {
            return self.give_up_move();
        }
        // The other keys only while the keyboard is on the picture. Elsewhere they belong to the control that has it.
        if !self.picks.borrow().iter().any(|pick| pick.button.has_focus()) {
            return false;
        }
        let (column, row) = (target.column(), target.row());
        let (columns, rows) = (self.draft.borrow().columns(), self.shown_rows());
        let next = match key {
            gdk::Key::Left | gdk::Key::KP_Left => slot(column.saturating_sub(1), row),
            gdk::Key::Right | gdk::Key::KP_Right => slot((column + 1).min(columns - 1), row),
            gdk::Key::Up | gdk::Key::KP_Up => slot(column, row.saturating_sub(1)),
            gdk::Key::Down | gdk::Key::KP_Down => slot(column, (row + 1).min(rows - 1)),
            gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter => {
                self.finish_move(Some(target));
                return true;
            }
            _ => return false,
        };
        // Where the button would begin: a wide one stops a column before the last. So the next key the other way
        // moves it at once.
        let next = match self.selected.get() {
            Some(button) => self.landing(button, next),
            _ => next,
        };
        self.moving.set(Some(next));
        self.mark_target();
        if let Some(button) = self.selected.get() {
            aloud::say(&self.picture, &target_words(&self.draft.borrow(), button, next));
        }
        true
    }

    /// Ends moving: at `to`, or where the button was.
    fn finish_move(self: &Rc<Self>, to: Option<Slot>) {
        self.moving.set(None);
        self.note.take();
        if let (Some(button), Some(to)) = (self.selected.get(), to) {
            self.move_to(button, to);
            // The keyboard goes with the button, or stays with it.
            let now = self.draft.borrow().buttons().get(button).map(|button| button.slot);
            self.focus_next.set(now);
        } else {
            aloud::say(&self.picture, "Not moved.");
            self.refresh_soon();
        }
    }

    /// Moves a button, by any of the ways there are, and says why if it can't go there.
    fn move_to(self: &Rc<Self>, button: usize, to: Slot) {
        let to = self.landing(button, to);
        // Where it is, how wide it is, and who is where it goes: that one takes its place, if they swap.
        let (from, cells, other) = {
            let draft = self.draft.borrow();
            let moving = draft.buttons().get(button);
            let other = draft.at(to).filter(|&other| other != button).and_then(|other| draft.buttons().get(other));
            (
                moving.map(|moving| moving.slot),
                moving.map_or(1, |moving| moving.span.cells()),
                other.map(|other| other.label.as_str().to_owned()),
            )
        };
        let result = self.draft.borrow_mut().move_to(button, to);
        match (&result, from) {
            (Ok(()), Some(from)) if from != to => {
                let swapped = other.map(|label| format!(" \u{201c}{label}\u{201d} is in {} now.", place_words(from, cells).to_lowercase()));
                aloud::say(&self.picture, &format!("Moved to {}.{}", place_words(to, cells).to_lowercase(), swapped.unwrap_or_default()));
            }
            // Put down where it was.
            (Ok(()), _) => aloud::say(&self.picture, "Not moved."),
            (Err(_), _) => {}
        }
        self.tell(result.err().map(|conflict| move_problem(&conflict)));
        self.refresh_soon();
    }

    /// Where a button starts when the user points at a place. A wide one can't start in the last columns, so there it
    /// ends at the edge.
    fn landing(&self, button: usize, to: Slot) -> Slot {
        let draft = self.draft.borrow();
        let cells = draft.buttons().get(button).map_or(1, |button| button.span.cells());
        slot(to.column().min(draft.columns().saturating_sub(cells)), to.row())
    }

    /// The rows of the picture: those with buttons, and an empty one below them for more. The panel itself only has those
    /// with buttons.
    fn shown_rows(&self) -> u8 {
        (self.draft.borrow().rows() + 1).min(MAX_ROWS)
    }

    /// A button of the picture was dropped on a place. It is known by its id: the picture may have changed since the
    /// drag began.
    fn dropped(self: &Rc<Self>, id: &str, to: Slot) {
        let Some(button) = self.draft.borrow().buttons().iter().position(|button| button.id.as_str() == id) else { return };
        self.moving.set(None);
        self.bad_label.set(None);
        self.selected.set(Some(button));
        self.remember_label();
        self.move_to(button, to);
    }

    /// Shows the draft as it is now, once whatever caused the change is over: the picture's own buttons can't be
    /// replaced while one of them is still being pressed or dropped on.
    fn refresh_soon(self: &Rc<Self>) {
        let editor = self.clone();
        glib::idle_add_local_once(move || editor.refresh());
    }

    fn refresh(self: &Rc<Self>) {
        self.show();
        self.draw_picture();
        (self.changed)(self);
        self.settle_focus();
    }

    /// Sees to it that the keyboard is somewhere, once the change is over: a control that had it may be switched off
    /// now, by what it did. Then it goes to the place that the change was about, or to the selected one, or to the
    /// first. After a move it goes with the button, if it was on the picture.
    fn settle_focus(self: &Rc<Self>) {
        let editor = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            let Some(editor) = editor.upgrade() else { return };
            let (with_button, if_lost) = (editor.focus_next.take(), editor.focus_if_lost.take());
            let Some(window) = editor.root.root().and_downcast::<gtk::Window>() else { return };
            let focus = gtk::prelude::GtkWindowExt::focus(&window);
            let picks = editor.picks.borrow();
            let in_picture = focus.as_ref().is_some_and(|focus| picks.iter().any(|pick| pick.button.upcast_ref::<gtk::Widget>() == focus));
            // Not what is only out of sight for a moment, like a field whose menu has just closed: GTK puts the
            // keyboard back there by itself.
            let lost = focus.is_none_or(|focus| !focus.is_sensitive() || focus.root().is_none());
            let to = if lost { if_lost.or(with_button) } else { with_button.filter(|_| in_picture) };
            if !lost && to.is_none() {
                return;
            }
            let selected = picks.iter().find(|pick| pick.button.is_active()).map(|pick| pick.slot);
            let at = |slot: Slot| {
                let covers = |pick: &&Pick| {
                    pick.slot.row() == slot.row() && (pick.slot.column()..pick.slot.column() + pick.cells).contains(&slot.column())
                };
                picks.iter().find(covers)
            };
            if let Some(pick) = to.and_then(at).or_else(|| selected.and_then(at)).or(picks.first()) {
                pick.button.grab_focus();
            }
        });
    }

    /// Fills in the controls from the draft.
    fn show(&self) {
        self.showing.set(true);
        let draft = self.draft.borrow();
        let button = match self.selected.get() {
            Some(place) => draft.buttons().get(place).map(|button| (place, button)),
            _ => None,
        };
        self.inspector.set_sensitive(button.is_some());
        self.undo.set_sensitive(draft.can_undo());
        self.columns.set_value(draft.columns().into());
        for control in [
            self.label.upcast_ref::<gtk::Widget>(),
            self.mover.upcast_ref(),
            self.width.upcast_ref(),
            self.hint.upcast_ref(),
            self.ink.upcast_ref(),
            self.remove.upcast_ref(),
        ] {
            control.set_sensitive(button.is_some());
        }
        for choice in self.colors.iter().chain(self.icons.iter().map(|(_, choice, _)| choice)) {
            choice.set_sensitive(button.is_some());
        }
        self.fill.show(button.map(|(_, button)| &button.fill));
        self.background.show(Some(draft.background()));
        let is_chord = button.is_some_and(|(_, button)| matches!(button.action, Action::Chord(_)));
        for held in &self.held {
            held.set_sensitive(is_chord);
        }
        let recording = self.recording.get() == Recording::On;
        self.record.set_sensitive(button.is_some());
        self.record.set_active(recording);
        self.record.set_label(if recording { "Press the shortcut now…" } else { RECORD });
        self.show_color(button.map(|(_, button)| button.color));
        self.key.set_sensitive(is_chord);
        self.mover.set_active(self.moving.get().is_some());
        match button {
            None => {
                // Nothing of the button that was looked at before.
                self.label.set_text("");
                self.show_chord(BLANK_CHORD);
                for choice in self.colors.iter().chain(self.icons.iter().map(|(_, choice, _)| choice)) {
                    choice.set_active(false);
                }
                self.preset.set_selected(0);
                self.width.set_value(1.0);
                self.hint.set_active(true);
                self.ink.set_selected(0);
                self.heading.set_label("No button");
                self.does.set_label(if draft.buttons().is_empty() {
                    "This slate is blank. Click an empty place in the draft to add a button."
                } else {
                    "Click a button in the draft to change it, or an empty place to add one."
                });
            }
            Some((place, button)) => {
                // Numbered by where it is, like the picture's buttons.
                self.heading.set_label(&format!("Button {}", button.slot.number(draft.columns()) + 1));
                // Not while the field has something that isn't a label: the user is still typing.
                if self.bad_label.get().is_none() && self.label.text() != button.label.as_str() {
                    self.label.set_text(button.label.as_str());
                }
                self.preset.set_selected(draft.preset(place).map_or(0, |preset| preset as u32 + 1));
                self.width.set_value(button.span.cells().into());
                self.hint.set_active(button.hint);
                let ink = button.ink.and_then(|ink| Ink::ALL.iter().position(|&other| other == ink));
                self.ink.set_selected(ink.map_or(0, |place| place as u32 + 1));
                match button.action {
                    Action::Chord(chord) => {
                        self.show_chord(chord);
                        self.does.set_label(&format!("Sends {chord} to the window with the keyboard."));
                    }
                    Action::Media(_) => {
                        // Not what another button had: "Custom shortcut" starts from here.
                        self.show_chord(BLANK_CHORD);
                        self.does.set_label("Asks a media player. On the slate, the button names the player that it is for.");
                    }
                    Action::Move => {
                        self.show_chord(BLANK_CHORD);
                        self.does.set_label("Drag the slate by this button. A click on it does nothing.");
                    }
                }
                for (choice, (color, _)) in self.colors.iter().zip(COLORS) {
                    choice.set_active(button.color == color.into());
                }
                for (icon, choice, _) in &self.icons {
                    choice.set_active(*icon == button.icon);
                }
                self.find_icon(button.icon);
            }
        }
        self.set_icon_stop();
        if recording {
            self.does.set_label(HOW_TO_RECORD);
        }
        let how = self.moving.get().map(|_| HOW_TO_MOVE);
        let note = self.note.borrow();
        // What the last action led to comes first.
        let text = note.as_deref().or(self.bad_label.get()).or(how).unwrap_or_default();
        // A screen reader says it when it is new, or when the last action led to it again.
        let fresh = self.fresh.take();
        if fresh || self.problem.text() != text {
            aloud::say(&self.problem, text);
        }
        self.problem.set_label(text);
        self.showing.set(false);
    }

    /// Marks the place that a button being moved would go to.
    fn mark_target(&self) {
        // Every place that the button would take.
        let target = match (self.moving.get(), self.selected.get()) {
            (Some(to), Some(button)) => {
                let cells = self.draft.borrow().buttons().get(button).map_or(1, |button| button.span.cells());
                Some((self.landing(button, to), cells))
            }
            _ => None,
        };
        for pick in &*self.picks.borrow() {
            let here = target.is_some_and(|(start, cells)| {
                pick.slot.row() == start.row()
                    && (pick.slot.column()..pick.slot.column() + pick.cells)
                        .any(|column| (start.column()..start.column() + cells).contains(&column))
            });
            if here { pick.button.add_css_class("target") } else { pick.button.remove_css_class("target") }
        }
    }

    /// Draws the draft again. Its tiles are made new, because a tile doesn't change once it is made.
    fn draw_picture(self: &Rc<Self>) {
        // The keyboard focus stays on the place that had it.
        let focused = self.picks.borrow().iter().find(|pick| pick.button.has_focus()).map(|pick| pick.slot);
        while let Some(child) = self.picture.first_child() {
            self.picture.remove(&child);
        }
        let draft = self.draft.borrow();
        let mut picks: Vec<Pick> = Vec::new();
        let (columns, rows) = (draft.columns(), self.shown_rows());
        self.scaled.resize(tile::picture_scale((columns, rows)), (columns, rows), PADDING);
        self.scaled.show(draft.background());
        for place in (0..rows).flat_map(|row| (0..columns).filter_map(move |column| Slot::new(column, row))) {
            let button = draft.at(place).map(|index| (index, &draft.buttons()[index]));
            let pick = match button {
                // A wide button's second place.
                Some((_, button)) if button.slot != place => continue,
                Some((index, button)) => {
                    // The button around it speaks for it.
                    let tile = TileView::with_role(button, gtk::AccessibleRole::Presentation);
                    // A draft asks no player, so it names none.
                    tile.draw(button, false, false, None, None);
                    let pick = gtk::ToggleButton::builder().child(&tile.root).css_classes(["pick"]).build();
                    pick.set_active(self.selected.get() == Some(index));
                    let wide = match button.span.cells() {
                        1 => String::new(),
                        cells => format!(", {cells} columns wide"),
                    };
                    let spoken = format!("Button {}, {}{wide}", place.number(columns) + 1, tile::spoken(button, None, None));
                    pick.update_property(&[gtk::accessible::Property::Label(&spoken)]);
                    // It can be dragged to another place.
                    let source = gtk::DragSource::builder().actions(gdk::DragAction::MOVE).build();
                    let id = button.id.as_str().to_owned();
                    source.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&id.to_value())));
                    pick.add_controller(source);
                    Pick { button: pick, slot: place, cells: button.span.cells() }
                }
                None => {
                    let pick = gtk::ToggleButton::builder()
                        .child(&gtk::Box::builder().css_classes(["free"]).build())
                        .css_classes(["pick"])
                        .build();
                    let spoken = format!("Empty place, row {}, column {}", place.row() + 1, place.column() + 1);
                    pick.update_property(&[gtk::accessible::Property::Label(&spoken)]);
                    Pick { button: pick, slot: place, cells: 1 }
                }
            };
            if let Some(first) = picks.first() {
                pick.button.set_group(Some(&first.button));
            }
            let editor = Rc::downgrade(self);
            pick.button.connect_toggled(move |pick| {
                if let Some(editor) = editor.upgrade().filter(|_| pick.is_active()) {
                    editor.pressed(place);
                }
            });
            let target = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
            let editor = Rc::downgrade(self);
            target.connect_drop(move |_, value, _, _| match (editor.upgrade(), value.get::<String>()) {
                (Some(editor), Ok(id)) => {
                    editor.dropped(&id, place);
                    true
                }
                _ => false,
            });
            pick.button.add_controller(target);
            self.picture.attach(&pick.button, place.column().into(), place.row().into(), pick.cells.into(), 1);
            picks.push(pick);
        }
        // Or it goes with a button that was moved with it: at once, so that a screen reader says that button only.
        let stays = if focused.is_some() { self.focus_next.get().or(focused) } else { None };
        if let Some(pick) = stays.and_then(|slot| picks.iter().find(|pick| pick.slot == slot)) {
            pick.button.grab_focus();
        }
        // The arrow keys choose a place while the keyboard is on the picture, so that is where it goes for a move.
        if self.moving.get().is_some()
            && !picks.iter().any(|pick| pick.button.has_focus())
            && let Some(pick) = picks.iter().find(|pick| pick.button.is_active())
        {
            pick.button.grab_focus();
        }
        self.picks.replace(picks);
        self.mark_target();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_in_the_list_once() {
        let keys = listed_keys();
        assert_eq!(keys.len(), 26 + Named::ALL.len() + 21);
        assert!(keys.iter().enumerate().all(|(place, key)| keys.iter().position(|other| other == key) == Some(place)));
    }

    #[test]
    fn the_key_shown_for_a_button_without_a_shortcut_is_that_of_a_new_button() {
        assert_eq!(BLANK.action, Action::Chord(BLANK_CHORD));
        assert_eq!(listed_keys()[BLANK_KEY as usize], BLANK_CHORD.key);
    }

    #[test]
    fn a_screen_reader_hears_where_a_button_would_go_and_what_is_there() {
        // The Browser panel: New tab, Next tab, Reopen tab in the first row, and Find, Address, Play / pause below.
        let mut draft = Draft::new(&Profile::browser());
        let place = |n| Slot::at(n, 3).expect("a place");
        assert_eq!(target_words(&draft, 0, place(0)), "Row 1, column 1. This is where it is.");
        assert_eq!(target_words(&draft, 0, place(4)), "Row 2, column 2. \u{201c}Address\u{201d} is there.");
        draft.remove(1);
        assert_eq!(target_words(&draft, 0, place(1)), "Row 1, column 2. Empty.");
        // A wide button takes two places, and says so. Its own places don't count as taken.
        draft.set_span(0, Span::TWO).expect("the place to the right is empty");
        assert_eq!(target_words(&draft, 0, place(0)), "Row 1, columns 1 and 2. This is where it is.");
        assert_eq!(target_words(&draft, 0, place(1)), "Row 1, columns 2 and 3. \u{201c}Reopen tab\u{201d} is there.");
        assert_eq!(
            target_words(&draft, 0, place(3)),
            "Row 2, columns 1 and 2. \u{201c}Find\u{201d} and \u{201c}Address\u{201d} are there."
        );
        assert_eq!(target_words(&draft, 9, place(0)), "");
        assert_eq!(place_words(place(5), 1), "Row 2, column 3");
    }

    #[test]
    fn every_color_and_icon_can_be_chosen_once() {
        for &color in Color::ALL {
            assert_eq!(COLORS.iter().filter(|(choice, _)| *choice == color).count(), 1);
        }
        for &icon in Icon::ALL {
            assert_eq!(icon::all().filter(|(choice, _, _)| *choice == icon).count(), 1);
        }
    }
}
