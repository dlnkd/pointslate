//! The floating panel, and the setup and editor windows. The rules for what may act are in pointslate_core::panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use ashpd::WindowIdentifier;
use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use pointslate_core::panel::{self, Effect, Event, Job, Mode, Panel, Session};
use pointslate_core::profile::{Action, Button, COLUMNS, Chord, Profile, ROWS};
use pointslate_core::tap::{Contact, Tile, Time};

use crate::icon::{self, Picture};
use crate::input::{self, Pointer};
use crate::keyboard::{Keyboard, Notice, Outcome};
use crate::tile::{TileView, Trouble};

/// How long the desktop may take to confirm a shortcut. It normally takes a few milliseconds.
const ANSWER: Duration = Duration::from_secs(1);

/// Space between the panel and the corner of the screen.
const MARGIN: i32 = 16;

/// The answer to a tap on a media button. They come with P17.
const NO_MEDIA: &str = "PointSlate can't control media players yet. Nothing was sent.";

/// What the panel says while there is no keyboard access, depending on why.
const NOT_ASKED: &str = "Try the buttons. Nothing is sent to other apps.";
const REFUSED: &str = "Keyboard access is off. Press Enable to ask for it again.";
const ENDED: &str = "Keyboard access has ended. Press Enable to ask for it again.";

pub fn load_style() {
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    let display = gdk::Display::default().expect("GTK has started, so there is a display");
    gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}

struct Ui {
    app: gtk::Application,
    window: gtk::ApplicationWindow,
    body: gtk::Box,
    slate: gtk::Box,
    status: gtk::Button,
    status_icon: Picture,
    status_text: gtk::Label,
    grid: gtk::Grid,
    profile: Profile,
    /// In the order of the profile's buttons, like the numbers in [`Tile`].
    tiles: Vec<TileView>,
    note: gtk::Label,
    setup: RefCell<Option<Setup>>,
    editor: RefCell<Option<gtk::ApplicationWindow>>,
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
    enable: gtk::Button,
}

thread_local! {
    static UI: RefCell<Option<Rc<Ui>>> = const { RefCell::new(None) };
}

/// Shows the panel, and brings it back if it was collapsed.
pub fn show(app: &gtk::Application) {
    if let Some(ui) = UI.with_borrow(Clone::clone) {
        ui.send(Event::Expand);
        return;
    }
    if !gtk4_layer_shell::is_supported() {
        explain_unsupported(app);
        return;
    }
    let ui = Ui::new(app);
    UI.set(Some(ui.clone()));
    ui.window.present();
}

/// Without layer shell the panel would take the focus from the app it is meant to control, so there is no panel.
fn explain_unsupported(app: &gtk::Application) {
    let text = "PointSlate can't float above other windows on this desktop without taking their keyboard focus.\n\n\
                It needs KDE Plasma 6 in a Wayland session.";
    let label = gtk::Label::builder().label(text).wrap(true).max_width_chars(48).build();
    for set in [gtk::Label::set_margin_top, gtk::Label::set_margin_bottom, gtk::Label::set_margin_start, gtk::Label::set_margin_end] {
        set(&label, 24);
    }
    gtk::ApplicationWindow::builder().application(app).title("PointSlate").child(&label).build().present();
}

/// A button for the panel. The panel never has the keyboard focus, so nothing on it can be focused either.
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
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);
    for part in parts {
        content.append(*part);
    }
    content.append(&row);
    gtk::ApplicationWindow::builder().application(app).title(title).default_width(460).child(&content).build()
}

