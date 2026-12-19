//! The floating panel, and the setup and editor windows. The rules for what may act are in pointslate_core::panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use ashpd::WindowIdentifier;
use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use pointslate_core::panel::{self, Effect, Event, Job, Mode, Panel, Session};
use pointslate_core::profile::{Chord, Key, Letter};
use pointslate_core::tap::{Contact, Tile, Time};

use crate::chord::Problem;
use crate::input::{self, Pointer};
use crate::keyboard::{Keyboard, Notice, Outcome, Refusal};

/// How long the desktop may take to confirm a shortcut. It normally takes a few milliseconds.
const ANSWER: Duration = Duration::from_secs(1);

/// Space between the panel and the corner of the screen.
const MARGIN: i32 = 16;

struct Action {
    name: &'static str,
    chord: Chord,
    /// The tile's style class.
    color: &'static str,
}

/// The panel's tiles, from the top left. They are the kit's Browser panel, with Undo in place of Play / pause, which
/// comes with P17.
const ACTIONS: [Action; 6] = [
    Action { name: "New tab", chord: ctrl(letter('T')), color: "mint" },
    Action { name: "Next tab", chord: ctrl(Key::Tab), color: "sky" },
    Action { name: "Reopen tab", chord: Chord { shift: true, key: letter('T') }, color: "lilac" },
    Action { name: "Find", chord: ctrl(letter('F')), color: "slate-blue" },
    Action { name: "Address", chord: ctrl(letter('L')), color: "slate-blue" },
    Action { name: "Undo", chord: ctrl(letter('Z')), color: "amber" },
];
const COLUMNS: usize = 3;

const fn ctrl(key: Key) -> Chord {
    Chord { shift: false, key }
}

const fn letter(letter: char) -> Key {
    Key::Letter(Letter::new(letter).expect("a capital letter"))
}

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
    grid: gtk::Grid,
    tiles: [TileView; ACTIONS.len()],
    note: gtk::Label,
    setup: RefCell<Option<Setup>>,
    editor: RefCell<Option<gtk::ApplicationWindow>>,
    panel: RefCell<Panel>,
    pointer: Cell<Pointer>,
    keyboard: RefCell<Option<(Session, Rc<Keyboard>)>>,
    /// The result of the last tap, shown until the mode changes.
    result: RefCell<Option<String>>,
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
fn panel_button(label: &str, name: &str) -> gtk::Button {
    let button = gtk::Button::builder().label(label).focusable(false).build();
    button.update_property(&[gtk::accessible::Property::Label(name)]);
    button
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

/// What a tile does. Every tile on the panel comes from [`ACTIONS`].
fn action(tile: Tile) -> &'static Action {
    &ACTIONS[usize::from(tile.0)]
}

/// A tile's widgets that change.
struct TileView {
    root: gtk::Box,
    detail: gtk::Label,
}

impl TileView {
    fn new(action: &Action) -> Self {
        let name = gtk::Label::builder().label(action.name).css_classes(["name"]).build();
        let detail = gtk::Label::builder().css_classes(["detail"]).build();
        let words = gtk::Box::new(gtk::Orientation::Vertical, 0);
        words.set_valign(gtk::Align::Center);
        words.set_vexpand(true);
        words.set_hexpand(true);
        words.append(&name);
        words.append(&detail);
        let root = gtk::Box::builder().accessible_role(gtk::AccessibleRole::Button).css_classes(["tile", action.color]).build();
        root.append(&words);
        Self { root, detail }
    }

    /// `problem` says why the tile's shortcut can't be typed, if so. It shows in words and in the tile's outline, not
    /// only in its color.
    fn draw(&self, action: &Action, off: bool, pressed: bool, problem: Option<Problem>) {
        for (class, wanted) in [("off", off), ("pressed", pressed), ("blocked", problem.is_some())] {
            if wanted { self.root.add_css_class(class) } else { self.root.remove_css_class(class) }
        }
        let detail = match problem {
            None => action.chord.to_string(),
            Some(Problem::UnknownLayout | Problem::UnreportedLayout) => "Which layout?".to_owned(),
            Some(_) => "Not on this layout".to_owned(),
        };
        self.root.update_property(&[gtk::accessible::Property::Label(&format!("{}, {detail}", action.name))]);
        self.detail.set_label(&detail);
    }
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

