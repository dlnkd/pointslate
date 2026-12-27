//! What the panel has to say. The panel itself only has buttons, so this is next to it, for a few seconds, and only when
//! something didn't go as the button says.

use super::*;

/// The space between the panel and a message.
const AWAY: i32 = 8;

pub(super) struct Message {
    /// Above all other windows like the panel, and like it without the keyboard. A panel that is an ordinary window has the
    /// text in it instead.
    window: Option<gtk::ApplicationWindow>,
    label: gtk::Label,
    /// Counts the messages, so that the end of one doesn't take the next one away.
    turn: Cell<u32>,
}

impl Message {
    pub(super) fn new(app: &gtk::Application, slate: &gtk::Box, floating: bool) -> Self {
        let label = gtk::Label::builder().css_classes(["message"]).wrap(true).max_width_chars(44).visible(floating).build();
        let window = floating.then(|| {
            let window = gtk::ApplicationWindow::builder().application(app).title("PointSlate").resizable(false).build();
            window.add_css_class("message-window");
            window.init_layer_shell();
            window.set_namespace(Some("pointslate-message"));
            window.set_layer(Layer::Top);
            window.set_keyboard_mode(KeyboardMode::None);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Top, true);
            window.set_exclusive_zone(-1);
            window.set_child(Some(&label));
            window
        });
        if window.is_none() {
            slate.append(&label);
        }
        Self { window, label, turn: Cell::default() }
    }
}

impl Ui {
    /// Says something next to the panel, for as long as it takes to read. A screen reader doesn't say it: Orca only speaks
    /// for a window once that has had the keyboard, which the floating panel never has.
    pub(super) fn answer(self: &Rc<Self>, text: &str) {
        let message = &self.message;
        println!("message: {text}");
        if self.panel.borrow().hidden() {
            return;
        }
        message.label.set_label(text);
        if let Some(window) = &message.window {
            let spot = self.spot.borrow();
            let Some((_, width, height)) = spot.screen else { return };
            let long = message.label.measure(gtk::Orientation::Horizontal, -1).1;
            let high = message.label.measure(gtk::Orientation::Vertical, long).1;
            let left = (spot.at.0 + (spot.panel.0 - long) / 2).min(width - long).max(0);
            // Above the panel, or below it where there is no room.
            let above = spot.at.1 - AWAY - high;
            let top = if above >= 0 { above } else { (spot.at.1 + spot.panel.1 + AWAY).min(height - high) };
            window.set_margin(Edge::Left, left);
            window.set_margin(Edge::Top, top);
            let screen = self.window.monitor();
            if window.monitor() != screen {
                window.set_monitor(screen.as_ref());
            }
            window.set_visible(true);
        } else {
            message.label.set_visible(true);
        }
        let turn = message.turn.get().wrapping_add(1);
        message.turn.set(turn);
        let time = Duration::from_millis(3000 + 45 * text.chars().count() as u64);
        let ui = Rc::downgrade(self);
        glib::timeout_add_local_once(time, move || {
            if let Some(ui) = ui.upgrade().filter(|ui| ui.message.turn.get() == turn) {
                ui.hush();
            }
        });
    }

    /// Takes the message away: it was about something that is over.
    pub(super) fn hush(&self) {
        match &self.message.window {
            Some(window) => window.set_visible(false),
            None => self.message.label.set_visible(false),
        }
    }

    /// A press on the message is enough to be rid of it.
    pub(super) fn follow_message(self: &Rc<Self>) {
        let press = gtk::GestureClick::new();
        let ui = Rc::downgrade(self);
        press.connect_pressed(move |_, _, _, _| {
            if let Some(ui) = ui.upgrade() {
                ui.hush();
            }
        });
        self.message.label.add_controller(press);
    }
}