impl Ui {
    fn new(app: &gtk::Application) -> Rc<Self> {
        let window = gtk::ApplicationWindow::builder().application(app).title("PointSlate").resizable(false).build();
        window.add_css_class("panel");
        window.init_layer_shell();
        window.set_namespace(Some("pointslate"));
        window.set_layer(Layer::Top);
        window.set_keyboard_mode(KeyboardMode::None);
        for edge in [Edge::Right, Edge::Bottom] {
            window.set_anchor(edge, true);
            window.set_margin(edge, MARGIN);
        }

        let profile = Profile::browser();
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
        let edit = panel_button(&icon_and_text(&Picture::new(16, icon::PENCIL), &gtk::Label::new(Some("Edit"))), "Edit this panel");
        edit.add_css_class("edit");
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        header.append(&grip);
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        controls.set_hexpand(true);
        controls.append(&name);
        controls.append(&status);
        controls.append(&edit);
        header.append(&controls);

        let grid = gtk::Grid::builder().row_spacing(6).column_spacing(6).column_homogeneous(true).row_homogeneous(true).build();
        let tiles = lay_out(&profile, &grid);
        // Two lines, always, so that the panel keeps its size.
        let note = gtk::Label::builder().css_classes(["note"]).wrap(true).lines(2).max_width_chars(1).valign(gtk::Align::Center).build();

        let slate = gtk::Box::new(gtk::Orientation::Vertical, 6);
        slate.add_css_class("slate");
        slate.append(&header);
        slate.append(&grid);
        slate.append(&note);
        window.set_child(Some(&slate));

        let ui = Rc::new(Self {
            app: app.clone(),
            window,
            body: controls,
            slate,
            status,
            status_icon,
            status_text,
            grid,
            profile,
            tiles,
            note,
            setup: RefCell::default(),
            editor: RefCell::default(),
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
                ui.send(Event::Unmapped);
            }
        });
        let weak = Rc::downgrade(&ui);
        app.connect_screensaver_active_notify(move |app| {
            if let Some(ui) = weak.upgrade() {
                ui.follow_lock(app.is_screensaver_active());
            }
        });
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
            if let Some(index) = self.tiles.iter().position(|tile| found == tile.root) {
                return Some(Tile(index as u8));
            }
            widget = found.parent();
        }
        None
    }

    fn button(&self, tile: Tile) -> &Button {
        &self.profile.buttons()[usize::from(tile.0)]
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
        self.draw();
    }

    fn perform(self: &Rc<Self>, effect: Effect) {
        let result = match effect {
            Effect::RequestAccess(session) => {
                glib::spawn_future_local(self.clone().request_access(session));
                return;
            }
            Effect::Explain(tile) => match self.button(tile).action {
                Action::Chord(chord) => format!("This would send {chord}. Nothing was sent. To use it, press Enable."),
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
                self.open_setup(Some(format!("{refusal}\n\nYou can still edit and preview this panel.")));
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

    /// Opens the setup window, or raises it. `problem` says why the last request failed.
    fn open_setup(self: &Rc<Self>, problem: Option<String>) {
        if self.setup.borrow().is_none() {
            let text = gtk::Label::builder().wrap(true).xalign(0.0).max_width_chars(52).build();
            let later = gtk::Button::with_label("Not now");
            let enable = gtk::Button::new();
            let window = dialog(&self.app, "Set up shortcuts", &[text.upcast_ref()], &[&later, &enable]);
            let closing = window.clone();
            later.connect_clicked(move |_| closing.close());
            let ui = Rc::downgrade(self);
            enable.connect_clicked(move |button| {
                if let Some(ui) = ui.upgrade() {
                    button.set_sensitive(false);
                    ui.send(Event::Enable);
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
            self.setup.replace(Some(Setup { window, text, enable }));
            self.draw();
        }
        let setup = self.setup.borrow();
        let setup = setup.as_ref().expect("it was just opened");
        let asking = self.panel.borrow().mode() == Mode::Requesting;
        setup.enable.set_label(if problem.is_some() { "Try again" } else { "Enable shortcuts" });
        setup.enable.set_sensitive(!asking);
        setup.text.set_label(problem.as_deref().unwrap_or(
            "To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard. Your desktop will ask you next.\n\n\
             It only asks for the keyboard, even if your desktop's question sounds like more. It doesn't ask to see your screen or what you type. \
             The permission ends when you quit.\n\n\
             A shortcut goes to the window that has the keyboard, usually the one you clicked last.",
        ));
        setup.window.present();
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
        let asking = mode == Mode::Requesting || self.setup.borrow().is_some();
        let layer = if asking { Layer::Bottom } else { Layer::Top };
        if self.window.layer() != layer {
            self.window.set_layer(layer);
        }

        let (icon, label, name) = match mode {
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
            Mode::Preview => self.no_access.get(),
            Mode::Requesting => "Your desktop is asking you about keyboard access.",
            Mode::Paused => "Click the window you want to control, then Arm.",
            Mode::Ready => "Goes to the window you clicked last.",
            Mode::Editing => "Paused while the editor is open.",
            Mode::Suspended => "Paused while the screen is locked.",
        };
        self.note.set_label(self.result.borrow().as_deref().unwrap_or(note));
        let off = !matches!(mode, Mode::Ready | Mode::Preview);
        let keyboard = self.keyboard.borrow().as_ref().map(|(_, keyboard)| keyboard.clone());
        for (index, (tile, button)) in self.tiles.iter().zip(self.profile.buttons()).enumerate() {
            let trouble = match button.action {
                Action::Chord(chord) => keyboard.as_ref().and_then(|keyboard| keyboard.layout_problem(chord)).map(Trouble::Blocked),
                Action::Media(_) => Some(Trouble::Unavailable),
            };
            tile.draw(button, off, panel.pressed() == Some(Tile(index as u8)), trouble.as_ref());
        }
    }

    /// Opens the editor, an ordinary window that takes the keyboard focus, or raises it. Nothing can be edited yet.
    fn open_editor(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        if let Some(editor) = &*self.editor.borrow() {
            editor.present();
            return;
        }
        let note = gtk::Label::builder()
            .label("The panel is paused while this window is open.\nEditing tiles comes later. Type here to check that this window takes the keyboard:")
            .wrap(true)
            .xalign(0.0)
            .build();
        let entry = gtk::Entry::new();
        let close = gtk::Button::with_label("Close");
        let quit = gtk::Button::with_label("Quit PointSlate");
        let editor = dialog(&self.app, "Edit panel", &[note.upcast_ref(), entry.upcast_ref()], &[&quit, &close]);
        let window = editor.clone();
        close.connect_clicked(move |_| window.close());
        let app = self.app.clone();
        quit.connect_clicked(move |_| app.quit());
        let ui = Rc::downgrade(self);
        editor.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.editor.replace(None);
                ui.send(Event::CloseEditor);
            }
            glib::Propagation::Proceed
        });
        self.editor.replace(Some(editor.clone()));
        editor.present();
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
