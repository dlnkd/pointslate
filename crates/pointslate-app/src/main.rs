//! PointSlate: a floating panel of shortcuts for KDE Plasma and Windows. It comes with a Browser panel and a Listening one, and keeps up to twelve.
// No terminal opens with it.
#![cfg_attr(windows, windows_subsystem = "windows")]

/// A Windows program has nowhere to print to but a file of its own.
#[cfg(windows)]
macro_rules! println {
    ($($what:tt)*) => { pointslate_windows::system::print(format_args!($($what)*)) };
}

mod aloud;
mod arrange;
#[cfg_attr(windows, path = "windows/chord.rs")]
mod chord;
mod editor;
#[cfg_attr(windows, path = "windows/floating.rs")]
mod floating;
mod icon;
mod images;
mod input;
#[cfg_attr(windows, path = "windows/keyboard.rs")]
mod keyboard;
mod menu;
#[cfg(target_os = "linux")]
mod modifiers;
#[cfg_attr(windows, path = "windows/neighbors.rs")]
mod neighbors;
mod paint;
mod panels;
#[cfg_attr(windows, path = "windows/players.rs")]
mod players;
mod store;
#[cfg(target_os = "linux")]
mod strike;
mod tile;
#[cfg_attr(windows, path = "windows/tray.rs")]
mod tray;
mod ui;

use gtk::prelude::*;
use gtk::{gio, glib};

/// Also the name of the desktop file and the Flatpak, so it can't change after the first release.
const APP_ID: &str = "com.dlnkd.PointSlate";

/// Which commit this was built from, as tools/build-flatpak.sh hands it over. A commit is the same program whatever
/// its file is called. A build that was made another way doesn't know.
const BUILD: Option<&str> = match option_env!("POINTSLATE_BUILD") {
    Some(name) if !name.is_empty() => Some(name),
    _ => None,
};

/// What this build calls itself, for --version and for the log: the version, and the commit in brackets if it knows it.
pub fn version() -> String {
    match BUILD {
        Some(commit) => format!("{} ({commit})", env!("CARGO_PKG_VERSION")),
        None => env!("CARGO_PKG_VERSION").to_owned(),
    }
}

#[cfg(windows)]
fn main() -> glib::ExitCode {
    use pointslate_windows::{host, system};
    system::prepare();
    if std::env::args_os().len() < 2 {
        // Starting PointSlate again only reaches the copy that is running, which shows its panel.
        if host::is_second() {
            return glib::ExitCode::SUCCESS;
        }
        // For a report of a problem: only what happened since the last start.
        system::print_to(&store::folder().join("log.txt"));
    }
    // GLib would look for other copies over a bus that Windows doesn't have.
    let app = gtk::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.set_version(&version());
    app.connect_startup(|_| ui::load_style());
    app.connect_activate(ui::show);
    app.connect_shutdown(|_| ui::leave());
    app.run()
}

/// How long a start without a display waits for another program's answer: for a copy that is running, and then for the
/// desktop's notifications.
#[cfg(target_os = "linux")]
const WAIT: std::time::Duration = std::time::Duration::from_secs(3);

#[cfg(target_os = "linux")]
fn main() -> glib::ExitCode {
    // As a Flatpak, PointSlate is given a Wayland session and nothing else. In a session without one it can't show
    // anything, not even why. Started with more than its name, as with --help, it goes on to what answers that.
    if std::env::args_os().len() < 2 && gtk::init().is_err() {
        // A copy that is running somewhere can still be asked to show itself: that goes over the session bus. As a
        // launcher this one only looks for that copy. It never becomes the one that another start would find.
        let other = gio::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::IS_LAUNCHER).build();
        // A copy that has stopped answering would keep this waiting, with nothing said, for as long as the bus allows.
        let patience = gio::Cancellable::new();
        let enough = patience.clone();
        std::thread::spawn(move || {
            std::thread::sleep(WAIT);
            enough.cancel();
        });
        if other.register(Some(&patience)).is_ok() && other.is_remote() {
            other.activate();
            // The message is only on its way. It has to be out before this ends.
            if let Some(bus) = other.dbus_connection() {
                let _ = bus.flush_sync(gio::Cancellable::NONE);
            }
            return glib::ExitCode::SUCCESS;
        }
        return no_display();
    }
    let app = gtk::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::empty()).build();
    // What --version says, with the program's name before it.
    app.set_version(&version());
    app.connect_startup(|_| ui::load_style());
    // Starting PointSlate again only reaches the copy that is running, which shows its panel.
    app.connect_activate(ui::show);
    app.run()
}

/// Says why PointSlate can't start, where it has no window to say it in: in the terminal, and through the desktop's
/// notifications, which need none. Started from the desktop's menu, nothing else would be seen of it.
#[cfg(target_os = "linux")]
fn no_display() -> glib::ExitCode {
    use ashpd::desktop::notification::{Notification, NotificationProxy};
    use futures_util::future::{Either, select};

    const TITLE: &str = "PointSlate can't start here";
    const WHY: &str = "It needs a Wayland session with KDE Plasma 6. This session has no display that it can use.";
    eprintln!("{TITLE}. {WHY}");
    let tell = async {
        let portal = NotificationProxy::new().await?;
        // One for each try, named by the time: a second one under the same name would only change the first, without
        // showing up again. The process's number won't do: in a Flatpak it is the same every time.
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_millis());
        portal.add_notification(&format!("no-display-{now}"), Notification::new(TITLE).body(WHY)).await
    };
    // The desktop may not answer, and this has to end all the same.
    let wait = glib::timeout_future(WAIT);
    let (tell, wait) = (std::pin::pin!(tell), std::pin::pin!(wait));
    let told = matches!(glib::MainContext::default().block_on(select(tell, wait)), Either::Left((Ok(()), _)));
    if !told {
        eprintln!("The desktop's notifications couldn't be reached to say so there.");
    }
    glib::ExitCode::FAILURE
}
