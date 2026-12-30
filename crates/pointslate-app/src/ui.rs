//! The floating panel, and PointSlate's ordinary windows. The rules for what may act are in pointslate_core::panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use pointslate_core::media::Players;
use pointslate_core::panel::{self, Effect, Event, Job, Mode, Panel, Session};
use pointslate_core::placement::{self, GAP, Grip, Place, Placement};
use pointslate_core::profile::{Action, Button, Chord, Profile};
use pointslate_core::snap::{self, Area};
use pointslate_core::store::{self as saving, Expected, Files, Loaded, Refused, Saved, Unreadable};
use pointslate_core::tap::{self, Contact, Tile, Time};

use crate::aloud;
use crate::arrange::Controls;
use crate::editor::TileEditor;
use crate::floating::{self, Screen};
use crate::images;
use crate::input::{self, Pointer};
use crate::keyboard::{Keyboard, Notice, Outcome};
use crate::menu::{self, Wish};
use crate::neighbors;
use crate::panels::Folder;
use crate::store;
use crate::tile::{self, Scaled, TileView, Trouble};
use crate::tray::Tray;

mod about;
#[cfg_attr(windows, path = "windows/access.rs")]
mod access;
#[cfg(windows)]
pub use access::{follow_look, hear, leave};
mod edit;
mod export;
mod image;
mod import;
mod media;
mod message;
mod place;
mod profiles;

/// How long the desktop may take to confirm a shortcut. It normally takes a few milliseconds.
const ANSWER: Duration = Duration::from_secs(1);

/// The least width of PointSlate's ordinary windows, and the space around what is in them. What is in them asks for
/// more where the desktop's text is larger, and the editor is as wide as what it shows.
const DIALOG: i32 = 440;
const DIALOG_MARGIN: i32 = 24;

/// What it says where the panel can't float: there it would take the keyboard from the app that it is meant to control.
const NO_FLOATING: &str = "PointSlate can't float above other windows on this desktop without taking their keyboard focus. So it can show what its \
                           buttons would do, but not do it.\n\nIt needs KDE Plasma 6 in a Wayland session.";

pub fn load_style() {
    crate::paint::style(&gdk::Display::default().expect("GTK has started, so there is a display"));
    // The icon of PointSlate's windows, where the desktop doesn't take it from the entry in its menu. It has the name of
    // that entry, and is there once PointSlate is installed.
    gtk::Window::set_default_icon_name(crate::APP_ID);
    #[cfg(windows)]
    follow_look();
}

struct Ui {
    app: gtk::Application,
    window: gtk::ApplicationWindow,
    /// Whether the panel is above the other windows and never takes the keyboard. Otherwise it is an ordinary window,
    /// only for preview.
    floating: bool,
    /// Whether it is above them now. It makes room for a question.
    above: Cell<bool>,
    /// Why this desktop can't give keyboard access, if it can't. The panel's rules know whether, and this is the reason.
    unsupported: RefCell<Option<String>>,
    /// All that is in the panel's window, at the size that the user gave it.
    scaled: Scaled,
    grid: gtk::Grid,
    message: message::Message,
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
    /// As saved. The panel can be smaller, or on another screen, if this isn't possible now.
    placement: RefCell<Placement>,
    /// How much larger the user wants things on the panel's screen, where GTK doesn't do that by itself. In percent.
    percent: Cell<i32>,
    /// What is on the screen now.
    spot: RefCell<Spot>,
    /// Whether [`Ui::place`] is about to run.
    placing: Cell<bool>,
    /// The last change of placement couldn't be saved.
    unsaved: Cell<bool>,
    #[cfg(target_os = "linux")]
    setup: access::State,
    /// The window that edits the panels.
    editing: RefCell<Option<edit::Editing>>,
    /// While the panel is being dragged.
    drag: Cell<Option<place::Drag>>,
    /// The button under the mouse, which is lighter than the others.
    lit: Cell<Option<Tile>>,
    /// Where other programs' windows were when that began, among all screens and with the uppermost first.
    neighbors: RefCell<Vec<Area>>,
    /// Whether KWin is being asked for them.
    #[cfg(target_os = "linux")]
    looking: Cell<bool>,
    /// What was pressed for that, and has the shape of the pointer for as long.
    held: RefCell<Option<gtk::Widget>>,
    /// The icon in the desktop's tray, once it is on the session bus.
    tray: RefCell<Option<Tray>>,
    /// What the desktop gave with the last click on that icon, so that a window can come to the front.
    token: Cell<Option<String>>,
    panel: RefCell<Panel>,
    pointer: Cell<Pointer>,
    keyboard: RefCell<Option<(Session, Rc<Keyboard>)>>,
    /// What pressed on the panel last, and the number of taps, for the log.
    contact: Cell<Contact>,
    taps: Cell<u32>,
    /// The shortcut that the desktop hasn't confirmed yet.
    sending: Cell<Option<(Job, Chord)>>,
    /// How long the computer had been asleep when this was last looked at.
    slept: Cell<Duration>,
    /// The session bus, where media players are. None until it is reached, and if it can't be.
    bus: RefCell<Option<crate::players::Bus>>,
    /// The media players that are running, and the one that the media buttons are for.
    players: RefCell<Players>,
    /// The window that asks which player the media buttons are for.
    chooser: RefCell<Option<media::Chooser>>,
    /// The window that says what PointSlate is.
    about: RefCell<Option<gtk::ApplicationWindow>>,
    /// The window that shows a panel from a file before it is added.
    review: RefCell<Option<import::Review>>,
    /// Whether the desktop's window for choosing a file is open.
    choosing: Cell<bool>,
    /// How often the panel has stopped being ready. A command that waits for a player's answers isn't sent if this
    /// changed in the meantime.
    left_ready: Cell<u32>,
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

/// The size of the panel, the screen it is on, and where its top left is there.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Spot {
    /// In tenths of a percent.
    scale: i32,
    /// Its width and height at that scale.
    panel: (i32, i32),
    /// The connector, width and height. Unknown until the panel is on a screen.
    screen: Option<(String, i32, i32)>,
    at: (i32, i32),
}

