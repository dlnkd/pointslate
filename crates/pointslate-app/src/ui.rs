//! The floating panel and the editor window. The rules for what may act are in pointslate_core::panel.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use pointslate_core::panel::{self, Event, Mode, Panel};
use pointslate_core::tap::{Effect, Tile};

use crate::input::{self, Device, Pointer};

/// Space between the panel and the corner of the screen.
const MARGIN: i32 = 16;
const TILE: Tile = Tile(0);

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
    tile: gtk::Box,
    count: gtk::Label,
    detail: gtk::Label,
    editor: RefCell<Option<gtk::ApplicationWindow>>,
    panel: RefCell<Panel>,
    pointer: Cell<Pointer>,
    mouse_taps: Cell<u32>,
    touch_taps: Cell<u32>,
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

        let grip = panel_button("⠿", "Collapse or restore the panel");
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

        let count = gtk::Label::builder().css_classes(["count"]).build();
        let detail = gtk::Label::builder().css_classes(["detail"]).build();
        let tile = gtk::Box::builder().orientation(gtk::Orientation::Vertical).accessible_role(gtk::AccessibleRole::Button).build();
        tile.add_css_class("tile");
        let words = gtk::Box::new(gtk::Orientation::Vertical, 0);
        words.set_valign(gtk::Align::Center);
        words.set_vexpand(true);
        words.append(&count);
        words.append(&detail);
        tile.append(&words);

        let slate = gtk::Box::new(gtk::Orientation::Vertical, 6);
        slate.add_css_class("slate");
        slate.append(&header);
        slate.append(&tile);
        window.set_child(Some(&slate));

        let ui = Rc::new(Self {
            app: app.clone(),
            window,
            body: controls,
            slate,
            status,
            tile,
            count,
            detail,
            editor: RefCell::default(),
            panel: RefCell::default(),
            pointer: Cell::new(Pointer::new(Instant::now())),
            mouse_taps: Cell::default(),
            touch_taps: Cell::default(),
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
            let ready = ui.panel.borrow().mode() == Mode::Ready;
            ui.send(if ready { Event::Pause } else { Event::Arm });
        });
        on(&edit, Self::open_editor);

        // On the window and before its widgets, so that the release of every contact is seen, wherever it ends.
        let contacts = gtk::EventControllerLegacy::new();
        contacts.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&ui);
        contacts.connect_event(move |_, event| {
            let Some(ui) = weak.upgrade() else { return glib::Propagation::Proceed };
            if !ui.trust(event) {
                return glib::Propagation::Stop;
            }
            if let Some((device, tap)) = input::translate(event, |x, y| ui.tile_at(x, y)) {
                for effect in ui.send(Event::Tap(tap)) {
                    ui.perform(effect, device);
                }
            }
            glib::Propagation::Proceed
        });
        ui.window.add_controller(contacts);
        // GTK doesn't pass the pointer's arrival to the controller above.
        let arrivals = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(&ui);
        arrivals.connect_enter(move |_, _, _| {
            if let Some(ui) = weak.upgrade() {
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
        ui.draw();
        ui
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
            if found == self.tile {
                return Some(TILE);
            }
            widget = found.parent();
        }
        None
    }

    /// Updates the panel and the screen. The caller decides what to do with the effects.
    fn send(&self, event: Event) -> Vec<Effect> {
        let (next, effects) = panel::update(self.panel.take(), event);
        self.panel.replace(next);
        self.draw();
        effects
    }

    fn perform(&self, effect: Effect, device: Device) {
        let Effect::Activate(tile) = effect;
        let taps = if device == Device::Mouse { &self.mouse_taps } else { &self.touch_taps };
        taps.set(taps.get() + 1);
        println!("tap tile={} by={device:?} mouse={} touch={}", tile.0, self.mouse_taps.get(), self.touch_taps.get());
        self.draw();
    }

    fn draw(&self) {
        let panel = self.panel.borrow();
        let (mode, collapsed) = (panel.mode(), panel.collapsed());
        self.body.set_visible(!collapsed);
        self.tile.set_visible(!collapsed);
        if collapsed {
            self.slate.add_css_class("handle")
        } else {
            self.slate.remove_css_class("handle")
        }

        let (label, name) = match mode {
            Mode::Paused => ("Paused · Arm", "Paused. Arm the panel"),
            Mode::Ready => ("Ready", "Ready. Pause the panel"),
            Mode::Editing => ("Editing", "Paused while the editor is open"),
        };
        self.status.set_label(label);
        self.status.set_sensitive(mode != Mode::Editing);
        self.status.update_property(&[gtk::accessible::Property::Label(name)]);

        let (mouse, touch) = (self.mouse_taps.get(), self.touch_taps.get());
        self.count.set_label(&(mouse + touch).to_string());
        self.detail.set_label(&format!("Mouse {mouse} · Touch {touch}"));
        self.tile.update_property(&[gtk::accessible::Property::Label(&format!("Count a tap. {} so far", mouse + touch))]);
        for (class, wanted) in [("off", mode != Mode::Ready), ("pressed", panel.pressed() == Some(TILE))] {
            if wanted { self.tile.add_css_class(class) } else { self.tile.remove_css_class(class) }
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
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        buttons.set_halign(gtk::Align::End);
        buttons.append(&quit);
        buttons.append(&close);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
        content.set_margin_top(24);
        content.set_margin_bottom(24);
        content.set_margin_start(24);
        content.set_margin_end(24);
        content.append(&note);
        content.append(&entry);
        content.append(&buttons);

        let editor =
            gtk::ApplicationWindow::builder().application(&self.app).title("Edit panel").default_width(460).child(&content).build();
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
