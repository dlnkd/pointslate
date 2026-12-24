//! The floating panel, and the setup and editor windows. The rules for what may act are in pointslate_core::panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use ashpd::WindowIdentifier;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use pointslate_core::media::Players;
use pointslate_core::panel::{self, Effect, Event, Job, Mode, Panel, Session};
use pointslate_core::placement::{MARGIN, Placement, Shown, Size, TASKBAR};
use pointslate_core::profile::{Action, Button, COLUMNS, Chord, Profile, ROWS};
use pointslate_core::store::{self as saving, Expected, Loaded, Refused, Saved, Unreadable};
use pointslate_core::tap::{Contact, Tile, Time};

use crate::aloud;
use crate::arrange::{Choice, Controls};
use crate::editor::TileEditor;
use crate::icon::{self, Picture};
use crate::input::{self, Pointer};
use crate::keyboard::{Keyboard, Notice, Outcome, Refusal};
use crate::panels::Folder;
use crate::store;
use crate::tile::{TileView, Trouble};

mod access;
mod edit;
mod export;
mod import;
mod media;
mod place;
mod profiles;

/// How long the desktop may take to confirm a shortcut. It normally takes a few milliseconds.
const ANSWER: Duration = Duration::from_secs(1);

/// The least width of PointSlate's ordinary windows, and the space around what is in them. What is in them asks for
/// more where the desktop's text is larger, and the editor is as wide as what it shows.
const DIALOG: i32 = 440;
const DIALOG_MARGIN: i32 = 24;
/// The most that is left of a panel that isn't shown whole.
const HANDLE: (i32, i32) = (80, 72);
/// About the height of the smaller of these windows, for as long as their real size isn't known.
const EDITOR_HEIGHT: i32 = 380;

/// What the panel says while there is no keyboard access, depending on why.
const NOT_ASKED: &str = "Try the buttons. Nothing is sent to other apps.";
const REFUSED: &str = "Keyboard access is off. Press Enable to ask for it again.";
const ENDED: &str = "Keyboard access has ended. Press Enable to ask for it again.";
/// The same where this desktop can't give it. The setup window has the reason.
const UNSUPPORTED: &str = "Try the buttons. Shortcuts can't be used here: press Preview only to see why.";

/// What the setup window says before the desktop asks.
const RATIONALE: &str = "To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard. Your desktop will ask you next.\n\n\
                         It only asks for the keyboard, even if your desktop's question sounds like more. It doesn't ask to see your screen or what you type. \
                         The permission ends when you quit.\n\n\
                         A shortcut goes to the window that has the keyboard, usually the one you clicked last.";
/// What it says where the panel can't float: there it would take the keyboard from the app that it is meant to control.
const NO_FLOATING: &str = "PointSlate can't float above other windows on this desktop without taking their keyboard focus. So it can show what its \
                           buttons would do, but not do it.\n\nIt needs KDE Plasma 6 in a Wayland session.";
const STILL: &str = "You can still edit and preview this panel.";

pub fn load_style() {
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    let display = gdk::Display::default().expect("GTK has started, so there is a display");
    gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    // The icon of PointSlate's windows, where the desktop doesn't take it from the entry in its menu. It has the name of
    // that entry, and is there once PointSlate is installed.
    gtk::Window::set_default_icon_name(crate::APP_ID);
}