thread_local! {
    static UI: RefCell<Option<Rc<Ui>>> = const { RefCell::new(None) };
}

/// Shows the panel. If it is there already, this opens the window that edits it: that is the way there on a desktop
/// without a tray, and with the keyboard.
pub fn show(app: &gtk::Application) {
    if let Some(ui) = UI.with_borrow(Clone::clone) {
        let hidden = ui.panel.borrow().hidden();
        match ui.setup_window() {
            Some(setup) => to_front(&setup),
            None if hidden => ui.set_shown(true),
            None => ui.open_editor(),
        }
        return;
    }
    // After an update the copy that is running is still the build from before, until it is ended and started again.
    println!("build: {}", crate::version());
    // Whether the desktop's choices for text size and motion arrive here: the windows follow them, and the panel has
    // sizes of its own.
    if let Some(settings) = gtk::Settings::default() {
        let dpi = settings.gtk_xft_dpi();
        let text = if dpi > 0 { (f64::from(dpi) / 1024.0 / 96.0 * 100.0).round() } else { 100.0 };
        println!("settings: text at {text}%, animations {}", if settings.is_gtk_enable_animations() { "on" } else { "off" });
    }
    let ui = Ui::new(app, floating::possible());
    UI.set(Some(ui.clone()));
    if ui.floating {
        ui.put(ui.spot.borrow().at);
        floating::show(&ui.window);
        // Not every system says that the panel is on a screen now.
        ui.place_soon();
    } else {
        ui.window.present();
    }
    if ui.unreadable.get().is_some() {
        // Once the panel is on the screen, so that this is next to it.
        let ui = ui.clone();
        glib::timeout_add_local_once(Duration::from_secs(1), move || {
            ui.answer("Your saved slates can't be read. Edit slates, in the tray icon's menu, can help.");
        });
    }
    glib::spawn_future_local(ui.clone().watch_players());
    glib::spawn_future_local(ui.clone().join_tray());
    glib::spawn_future_local(async move {
        if ui.clone().check_support().await {
            ui.resume_access();
        }
    });
}

/// Puts a tile for each button on the grid, and something empty in the free places between them, so that these keep
/// their size.
fn lay_out(profile: &Profile, grid: &gtk::Grid) -> Vec<TileView> {
    lay_out_as(profile, grid, gtk::AccessibleRole::Button)
}

