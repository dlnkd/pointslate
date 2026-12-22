//! The floating panel, and the setup and editor windows. The rules for what may act are in pointslate_core::panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use ashpd::WindowIdentifier;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use pointslate_core::panel::{self, Effect, Event, Job, Mode, Panel, Session};
use pointslate_core::placement::{MARGIN, Placement, Shown, Size, TASKBAR};
use pointslate_core::profile::{Action, Button, COLUMNS, Chord, Profile, ROWS};
use pointslate_core::store::{self as saving, Expected, Loaded, Refused, Saved, Unreadable};
use pointslate_core::tap::{Contact, Tile, Time};

use crate::arrange::{Choice, Controls};
use crate::editor::TileEditor;
use crate::icon::{self, Picture};
use crate::input::{self, Pointer};
use crate::keyboard::{Keyboard, Notice, Outcome, Refusal};
use crate::panels::Folder;
use crate::store;
use crate::tile::{TileView, Trouble};

/// How long the desktop may take to confirm a shortcut. It normally takes a few milliseconds.
const ANSWER: Duration = Duration::from_secs(1);

/// The width of the setup and editor windows, unless their text needs more, and the space around what is in them.
const DIALOG: i32 = 440;
const DIALOG_MARGIN: i32 = 24;
/// About the height of the smaller of these windows, for as long as their real size isn't known.
const EDITOR_HEIGHT: i32 = 380;

/// The answer to a tap on a media button. They come with P17.
const NO_MEDIA: &str = "PointSlate can't control media players yet. Nothing was sent.";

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
}

struct Ui {
    app: gtk::Application,
    window: gtk::ApplicationWindow,
    /// Whether the panel is above the other windows and never takes the keyboard. Otherwise it is an ordinary window,
    /// only for preview.
    floating: bool,
    /// Why this desktop can't give keyboard access, if it can't. The panel's rules know whether, and this is the reason.
    unsupported: RefCell<Option<String>>,
    /// Whether the panel is the Browser example, unchanged. Preview then says what its shortcuts do in Firefox.
    example: Cell<bool>,
    header: gtk::Box,
    body: gtk::Box,
    slate: gtk::Box,
    status: gtk::Button,
    status_icon: Picture,
    status_text: gtk::Label,
    edit_text: gtk::Label,
    grid: gtk::Grid,
    /// The panel in use. Only saving in the editor replaces it.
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
}

/// The window that explains keyboard access before the desktop asks for it.
struct Setup {
    window: gtk::ApplicationWindow,
    text: gtk::Label,
    later: gtk::Button,
    enable: gtk::Button,
    /// Why the last request failed.
    problem: RefCell<Option<String>>,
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

/// An ordinary window with a draft of the panel.
struct TilesWindow {
    window: gtk::ApplicationWindow,
    editor: Rc<TileEditor>,
}

/// An ordinary window that has where the panel goes.
struct Editor {
    window: gtk::ApplicationWindow,
    controls: Controls,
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
        match setup {
            _ if collapsed => ui.send(Event::Expand),
            Some(setup) => setup.present(),
            None if ui.floating => ui.open_placement(),
            None => ui.window.present(),
        }
        return;
    }
    // Without layer shell the panel would take the focus from the app it is meant to control. Only Wayland can have it.
    let wayland = gdk::Display::default().is_some_and(|display| display.backend().is_wayland());
    let ui = Ui::new(app, wayland && gtk4_layer_shell::is_supported());
    UI.set(Some(ui.clone()));
    ui.window.present();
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

/// A button for the panel. A floating panel never has the keyboard focus, so nothing on it can be focused either.
fn panel_button(content: &impl IsA<gtk::Widget>, name: &str) -> gtk::Button {
    let button = gtk::Button::builder().child(content).focusable(false).build();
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
    let mut free: Vec<_> = (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| (column, row))).collect();
    let tiles = profile.buttons().iter().map(|button| {
        let (column, row, cells) = (button.slot.column(), button.slot.row(), button.span.cells());
        free.retain(|&(x, y)| y != row || !(column..column + cells).contains(&x));
        let tile = TileView::new(button);
        grid.attach(&tile.root, column.into(), row.into(), cells.into(), 1);
        tile
    });
    let tiles = tiles.collect();
    for (column, row) in free {
        grid.attach(&gtk::Box::builder().css_classes(["free"]).build(), column.into(), row.into(), 1, 1);
    }
    tiles
}