struct Ui {
    app: gtk::Application,
    window: gtk::ApplicationWindow,
    /// Whether the panel is above the other windows and never takes the keyboard. Otherwise it is an ordinary window,
    /// only for preview.
    floating: bool,
    /// Why this desktop can't give keyboard access, if it can't. The panel's rules know whether, and this is the reason.
    unsupported: RefCell<Option<String>>,
    /// Whether the panel has the buttons of the Browser example, unchanged. Preview then says what its shortcuts do in
    /// Firefox.
    example: Cell<bool>,
    header: gtk::Box,
    body: gtk::Box,
    slate: gtk::Box,
    status: gtk::Button,
    status_icon: Picture,
    status_text: gtk::Label,
    edit_text: gtk::Label,
    grid: gtk::Grid,
    grip: gtk::Button,
    /// The panel in use. Saving in the editor replaces it, and so does the list of panels.
    profile: RefCell<Profile>,
    /// Where the panels are kept between starts.
    folder: Folder,
    /// The panels as the app has them: what the next save writes, with the editor's draft in the place of the one in use.
    stored: RefCell<Saved>,
    /// What the file held when it was last read or written. None if there was no file, or none that could be read.
    known: RefCell<Option<Saved>>,
    /// Why the file can't be read, while that is so, and which panel is shown in its place.
    unreadable: Cell<Option<(Unreadable, StandIn)>>,
    /// In the order of the profile's buttons, like the numbers in [`Tile`].
    tiles: RefCell<Vec<TileView>>,
    title: gtk::Label,
    /// The button around the name, which leads to the list of panels.
    choose: gtk::Button,
    note: gtk::Label,
    /// As saved. The panel can be smaller, or on another screen, if this isn't possible now.
    placement: RefCell<Placement>,
    /// What is on the screen now.
    spot: RefCell<Spot>,
    /// Whether [`Ui::place`] is about to run.
    placing: Cell<bool>,
    /// The last change of placement couldn't be saved.
    unsaved: Cell<bool>,
    setup: RefCell<Option<Setup>>,
    /// The window that says where the panel goes.
    editor: RefCell<Option<Editor>>,
    /// The window that changes what is on it.
    tiles_window: RefCell<Option<TilesWindow>>,
    panel: RefCell<Panel>,
    pointer: Cell<Pointer>,
    keyboard: RefCell<Option<(Session, Rc<Keyboard>)>>,
    /// The result of the last tap, shown until the mode changes.
    result: RefCell<Option<String>>,
    /// Why there is no keyboard access, while there is none.
    no_access: Cell<&'static str>,
    /// What pressed on the panel last, and the number of taps, for the log.
    contact: Cell<Contact>,
    taps: Cell<u32>,
    /// The shortcut that the desktop hasn't confirmed yet.
    sending: Cell<Option<(Job, Chord)>>,
    /// Why the panel will be paused after the screen is unlocked.
    why_paused: Cell<Option<&'static str>>,
    /// How long the computer had been asleep when this was last looked at.
    slept: Cell<Duration>,
    /// The session bus, where media players are. None until it is reached, and if it can't be.
    bus: RefCell<Option<ashpd::zbus::Connection>>,
    /// The media players that are running, and the one that the media buttons are for.
    players: RefCell<Players>,
    /// The window that asks which player the media buttons are for.
    chooser: RefCell<Option<media::Chooser>>,
    /// The window that lists the panels.
    profiles: RefCell<Option<profiles::Profiles>>,
    /// The window that shows a panel from a file before it is added.
    review: RefCell<Option<import::Review>>,
    /// Whether the desktop's window for choosing a file is open.
    choosing: Cell<bool>,
    /// How often the panel has stopped being ready. A command that waits for a player's answers isn't sent if this
    /// changed in the meantime.
    left_ready: Cell<u32>,
}

/// The window that explains keyboard access before the desktop asks for it.
struct Setup {
    window: gtk::ApplicationWindow,
    text: gtk::Label,
    later: gtk::Button,
    enable: gtk::Button,
    /// Why the last request failed.
    problem: RefCell<Option<String>>,
    /// Whether the button that asks was pressed. It is switched off while the desktop is asked, and the keyboard,
    /// which was on it, is on nothing then.
    asked: Cell<bool>,
}

/// The panel that is shown while the saved file can't be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StandIn {
    /// The one from before the last save.
    Backup,
    /// The one that everybody starts with: there was no save before.
    Start,
    /// The one that was in use when the file turned out to be unreadable.
    InUse,
}

/// What the user chose when the saved file wasn't what PointSlate expected.
enum Answer {
    /// To replace this other file.
    Replace(Saved),
    /// To replace a file that can't be read.
    OverUnreadable,
}

/// Who asked for a save, and what they want to hear about it.
struct Asker {
    /// The window that questions about the save belong to.
    window: gtk::ApplicationWindow,
    /// The answer that changes nothing, in this window's words.
    keep: &'static str,
    /// Whether the save is still wanted, when a step of it is about to happen.
    still: Box<Still>,
    /// Told how it ended, unless a question was left without an answer that changes something.
    then: Box<Then>,
}

type Still = dyn Fn(&Rc<Ui>) -> bool;
type Then = dyn Fn(&Rc<Ui>, Wrote);

/// How a save ended. What PointSlate has as saved is up to date when this is told.
enum Wrote {
    Saved,
    /// Nothing was written: the user took the other file that was there instead.
    Theirs,
    /// Nothing was written, and this is why.
    Failed(String),
    /// Nothing was written: the user was asked, and chose to leave the file alone.
    Dropped,
}

/// An ordinary window with a draft of the panel.
struct TilesWindow {
    window: gtk::ApplicationWindow,
    editor: Rc<TileEditor>,
    /// Only shown once saving has failed: then the draft can at least be kept as a file.
    export: gtk::Button,
}

/// An ordinary window that has where the panel goes.
struct Editor {
    window: gtk::ApplicationWindow,
    controls: Controls,
    /// Says which player the media buttons are for.
    media: gtk::Label,
}

/// The size of the panel, and the screen it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Spot {
    size: Size,
    /// The connector, width and height. Unknown until the panel is on a screen.
    screen: Option<(String, i32, i32)>,
}

thread_local! {
    static UI: RefCell<Option<Rc<Ui>>> = const { RefCell::new(None) };
}