        let grip = panel_button("", "Collapse or restore the panel");
        grip.set_child(Some(&dots()));
        let status = panel_button("", "");
        status.add_css_class("status");
        status.set_hexpand(true);
        let edit = panel_button("Edit", "Edit this panel");
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        header.append(&grip);
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        controls.set_hexpand(true);
        controls.append(&status);
        controls.append(&edit);
        header.append(&controls);

        let grid = gtk::Grid::builder().row_spacing(6).column_spacing(6).column_homogeneous(true).row_homogeneous(true).build();
        let tiles = ACTIONS.map(|action| TileView::new(&action));
        for (slot, tile) in tiles.iter().enumerate() {
            grid.attach(&tile.root, (slot % COLUMNS) as i32, (slot / COLUMNS) as i32, 1, 1);
        }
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
            grid,
            tiles,
            note,
            setup: RefCell::default(),
            editor: RefCell::default(),
            panel: RefCell::default(),
            pointer: Cell::new(Pointer::new(Instant::now())),
            keyboard: RefCell::default(),
            result: RefCell::default(),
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
            if let Some(slot) = self.tiles.iter().position(|tile| found == tile.root) {
                return Some(Tile(slot as u8));
            }
            widget = found.parent();
        }
        None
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
            Effect::Explain(tile) => format!("This would send {}. Nothing was sent.", action(tile).chord),
            Effect::Busy(_) => "Still sending the last one. This tap was ignored.".to_owned(),
            Effect::Activate(tile, session, job) => match self.activate(action(tile).chord, session, job) {
                Some(result) => result,
                None => return,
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
                        ui.finish(format!("Your desktop didn't confirm {chord}. Check the app before trying again."));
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
                Some(format!("{chord} may have been sent. Check the app before trying again."))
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
                self.send(Event::Refused(session));
                self.open_setup(Some(match refusal {
                    Refusal::Denied => "Keyboard access is off. You can still edit and preview this panel.".to_owned(),
                    Refusal::Failed(why) => format!("Keyboard access didn't work: {why}\n\nYou can still edit and preview this panel."),
                }));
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
                    Some((_, chord)) => self.finish(format!("{chord} may have been sent. Check the app before trying again.")),
                    None => {
                        self.result.replace(Some("Keyboard access has ended.".to_owned()));
                        self.draw();
                    }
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

        let (label, name) = match mode {
            Mode::Preview => ("Preview · Enable", "Preview only. Enable shortcuts"),
            Mode::Requesting => ("Waiting…", "Waiting for your answer to the desktop's question"),
            Mode::Paused => ("Paused · Arm", "Paused. Arm the panel"),
            Mode::Ready => ("Ready", "Ready. Pause the panel"),
            Mode::Editing => ("Editing", "Paused while the editor is open"),
            Mode::Suspended => ("Locked", "Paused while the screen is locked"),
        };
        self.status.set_label(label);
        // Not set_sensitive(): GTK 4.24 leaves bits of the old label behind when it draws an insensitive button.
        self.status.update_state(&[gtk::accessible::State::Disabled(matches!(mode, Mode::Editing | Mode::Requesting | Mode::Suspended))]);
        self.status.update_property(&[gtk::accessible::Property::Label(name)]);

        let note = match mode {
            Mode::Preview => "Try the buttons. Nothing is sent to other apps.",
            Mode::Requesting => "Your desktop is asking you about keyboard access.",
            Mode::Paused => "Click the window you want to control, then Arm.",
            Mode::Ready => "Goes to the window you clicked last.",
            Mode::Editing => "Paused while the editor is open.",
            Mode::Suspended => "Paused while the screen is locked.",
        };
        self.note.set_label(self.result.borrow().as_deref().unwrap_or(note));
        let off = !matches!(mode, Mode::Ready | Mode::Preview);
        let keyboard = self.keyboard.borrow().as_ref().map(|(_, keyboard)| keyboard.clone());
        for (slot, (tile, action)) in self.tiles.iter().zip(&ACTIONS).enumerate() {
            let problem = keyboard.as_ref().and_then(|keyboard| keyboard.layout_problem(action.chord));
            tile.draw(action, off, panel.pressed() == Some(Tile(slot as u8)), problem);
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

/// How long the computer has been asleep since it started: one clock stops then, and the other doesn't.
fn time_asleep() -> Duration {
    use rustix::time::{ClockId, clock_gettime};
    let read = |clock| Duration::try_from(clock_gettime(clock)).unwrap_or_default();
    // The difference comes out a little too large, by the time between the two readings: microseconds, normally.
    let awake = read(ClockId::Monotonic);
    read(ClockId::Boottime).saturating_sub(awake)
}
