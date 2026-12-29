//! Windows that float: above all others, at a place that PointSlate chooses, and never the one with the keyboard.

use std::cell::RefCell;

use gtk::gdk;
use gtk::prelude::*;
use pointslate_windows::window::{self, Handle};

/// The pointer where the panel can be dragged, and while it is. Windows has no hands for that, and GTK shows no pointer at
/// all when it is asked for one that isn't there.
pub const GRAB: &str = "move";
pub const GRABBING: &str = "move";

/// A screen that is in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// Such as "DISPLAY1". The user's choice of a screen is kept by it.
    pub name: String,
    pub description: String,
    /// Its left, top, width and height among all screens, in the screens' own points.
    pub area: gdk::Rectangle,
    /// How many of those one of GTK's points is wide and high.
    pub unit: i32,
    /// How much larger than GTK's points the user wants things here, in percent. GTK only knows whole numbers, and
    /// does nothing for a screen at 150%.
    pub percent: i32,
}

thread_local! {
    /// They are asked for with every move of the pointer, and Windows takes a while to tell.
    static SCREENS: RefCell<Vec<Screen>> = const { RefCell::new(Vec::new()) };
}

pub fn possible() -> bool {
    true
}

pub fn prepare(window: &gtk::ApplicationWindow, _: &str) {
    // Its frame would be Windows' own.
    window.set_decorated(false);
}

/// The window as Windows knows it, which it does from here on.
fn handle(window: &gtk::ApplicationWindow) -> Option<Handle> {
    if !window.is_realized() {
        gtk::prelude::WidgetExt::realize(window);
        let handle = Handle::of(window)?;
        handle.never_take_keyboard();
        handle.float(true);
        return Some(handle);
    }
    Handle::of(window)
}

pub fn show(window: &gtk::ApplicationWindow) {
    // It has to know that it floats before it is there. And GTK puts it somewhere else when it shows it.
    let before = handle(window).and_then(|handle| Some((handle, handle.place()?)));
    // Not present(), which asks Windows for the keyboard.
    window.set_visible(true);
    if let Some((handle, at)) = before {
        // Windows tells GTK the size with every move, and GTK then keeps it, though what is in the window may need less
        // room than the last time.
        let (size, unit) = (window.preferred_size().1, window.scale_factor());
        handle.fit(at, (size.width() * unit, size.height() * unit));
    }
}

/// Gives an ordinary window the keyboard. GTK only asks for that in a way that Windows ignores while another program
/// has it.
pub fn take_keyboard(window: &gtk::ApplicationWindow) {
    if let Some(handle) = Handle::of(window) {
        handle.take_keyboard();
    }
}

/// Makes the text in the ordinary windows and the messages as large as the user wants things on the panel's screen, in
/// percent. GTK leaves that to the program once it is told that screens can differ.
pub fn enlarge_text(percent: i32) {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_xft_dpi(96 * 1024 * percent / 100);
    }
}

/// Puts it above the other windows, or among them.
pub fn raise(window: &gtk::ApplicationWindow, above: bool) {
    if let Some(handle) = handle(window) {
        handle.float(above);
    }
}

/// Puts its top left there, measured from that of the screen.
pub fn put(window: &gtk::ApplicationWindow, screen: Option<&Screen>, at: (i32, i32)) {
    if let (Some(handle), Some(screen)) = (handle(window), screen) {
        handle.move_to((screen.area.x() + at.0 * screen.unit, screen.area.y() + at.1 * screen.unit));
    }
}

/// [`put`] says where it goes, whatever the screen.
pub fn assign(_: &gtk::ApplicationWindow, _: Option<&Screen>) {}

pub fn follow(_: &gtk::ApplicationWindow, _: &gtk::ApplicationWindow) {}

/// The screens that there are now, the main one first.
pub fn screens() -> Vec<Screen> {
    if SCREENS.with_borrow(Vec::is_empty) {
        refresh();
    }
    SCREENS.with_borrow(Clone::clone)
}

/// Asks Windows again, and says whether anything is different.
pub fn refresh() -> bool {
    let screen = |screen: window::Screen| {
        let (unit, (left, top, width, height)) = (screen.unit(), screen.area);
        let percent = screen.percent as i32 / unit;
        Screen { name: screen.name, description: screen.description, area: gdk::Rectangle::new(left, top, width, height), unit, percent }
    };
    let now: Vec<_> = window::Screen::all().into_iter().map(screen).collect();
    SCREENS.with_borrow_mut(|screens| {
        let changed = *screens != now;
        *screens = now;
        changed
    })
}

/// The name of the screen that has most of it.
pub fn screen_of(window: &gtk::ApplicationWindow) -> Option<String> {
    Handle::of(window).filter(|_| window.is_mapped())?.screen()
}

/// Where the pointer is among all screens. A finger moves it too.
pub fn pointer() -> Option<(i32, i32)> {
    window::pointer()
}

/// Windows has moved it before it answers.
pub fn settle(_: &gtk::ApplicationWindow) {}