/// The same, with tiles that are something else for screen readers than buttons: in a picture of a panel, they do
/// nothing.
fn lay_out_as(profile: &Profile, grid: &gtk::Grid, role: gtk::AccessibleRole) -> Vec<TileView> {
    let area = profile.area();
    let mut free: Vec<_> = (0..area.rows).flat_map(|row| (0..area.columns).map(move |column| (column, row))).collect();
    let tiles = profile.buttons().iter().map(|button| {
        let (column, row, cells) = (button.slot.column() - area.left, button.slot.row() - area.top, button.span.cells());
        free.retain(|&(x, y)| y != row || !(column..column + cells).contains(&x));
        let tile = TileView::with_role(button, role);
        grid.attach(&tile.root, column.into(), row.into(), cells.into(), 1);
        tile
    });
    let tiles = tiles.collect();
    for (column, row) in free {
        let place = gtk::Box::builder().css_classes(["free"]).build();
        // Something has to be there to see and to drag, and to say why nothing happens.
        if profile.buttons().is_empty() {
            place.append(&gtk::Label::builder().label("Blank slate").hexpand(true).css_classes(["blank"]).build());
        }
        grid.attach(&place, column.into(), row.into(), 1, 1);
    }
    tiles
}

/// How many columns and rows of tiles a panel shows.
fn grid_of(profile: &Profile) -> (u8, u8) {
    let area = profile.area();
    (area.columns, area.rows)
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

/// Shows one of PointSlate's ordinary windows, and gives it the keyboard.
fn to_front(window: &gtk::ApplicationWindow) {
    window.present();
    #[cfg(windows)]
    floating::take_keyboard(window);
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

/// Lets a button close the window that it is in. The button can't own the window: the window owns the button, and then
/// neither would ever leave the memory.
fn closes(button: &gtk::Button, window: &gtk::ApplicationWindow) {
    let window = window.downgrade();
    button.connect_clicked(move |_| {
        if let Some(window) = window.upgrade() {
            window.close();
        }
    });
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
            floating::prepare(&window, "pointslate");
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
        // Only while everything that can name an image was read.
        if known.is_some() && !folder.exists("panels.unreadable-1.json") {
            let before = saving::backup(&folder);
            if before.is_some() || !folder.exists(saving::BACKUP) {
                images::tidy(&folder, before.iter().chain([&stored]).flat_map(|saved| saved.panels()));
            }
        }
        let profile = stored.panel().clone();
        let grid = gtk::Grid::builder().column_homogeneous(true).row_homogeneous(true).column_spacing(GAP).row_spacing(GAP).build();
        let tiles = lay_out(&profile, &grid);
        let scaled = Scaled::new(&grid, gtk::AccessibleRole::Generic);
        scaled.show(&profile.background);
        window.set_child(Some(&scaled.root));
        let message = message::Message::new(app, &scaled.content, floating);

        let placement = store::load();
        let ui = Rc::new(Self {
            app: app.clone(),
            window,
            floating,
            above: Cell::new(true),
            unsupported: RefCell::default(),
            // The size that the widgets get below. Where the panel is, and whether that size fits there, comes later.
            spot: RefCell::new(Spot {
                scale: placement.scale,
                panel: placement::size_at(placement.scale, grid_of(&profile), placement.padding),
                screen: None,
                at: (0, 0),
            }),
            scaled,
            grid,
            message,
            profile: RefCell::new(profile),
            folder,
            stored: RefCell::new(stored),
            known: RefCell::new(known),
            unreadable: Cell::new(unreadable),
            tiles: RefCell::new(tiles),
            placement: RefCell::new(placement),
            percent: Cell::new(100),
            placing: Cell::default(),
            unsaved: Cell::default(),
            #[cfg(target_os = "linux")]
            setup: Default::default(),
            editing: RefCell::default(),
            drag: Cell::default(),
            lit: Cell::default(),
            neighbors: RefCell::default(),
            #[cfg(target_os = "linux")]
            looking: Cell::default(),
            held: RefCell::default(),
            tray: RefCell::default(),
            token: Cell::default(),
            panel: RefCell::default(),
            pointer: Cell::new(Pointer::new(Instant::now())),
            keyboard: RefCell::default(),
            contact: Cell::new(Contact::Mouse),
            taps: Cell::default(),
            sending: Cell::default(),
            slept: Cell::new(time_asleep()),
            bus: RefCell::default(),
            players: RefCell::default(),
            chooser: RefCell::default(),
            about: RefCell::default(),
            review: RefCell::default(),
            choosing: Cell::default(),
            left_ready: Cell::default(),
        });

        ui.follow_message();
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
                if changes_tap(tap, ui.panel.borrow().pressed()) {
                    ui.send(Event::Tap(tap, now));
                }
                ui.follow_drag(tap, event);
            }
            match input::other_click(event) {
                Some((gdk::BUTTON_SECONDARY, at)) => ui.edit_at(at),
                Some((gdk::BUTTON_MIDDLE, at)) => ui.hide_at(at),
                _ => {}
            }
            glib::Propagation::Proceed
        });
        ui.window.add_controller(contacts);
        // GTK doesn't pass the pointer's arrival to the controller above.
        let arrivals = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(&ui);
        arrivals.connect_leave(move |_| {
            if let Some(ui) = weak.upgrade() {
                ui.light(None);
            }
        });
        let weak = Rc::downgrade(&ui);
        arrivals.connect_enter(move |_, x, y| {
            if let Some(ui) = weak.upgrade() {
                ui.notice_sleep();
                ui.update_pointer(Pointer::moved);
                // It may stop right where it arrives.
                if ui.floating && ui.drag.get().is_none() && ui.pointer.get().is_known() {
                    let (left, top) = ui.window.surface_transform();
                    ui.light(ui.any_tile_at(x + left, y + top));
                }
            }
        });
        ui.window.add_controller(arrivals);
        let weak = Rc::downgrade(&ui);
        ui.window.connect_realize(move |window| {
            let Some(surface) = window.surface() else { return };
            if let Some(clock) = window.frame_clock() {
                let weak = weak.clone();
                clock.connect_after_paint(move |_| {
                    if let Some(ui) = weak.upgrade() {
                        ui.drag_shown();
                    }
                });
            }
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
                ui.stop_drag();
                ui.light(None);
                ui.send(Event::Unmapped);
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
        ui.resize();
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

    /// Puts PointSlate's icon into the desktop's tray, and keeps it there. This runs for as long as PointSlate does.
    async fn join_tray(self: Rc<Self>) {
        let tell = |wish| {
            if let Some(ui) = UI.with_borrow(Clone::clone) {
                // Not the name of a panel, which is the user's own words.
                println!("tray: {}", if let Wish::Use(_) = wish { "Use".to_owned() } else { format!("{wish:?}") });
                #[cfg(windows)]
                if matches!(wish, Wish::Toggle | Wish::Use(_)) {
                    ui.give_keyboard_back();
                }
                match wish {
                    Wish::Toggle => {
                        let hidden = ui.panel.borrow().hidden();
                        ui.set_shown(hidden);
                    }
                    Wish::Use(name) => ui.use_panel(&name),
                    Wish::Edit => ui.open_editor(),
                    Wish::About => ui.open_about(),
                    Wish::Quit => ui.quit(),
                }
            }
        };
        let token = |token: String| {
            if let Some(ui) = UI.with_borrow(Clone::clone) {
                ui.token.set(Some(token).filter(|token| !token.is_empty()));
            }
        };
        let shown = self.in_tray();
        Tray::join(shown, tell, token, move |tray| {
            self.tray.replace(Some(tray));
            // Something may have changed while that took place.
            self.draw();
        })
        .await;
    }

    /// What the tray icon's menu shows.
    fn in_tray(&self) -> menu::Shown {
        let stored = self.stored.borrow();
        let panels = stored.panels().iter().map(|panel| panel.name().to_owned()).collect();
        menu::Shown { hidden: self.panel.borrow().hidden(), panels, active: stored.active() }
    }

    /// Shows the panel or takes it off the screen. It comes back where it was.
    fn set_shown(self: &Rc<Self>, shown: bool) {
        if shown != self.panel.borrow().hidden() {
            return;
        }
        self.stop_drag();
        self.send(if shown { Event::Show } else { Event::Hide });
        self.hush();
        if shown {
            self.place();
        }
        if shown && self.floating {
            floating::show(&self.window);
        } else {
            self.window.set_visible(shown);
        }
        println!("panel: {}", if shown { "shown" } else { "hidden" });
    }

    /// The panel was clicked with the middle button, on one of its buttons or anywhere else: that hides it.
    fn hide_at(self: &Rc<Self>, at: (f64, f64)) {
        // An ordinary window stays: there may be no tray icon that brings it back.
        if !self.floating || !self.is_clicked(at) || self.panel.borrow().pressed().is_some() {
            return;
        }
        // GTK can't have the window taken away while it handles the release.
        let ui = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(ui) = ui.upgrade() {
                ui.set_shown(false);
            }
        });
    }

    /// Whether another mouse button that was let go at this position clicked the panel: not in the middle of a drag, and
    /// not if it was let go somewhere else.
    fn is_clicked(&self, (x, y): (f64, f64)) -> bool {
        let (width, height) = self.spot.borrow().panel;
        let inside = (0.0..f64::from(width)).contains(&x) && (0.0..f64::from(height)).contains(&y);
        inside && self.drag.get().is_none()
    }

    /// The desktop takes keys while the screen is locked too, and gives them to the lock screen. So the panel has to
    /// stop by itself.
    fn follow_lock(self: &Rc<Self>, locked: bool) {
        println!("screen: {}", if locked { "locked" } else { "unlocked" });
        self.send(if locked { Event::Suspend } else { Event::Resume });
    }

    /// Ends a tap that the computer slept through: its release can come hours after its press. Nothing reports sleep to a
    /// sandboxed app, and the screen isn't always locked then.
    fn notice_sleep(self: &Rc<Self>) {
        let asleep = time_asleep();
        if asleep < self.slept.replace(asleep) + Duration::from_millis(100) {
            return;
        }
        println!("the computer was asleep");
        self.send(Event::Suspend);
        self.send(Event::Resume);
    }

    fn update_pointer(&self, change: fn(&mut Pointer, Instant)) {
        let mut pointer = self.pointer.get();
        change(&mut pointer, Instant::now());
        self.pointer.set(pointer);
        if !pointer.is_known() {
            self.light(None);
        }
    }

    /// Makes the button under the mouse lighter, and the one from before like the others again.
    fn light(&self, tile: Option<Tile>) {
        if self.lit.replace(tile) != tile {
            for (index, view) in self.tiles.borrow().iter().enumerate() {
                view.light(tile == Some(Tile(index as u8)));
            }
        }
    }

    /// Returns false for a mouse press at a position that may be wrong. It must reach neither the tiles nor the buttons.
    fn trust(&self, event: &gdk::Event) -> bool {
        if event.event_type() == gdk::EventType::MotionNotify {
            self.update_pointer(Pointer::moved);
        }
        event.event_type() != gdk::EventType::ButtonPress || self.pointer.get().is_known()
    }

    /// What is at a position on the panel's surface, and everything that this is in.
    fn widgets_at(&self, x: f64, y: f64) -> impl Iterator<Item = gtk::Widget> {
        let (left, top) = self.window.surface_transform();
        std::iter::successors(self.window.pick(x - left, y - top, gtk::PickFlags::DEFAULT), gtk::Widget::parent)
    }

    /// The tile at a position on the panel's surface that can be tapped. The button that drags the panel isn't one: it is like
    /// the space around the buttons.
    fn tile_at(&self, x: f64, y: f64) -> Option<Tile> {
        self.any_tile_at(x, y).filter(|&tile| !self.drags(tile))
    }

    fn drags(&self, tile: Tile) -> bool {
        self.profile.borrow().buttons()[usize::from(tile.0)].action == Action::Move
    }

    fn any_tile_at(&self, x: f64, y: f64) -> Option<Tile> {
        for found in self.widgets_at(x, y) {
            if let Some(index) = self.tiles.borrow().iter().position(|tile| found == tile.root) {
                return Some(Tile(index as u8));
            }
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
            self.hush();
        }
        if before == Mode::Ready && next.mode() != Mode::Ready {
            self.left_ready.set(self.left_ready.get().wrapping_add(1));
        }
        self.panel.replace(next);
        for effect in effects {
            self.perform(effect);
        }
        self.draw();
    }

    fn perform(self: &Rc<Self>, effect: Effect) {
        let result = match effect {
            Effect::RequestAccess(session) => {
                glib::spawn_future_local(self.clone().request_access(session));
                return;
            }
            Effect::Explain(_) => {
                // The window says what the panel needs, and asks for it.
                self.log_tap("Nothing was sent: there is no keyboard access.");
                self.open_setup(None);
                return;
            }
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
                // No tap reaches one: see `tile_at`.
                Action::Move => {
                    self.send(Event::Done(job));
                    "This button only drags the slate.".to_owned()
                }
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
                        ui.finish(format!(
                            "Your desktop didn't confirm {chord}. Check the app. The next press on the slate asks for the keyboard again."
                        ));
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

    /// Says how a tap ended, if it didn't do what its button says.
    fn finish(self: &Rc<Self>, result: String) {
        self.log_tap(&result);
        self.answer(&result);
    }

    /// The same for one that did.
    fn done(&self, result: &str) {
        self.log_tap(result);
        self.hush();
    }

    fn log_tap(&self, result: &str) {
        self.taps.set(self.taps.get() + 1);
        let by = if self.contact.get() == Contact::Mouse { "Mouse" } else { "Touch" };
        println!("tap {} by={by}: {result}", self.taps.get());
    }

    fn draw(&self) {
        if let Some(tray) = &*self.tray.borrow() {
            tray.show(self.in_tray());
        }
        let panel = self.panel.borrow();
        let mode = panel.mode();
        // The panel must never cover the desktop's question, or the window that explains it: "Deny" could be under it.
        let asking = panel.is_asking() || self.setup_window().is_some();
        // Nor the desktop's window for choosing a file. PointSlate's own windows it can cover: the user drags it out of
        // the way, and it stays above all windows while they do.
        let above = !asking && !self.choosing.get();
        if self.floating && self.above.replace(above) != above {
            floating::raise(&self.window, above);
        }

        let off = !matches!(mode, Mode::Ready | Mode::Preview);
        let keyboard = self.keyboard.borrow().as_ref().map(|(_, keyboard)| keyboard.clone());
        let (tiles, profile) = (self.tiles.borrow(), self.profile.borrow());
        let player = self.media_hint();
        for (index, (tile, button)) in tiles.iter().zip(profile.buttons()).enumerate() {
            let trouble = match button.action {
                Action::Chord(chord) => keyboard.as_ref().and_then(|keyboard| keyboard.layout_problem(chord)).map(Trouble::Blocked),
                Action::Media(_) => player.clone().err(),
                Action::Move => None,
            };
            let pressed = panel.pressed() == Some(Tile(index as u8));
            tile.draw(button, off, pressed, trouble.as_ref(), player.as_deref().ok());
        }
    }
}

/// What is wrong with the saved file, in a sentence.
fn cant_read(why: Unreadable) -> &'static str {
    match why {
        Unreadable::Damaged => "The file with your saved slate is damaged.",
        Unreadable::Newer => "The file with your saved slate was written by a newer version of PointSlate.",
        Unreadable::NoAccess => "The file with your saved slate can't be opened.",
    }
}

