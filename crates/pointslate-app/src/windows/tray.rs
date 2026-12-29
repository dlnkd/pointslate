//! PointSlate's icon next to the clock: a click shows or hides the panel, and its menu has the rest.

use std::cell::RefCell;

use pointslate_windows::host::{Entry, Host, Signal, icon_size};

use crate::menu::{LINE, SECOND_LINE, Shown, Wish, picture};
use crate::ui;

pub struct Tray {
    host: Host,
    shown: RefCell<Shown>,
}

thread_local! {
    /// The menu as it was last given to Windows: what an entry is for is asked when nothing else is at hand.
    static MENU: RefCell<Shown> = RefCell::default();
}

impl Tray {
    /// Puts the icon there and hands over what it is changed with. It stays until that is dropped. `tell` runs on GTK's
    /// main loop. The other things that Windows tells go to the panel itself.
    #[expect(clippy::unused_async, reason = "on Linux this lasts as long as the icon")]
    pub async fn join(shown: Shown, tell: fn(Wish), _: fn(String), have: impl FnOnce(Self)) {
        let hear = move |signal| match signal {
            Signal::Clicked => tell(Wish::Toggle),
            Signal::Chosen(entry) => {
                if let Some(wish) = i32::try_from(entry).ok().and_then(|entry| MENU.with_borrow(|menu| menu.wish(entry))) {
                    tell(wish);
                }
            }
            signal => ui::hear(signal),
        };
        let host = match Host::new(hear) {
            Ok(host) => host,
            Err(error) => {
                println!("tray: Windows gave no place for it: {error}");
                return;
            }
        };
        let tray = Self { host, shown: RefCell::new(shown.clone()) };
        let size = icon_size();
        let there = picture(size).is_ok_and(|points| tray.host.show_icon(size, &points));
        println!("tray: {}", if there { "the icon is there" } else { "there is none" });
        tray.fill(shown);
        have(tray);
    }

    /// Keeps the menu up to date.
    pub fn show(&self, shown: Shown) {
        if *self.shown.borrow() != shown {
            self.shown.replace(shown.clone());
            self.fill(shown);
        }
    }

    fn fill(&self, shown: Shown) {
        self.host.set_menu(shown.entries().into_iter().map(|entry| line(&shown, entry)).collect());
        MENU.set(shown);
    }
}

fn line(shown: &Shown, entry: i32) -> Entry {
    match shown.label(entry) {
        Some(label) if entry != LINE && entry != SECOND_LINE => {
            let on = shown.panel(entry).map(|(index, _)| index == shown.active);
            Entry::Item(entry.unsigned_abs(), marked(&label), on)
        }
        _ => Entry::Line,
    }
}

/// Windows marks the letter to press with "&", and GTK and Plasma do with an underscore.
fn marked(label: &str) -> String {
    label.replace('&', "&&").replace("__", "\0").replace('_', "&").replace('\0', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_shown_as_it_is_written() {
        assert_eq!(marked("_Hide slate"), "&Hide slate");
        let shown = Shown { hidden: false, panels: vec!["a_b & c__d".to_owned()], active: 0 };
        assert_eq!(line(&shown, crate::menu::PANELS), Entry::Item(10, "a_b && c__d".to_owned(), Some(true)));
        assert_eq!(line(&shown, LINE), Entry::Line);
    }
}