/// Shows the panel, and brings it back if it was collapsed. If it is there already, something may be covering it, so this
/// opens the window that can move it.
pub fn show(app: &gtk::Application) {
    if let Some(ui) = UI.with_borrow(Clone::clone) {
        let collapsed = ui.panel.borrow().collapsed();
        let setup = ui.setup.borrow().as_ref().map(|setup| setup.window.clone());
        let editing = ui.tiles_window.borrow().as_ref().map(|open| open.window.clone());
        match setup {
            // While the editor is open, the panel is out of the way whatever else is true of it.
            _ if editing.is_some() => editing.iter().for_each(gtk::prelude::GtkWindowExt::present),
            _ if collapsed => ui.send(Event::Expand),
            Some(setup) => setup.present(),
            None if ui.floating => ui.open_placement(),
            None => ui.window.present(),
        }
        return;
    }
    // After an update the copy that is running is still the build from before, until it is ended and started again.
    println!("build: {}", crate::version());
    // Without layer shell the panel would take the focus from the app it is meant to control. Only Wayland can have it.
    let wayland = gdk::Display::default().is_some_and(|display| display.backend().is_wayland());
    // Whether the desktop's choices for text size and motion arrive here: the windows follow them, and the panel has
    // sizes of its own.
    if let Some(settings) = gtk::Settings::default() {
        let dpi = settings.gtk_xft_dpi();
        let text = if dpi > 0 { (f64::from(dpi) / 1024.0 / 96.0 * 100.0).round() } else { 100.0 };
        println!("settings: text at {text}%, animations {}", if settings.is_gtk_enable_animations() { "on" } else { "off" });
    }
    let ui = Ui::new(app, wayland && gtk4_layer_shell::is_supported());
    UI.set(Some(ui.clone()));
    ui.window.present();
    glib::spawn_future_local(ui.clone().watch_players());
    glib::spawn_future_local(async move {
        ui.check_support().await;
    });
}

/// What the Browser example's shortcuts do in Firefox.
fn in_firefox(chord: Chord) -> Option<&'static str> {
    Some(match chord.to_string().as_str() {
        "Ctrl+T" => "opens a new tab",
        // Which one depends on a setting of Firefox: the next one, or the one used before.
        "Ctrl+Tab" => "switches to another tab",
        "Ctrl+Shift+T" => "reopens the last closed tab",
        "Ctrl+F" => "finds text on the page",
        "Ctrl+L" => "goes to the address bar",
        _ => return None,
    })
}

/// A button for the panel. A floating panel never has the keyboard focus, so nothing on it can be focused either. Where
/// the panel is an ordinary window, for preview only, that window has the keyboard like any other, and these buttons
/// are the way to PointSlate's other windows with it.
fn panel_button(content: &impl IsA<gtk::Widget>, name: &str, floating: bool) -> gtk::Button {
    let button = gtk::Button::builder().child(content).focusable(!floating).build();
    button.update_property(&[gtk::accessible::Property::Label(name)]);
    button
}

/// What is on a button: an icon and a word.
fn icon_and_text(icon: &Picture, text: &gtk::Label) -> gtk::Box {
    let content = gtk::Box::builder().spacing(6).halign(gtk::Align::Center).build();
    content.append(&icon.area);
    content.append(text);
    content
}

/// The grip's six dots. They are drawn, because not every system has a font with such a character.
fn dots() -> gtk::DrawingArea {
    const STEP: f64 = 7.0;
    let area =
        gtk::DrawingArea::builder().content_width(12).content_height(20).halign(gtk::Align::Center).valign(gtk::Align::Center).build();
    area.set_draw_func(|area, context, width, height| {
        let color = area.color();
        context.set_source_rgba(color.red().into(), color.green().into(), color.blue().into(), color.alpha().into());
        for (column, row) in (0..6).map(|n| (n % 2, n / 2)) {
            let x = f64::from(width) / 2.0 + (f64::from(column) - 0.5) * STEP;
            let y = f64::from(height) / 2.0 + (f64::from(row) - 1.0) * STEP;
            context.arc(x, y, 1.8, 0.0, std::f64::consts::TAU);
            // Drawing can only fail if the surface is gone, and then nobody sees the dots anyway.
            let _ = context.fill();
        }
    });
    area
}

/// Puts a tile for each button on the grid, and something empty in the free places, so that these keep their size.
fn lay_out(profile: &Profile, grid: &gtk::Grid) -> Vec<TileView> {
    lay_out_as(profile, grid, gtk::AccessibleRole::Button)
}

/// The same, with tiles that are something else for screen readers than buttons: in a picture of a panel, they do
/// nothing.
fn lay_out_as(profile: &Profile, grid: &gtk::Grid, role: gtk::AccessibleRole) -> Vec<TileView> {
    let mut free: Vec<_> = (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| (column, row))).collect();
    let tiles = profile.buttons().iter().map(|button| {
        let (column, row, cells) = (button.slot.column(), button.slot.row(), button.span.cells());
        free.retain(|&(x, y)| y != row || !(column..column + cells).contains(&x));
        let tile = TileView::with_role(button, role);
        grid.attach(&tile.root, column.into(), row.into(), cells.into(), 1);
        tile
    });
    let tiles = tiles.collect();
    for (column, row) in free {
        grid.attach(&gtk::Box::builder().css_classes(["free"]).build(), column.into(), row.into(), 1, 1);
    }
    tiles
}

/// Says something to a screen reader the first time a window has the keyboard: what the window says when it opens.
/// Before it is on the screen there is nothing to say it through, and a screen reader doesn't read a window's text
/// out by itself.
fn say_when_active(window: &gtk::ApplicationWindow, text: impl Fn() -> String + 'static) {
    let told = Cell::new(false);
    window.connect_is_active_notify(move |window| {
        if window.is_active() && !told.replace(true) {
            aloud::say(window, &text());
        }
    });
}

