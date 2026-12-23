//! The panels that are kept: the window that lists them, and putting another one in use, adding, copying, renaming
//! and deleting them. Every change is saved at once, the way the editor saves.

use pointslate_core::store::{Denied, MAX_PANELS};

use super::*;

const NO_NAME: &str = "A name needs something to read, and only characters that can be shown.";
const TAKEN: &str = "Another panel has this name.";
/// The most room that the list takes, in pixels: about six panels. With more, it scrolls.
const LIST_HEIGHT: i32 = 220;

/// The window that lists the panels.
pub(super) struct Profiles {
    window: gtk::ApplicationWindow,
    /// One row for each panel. The marked one is in use.
    list: gtk::Box,
    /// What the list scrolls in.
    rows: gtk::ScrolledWindow,
    /// How the last change ended, if it didn't work. It stays until a change does.
    said: RefCell<Option<String>>,
    /// Set when that is new, so that a screen reader says it even if the same words were there before.
    fresh: Cell<bool>,
    /// What the list last said about how many panels there are, where that stops something: at one, and at twelve.
    /// It is said when that becomes so, and not each time it is shown again after another sentence.
    standing: Cell<Option<&'static str>>,
    /// Never shown: it makes a list of one a choice like any other.
    group: gtk::CheckButton,
    count: gtk::Label,
    name: gtk::Entry,
    rename: gtk::Button,
    browser: gtk::Button,
    listening: gtk::Button,
    import: gtk::Button,
    copy: gtk::Button,
    delete: gtk::Button,
    /// What went wrong with the last change, or why something can't be done.
    message: gtk::Label,
    /// Set while the rows and the name are filled in, which isn't the user choosing or typing.
    showing: Cell<bool>,
}

impl Profiles {
    pub(super) fn window(&self) -> gtk::ApplicationWindow {
        self.window.clone()
    }
}

/// What the header's button for the list is called, for screen readers.
pub(super) fn spoken(name: &str) -> String {
    format!("Panel {name}. Choose a panel")
}

/// What a screen reader says after a change to the panels that worked. Whoever looks at the list sees it there. Nothing
/// for another panel being put in use: the list says that itself, where the keyboard is.
fn outcome(before: &Saved, after: &Saved) -> Option<String> {
    let (was, now) = (before.panel().name(), after.panel().name());
    match after.panels().len().cmp(&before.panels().len()) {
        std::cmp::Ordering::Greater => Some(format!("\u{201c}{now}\u{201d} was added, and is the panel in use now.")),
        std::cmp::Ordering::Less => Some(format!("\u{201c}{was}\u{201d} was deleted. \u{201c}{now}\u{201d} is the panel in use now.")),
        std::cmp::Ordering::Equal if before.active() == after.active() && was != now => {
            Some(format!("This panel is called \u{201c}{now}\u{201d} now."))
        }
        std::cmp::Ordering::Equal => None,
    }
}

/// Why a change wasn't made, in a sentence.
pub(super) const fn why(denied: Denied) -> &'static str {
    match denied {
        Denied::Full => {
            "PointSlate keeps up to 12 panels. To add another one, delete one first. If you want to keep it, export it to a file before that."
        }
        Denied::Last => "This is the only panel, and there is always one.",
        Denied::NoName => NO_NAME,
        Denied::Taken => TAKEN,
        Denied::Missing => "That panel isn't there any more.",
    }
}

