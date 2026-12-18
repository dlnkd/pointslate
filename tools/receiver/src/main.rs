//! A maximized text window that prints when it gains or loses the keyboard focus, and how many keys reached it.
//! It only sees events sent to itself, and prints counts, never which keys they were.

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id("com.dlnkd.PointSlate.Receiver").build();
    app.connect_activate(|app| {
        let text = gtk::TextView::builder().monospace(true).wrap_mode(gtk::WrapMode::WordChar).margin_top(24).margin_start(24).build();
        let scroller = gtk::ScrolledWindow::builder().child(&text).build();
        let window = gtk::ApplicationWindow::builder().application(app).title("PointSlate test receiver").child(&scroller).build();

        let losses = Rc::new(Cell::new(0));
        window.connect_is_active_notify(move |window| {
            if !window.is_active() {
                losses.set(losses.get() + 1);
            }
            println!("window active={} losses={}", window.is_active(), losses.get());
        });
        let focus = gtk::EventControllerFocus::new();
        focus.connect_enter(|_| println!("caret on"));
        focus.connect_leave(|_| println!("caret off"));
        text.add_controller(focus);

        let count = Rc::new(Cell::new(0));
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, _, _, _: gdk::ModifierType| {
            count.set(count.get() + 1);
            println!("key presses={}", count.get());
            glib::Propagation::Proceed
        });
        text.add_controller(keys);

        window.maximize();
        window.present();
        text.grab_focus();
    });
    app.run()
}
