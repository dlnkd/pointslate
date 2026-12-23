//! PointSlate: a floating panel of shortcuts for KDE Plasma. It comes with a Browser panel and a Listening one, and keeps up to twelve.

mod aloud;
mod arrange;
mod chord;
mod editor;
mod icon;
mod input;
mod keyboard;
mod modifiers;
mod panels;
mod players;
mod store;
mod strike;
mod tile;
mod ui;

use gtk::prelude::*;
use gtk::{gio, glib};

/// Also the name of the desktop file and the Flatpak, so it can't change after the first release.
const APP_ID: &str = "com.dlnkd.PointSlate";

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::empty()).build();
    app.connect_startup(|_| ui::load_style());
    // Starting PointSlate again only reaches the copy that is running, which shows its panel.
    app.connect_activate(ui::show);
    app.run()
}