impl Ui {
    /// Opens the window that lists the panels, or raises it. The panel is paused while it is open. While the editor
    /// has a draft of the panel in use, the list waits: the editor comes forward in its place.
    pub(super) fn open_profiles(self: &Rc<Self>) {
        if let Some(open) = &*self.tiles_window.borrow() {
            open.window.present();
            return;
        }
        self.send(Event::OpenEditor);
        if let Some(profiles) = &*self.profiles.borrow() {
            profiles.window.present();
            return;
        }
        let intro = gtk::Label::builder()
            .label("The marked panel is the one in use. The panel is paused while this window is open, and changes are saved at once.")
            .wrap(true)
            .max_width_chars(48)
            .xalign(0.0)
            .build();
        let list =
            gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).accessible_role(gtk::AccessibleRole::RadioGroup).build();
        list.update_property(&[gtk::accessible::Property::Label("Panels")]);
        let count = gtk::Label::builder().xalign(0.0).css_classes(["dim-label"]).build();
        let name = gtk::Entry::builder().max_length(32).hexpand(true).activates_default(false).build();
        let label = gtk::Label::with_mnemonic("_Name");
        label.set_mnemonic_widget(Some(&name));
        let rename = gtk::Button::with_mnemonic("_Rename");
        let naming = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        naming.append(&label);
        naming.append(&name);
        naming.append(&rename);
        let copy = gtk::Button::with_mnemonic("_Duplicate");
        let delete = gtk::Button::with_mnemonic("D_elete");
        let browser = gtk::Button::with_mnemonic("Add _Browser");
        browser.set_tooltip_text(Some("A new panel with the browser shortcuts that PointSlate comes with"));
        let listening = gtk::Button::with_mnemonic("Add _Listening");
        listening.set_tooltip_text(Some("A new panel with the media buttons that PointSlate comes with"));
        // In two rows: in one, the window would be wider than PointSlate's other ones, and so more often in the
        // panel's way.
        let changes = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let import = gtk::Button::with_mnemonic("_Import…");
        import.set_tooltip_text(Some("A new panel from a file. You see what is in it before it is added."));
        let export = gtk::Button::with_mnemonic("E_xport…");
        export.set_tooltip_text(Some("A copy of the panel in use as a file, to keep or to pass on"));
        for pair in [vec![&copy, &delete, &export], vec![&browser, &listening, &import]] {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            for button in pair {
                row.append(button);
            }
            changes.append(&row);
        }
        // Always there, with room for two lines, so that the window keeps its size when there is something to say.
        let message = gtk::Label::builder().wrap(true).max_width_chars(48).xalign(0.0).yalign(0.0).css_classes(["two-lines"]).build();
        let close = gtk::Button::with_mnemonic("_Close");
        // Twelve rows are higher than a small screen has room for, next to everything else.
        let rows = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(LIST_HEIGHT)
            .build();
        let parts = [
            intro.upcast_ref::<gtk::Widget>(),
            rows.upcast_ref(),
            count.upcast_ref(),
            naming.upcast_ref(),
            changes.upcast_ref(),
            message.upcast_ref(),
        ];
        let window = dialog(&self.app, "Panels", &parts, &[&close]);

