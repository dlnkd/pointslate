//! The window that says what PointSlate is and which version this is.

use super::*;

const PROJECT: &str = "https://dlnkd.com/pointslate/";
const SOURCE: &str = "https://github.com/dlnkd/pointslate";
const PROBLEM: &str = "https://github.com/dlnkd/pointslate/blob/main/docs/report.md";
const PARTS: &str = "https://github.com/dlnkd/pointslate/blob/main/docs/third-party.md";

/// The points along each side of the icon, which is shown at 64: enough for a screen at 300%.
const ICON: i32 = 192;

impl Ui {
    /// Opens it. Like PointSlate's other windows it has the keyboard, so the panel's buttons send nothing until it closes.
    pub(super) fn open_about(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        let token = self.token.take();
        if let Some(window) = &*self.about.borrow() {
            if let Some(token) = token {
                window.set_startup_id(&token);
            }
            to_front(&window);
            return;
        }
        // Drawn here, like the tray's: by its name it is only found once PointSlate is installed.
        let picture = gtk::Image::builder().pixel_size(64).accessible_role(gtk::AccessibleRole::Presentation).build();
        if let Ok(points) = menu::picture(ICON) {
            let points = glib::Bytes::from_owned(points);
            picture.set_paintable(Some(&gdk::MemoryTexture::new(ICON, ICON, gdk::MemoryFormat::A8r8g8b8, &points, ICON as usize * 4)));
        }
        let line = |text: &str, classes: &[&str]| {
            gtk::Label::builder().label(text).wrap(true).max_width_chars(48).xalign(0.0).css_classes(classes.to_vec()).build()
        };
        let version = line(&format!("Version {}", crate::version()), &[]);
        // For a report of a problem.
        version.set_selectable(true);
        version.set_focusable(false);
        let names = gtk::Box::new(gtk::Orientation::Vertical, 4);
        names.set_valign(gtk::Align::Center);
        names.append(&line("PointSlate", &["title-2"]));
        names.append(&version);
        let head = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        head.append(&picture);
        head.append(&names);
        let what = line(
            if cfg!(windows) { "A floating slate of shortcuts for Windows." } else { "A floating slate of shortcuts for KDE Plasma." },
            &[],
        );
        let made = line("An AI coding assistant (Claude) wrote the code in PointSlate. dlnkd designed and tested it.", &[]);
        let license = line(
            "© 2026 dlnkd. PointSlate is free software under the MIT license, and comes without any warranty. It is built from other people's free software.",
            &["dim-label"],
        );
        // The desktop opens these in the user's browser: PointSlate itself has no network.
        let links = gtk::Box::new(gtk::Orientation::Vertical, 0);
        for (label, address) in
            [("Project page", PROJECT), ("Source code", SOURCE), ("Report a problem", PROBLEM), ("What it is built from", PARTS)]
        {
            links.append(&gtk::LinkButton::builder().uri(address).label(label).halign(gtk::Align::Start).build());
        }
        let close = gtk::Button::with_mnemonic("_Close");
        let parts = [head.upcast_ref::<gtk::Widget>(), what.upcast_ref(), made.upcast_ref(), links.upcast_ref(), license.upcast_ref()];
        let window = dialog(&self.app, "About PointSlate", &parts, &[&close]);
        gtk::prelude::GtkWindowExt::set_focus(&window, Some(&close));
        closes(&close, &window);
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.about.replace(None);
                ui.window_closed();
            }
            glib::Propagation::Proceed
        });
        say_when_active(&window, || format!("PointSlate, version {}", crate::version()));
        self.about.replace(Some(window.clone()));
        if let Some(token) = token {
            window.set_startup_id(&token);
        }
        to_front(&window);
    }
}
