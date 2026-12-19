//! A maximized text window that prints when it gains or loses the keyboard focus, and the keys that reach it.
//! It only sees events sent to itself, but it prints all of those, so don't type anything private into it.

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
        keys.connect_key_pressed(move |_, key, code, _| {
            count.set(count.get() + 1);
            println!("down {}", name(key));
            // The place on the keyboard, whatever the layout has there.
            println!("code {code}");
            println!("key presses={}", count.get());
            glib::Propagation::Proceed
        });
        keys.connect_key_released(|_, key, _, _| println!("up {}", name(key)));
        text.add_controller(keys);

        window.maximize();
        window.present();
        text.grab_focus();
    });
    app.run()
}

fn name(key: gdk::Key) -> glib::GString {
    key.name().unwrap_or_else(|| "unknown".into())
}