        let closing = window.clone();
        close.connect_clicked(move |_| closing.close());
        let on = |button: &gtk::Button, act: fn(&Rc<Self>)| {
            let ui = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(ui) = ui.upgrade() {
                    act(&ui);
                }
            });
        };
        on(&browser, |ui| ui.change(|saved| saved.with_added(&Profile::browser())));
        on(&listening, |ui| ui.change(|saved| saved.with_added(&Profile::listening())));
        on(&copy, |ui| ui.change(|saved| saved.with_copy(saved.active())));
        on(&delete, Self::ask_to_delete);
        on(&rename, Self::rename);
        on(&import, Self::import);
        on(&export, Self::export);
        let ui = Rc::downgrade(self);
        name.connect_activate(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.rename();
            }
        });
        let ui = Rc::downgrade(self);
        name.connect_changed(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.show_name();
            }
        });
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                // A panel from a file is added through this list, so it goes with it.
                ui.close_review();
                ui.profiles.replace(None);
                ui.window_closed();
            }
            glib::Propagation::Proceed
        });
        self.follow_size(&window);
        // What it says below the list when it opens: why there is no deleting at one panel, or no adding at twelve.
        let ui = Rc::downgrade(self);
        say_when_active(&window, move || {
            let ui = ui.upgrade();
            ui.and_then(|ui| ui.profiles.borrow().as_ref().map(|open| open.message.text().to_string())).unwrap_or_default()
        });
        let group = gtk::CheckButton::new();
        let showing = Cell::new(false);
        self.profiles.replace(Some(Profiles {
            window: window.clone(),
            list,
            rows,
            said: RefCell::default(),
            fresh: Cell::default(),
            standing: Cell::default(),
            group,
            count,
            name,
            rename,
            browser,
            listening,
            import,
            copy,
            delete,
            message,
            showing,
        }));
        self.show_profiles(None);
        window.present();
    }

    /// Closes the list, for the editor: a draft is of the panel in use, which must stay that one.
    pub(super) fn close_profiles(self: &Rc<Self>) {
        let window = self.profiles.borrow().as_ref().map(Profiles::window);
        if let Some(window) = window {
            window.close();
        }
    }

    /// Brings the list up to date with what is saved. `message` is how the last change ended, if it didn't work.
    pub(super) fn show_profiles(self: &Rc<Self>, message: Option<&str>) {
        let profiles = self.profiles.borrow();
        let Some(profiles) = profiles.as_ref() else { return };
        let stored = self.stored.borrow();
        profiles.showing.set(true);
        profiles.fresh.set(message.is_some());
        profiles.said.replace(message.map(str::to_owned));
        // The same panels, with another one in use: the rows stay, and with them where the list is scrolled to and
        // where the keyboard is.
        let rows = || {
            std::iter::successors(profiles.list.first_child(), gtk::Widget::next_sibling)
                .filter_map(|row| row.downcast::<gtk::CheckButton>().ok())
        };
        let same =
            rows().map(|row| row.label().unwrap_or_default().to_string()).eq(stored.panels().iter().map(|panel| panel.name().to_owned()));
        if !same {
            while let Some(row) = profiles.list.first_child() {
                profiles.list.remove(&row);
            }
            for (index, panel) in stored.panels().iter().enumerate() {
                let row = gtk::CheckButton::builder().label(panel.name()).group(&profiles.group).css_classes(["choice"]).build();
                let ui = Rc::downgrade(self);
                row.connect_toggled(move |row| {
                    if row.is_active()
                        && let Some(ui) = ui.upgrade()
                        && !ui.profiles.borrow().as_ref().is_none_or(|profiles| profiles.showing.get())
                    {
                        ui.change(|saved| saved.using(index));
                    }
                });
                profiles.list.append(&row);
            }
        }
        // The list keeps the room that its rows need, up to where it scrolls by itself. Where the screen is too small
        // for the window, everything above the window's buttons scrolls, and the list isn't squeezed instead.
        let (_, needed, _, _) = profiles.list.measure(gtk::Orientation::Vertical, -1);
        profiles.rows.set_min_content_height(needed.min(LIST_HEIGHT));
        let in_use = rows().nth(stored.active());
        if let Some(row) = &in_use {
            row.set_active(true);
        }
        let (panels, full) = (stored.panels().len(), stored.is_full());
        profiles.count.set_label(&format!("{panels} of {MAX_PANELS} panels"));
        profiles.name.set_text(stored.panel().name());
        for button in [&profiles.copy, &profiles.browser, &profiles.listening, &profiles.import] {
            button.set_sensitive(!full);
        }
        profiles.delete.set_sensitive(panels > 1);
        profiles.showing.set(false);
        if let Some(row) = in_use.filter(|_| !same) {
            // The keyboard starts at the panel in use. A list that was made anew gets it back there.
            let focus = gtk::prelude::GtkWindowExt::focus(&profiles.window);
            if focus.is_none_or(|focus| focus.root().is_none()) {
                row.grab_focus();
            }
            // And that panel is in sight, which it can only be once the new rows have their places.
            let (scrolled, list) = (profiles.rows.clone(), profiles.list.clone());
            glib::idle_add_local_once(move || {
                let Some(bounds) = row.compute_bounds(&list) else { return };
                let (top, bottom) = (f64::from(bounds.y()), f64::from(bounds.y() + bounds.height()));
                let scroll = scrolled.vadjustment();
                if top < scroll.value() {
                    scroll.set_value(top);
                } else if bottom > scroll.value() + scroll.page_size() {
                    scroll.set_value(bottom - scroll.page_size());
                }
            });
        }
        // What follows only reads, like this.
        self.show_name();
        // The keyboard is never left on nothing. A button that had it can be off now: Rename when it has renamed, or
        // Delete when one panel is left.
        let focus = gtk::prelude::GtkWindowExt::focus(&profiles.window);
        if focus.is_none_or(|focus| !focus.is_sensitive() || focus.root().is_none())
            && let Some(row) = rows().nth(stored.active())
        {
            row.grab_focus();
        }
    }

    /// Whether the name in the field can be given to the panel in use. Below the list is what is wrong with it if not,
    /// or else how the last change failed, or else why a button is off.
    fn show_name(&self) {
        let profiles = self.profiles.borrow();
        let Some(profiles) = profiles.as_ref() else { return };
        if profiles.showing.get() {
            return;
        }
        let stored = self.stored.borrow();
        let typed = profiles.name.text();
        let same = typed.trim() == stored.panel().name();
        let problem = stored.renamed(stored.active(), &typed).err().filter(|_| !same);
        profiles.rename.set_sensitive(!same && problem.is_none());
        let standing = match (stored.is_full(), stored.panels().len()) {
            (true, _) => Some(why(Denied::Full)),
            (_, 1) => Some(why(Denied::Last)),
            _ => None,
        };
        let said = profiles.said.borrow();
        let (about_name, about_panels) = (problem.map(why), said.as_deref().or(standing));
        let text = about_name.or(about_panels);
        // A screen reader says a problem with the name when it comes up, and how a change ended when it has: also if
        // it ended like the one before, and not again when it is only shown again. What stops something at one panel
        // or at twelve it says when that becomes so.
        match (about_name, said.as_deref()) {
            (Some(problem), _) if profiles.message.text() != problem => aloud::say(&profiles.window, problem),
            (Some(_), _) => {}
            (None, Some(said)) => {
                if profiles.fresh.take() {
                    aloud::say(&profiles.window, said);
                }
            }
            (None, None) => {
                profiles.fresh.set(false);
                if profiles.standing.replace(standing) != standing {
                    aloud::say(&profiles.window, standing.unwrap_or_default());
                }
            }
        }
        profiles.message.set_label(text.unwrap_or_default());
    }

    fn rename(self: &Rc<Self>) {
        // Enter in the field is the button: with a name that can't be given, neither does anything.
        let typed = self.profiles.borrow().as_ref().filter(|profiles| profiles.rename.is_sensitive()).map(|profiles| profiles.name.text());
        if let Some(typed) = typed {
            self.change(|saved| saved.renamed(saved.active(), &typed));
        }
    }

    fn ask_to_delete(self: &Rc<Self>) {
        let Some(window) = self.profiles.borrow().as_ref().map(Profiles::window) else { return };
        let (index, name) = (self.stored.borrow().active(), self.stored.borrow().panel().name().to_owned());
        let question = gtk::AlertDialog::builder()
            .modal(true)
            .message(format!("Delete the panel \u{201c}{name}\u{201d}?"))
            .detail("Its buttons go with it. The other panels stay as they are.")
            .buttons(["Keep it", "Delete it"])
            .cancel_button(0)
            .default_button(0)
            .build();
        let ui = Rc::downgrade(self);
        question.choose(Some(&window), gio::Cancellable::NONE, move |answer| {
            if answer == Ok(1)
                && let Some(ui) = ui.upgrade()
            {
                // Only the panel that the question named, if it is still there and still the one in use.
                ui.change(|saved| {
                    if saved.active() == index && saved.panel().name() == name { saved.without(index) } else { Err(Denied::Missing) }
                });
            }
        });
    }

    /// Makes a change to the panels and saves it. What can't be done, or can't be saved, is said in the window, and then
    /// everything is as it was.
    pub(super) fn change(self: &Rc<Self>, make: impl FnOnce(&Saved) -> Result<Saved, Denied>) {
        let Some(window) = self.profiles.borrow().as_ref().map(Profiles::window) else { return };
        let next = make(&self.stored.borrow());
        let next = match next {
            Ok(next) if next == *self.stored.borrow() => return,
            Ok(next) => next,
            Err(denied) => {
                self.show_profiles(Some(why(denied)));
                return;
            }
        };
        let (open, before) = (window.clone(), self.stored.borrow().clone());
        let asker = Asker {
            window,
            keep: "Cancel",
            still: Box::new(move |ui| ui.profiles.borrow().as_ref().is_some_and(|now| now.window == open)),
            then: Box::new(move |ui, wrote| {
                let panel = ui.stored.borrow().panel().clone();
                if *ui.profile.borrow() != panel {
                    ui.take_over(panel, "panels: another one is in use");
                }
                match wrote {
                    Wrote::Saved => {
                        // First what was done, and then what the list says about how things are now.
                        let said = outcome(&before, &ui.stored.borrow());
                        if let (Some(said), Some(profiles)) = (said, &*ui.profiles.borrow()) {
                            aloud::say(&profiles.window, &said);
                        }
                        ui.show_profiles(None);
                    }
                    // Also when nothing was written: a row that was marked for it is no longer the one in use.
                    Wrote::Theirs | Wrote::Dropped => ui.show_profiles(None),
                    Wrote::Failed(why) => {
                        ui.show_profiles(Some(&format!("Saving didn't work: {why}. Your panels are as they were.")));
                    }
                }
            }),
        };
        self.write(next, None, Rc::new(asker));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_has_its_sentence() {
        let all = [Denied::Full, Denied::Last, Denied::NoName, Denied::Taken, Denied::Missing];
        let said: std::collections::BTreeSet<_> = all.into_iter().map(why).collect();
        assert_eq!(said.len(), all.len());
        assert!(why(Denied::Full).contains(&MAX_PANELS.to_string()));
        assert_eq!(spoken("Browser"), "Panel Browser. Choose a panel");
    }

    #[test]
    fn a_screen_reader_hears_how_a_change_to_the_panels_ended() {
        let start = Saved::start();
        let added = start.with_added(&Profile::browser()).expect("there is room");
        assert_eq!(outcome(&start, &added).as_deref(), Some("\u{201c}Browser 2\u{201d} was added, and is the panel in use now."));
        let deleted = added.without(added.active()).expect("it isn't the last one");
        assert_eq!(
            outcome(&added, &deleted).as_deref(),
            Some(
                format!("\u{201c}Browser 2\u{201d} was deleted. \u{201c}{}\u{201d} is the panel in use now.", deleted.panel().name())
                    .as_str()
            )
        );
        let renamed = start.renamed(start.active(), "Mine").expect("a name that is free");
        assert_eq!(outcome(&start, &renamed).as_deref(), Some("This panel is called \u{201c}Mine\u{201d} now."));
        // The list says which panel is in use, where the keyboard is.
        let other = start.using(1).expect("there are two");
        assert_eq!(outcome(&start, &other), None);
        assert_eq!(outcome(&start, &start), None);
    }
}