fn maybe_sent(chord: Chord) -> String {
    format!("{chord} may have been sent. Check the app. The next press on the slate asks for the keyboard again.")
}

/// How long the computer has been asleep since it started.
#[cfg(windows)]
use pointslate_windows::system::asleep as time_asleep;

/// How long the computer has been asleep since it started: one clock stops then, and the other doesn't.
#[cfg(target_os = "linux")]
fn time_asleep() -> Duration {
    use rustix::time::{ClockId, clock_gettime};
    let read = |clock| Duration::try_from(clock_gettime(clock)).unwrap_or_default();
    // The difference comes out a little too large, by the time between the two readings: microseconds, normally.
    let awake = read(ClockId::Monotonic);
    read(ClockId::Boottime).saturating_sub(awake)
}

/// Motion can only cancel a press. Still pass every move to follow_drag for resizing and cursor changes.
fn changes_tap(event: tap::Event, pressed: Option<Tile>) -> bool {
    match event {
        tap::Event::Move(_, over) => pressed.is_some() && over != pressed,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skipping_motion_preserves_the_tap_and_its_effects() {
        use tap::Event::{Move, Press, Release};
        let mouse = Contact::Mouse;
        let tile = Some(Tile(0));
        let mut panel = Panel::default();
        let mut forwarded = 0;
        for event in [
            Move(mouse, tile),
            Press(mouse, tile),
            Move(mouse, tile),
            Move(Contact::Touch(2), None),
            Move(mouse, Some(Tile(1))),
            Move(mouse, tile),
            Release(mouse, tile),
        ] {
            let input = Event::Tap(event, Time(100));
            let expected = panel::update(panel.clone(), input);
            let actual = if changes_tap(event, panel.pressed()) {
                forwarded += 1;
                panel::update(panel, input)
            } else {
                (panel, Vec::new())
            };
            assert_eq!(actual, expected);
            panel = actual.0;
        }
        assert_eq!(forwarded, 4);
    }
}
