//! Windows that float: above all others, at a place that PointSlate chooses, and never the one with the keyboard. On
//! Plasma, that is what layer shell is for.

use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

/// The pointer where the panel can be dragged, and while it is.
pub const GRAB: &str = "grab";
pub const GRABBING: &str = "grabbing";

/// A screen that is in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// The connector, such as "DP-1". The user's choice of a screen is kept by it.
    pub name: String,
    pub description: String,
    /// Its left, top, width and height among all screens.
    pub area: gdk::Rectangle,
    /// How many points of the screens' arrangement one of GTK's is.
    pub unit: i32,
    /// How much larger than GTK's points the user wants things here, in percent. Wayland's desktops do that by themselves.
    pub percent: i32,
}

/// Without layer shell the panel would take the focus from the app it is meant to control. Only Wayland can have it.
pub fn possible() -> bool {
    gdk::Display::default().is_some_and(|display| display.backend().is_wayland()) && gtk4_layer_shell::is_supported()
}

/// Makes this window one that floats, before it is on the screen. `name` is what the desktop knows it by.
pub fn prepare(window: &gtk::ApplicationWindow, name: &str) {
    window.init_layer_shell();
    window.set_namespace(Some(name));
    window.set_layer(Layer::Top);
    window.set_keyboard_mode(KeyboardMode::None);
    // It is where PointSlate puts it, measured from the top left of the whole screen: also over the desktop's own
    // panels, which don't push it away.
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Top, true);
    window.set_exclusive_zone(-1);
}

pub fn show(window: &gtk::ApplicationWindow) {
    window.set_visible(true);
}

/// The desktop tells GTK itself how large text is.
pub const fn enlarge_text(_: i32) {}

/// Puts it above the other windows, or below them.
pub fn raise(window: &gtk::ApplicationWindow, above: bool) {
    window.set_layer(if above { Layer::Top } else { Layer::Bottom });
}

/// Puts its top left there, measured from that of the screen it is on.
pub fn put(window: &gtk::ApplicationWindow, _: Option<&Screen>, at: (i32, i32)) {
    window.set_margin(Edge::Left, at.0);
    window.set_margin(Edge::Top, at.1);
}

/// Asks for a screen. Without one, the desktop chooses.
pub fn assign(window: &gtk::ApplicationWindow, screen: Option<&Screen>) {
    let chosen =
        screen.and_then(|screen| monitors().into_iter().find(|monitor| monitor.connector().is_some_and(|name| name == screen.name)));
    if window.monitor() != chosen {
        window.set_monitor(chosen.as_ref());
    }
}

/// Asks for the screen that this other one asked for.
pub fn follow(window: &gtk::ApplicationWindow, other: &gtk::ApplicationWindow) {
    let screen = other.monitor();
    if window.monitor() != screen {
        window.set_monitor(screen.as_ref());
    }
}

fn monitors() -> Vec<gdk::Monitor> {
    let monitors = gdk::Display::default().map(|display| display.monitors());
    let monitors = monitors.iter().flat_map(|monitors| monitors.iter::<gdk::Monitor>().flatten().collect::<Vec<_>>());
    monitors.filter(|monitor| monitor.is_valid() && monitor.connector().is_some()).collect()
}

/// The screens that there are now.
pub fn screens() -> Vec<Screen> {
    let text = |text: Option<glib::GString>| text.map(String::from).unwrap_or_default();
    let screen = |monitor: &gdk::Monitor| Screen {
        name: text(monitor.connector()),
        description: text(monitor.description()),
        area: monitor.geometry(),
        unit: 1,
        percent: 100,
    };
    monitors().iter().map(screen).collect()
}

/// The name of the screen that it is on, if the desktop has said so.
pub fn screen_of(window: &gtk::ApplicationWindow) -> Option<String> {
    let surface = window.surface().filter(|_| window.is_mapped())?;
    let monitor = gtk::prelude::WidgetExt::display(window).monitor_at_surface(&surface).filter(gdk::Monitor::is_valid)?;
    monitor.connector().map(String::from)
}

/// Where the pointer is among all screens. Wayland only tells where it is on a window.
pub fn pointer() -> Option<(i32, i32)> {
    None
}

/// Waits until the desktop has put the window where it was told to.
pub fn settle(window: &gtk::ApplicationWindow) {
    let display = gtk::prelude::WidgetExt::display(window);
    // KWin puts the panel there after it has answered the first one.
    display.sync();
    display.sync();
}