/// Whether the keyboard can go to something that is in this, and isn't hidden. The window itself may not be shown yet.
fn has_stops(widget: &gtk::Widget) -> bool {
    let mut child = widget.first_child();
    while let Some(next) = child {
        if next.get_visible() && (next.is_focusable() && next.is_sensitive() || has_stops(&next)) {
            return true;
        }
        child = next.next_sibling();
    }
    false
}

/// Says whether the part of a window that scrolls may have the keyboard. GTK puts the keyboard on that part itself
/// when nothing in it takes it, so that the arrow keys can scroll what is there. That is right while there is
/// something to scroll. Otherwise it would be the first stop in a window that only has a text above its buttons, with
/// nothing to do there. So it is only let in while something in it takes the keyboard, or while it scrolls.
fn keep_stops(pane: &gtk::ScrolledWindow) {
    let more = |adjustment: gtk::Adjustment| adjustment.upper() - adjustment.page_size() > 1.0;
    pane.set_can_focus(more(pane.vadjustment()) || more(pane.hadjustment()) || has_stops(pane.upcast_ref()));
}

/// The same, for whoever has changed what is in such a part and puts the keyboard there next: that needs the answer
/// now, and not when the window is next laid out.
fn stops_changed(inside: &impl IsA<gtk::Widget>) {
    if let Some(pane) = inside.ancestor(gtk::ScrolledWindow::static_type()).and_downcast::<gtk::ScrolledWindow>() {
        keep_stops(&pane);
    }
}