/// An ordinary window, with its buttons at the bottom right.
fn dialog(app: &gtk::Application, title: &str, parts: &[&gtk::Widget], buttons: &[&gtk::Button]) -> gtk::ApplicationWindow {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_halign(gtk::Align::End);
    row.set_valign(gtk::Align::End);
    row.set_vexpand(true);
    for button in buttons {
        row.append(*button);
    }
    let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
    content.set_margin_top(DIALOG_MARGIN);
    content.set_margin_bottom(DIALOG_MARGIN);
    content.set_margin_start(DIALOG_MARGIN);
    content.set_margin_end(DIALOG_MARGIN);
    for part in parts {
        content.append(*part);
    }
    content.append(&row);
    gtk::ApplicationWindow::builder().application(app).title(title).default_width(DIALOG).child(&content).build()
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
            Loaded::Fresh => (Saved::new(Profile::browser()), None, None),
            Loaded::Saved(saved) => (saved.clone(), Some(saved), None),
            // Not the unreadable file, but the last one that was good, or else the panel that everybody starts with.
            Loaded::Unreadable { why, backup: Some(backup) } => (backup, None, Some((why, StandIn::Backup))),
            Loaded::Unreadable { why, backup: None } => (Saved::new(Profile::browser()), None, Some((why, StandIn::Start))),
        };
        println!(
            "panels: revision {}{}",
            stored.revision,
            if unreadable.is_some() { ", in place of a file that can't be read" } else { "" }
        );
        let profile = stored.panel().clone();
        let grip = panel_button(&dots(), "Collapse or restore the panel");
        // It gets the space that the buttons leave, and can't make the panel wider.
        let name = gtk::Label::builder()
            .label(profile.name())
            .css_classes(["title"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .hexpand(true)
            .xalign(0.0)
            .build();
        let (status_icon, status_text) = (Picture::new(16, icon::EYE), gtk::Label::new(None));
        let status = panel_button(&icon_and_text(&status_icon, &status_text), "");
        status.add_css_class("status");
        let edit_text = gtk::Label::new(Some("Edit"));
        let edit = panel_button(&icon_and_text(&Picture::new(16, icon::PENCIL), &edit_text), "Edit this panel");
        edit.add_css_class("edit");
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        header.append(&grip);
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        controls.set_hexpand(true);
        controls.append(&name);
        controls.append(&status);
        controls.append(&edit);
        header.append(&controls);

        let grid = gtk::Grid::builder().column_homogeneous(true).row_homogeneous(true).build();
        let tiles = lay_out(&profile, &grid);
        // Two lines, always, so that the panel keeps its size.
        let note = gtk::Label::builder().css_classes(["note"]).wrap(true).lines(2).max_width_chars(1).valign(gtk::Align::Center).build();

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
            example: Cell::new(profile == Profile::browser()),
            header,
            body: controls,
            slate,
            status,
            status_icon,
            status_text,
            edit_text,
            grid,
            profile: RefCell::new(profile),
            folder,
            stored: RefCell::new(stored),
            known: RefCell::new(known),
            unreadable: Cell::new(unreadable),
            tiles: RefCell::new(tiles),
            title: name,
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
        });

        let on = |button: &gtk::Button, act: fn(&Rc<Self>)| {
            let ui = Rc::downgrade(&ui);
            button.connect_clicked(move |_| {
                if let Some(ui) = ui.upgrade() {
                    act(&ui);
                }
            });
        };
        on(&grip, |ui| {
            let collapsed = ui.panel.borrow().collapsed();
            ui.send(if collapsed { Event::Expand } else { Event::Collapse });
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

    /// A screen came, went, turned or changed its size. Arming and a tap in progress end at once: other tiles may be
    /// under the pointer now, and the desktop may have moved the windows. Where the panel goes is decided afterwards.
    fn screens_changed(self: &Rc<Self>) {
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        self.update_pointer(Pointer::resized);
        self.send(Event::Replaced);
        self.say_screen_changed(was_ready);
        self.place_soon();
    }

    fn follow_screens(self: &Rc<Self>, monitors: &gio::ListModel, position: u32, added: u32) {
        for monitor in (position..position + added).filter_map(|n| monitors.item(n).and_downcast::<gdk::Monitor>()) {
            let changed = |weak: std::rc::Weak<Self>| {
                move |_: &gdk::Monitor| {
                    if let Some(ui) = weak.upgrade() {
                        ui.screens_changed();
                    }
                }
            };
            monitor.connect_geometry_notify(changed(Rc::downgrade(self)));
            monitor.connect_connector_notify(changed(Rc::downgrade(self)));
        }
    }

    /// The screens that there are now.
    fn screens(&self) -> Vec<gdk::Monitor> {
        let monitors = gtk::prelude::WidgetExt::display(&self.window).monitors();
        monitors.iter::<gdk::Monitor>().flatten().filter(|monitor| monitor.is_valid() && monitor.connector().is_some()).collect()
    }

    /// Several things change at once when a screen does. This waits for all of them.
    fn place_soon(self: &Rc<Self>) {
        if !self.placing.replace(true) {
            let ui = Rc::downgrade(self);
            glib::idle_add_local_once(move || {
                if let Some(ui) = ui.upgrade() {
                    ui.placing.set(false);
                    ui.place();
                }
            });
        }
    }

    /// Puts the panel where it belongs on the screens that there are now, as large as it can be there. If that changes
    /// anything, a tap in progress and arming end, because other tiles may be under the pointer now.
    fn place(self: &Rc<Self>) {
        if !self.floating {
            // The desktop decides where an ordinary window is.
            return;
        }
        let placement = self.placement.borrow().clone();
        let screens = self.screens();
        let chosen = placement.screen.and_then(|name| screens.into_iter().find(|screen| screen.connector().is_some_and(|c| c == name)));
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        if self.window.monitor() != chosen {
            // This takes the panel off the screen for a moment.
            self.window.set_monitor(chosen.as_ref());
        }
        let mut moved = false;
        let (top, left) = (placement.corner.is_top(), placement.corner.is_left());
        for (edge, wanted) in [(Edge::Top, top), (Edge::Bottom, !top), (Edge::Left, left), (Edge::Right, !left)] {
            if self.window.is_anchor(edge) != wanted {
                self.window.set_anchor(edge, wanted);
                moved = true;
            }
        }
        let screen = chosen.or_else(|| {
            let surface = self.window.surface()?;
            gtk::prelude::WidgetExt::display(&self.window).monitor_at_surface(&surface).filter(gdk::Monitor::is_valid)
        });
        let screen = screen.map(|screen| {
            let area = screen.geometry();
            (screen.connector().unwrap_or_default().into(), area.width(), area.height())
        });
        let size = screen.as_ref().map_or(placement.size, |&(_, width, height)| placement.size.fit((width, height)));
        let spot = Spot { size, screen };
        let before = self.spot.replace(spot.clone());
        if spot != before || moved {
            println!("panel: {} {} on {:?}", placement.corner.name(), size.name(), spot.screen);
            if size != before.size {
                self.resize(size);
            }
            // A new place is like a new size: the pointer may be over something else now.
            self.update_pointer(Pointer::resized);
            self.send(Event::Replaced);
            self.say_screen_changed(was_ready);
        }
        self.show_placement();
        self.draw();
    }

    fn resize(&self, size: Size) {
        for &other in Size::ALL {
            if other == size { self.slate.add_css_class(other.name()) } else { self.slate.remove_css_class(other.name()) }
        }
        let gap = size.gap();
        for part in [&self.slate, &self.header, &self.body] {
            part.set_spacing(gap);
        }
        self.grid.set_row_spacing(gap as u32);
        self.grid.set_column_spacing(gap as u32);
        self.edit_text.set_visible(size != Size::Compact);
        for tile in &*self.tiles.borrow() {
            tile.resize(size);
        }
    }

    fn say_screen_changed(&self, was_ready: bool) {
        if was_ready && self.panel.borrow().mode() == Mode::Paused {
            self.result.replace(Some("Paused, because the screen changed.".to_owned()));
            self.draw();
        }
    }

    /// Changes the placement and remembers it.
    fn arrange(self: &Rc<Self>, change: impl FnOnce(&mut Placement)) {
        let mut placement = self.placement.borrow().clone();
        change(&mut placement);
        if *self.placement.borrow() == placement {
            return;
        }
        let saved = store::save(&placement);
        if let Err(error) = &saved {
            println!("placement: can't save it: {error}");
        }
        self.unsaved.set(saved.is_err());
        self.placement.replace(placement);
        self.place();
    }

    /// Updates the controls in the editor window.
    fn show_placement(&self) {
        if let Some(editor) = &*self.editor.borrow() {
            let text = |text: Option<glib::GString>| text.map(String::from).unwrap_or_default();
            let screens: Vec<_> = self.screens().iter().map(|screen| (text(screen.connector()), text(screen.description()))).collect();
            let problem = self.unsaved.get().then_some("This couldn't be saved, so it only counts until you quit.");
            editor.controls.show(&self.placement.borrow(), self.spot.borrow().size, &screens, problem);
        }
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
            self.result.replace(Some(why.to_owned()));
            self.draw();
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
            self.result.replace(Some("Paused, because the computer was asleep.".to_owned()));
            self.draw();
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
                Action::Media(_) => NO_MEDIA.to_owned(),
            },
            Effect::Busy(_) => "Still sending the last one. This tap was ignored.".to_owned(),
            Effect::Activate(tile, session, job) => match self.button(tile).action {
                Action::Chord(chord) => match self.activate(chord, session, job) {
                    Some(result) => result,
                    None => return,
                },
                Action::Media(_) => {
                    self.send(Event::Done(job));
                    NO_MEDIA.to_owned()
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
        self.result.replace(Some(result));
        self.draw();
    }

    /// Asks for keyboard access, and uses it until it ends.
    async fn request_access(self: Rc<Self>, session: Session) {
        println!("access requested");
        let window = self.setup.borrow().as_ref().map(|setup| setup.window.clone());
        let parent = match window {
            Some(window) => WindowIdentifier::from_native(&window).await,
            None => None,
        };
        let (keyboard, closed) = match Keyboard::open(parent).await {
            Ok(opened) => opened,
            Err(refusal) => {
                println!("access refused: {refusal:?}");
                self.no_access.set(REFUSED);
                self.send(Event::Refused(session));
                if refusal == Refusal::Unsupported {
                    // The desktop lost it between the check and the question. The window says so by itself then.
                    self.unsupported.replace(Some(refusal.to_string()));
                    self.send(Event::Support(false));
                    self.open_setup(None);
                } else {
                    self.open_setup(Some(format!("{refusal}\n\n{STILL}")));
                }
                return;
            }
        };
        if let Some((group, names, held)) = self.layout_in_use().await {
            keyboard.hint(group, &names, held);
            // The setup window has the keyboard now.
            keyboard.test_reports().await;
        }
        self.send(Event::Granted(session));
        if !self.panel.borrow().has_access(session) {
            // Nobody is waiting for it any more.
            keyboard.close().await;
            return;
        }
        println!("access granted");
        let keyboard = Rc::new(keyboard);
        self.keyboard.replace(Some((session, keyboard.clone())));
        if let Some(setup) = self.setup.take() {
            setup.window.destroy();
        }
        self.draw();
        let ui = Rc::downgrade(&self);
        drop(self);
        let notify = |notice| {
            if let Some(ui) = ui.upgrade() {
                ui.hear(session, notice);
            }
        };
        keyboard.watch(closed, notify).await;
    }

    /// Passes on what the desktop said about the keyboard.
    fn hear(self: &Rc<Self>, session: Session, notice: Notice) {
        if !matches!(notice, Notice::Done(_)) {
            println!("keyboard: {notice:?}");
        }
        match notice {
            Notice::Stalled => self.send(Event::Stalled(session)),
            Notice::LayoutChanged => {
                self.result.take();
                self.send(Event::LayoutChanged(session));
            }
            Notice::Done(job) => {
                self.send(Event::Done(job));
                if let Some((_, chord)) = self.sending.take().filter(|&(sent, _)| sent == job) {
                    self.finish(format!("Sent {chord}."));
                }
            }
            // Unless it was ended from here, and that already said why.
            Notice::Lost if self.keyboard_of(session).is_some() => {
                self.end_access(session);
                match self.sending.take() {
                    Some((_, chord)) => self.finish(maybe_sent(chord)),
                    None => self.draw(),
                }
            }
            Notice::Lost => {}
        }
    }

    /// The keyboard layout in use, the names of all of them, and whether a modifier is held. Wayland only tells the window that has the keyboard, so
    /// this works while the setup window has it: it gets it back when the desktop's dialog closes.
    async fn layout_in_use(&self) -> Option<(u32, Vec<String>, bool)> {
        let window = self.setup.borrow().as_ref()?.window.clone();
        for _ in 0..25 {
            if window.is_active() {
                let keyboard = gtk::prelude::WidgetExt::display(&window).default_seat()?.keyboard()?;
                let names = keyboard.layout_names().iter().map(ToString::to_string).collect();
                let held = !(keyboard.modifier_state() - gdk::ModifierType::LOCK_MASK).is_empty();
                return Some((keyboard.active_layout_index().try_into().ok()?, names, held));
            }
            glib::timeout_future(std::time::Duration::from_millis(20)).await;
        }
        None
    }

    /// The keyboard, if it still belongs to this session.
    fn keyboard_of(&self, session: Session) -> Option<Rc<Keyboard>> {
        self.keyboard.borrow().as_ref().filter(|(owner, _)| *owner == session).map(|(_, keyboard)| keyboard.clone())
    }

    fn end_access(self: &Rc<Self>, session: Session) {
        if let Some(keyboard) = self.keyboard_of(session) {
            self.keyboard.take();
            self.no_access.set(ENDED);
            keyboard.hang_up();
            glib::spawn_future_local(async move { keyboard.close().await });
        }
        self.send(Event::Lost(session));
    }

    /// Finds out whether this desktop can give keyboard access, without asking the user anything, and returns that.
    async fn check_support(self: Rc<Self>) -> bool {
        if !self.floating {
            return false;
        }
        let problem = Keyboard::support().await.err().map(|refusal| refusal.to_string());
        let supported = problem.is_none();
        println!("support: {}", if supported { "yes" } else { "no" });
        self.unsupported.replace(problem);
        if self.panel.borrow().is_supported() != supported {
            self.send(Event::Support(supported));
        }
        self.refresh_setup();
        supported
    }

    /// The user pressed the setup window's button. Asks for keyboard access, if this desktop can give it now and the
    /// window said so. If it can't, the window says why. If it can only now, the window explains first, and asks on
    /// the next press.
    fn enable(self: &Rc<Self>) {
        let ui = self.clone();
        let window = self.setup.borrow().as_ref().map(|setup| setup.window.clone());
        let explained = self.panel.borrow().is_supported();
        glib::spawn_future_local(async move {
            let supported = ui.clone().check_support().await;
            // The check can take a while. If the user closed the window meanwhile, they no longer want to be asked.
            let waiting = ui.setup.borrow().as_ref().map(|setup| setup.window.clone()) == window;
            if supported && explained && waiting {
                if let Some(setup) = &*ui.setup.borrow() {
                    setup.problem.take();
                }
                ui.send(Event::Enable);
                ui.refresh_setup();
            }
        });
    }

    /// Opens the setup window, or raises it. `problem` says why the last request failed.
    fn open_setup(self: &Rc<Self>, problem: Option<String>) {
        if self.setup.borrow().is_none() {
            let text = gtk::Label::builder().wrap(true).xalign(0.0).max_width_chars(52).build();
            let later = gtk::Button::new();
            let enable = gtk::Button::new();
            let window = dialog(&self.app, "Set up shortcuts", &[text.upcast_ref()], &[&later, &enable]);
            let closing = window.clone();
            later.connect_clicked(move |_| closing.close());
            let ui = Rc::downgrade(self);
            enable.connect_clicked(move |button| {
                if let Some(ui) = ui.upgrade() {
                    button.set_sensitive(false);
                    ui.enable();
                }
            });
            let ui = Rc::downgrade(self);
            window.connect_close_request(move |_| {
                if let Some(ui) = ui.upgrade() {
                    ui.setup.take();
                    ui.draw();
                }
                glib::Propagation::Proceed
            });
            self.setup.replace(Some(Setup { window, text, later, enable, problem: RefCell::default() }));
            self.draw();
        }
        // The user opened it. What the desktop can do may have changed since the last look.
        if problem.is_none() {
            let ui = self.clone();
            glib::spawn_future_local(async move {
                ui.check_support().await;
            });
        }
        let window = {
            let setup = self.setup.borrow();
            let setup = setup.as_ref().expect("it was just opened");
            setup.problem.replace(problem);
            setup.window.clone()
        };
        self.refresh_setup();
        window.present();
    }

    /// Says in the setup window, if it is open, what stands between the user and the shortcuts.
    fn refresh_setup(&self) {
        let setup = self.setup.borrow();
        let Some(setup) = setup.as_ref() else { return };
        let asking = self.panel.borrow().is_asking();
        let (text, again) = match (&*self.unsupported.borrow(), &*setup.problem.borrow()) {
            (Some(reason), _) => (format!("{reason}\n\n{STILL}"), true),
            (None, Some(problem)) => (problem.clone(), true),
            (None, None) => (RATIONALE.to_owned(), false),
        };
        setup.text.set_label(&text);
        setup.enable.set_label(if again { "Try again" } else { "Enable shortcuts" });
        setup.enable.set_sensitive(!asking);
        // Where the panel can't float, no desktop setting changes that while PointSlate runs.
        setup.enable.set_visible(self.floating);
        setup.later.set_label(if self.floating { "Not now" } else { "Close" });
    }

    fn draw(&self) {
        let panel = self.panel.borrow();
        let (mode, collapsed) = (panel.mode(), panel.collapsed());
        self.body.set_visible(!collapsed);
        self.grid.set_visible(!collapsed);
        self.note.set_visible(!collapsed);
        if collapsed {
            self.slate.add_css_class("handle")
        } else {
            self.slate.remove_css_class("handle")
        }

        // The panel must never cover the desktop's question, or the window that explains it: "Deny" could be under it.
        let asking = panel.is_asking() || self.setup.borrow().is_some();
        // Plasma puts the editor window in the middle of the screen. Where the panel would cover more of it than its
        // margin, the panel goes behind it too. That is behind all other windows, so not where there is room for both.
        let spot = self.spot.borrow();
        let placement = self.editor.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window.clone()));
        let tiles_window = self.tiles_window.try_borrow().ok().and_then(|open| open.as_ref().map(|open| open.window.clone()));
        // As wide as the wider one and as high as the higher one, if both are open.
        let sizes = [placement, tiles_window].into_iter().flatten().map(|window| (window.width(), window.height()));
        let editor = sizes.reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)));
        // Until the window has its size, these are close.
        let (editor_width, editor_height) = editor.filter(|&(width, height)| width > 0 && height > 0).unwrap_or((DIALOG, EDITOR_HEIGHT));
        let covers = !collapsed
            && spot.screen.as_ref().is_some_and(|&(_, width, height)| {
                let (panel_width, panel_height) = spot.size.panel();
                let beside = (width - editor_width) / 2 + DIALOG_MARGIN;
                let above = (height - TASKBAR - editor_height) / 2 + DIALOG_MARGIN;
                MARGIN + panel_width > beside && MARGIN + panel_height > above
            });
        let layer = if asking || covers && mode == Mode::Editing { Layer::Bottom } else { Layer::Top };
        if self.floating && self.window.layer() != layer {
            self.window.set_layer(layer);
        }

        let (icon, label, name) = match mode {
            Mode::Preview if !panel.is_supported() => (icon::EYE, "Preview only", "Preview only. Shortcuts can't be used here"),
            Mode::Preview => (icon::EYE, "Preview · Enable", "Preview only. Enable shortcuts"),
            Mode::Requesting => (icon::CLOCK, "Waiting…", "Waiting for your answer to the desktop's question"),
            Mode::Paused => (icon::PAUSE, "Paused · Arm", "Paused. Arm the panel"),
            Mode::Ready => (icon::CHECK, "Ready", "Ready. Pause the panel"),
            Mode::Editing => (icon::PENCIL, "Editing", "Paused while the editor is open"),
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
            Mode::Editing => "Paused while the editor is open.",
            Mode::Suspended => "Paused while the screen is locked.",
        };
        // Until the user has done something about a saved file that can't be read, the panel says so in every mode.
        let note =
            if self.unreadable.get().is_some() { "Your saved panel can't be read. Press Edit to see what can be done." } else { note };
        self.note.set_label(self.result.borrow().as_deref().unwrap_or(note));
        let off = !matches!(mode, Mode::Ready | Mode::Preview);
        let keyboard = self.keyboard.borrow().as_ref().map(|(_, keyboard)| keyboard.clone());
        let (tiles, profile) = (self.tiles.borrow(), self.profile.borrow());
        for (index, (tile, button)) in tiles.iter().zip(profile.buttons()).enumerate() {
            let trouble = match button.action {
                Action::Chord(chord) => keyboard.as_ref().and_then(|keyboard| keyboard.layout_problem(chord)).map(Trouble::Blocked),
                Action::Media(_) => Some(Trouble::Unavailable),
            };
            tile.draw(button, off, panel.pressed() == Some(Tile(index as u8)), trouble.as_ref(), spot.size);
        }
    }

    /// Opens the editor, an ordinary window that takes the keyboard focus, or raises it. It works on a draft, which only
    /// becomes the panel when it is saved.
    fn open_editor(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        if let Some(open) = &*self.tiles_window.borrow() {
            open.window.present();
            return;
        }
        let placement = gtk::Button::with_mnemonic("_Placement…");
        // An ordinary window is where the desktop puts it.
        placement.set_visible(self.floating);
        // Short, so that the four fit next to each other.
        let quit = gtk::Button::with_mnemonic("_Quit");
        quit.set_tooltip_text(Some("Quit PointSlate"));
        let cancel = gtk::Button::with_mnemonic("_Cancel");
        let save = gtk::Button::with_mnemonic("_Save panel");
        save.add_css_class("suggested-action");
        save.set_sensitive(false);
        let saving = save.clone();
        // While the saved file can't be read, saving what is shown is the way out, also without a change.
        let unreadable = self.unreadable.get();
        let backup = if unreadable.is_none() { saving::backup(&self.folder).map(|saved| saved.panel().clone()) } else { None };
        let editor = TileEditor::new(&self.profile.borrow(), backup, move |editor| {
            saving.set_sensitive((editor.is_changed() || unreadable.is_some()) && editor.result().is_some());
        });
        if let Some((why, shown)) = unreadable {
            let shown = match shown {
                StandIn::Backup => "the one from before the last save",
                StandIn::Start => "the panel that PointSlate starts with",
                StandIn::InUse => "the panel that you were using",
            };
            editor.say(&format!("{} This is {shown}. Save panel puts it in the file's place.", cant_read(why)));
        }
        // On a small screen the window can be smaller than what is in it.
        let scrolled =
            gtk::ScrolledWindow::builder().child(&editor.root).propagate_natural_width(true).propagate_natural_height(true).build();
        let window = dialog(&self.app, "Edit panel", &[scrolled.upcast_ref()], &[&placement, &quit, &cancel, &save]);
        // As high as what is in it, where the screen has room for that.
        window.set_default_size(DIALOG, -1);
        let ui = Rc::downgrade(self);
        placement.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.open_placement();
            }
        });
        let ui = Rc::downgrade(self);
        quit.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.quit();
            }
        });
        let closing = window.clone();
        cancel.connect_clicked(move |_| closing.close());
        // Set once the draft may go: it was saved, or the user said so.
        let done = Rc::new(Cell::new(false));
        let (ui, draft, closing, finished) = (Rc::downgrade(self), Rc::downgrade(&editor), window.clone(), done.clone());
        save.connect_clicked(move |_| {
            if let (Some(ui), Some(editor)) = (ui.upgrade(), draft.upgrade()) {
                ui.save(&closing, &editor, &finished, None);
            }
        });
        let (ui, draft) = (Rc::downgrade(self), Rc::downgrade(&editor));
        window.connect_close_request(move |window| {
            if draft.upgrade().is_some_and(|editor| editor.is_changed()) && !done.get() {
                let question = gtk::AlertDialog::builder()
                    .modal(true)
                    .message("Discard your changes?")
                    .detail("The panel stays as it was.")
                    .buttons(["Keep editing", "Discard"])
                    .cancel_button(0)
                    .default_button(0)
                    .build();
                let (closing, done) = (window.clone(), done.clone());
                question.choose(Some(window), gio::Cancellable::NONE, move |answer| {
                    if answer == Ok(1) {
                        done.set(true);
                        closing.close();
                    }
                });
                return glib::Propagation::Stop;
            }
            if let Some(ui) = ui.upgrade() {
                ui.tiles_window.replace(None);
                ui.window_closed();
            }
            glib::Propagation::Proceed
        });
        self.follow_size(&window);
        self.tiles_window.replace(Some(TilesWindow { window: window.clone(), editor }));
        window.present();
    }

    /// Saves the editor's draft and makes it the panel in use. If the saved file isn't the one that PointSlate last read
    /// or wrote, nothing is written until the user has said what should happen. `answer` is what they said, if they did.
    fn save(self: &Rc<Self>, window: &gtk::ApplicationWindow, editor: &Rc<TileEditor>, done: &Rc<Cell<bool>>, answer: Option<Answer>) {
        // An answer only counts for the draft that the question was about, in the window that is still open.
        let open = self.tiles_window.borrow().as_ref().is_some_and(|open| open.window == *window);
        let Some(profile) = editor.result().filter(|_| open) else { return };
        let known = self.known.borrow().clone();
        let expected = match &answer {
            None => Expected::Known(known.as_ref()),
            Some(Answer::Replace(theirs)) => Expected::Replacing(theirs),
            Some(Answer::OverUnreadable) => Expected::Unreadable,
        };
        let next = self.stored.borrow().with_panel(profile.clone());
        let ask = |message: &str, detail: &str, buttons: &[&str], answered: Box<dyn Fn(i32)>| {
            let question =
                gtk::AlertDialog::builder().modal(true).message(message).detail(detail).cancel_button(0).default_button(0).build();
            question.set_buttons(buttons);
            question.choose(Some(window), gio::Cancellable::NONE, move |answer| answered(answer.unwrap_or(0)));
        };
        let again = |answer: fn(Saved) -> Answer, theirs: Saved| {
            let (ui, window, editor, done) = (self.clone(), window.clone(), editor.clone(), done.clone());
            move || ui.save(&window, &editor, &done, Some(answer(theirs.clone())))
        };
        match saving::commit(&self.folder, expected, &next) {
            Ok(saved) => {
                println!("panels: saved revision {}", saved.revision);
                self.stored.replace(saved.clone());
                self.known.replace(Some(saved));
                self.unreadable.set(None);
                self.take_over(profile);
                done.set(true);
                window.close();
            }
            Err(Refused::Failed(why)) => {
                println!("panels: not saved: {why}");
                editor.say(&format!("Saving didn't work: {why}. Your last saved panel is unchanged, and this draft is still open."));
            }
            Err(Refused::Changed(theirs)) => {
                println!("panels: not saved: the file is another one now, with revision {}", theirs.revision);
                let replace = again(Answer::Replace, (*theirs).clone());
                let (ui, closing, done) = (self.clone(), window.clone(), done.clone());
                ask(
                    "The saved panel has changed",
                    "Its file isn't the one that PointSlate last read or wrote. Nothing was written. \
                     If you replace it, it is kept as the copy from before the last save.",
                    &["Keep editing", "Use the saved one", "Replace it"],
                    Box::new(move |answer| match answer {
                        1 => {
                            let panel = theirs.panel().clone();
                            ui.stored.replace((*theirs).clone());
                            ui.known.replace(Some((*theirs).clone()));
                            ui.unreadable.set(None);
                            ui.take_over(panel);
                            done.set(true);
                            closing.close();
                        }
                        2 => replace(),
                        _ => {}
                    }),
                );
            }
            Err(Refused::Unreadable(why)) => {
                println!("panels: not saved: the file can't be read");
                // If this is news, the panel that is shown is the one that was in use.
                if self.unreadable.get().is_none() {
                    self.unreadable.set(Some((why, StandIn::InUse)));
                    self.known.replace(None);
                    self.draw();
                }
                let replace = again(|_| Answer::OverUnreadable, next.clone());
                ask(
                    "The saved panel can't be read",
                    &format!(
                        "{} Saving puts this draft in its place. The file that can't be read is kept next to it, under another name.",
                        cant_read(why)
                    ),
                    &["Keep editing", "Save anyway"],
                    Box::new(move |answer| {
                        if answer == 1 {
                            replace();
                        }
                    }),
                );
            }
        }
    }

    /// Ends PointSlate. A draft with changes isn't dropped without a question.
    fn quit(self: &Rc<Self>) {
        let open = self.tiles_window.borrow().as_ref().filter(|open| open.editor.is_changed()).map(|open| open.window.clone());
        let Some(window) = open else {
            self.app.quit();
            return;
        };
        window.present();
        let question = gtk::AlertDialog::builder()
            .modal(true)
            .message("Quit without saving?")
            .detail("The panel stays as it was, and your changes are lost.")
            .buttons(["Keep editing", "Quit without saving"])
            .cancel_button(0)
            .default_button(0)
            .build();
        let app = self.app.clone();
        question.choose(Some(&window), gio::Cancellable::NONE, move |answer| {
            if answer == Ok(1) {
                app.quit();
            }
        });
    }

    /// Makes a finished draft the panel in use. It stays paused: the tiles under the pointer may be other ones now.
    fn take_over(self: &Rc<Self>, profile: Profile) {
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let tiles = lay_out(&profile, &self.grid);
        let size = self.spot.borrow().size;
        for tile in &tiles {
            tile.resize(size);
        }
        self.title.set_label(profile.name());
        self.example.set(profile == Profile::browser());
        self.tiles.replace(tiles);
        self.profile.replace(profile);
        self.result.take();
        println!("edit: saved");
        // What is where, for the checks: two ways of arranging have to end in the same panel.
        let profile = self.profile.borrow();
        let mut places: Vec<_> = profile.buttons().iter().collect();
        places.sort_by_key(|button| button.slot.number());
        let places = places.iter().map(|button| {
            let action = match button.action {
                Action::Chord(chord) => chord.to_string(),
                Action::Media(media) => media.name().to_owned(),
            };
            format!(
                "{}x{} {} [{} {} {action}]",
                button.slot.number(),
                button.span.cells(),
                // Not its label, which is the user's own words.
                button.id.as_str(),
                button.color.name(),
                button.icon.name()
            )
        });
        println!("layout: {}", places.collect::<Vec<_>>().join(" | "));
        drop(profile);
        self.send(Event::Replaced);
    }

    /// One of the two ordinary windows closed. The panel can be armed again when both are.
    fn window_closed(self: &Rc<Self>) {
        if self.editor.borrow().is_none() && self.tiles_window.borrow().is_none() {
            self.send(Event::CloseEditor);
        } else {
            self.draw();
        }
    }

    /// Whether the panel would cover a window depends on that window's size.
    fn follow_size(self: &Rc<Self>, window: &gtk::ApplicationWindow) {
        for notify in [gtk::ApplicationWindow::connect_default_width_notify, gtk::ApplicationWindow::connect_default_height_notify] {
            let ui = Rc::downgrade(self);
            notify(
                window,
                Box::new(move |_: &gtk::ApplicationWindow| {
                    if let Some(ui) = ui.upgrade() {
                        ui.draw();
                    }
                }),
            );
        }
    }

    /// Opens the window that says where the panel goes, or raises it. The panel is paused while it is open.
    fn open_placement(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        if let Some(editor) = &*self.editor.borrow() {
            editor.window.present();
            return;
        }
        let note = gtk::Label::builder()
            .label("The panel is paused while this window is open. Changes count at once.")
            .wrap(true)
            .max_width_chars(48)
            .xalign(0.0)
            .build();
        let ui = Rc::downgrade(self);
        let controls = Controls::new(move |choice| {
            if let Some(ui) = ui.upgrade() {
                ui.arrange(|placement| match choice {
                    Choice::Corner(corner) => placement.corner = corner,
                    Choice::Size(size) => placement.size = size,
                    Choice::Screen(screen) => placement.screen = screen,
                });
            }
        });
        let reset = gtk::Button::with_mnemonic("_Reset placement");
        let quit = gtk::Button::with_mnemonic("_Quit PointSlate");
        let close = gtk::Button::with_mnemonic("_Close");
        let window = dialog(&self.app, "Place panel", &[note.upcast_ref(), controls.root.upcast_ref()], &[&reset, &quit, &close]);
        let ui = Rc::downgrade(self);
        reset.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.arrange(|placement| *placement = Placement { shown: placement.shown, ..Placement::default() });
                ui.send(Event::Expand);
            }
        });
        let closing = window.clone();
        close.connect_clicked(move |_| closing.close());
        let ui = Rc::downgrade(self);
        quit.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.quit();
            }
        });
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.editor.replace(None);
                ui.window_closed();
            }
            glib::Propagation::Proceed
        });
        self.follow_size(&window);
        self.editor.replace(Some(Editor { window: window.clone(), controls }));
        self.show_placement();
        window.present();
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