/// An ordinary window, with its buttons at the bottom right. It is as large as what is in it, and stays so when that
/// changes. Where the screen has no room for all of it, as with large text or at a high scale, the part above the
/// buttons scrolls: a window that is higher than the screen has its buttons where nothing reaches them. Escape closes
/// it, like its own button for that does.
fn dialog(app: &gtk::Application, title: &str, parts: &[&gtk::Widget], buttons: &[&gtk::Button]) -> gtk::ApplicationWindow {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_halign(gtk::Align::End);
    for button in buttons {
        row.append(*button);
    }
    let above = gtk::Box::new(gtk::Orientation::Vertical, 16);
    // At least as wide as PointSlate's windows are. A text that wraps asks for up to 48 characters in a line, which is
    // about this much, and for more room when the desktop's text is larger. The window gets the width that its texts
    // ask for: what scrolls is measured at that width, and would lose its last lines at a smaller one.
    above.set_width_request(DIALOG - 2 * DIALOG_MARGIN);
    for part in parts {
        above.append(*part);
    }
    let scrolled =
        gtk::ScrolledWindow::builder().child(&above).propagate_natural_width(true).propagate_natural_height(true).vexpand(true).build();
    keep_stops(&scrolled);
    for adjustment in [scrolled.vadjustment(), scrolled.hadjustment()] {
        let pane = scrolled.downgrade();
        adjustment.connect_changed(move |_| {
            if let Some(pane) = pane.upgrade() {
                keep_stops(&pane);
            }
        });
    }
    let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
    content.set_margin_top(DIALOG_MARGIN);
    content.set_margin_bottom(DIALOG_MARGIN);
    content.set_margin_start(DIALOG_MARGIN);
    content.set_margin_end(DIALOG_MARGIN);
    content.append(&scrolled);
    content.append(&row);
    // Not resizable: then GTK keeps it at the size of what is in it, or at the most that the desktop has room for.
    let window = gtk::ApplicationWindow::builder().application(app).title(title).resizable(false).child(&content).build();
    // After everything in the window had its turn: a list that is open closes with this key, and a move ends with it.
    let keys = gtk::EventControllerKey::new();
    let closing = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, held| {
        let alone = (held & (gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK)).is_empty();
        match closing.upgrade() {
            Some(window) if key == gdk::Key::Escape && alone => {
                window.close();
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    window.add_controller(keys);
    window
}

impl Ui {
    fn new(app: &gtk::Application, floating: bool) -> Rc<Self> {
        let title = if floating { "PointSlate" } else { "PointSlate · Preview only" };
        let window = gtk::ApplicationWindow::builder().application(app).title(title).resizable(false).build();
        window.add_css_class("panel");
        if floating {
            window.init_layer_shell();
            window.set_namespace(Some("pointslate"));
            window.set_layer(Layer::Top);
            window.set_keyboard_mode(KeyboardMode::None);
            for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
                window.set_margin(edge, MARGIN);
            }
        }

        let folder = Folder::of_the_app();
        let (stored, known, unreadable) = match saving::load(&folder) {
            Loaded::Fresh => (Saved::start(), None, None),
            Loaded::Saved(saved) => (saved.clone(), Some(saved), None),
            // Not the unreadable file, but the last one that was good, or else the panel that everybody starts with.
            Loaded::Unreadable { why, backup: Some(backup) } => (backup, None, Some((why, StandIn::Backup))),
            Loaded::Unreadable { why, backup: None } => (Saved::start(), None, Some((why, StandIn::Start))),
        };
        println!(
            "panels: revision {}{}",
            stored.revision,
            if unreadable.is_some() { ", in place of a file that can't be read" } else { "" }
        );
        let profile = stored.panel().clone();
        let grip = panel_button(&dots(), "", floating);
        // It gets the space that the buttons leave, and can't make the panel wider.
        let name = gtk::Label::builder()
            .label(profile.name())
            .css_classes(["title"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .hexpand(true)
            .xalign(0.0)
            .build();
        // The name leads to the list of panels.
        let choose = panel_button(&name, &profiles::spoken(profile.name()), floating);
        choose.add_css_class("name");
        choose.set_hexpand(true);
        let (status_icon, status_text) = (Picture::new(16, icon::EYE), gtk::Label::new(None));
        let status = panel_button(&icon_and_text(&status_icon, &status_text), "", floating);
        status.add_css_class("status");
        let edit_text = gtk::Label::new(Some("Edit"));
        let edit = panel_button(&icon_and_text(&Picture::new(16, icon::PENCIL), &edit_text), "Edit this panel", floating);
        edit.add_css_class("edit");
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        header.append(&grip);
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        controls.set_hexpand(true);
        controls.append(&choose);
        controls.append(&status);
        controls.append(&edit);
        header.append(&controls);

        let grid = gtk::Grid::builder().column_homogeneous(true).row_homogeneous(true).build();
        let tiles = lay_out(&profile, &grid);
        // Two lines, always, so that the panel keeps its size.
        let note = gtk::Label::builder()
            .css_classes(["note"])
            .wrap(true)
            .lines(2)
            // No sentence of PointSlate's own is longer, but one with a player's name in it can be.
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .valign(gtk::Align::Center)
            .build();

        let slate = gtk::Box::new(gtk::Orientation::Vertical, 0);
        slate.add_css_class("slate");
        slate.append(&header);
        slate.append(&grid);
        slate.append(&note);
        window.set_child(Some(&slate));

        let placement = store::load();
        let ui = Rc::new(Self {
            app: app.clone(),
            window,
            floating,
            unsupported: RefCell::default(),
            example: Cell::new(profile.buttons() == Profile::browser().buttons()),
            header,
            body: controls,
            slate,
            status,
            status_icon,
            status_text,
            edit_text,
            grid,
            grip: grip.clone(),
            profile: RefCell::new(profile),
            folder,
            stored: RefCell::new(stored),
            known: RefCell::new(known),
            unreadable: Cell::new(unreadable),
            tiles: RefCell::new(tiles),
            title: name,
            choose: choose.clone(),
            note,
            // The size that the widgets get below. Where the panel is, and whether that size fits there, comes later.
            spot: RefCell::new(Spot { size: placement.size, screen: None }),
            placement: RefCell::new(placement),
            placing: Cell::default(),
            unsaved: Cell::default(),
            setup: RefCell::default(),
            editor: RefCell::default(),
            tiles_window: RefCell::default(),
            panel: RefCell::default(),
            pointer: Cell::new(Pointer::new(Instant::now())),
            keyboard: RefCell::default(),
            result: RefCell::default(),
            no_access: Cell::new(NOT_ASKED),
            contact: Cell::new(Contact::Mouse),
            taps: Cell::default(),
            sending: Cell::default(),
            why_paused: Cell::default(),
            slept: Cell::new(time_asleep()),
            bus: RefCell::default(),
            players: RefCell::default(),
            chooser: RefCell::default(),
            profiles: RefCell::default(),
            review: RefCell::default(),
            choosing: Cell::default(),
            left_ready: Cell::default(),
        });

        let on = |button: &gtk::Button, act: fn(&Rc<Self>)| {
            let ui = Rc::downgrade(&ui);
            button.connect_clicked(move |_| {
                if let Some(ui) = ui.upgrade() {
                    act(&ui);
                }
            });
        };
        // The grip is the way to everything about the panel itself. Of a panel that isn't shown whole, it is all there
        // is: while the editor is open it leads back to the editor, and otherwise it brings the panel back.
        on(&grip, |ui| {
            let collapsed = ui.panel.borrow().collapsed();
            let editing = ui.tiles_window.borrow().as_ref().map(|open| open.window.clone());
            match editing {
                Some(editor) => editor.present(),
                None if collapsed => ui.send(Event::Expand),
                None => ui.open_placement(),
            }
        });
        on(&ui.status, |ui| {
            let mode = ui.panel.borrow().mode();
            match mode {
                Mode::Preview => ui.open_setup(None),
                Mode::Paused => ui.send(Event::Arm),
                Mode::Ready => ui.send(Event::Pause),
                Mode::Requesting | Mode::Editing | Mode::Suspended => {}
            }
        });
        on(&edit, Self::open_editor);
        on(&choose, Self::open_profiles);

        // On the window and before its widgets, so that the release of every contact is seen, wherever it ends.
        let contacts = gtk::EventControllerLegacy::new();
        contacts.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&ui);
        contacts.connect_event(move |_, event| {
            let Some(ui) = weak.upgrade() else { return glib::Propagation::Proceed };
            ui.notice_sleep();
            if !ui.trust(event) {
                return glib::Propagation::Stop;
            }
            if let Some(tap) = input::translate(event, |x, y| ui.tile_at(x, y)) {
                ui.contact.set(tap.contact());
                let now = Time((glib::monotonic_time() / 1000) as u32);
                ui.send(Event::Tap(tap, now));
            }
            glib::Propagation::Proceed
        });
        ui.window.add_controller(contacts);
        // GTK doesn't pass the pointer's arrival to the controller above.
        let arrivals = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(&ui);
        arrivals.connect_enter(move |_, _, _| {
            if let Some(ui) = weak.upgrade() {
                ui.notice_sleep();
                ui.update_pointer(Pointer::moved);
            }
        });
        ui.window.add_controller(arrivals);
        let weak = Rc::downgrade(&ui);
        ui.window.connect_realize(move |window| {
            let Some(surface) = window.surface() else { return };
            let on_screen = weak.clone();
            surface.connect_enter_monitor(move |_, _| {
                if let Some(ui) = on_screen.upgrade() {
                    ui.place_soon();
                }
            });
            for size in ["width", "height"] {
                let weak = weak.clone();
                surface.connect_notify_local(Some(size), move |_, _| {
                    if let Some(ui) = weak.upgrade() {
                        ui.update_pointer(Pointer::resized);
                    }
                });
            }
        });
        let weak = Rc::downgrade(&ui);
        ui.window.connect_unmap(move |_| {
            if let Some(ui) = weak.upgrade() {
                let was_ready = ui.panel.borrow().mode() == Mode::Ready;
                ui.send(Event::Unmapped);
                ui.say_screen_changed(was_ready);
            }
        });
        // Screens come and go, turn, and change their scale.
        let monitors = gtk::prelude::WidgetExt::display(&ui.window).monitors();
        ui.follow_screens(&monitors, 0, monitors.n_items());
        let weak = Rc::downgrade(&ui);
        monitors.connect_items_changed(move |monitors, position, _, added| {
            if let Some(ui) = weak.upgrade() {
                ui.follow_screens(monitors, position, added);
                ui.screens_changed();
            }
        });
        let weak = Rc::downgrade(&ui);
        app.connect_screensaver_active_notify(move |app| {
            if let Some(ui) = weak.upgrade() {
                ui.follow_lock(app.is_screensaver_active());
            }
        });
        let (size, shown) = (ui.spot.borrow().size, ui.placement.borrow().shown);
        ui.resize(size);
        if shown == Shown::Handle {
            ui.send(Event::Collapse);
        }
        ui.place();
        // The rest comes after the saved placement is in use: what it does must not look like a change to it.
        if !floating {
            ui.unsupported.replace(Some(NO_FLOATING.to_owned()));
            ui.send(Event::Support(false));
            // This window is all there is to see, so closing it ends PointSlate, also while another one is open.
            let weak = Rc::downgrade(&ui);
            ui.window.connect_close_request(move |_| {
                if let Some(ui) = weak.upgrade() {
                    ui.quit();
                }
                glib::Propagation::Stop
            });
        }
        if app.is_screensaver_active() {
            ui.follow_lock(true);
        }
        ui.draw();
        ui
    }

    /// The desktop takes keys while the screen is locked too, and gives them to the lock screen. So the panel has to
    /// stop by itself.
    fn follow_lock(self: &Rc<Self>, locked: bool) {
        println!("screen: {}", if locked { "locked" } else { "unlocked" });
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        self.send(if locked { Event::Suspend } else { Event::Resume });
        if was_ready {
            self.why_paused.set(Some("Paused, because the screen was locked."));
        }
        if !locked && let Some(why) = self.why_paused.take() {
            self.answer(why.to_owned());
        }
    }

    /// Disarms the panel if the computer was asleep since the last event. Nothing reports that to a sandboxed app, and
    /// the screen isn't always locked then.
    fn notice_sleep(self: &Rc<Self>) {
        let asleep = time_asleep();
        if asleep < self.slept.replace(asleep) + Duration::from_millis(100) {
            return;
        }
        println!("the computer was asleep");
        if self.panel.borrow().mode() == Mode::Ready {
            self.send(Event::Suspend);
            self.send(Event::Resume);
            self.answer("Paused, because the computer was asleep.".to_owned());
        }
    }

    fn update_pointer(&self, change: fn(&mut Pointer, Instant)) {
        let mut pointer = self.pointer.get();
        change(&mut pointer, Instant::now());
        self.pointer.set(pointer);
    }

    /// Returns false for a mouse press at a position that may be wrong. It must reach neither the tiles nor the buttons.
    fn trust(&self, event: &gdk::Event) -> bool {
        if event.event_type() == gdk::EventType::MotionNotify {
            self.update_pointer(Pointer::moved);
        }
        event.event_type() != gdk::EventType::ButtonPress || self.pointer.get().is_known()
    }

    /// The tile at a position on the panel's surface.
    fn tile_at(&self, x: f64, y: f64) -> Option<Tile> {
        let (left, top) = self.window.surface_transform();
        let mut widget = self.window.pick(x - left, y - top, gtk::PickFlags::DEFAULT);
        while let Some(found) = widget {
            if let Some(index) = self.tiles.borrow().iter().position(|tile| found == tile.root) {
                return Some(Tile(index as u8));
            }
            widget = found.parent();
        }
        None
    }

    fn button(&self, tile: Tile) -> Button {
        self.profile.borrow().buttons()[usize::from(tile.0)].clone()
    }

    /// Updates the panel and the screen, and does what follows from it.
    fn send(self: &Rc<Self>, event: Event) {
        let before = self.panel.borrow().mode();
        let (next, effects) = panel::update(self.panel.take(), event);
        if next.mode() != before {
            self.result.take();
        }
        if before == Mode::Ready && next.mode() != Mode::Ready {
            self.left_ready.set(self.left_ready.get().wrapping_add(1));
        }
        self.panel.replace(next);
        for effect in effects {
            self.perform(effect);
        }
        let shown = if self.panel.borrow().collapsed() { Shown::Handle } else { Shown::Panel };
        if self.placement.borrow().shown != shown {
            self.arrange(|placement| placement.shown = shown);
        }
        self.draw();
    }

    fn perform(self: &Rc<Self>, effect: Effect) {
        let result = match effect {
            Effect::RequestAccess(session) => {
                glib::spawn_future_local(self.clone().request_access(session));
                return;
            }
            Effect::Explain(tile) => match self.button(tile).action {
                Action::Chord(chord) => {
                    let what = match in_firefox(chord).filter(|_| self.example.get()) {
                        Some(does) => format!("{chord} {does} in Firefox."),
                        None => format!("This would send {chord}."),
                    };
                    let how = if self.panel.borrow().is_supported() { " To use it, press Enable." } else { "" };
                    format!("{what} Nothing was sent.{how}")
                }
                Action::Media(command) => self.explain_media(command),
            },
            Effect::Busy(_) => "Still sending the last one. This tap was ignored.".to_owned(),
            Effect::Activate(tile, session, job) => match self.button(tile).action {
                Action::Chord(chord) => match self.activate(chord, session, job) {
                    Some(result) => result,
                    None => return,
                },
                Action::Media(command) => match self.play(command, job) {
                    Some(result) => result,
                    None => return,
                },
            },
        };
        self.finish(result);
    }

    /// Sends a shortcut. Returns how that ended, or None if the desktop still has to confirm it.
    fn activate(self: &Rc<Self>, chord: Chord, session: Session, job: Job) -> Option<String> {
        let keyboard = self.keyboard_of(session);
        let outcome = match &keyboard {
            Some(keyboard) => keyboard.send(chord, job),
            None => Outcome::Unavailable("There is no keyboard access".to_owned()),
        };
        for notice in keyboard.iter().flat_map(|keyboard| keyboard.take_notices()) {
            self.hear(session, notice);
        }
        match outcome {
            Outcome::Sending => {
                self.sending.set(Some((job, chord)));
                let ui = Rc::downgrade(self);
                glib::spawn_future_local(async move {
                    glib::timeout_future(ANSWER).await;
                    if let Some(ui) = ui.upgrade().filter(|ui| ui.panel.borrow().is_sending(job)) {
                        ui.sending.take();
                        ui.end_access(session);
                        ui.finish(format!("Your desktop didn't confirm {chord}. Check the app, then press Enable to go on."));
                    }
                });
                None
            }
            Outcome::Unavailable(why) => {
                self.send(Event::Done(job));
                Some(format!("{why}. Nothing was sent."))
            }
            Outcome::Uncertain => {
                self.end_access(session);
                Some(maybe_sent(chord))
            }
        }
    }

    /// Shows how a tap ended.
    fn finish(&self, result: String) {
        self.taps.set(self.taps.get() + 1);
        let by = if self.contact.get() == Contact::Mouse { "Mouse" } else { "Touch" };
        println!("tap {} by={by}: {result}", self.taps.get());
        self.answer(result);
    }

    /// Puts a sentence where the answer to a tap goes, until the mode changes. A screen reader doesn't say it: Orca
    /// only speaks for a window once that has had the keyboard, which the floating panel never has.
    fn answer(&self, text: String) {
        self.result.replace(Some(text));
        self.draw();
    }

    fn draw(&self) {
        let panel = self.panel.borrow();
        let (mode, collapsed) = (panel.mode(), panel.collapsed());
        // While the editor is open, the panel is out of the way: the editor has its own picture of it.
        let tucked = self.tiles_window.try_borrow().is_ok_and(|open| open.is_some());
        let small = collapsed || tucked;
        self.body.set_visible(!small);
        self.grid.set_visible(!small);
        self.note.set_visible(!small);
        if small {
            self.slate.add_css_class("handle")
        } else {
            self.slate.remove_css_class("handle")
        }
        let grip = match (collapsed, tucked) {
            (_, true) => "Show the editor",
            (true, false) => "Show the panel",
            (false, false) => "Panel settings",
        };
        self.grip.update_property(&[gtk::accessible::Property::Label(grip)]);

        // The panel must never cover the desktop's question, or the window that explains it: "Deny" could be under it.
        let asking = panel.is_asking() || self.setup.borrow().is_some();
        // Plasma puts the editor window in the middle of the screen. Where the panel would cover more of it than its
        // margin, the panel goes behind it too. That is behind all other windows, so not where there is room for both.
        let spot = self.spot.borrow();
        let placement = self.editor.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window.clone()));
        let tiles_window = self.tiles_window.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window.clone()));
        let chooser = self.chooser.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window()));
        let profiles = self.profiles.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window()));
        let review = self.review.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window()));
        // As wide as the widest one and as high as the highest one, if several are open.
        let open = [placement, tiles_window, chooser, profiles, review];
        let sizes = open.into_iter().flatten().map(|window| (window.width(), window.height()));
        let editor = sizes.reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)));
        // A window that was just opened has no size yet. For the editor this is too little, for the moment that takes.
        let (editor_width, editor_height) = editor.filter(|&(width, height)| width > 0 && height > 0).unwrap_or((DIALOG, EDITOR_HEIGHT));
        let covers = spot.screen.as_ref().is_some_and(|&(_, width, height)| {
            // Of a panel that isn't shown whole, only the grip is there.
            let (panel_width, panel_height) = if small { HANDLE } else { spot.size.panel() };
            let beside = (width - editor_width) / 2 + DIALOG_MARGIN;
            let above = (height - TASKBAR - editor_height) / 2 + DIALOG_MARGIN;
            MARGIN + panel_width > beside && MARGIN + panel_height > above
        });
        let layer = if asking || self.choosing.get() || covers && mode == Mode::Editing { Layer::Bottom } else { Layer::Top };
        if self.floating && self.window.layer() != layer {
            self.window.set_layer(layer);
        }

        let (icon, label, name) = match mode {
            Mode::Preview if !panel.is_supported() => (icon::EYE, "Preview only", "Preview only. Shortcuts can't be used here"),
            Mode::Preview => (icon::EYE, "Preview · Enable", "Preview only. Enable shortcuts"),
            Mode::Requesting => (icon::CLOCK, "Waiting…", "Waiting for your answer to the desktop's question"),
            Mode::Paused => (icon::PAUSE, "Paused · Arm", "Paused. Arm the panel"),
            Mode::Ready => (icon::CHECK, "Ready", "Ready. Pause the panel"),
            Mode::Editing => (icon::PAUSE, "Paused", "Paused while a window of PointSlate is open"),
            Mode::Suspended => (icon::LOCK, "Locked", "Paused while the screen is locked"),
        };
        self.status_icon.set(icon);
        self.status_text.set_label(label);
        // Not set_sensitive(): GTK 4.24 leaves bits of the old label behind when it draws an insensitive button.
        self.status.update_state(&[gtk::accessible::State::Disabled(matches!(mode, Mode::Editing | Mode::Requesting | Mode::Suspended))]);
        self.status.update_property(&[gtk::accessible::Property::Label(name)]);

        let note = match mode {
            Mode::Preview if !panel.is_supported() => UNSUPPORTED,
            Mode::Preview => self.no_access.get(),
            Mode::Requesting => "Your desktop is asking you about keyboard access.",
            Mode::Paused => "Click the window you want to control, then Arm.",
            Mode::Ready => "Goes to the window you clicked last.",
            Mode::Editing => "Paused while a window of PointSlate is open.",
            Mode::Suspended => "Paused while the screen is locked.",
        };
        // Until the user has done something about a saved file that can't be read, the panel says so in every mode.
        let note =
            if self.unreadable.get().is_some() { "Your saved panel can't be read. Press Edit to see what can be done." } else { note };
        self.note.set_label(self.result.borrow().as_deref().unwrap_or(note));
        let off = !matches!(mode, Mode::Ready | Mode::Preview);
        let keyboard = self.keyboard.borrow().as_ref().map(|(_, keyboard)| keyboard.clone());
        let (tiles, profile) = (self.tiles.borrow(), self.profile.borrow());
        let player = self.media_hint();
        for (index, (tile, button)) in tiles.iter().zip(profile.buttons()).enumerate() {
            let trouble = match button.action {
                Action::Chord(chord) => keyboard.as_ref().and_then(|keyboard| keyboard.layout_problem(chord)).map(Trouble::Blocked),
                Action::Media(_) => player.clone().err(),
            };
            let pressed = panel.pressed() == Some(Tile(index as u8));
            tile.draw(button, off, pressed, trouble.as_ref(), player.as_deref().ok(), spot.size);
        }
    }
}

/// What is wrong with the saved file, in a sentence.
fn cant_read(why: Unreadable) -> &'static str {
    match why {
        Unreadable::Damaged => "The file with your saved panel is damaged.",
        Unreadable::Newer => "The file with your saved panel was written by a newer version of PointSlate.",
        Unreadable::NoAccess => "The file with your saved panel can't be opened.",
    }
}

fn maybe_sent(chord: Chord) -> String {
    format!("{chord} may have been sent. Check the app, then press Enable to go on.")
}

/// How long the computer has been asleep since it started: one clock stops then, and the other doesn't.
fn time_asleep() -> Duration {
    use rustix::time::{ClockId, clock_gettime};
    let read = |clock| Duration::try_from(clock_gettime(clock)).unwrap_or_default();
    // The difference comes out a little too large, by the time between the two readings: microseconds, normally.
    let awake = read(ClockId::Monotonic);
    read(ClockId::Boottime).saturating_sub(awake)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_says_what_every_shortcut_of_the_example_does() {
        for button in Profile::browser().buttons() {
            if let Action::Chord(chord) = button.action {
                assert!(in_firefox(chord).is_some(), "{chord}");
            }
        }
    }
}
