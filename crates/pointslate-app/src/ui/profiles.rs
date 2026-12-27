//! The panels that are kept: the list of them in the editing window, and putting another one in use, adding, copying, renaming
//! and deleting them. Every change is saved at once, the way the editor saves.

use pointslate_core::store::{Denied, MAX_PANELS};

use super::*;

const NO_NAME: &str = "A name needs something to read, and only characters that can be shown.";
const TAKEN: &str = "Another slate has this name.";
/// The most room that the list takes, in pixels: about six panels. With more, it scrolls.
const LIST_HEIGHT: i32 = 220;

/// The part of the editing window that lists the panels.
pub(super) struct Profiles {
    pub(super) root: gtk::Box,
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
    blank: gtk::Button,
    import: gtk::Button,
    copy: gtk::Button,
    delete: gtk::Button,
    /// What went wrong with the last change, or why something can't be done.
    pub(super) message: gtk::Label,
    /// Set while the rows and the name are filled in, which isn't the user choosing or typing.
    showing: Cell<bool>,
}

/// What a screen reader says after a change to the panels that worked. Whoever looks at the list sees it there. Nothing
/// for another panel being put in use: the list says that itself, where the keyboard is.
fn outcome(before: &Saved, after: &Saved) -> Option<String> {
    let (was, now) = (before.panel().name(), after.panel().name());
    match after.panels().len().cmp(&before.panels().len()) {
        std::cmp::Ordering::Greater => Some(format!("\u{201c}{now}\u{201d} was added, and is the slate in use now.")),
        std::cmp::Ordering::Less => Some(format!("\u{201c}{was}\u{201d} was deleted. \u{201c}{now}\u{201d} is the slate in use now.")),
        std::cmp::Ordering::Equal if before.active() == after.active() && was != now => {
            Some(format!("This slate is called \u{201c}{now}\u{201d} now."))
        }
        std::cmp::Ordering::Equal => None,
    }
}

/// Why a change wasn't made, in a sentence.
pub(super) const fn why(denied: Denied) -> &'static str {
    match denied {
        Denied::Full => {
            "PointSlate keeps up to 12 slates. To add another one, delete one first. If you want to keep it, export it to a file before that."
        }
        Denied::Last => "This is the only slate, and there is always one.",
        Denied::NoName => NO_NAME,
        Denied::Taken => TAKEN,
        Denied::Missing => "That slate isn't there any more.",
    }
}

impl Ui {
    /// Makes the list, for the editing window that is about to open.
    pub(super) fn list_panels(self: &Rc<Self>) -> Profiles {
        let list =
            gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).accessible_role(gtk::AccessibleRole::RadioGroup).build();
        list.update_property(&[gtk::accessible::Property::Label("Slates")]);
        let count = gtk::Label::builder().xalign(0.0).css_classes(["dim-label"]).build();
        let name = gtk::Entry::builder().max_length(32).width_chars(8).hexpand(true).activates_default(false).build();
        let label = gtk::Label::with_mnemonic("_Name");
        label.set_mnemonic_widget(Some(&name));
        // Enter in the field does the same.
        let rename = gtk::Button::with_label("Rename");
        let naming = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        naming.append(&label);
        naming.append(&name);
        // The letters after the underscores are the ones that the button editor next to this leaves.
        let copy = gtk::Button::with_mnemonic("Duplicat_e");
        let delete = gtk::Button::with_label("Delete");
        let blank = gtk::Button::with_label("Add new slate");
        blank.set_tooltip_text(Some("A blank slate, for the buttons that you want"));
        let import = gtk::Button::with_mnemonic("_Import…");
        import.set_tooltip_text(Some("A new slate from a file. You see what is in it before it is added."));
        let export = gtk::Button::with_mnemonic("E_xport…");
        export.set_tooltip_text(Some("A copy of the marked slate as a file, to keep or to pass on"));
        let changes = gtk::Grid::builder().row_spacing(8).column_spacing(8).column_homogeneous(true).build();
        changes.attach(&blank, 0, 0, 2, 1);
        for (place, button) in (2..).zip([&rename, &copy, &import, &export]) {
            changes.attach(button, place % 2, place / 2, 1, 1);
        }
        changes.attach(&delete, 0, 3, 2, 1);
        // Always there, with room for its longest text, so that the window keeps its size when there is something to say.
        let message = gtk::Label::builder().wrap(true).max_width_chars(24).xalign(0.0).yalign(0.0).css_classes(["two-lines"]).build();
        // Twelve rows are higher than a small screen has room for, next to everything else.
        let rows = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(LIST_HEIGHT)
            .build();
        let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
        root.append(&gtk::Label::builder().label("Slates").xalign(0.0).css_classes(["heading"]).build());
        for part in [rows.upcast_ref::<gtk::Widget>(), count.upcast_ref(), naming.upcast_ref(), changes.upcast_ref()] {
            root.append(part);
        }
        root.append(&message);

        let on = |button: &gtk::Button, act: fn(&Rc<Self>)| {
            let ui = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(ui) = ui.upgrade() {
                    act(&ui);
                }
            });
        };
        on(&blank, |ui| ui.change(|saved| saved.with_added(&Profile::blank())));
        on(&copy, |ui| ui.change(|saved| saved.with_copy(saved.active())));
        on(&delete, Self::ask_to_delete);
        on(&rename, Self::rename);
        on(&import, Self::import);
        // The file gets the panel as it is saved, so a draft of it is settled before.
        on(&export, |ui| ui.settle_draft(Self::export));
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
        Profiles {
            root,
            list,
            rows,
            said: RefCell::default(),
            fresh: Cell::default(),
            standing: Cell::default(),
            group: gtk::CheckButton::new(),
            count,
            name,
            rename,
            blank,
            import,
            copy,
            delete,
            message,
            showing: Cell::new(false),
        }
    }

    /// Brings the list up to date with what is saved. `message` is how the last change ended, if it didn't work.
    pub(super) fn show_profiles(self: &Rc<Self>, message: Option<&str>) {
        let editing = self.editing.borrow();
        let Some((window, profiles)) = editing.as_ref().map(|editing| (&editing.window, &editing.profiles)) else { return };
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
                // A long name doesn't make the list wider.
                if let Some(name) = row.last_child().and_downcast::<gtk::Label>() {
                    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
                    name.set_max_width_chars(16);
                    row.set_tooltip_text(Some(panel.name()));
                }
                let ui = Rc::downgrade(self);
                row.connect_toggled(move |row| {
                    if row.is_active()
                        && let Some(ui) = ui.upgrade()
                        && !ui.editing.borrow().as_ref().is_none_or(|editing| editing.profiles.showing.get())
                    {
                        ui.change(move |saved| saved.using(index));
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
        profiles.count.set_label(&format!("{panels} of {MAX_PANELS} slates"));
        profiles.name.set_text(stored.panel().name());
        for button in [&profiles.copy, &profiles.blank, &profiles.import] {
            button.set_sensitive(!full);
        }
        profiles.delete.set_sensitive(panels > 1);
        profiles.showing.set(false);
        if let Some(row) = in_use.filter(|_| !same) {
            // The keyboard starts at the panel in use. A list that was made anew gets it back there.
            let focus = gtk::prelude::GtkWindowExt::focus(window);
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
        let focus = gtk::prelude::GtkWindowExt::focus(window);
        if focus.is_none_or(|focus| !focus.is_sensitive() || focus.root().is_none())
            && let Some(row) = rows().nth(stored.active())
        {
            row.grab_focus();
        }
    }

    /// Whether the name in the field can be given to the panel in use. Below the list is what is wrong with it if not,
    /// or else how the last change failed, or else why a button is off.
    fn show_name(&self) {
        let editing = self.editing.borrow();
        let Some((window, profiles)) = editing.as_ref().map(|editing| (&editing.window, &editing.profiles)) else { return };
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
            (Some(problem), _) if profiles.message.text() != problem => aloud::say(window, problem),
            (Some(_), _) => {}
            (None, Some(said)) => {
                if profiles.fresh.take() {
                    aloud::say(window, said);
                }
            }
            (None, None) => {
                profiles.fresh.set(false);
                if profiles.standing.replace(standing) != standing {
                    aloud::say(window, standing.unwrap_or_default());
                }
            }
        }
        profiles.message.set_label(text.unwrap_or_default());
    }

    fn rename(self: &Rc<Self>) {
        // Enter in the field is the button: with a name that can't be given, neither does anything.
        let editing = self.editing.borrow();
        let typed =
            editing.as_ref().map(|editing| &editing.profiles).filter(|list| list.rename.is_sensitive()).map(|list| list.name.text());
        drop(editing);
        if let Some(typed) = typed {
            self.change(move |saved| saved.renamed(saved.active(), &typed));
        }
    }

    fn ask_to_delete(self: &Rc<Self>) {
        let Some(window) = self.editing.borrow().as_ref().map(edit::Editing::window) else { return };
        let (index, name) = (self.stored.borrow().active(), self.stored.borrow().panel().name().to_owned());
        let question = gtk::AlertDialog::builder()
            .modal(true)
            .message(format!("Delete the slate \u{201c}{name}\u{201d}?"))
            .detail("Its buttons go with it, also what you changed and didn't save. The other slates stay as they are.")
            .buttons(["Keep it", "Delete it"])
            .cancel_button(0)
            .default_button(0)
            .build();
        let ui = Rc::downgrade(self);
        question.choose(Some(&window), gio::Cancellable::NONE, move |answer| {
            if answer == Ok(1)
                && let Some(ui) = ui.upgrade()
            {
                // Only the panel that the question named, if it is still there and still the one in use. A draft of it
                // isn't asked about: it goes with the panel.
                ui.change_now(|saved| {
                    if saved.active() == index && saved.panel().name() == name { saved.without(index) } else { Err(Denied::Missing) }
                });
            }
        });
    }

    /// Puts the panel of this name on the screen, from the tray icon's menu.
    pub(super) fn use_panel(self: &Rc<Self>, name: &str) {
        self.set_shown(true);
        let index = self.stored.borrow().panels().iter().position(|panel| panel.name() == name);
        let Some(index) = index else { return };
        if self.editing.borrow().is_none() {
            let next = self.stored.borrow().using(index);
            let Ok(next) = next else { return };
            if next == *self.stored.borrow() {
                return;
            }
            let known = self.known.borrow().clone();
            if let Ok(saved) = saving::commit(&self.folder, Expected::Known(known.as_ref()), &next) {
                println!("panels: saved revision {}", saved.revision);
                let panel = saved.panel().clone();
                self.stored.replace(saved.clone());
                self.known.replace(Some(saved));
                self.unreadable.set(None);
                self.take_over(panel, "panels: another one is in use");
                return;
            }
            // It couldn't be saved, or not without a question. The editing window is where that is said and asked.
            self.open_editor();
        }
        self.change(move |saved| saved.using(index));
    }

    /// Makes a change to the panels, once the draft of the one in use is saved or given up.
    pub(super) fn change(self: &Rc<Self>, make: impl FnOnce(&Saved) -> Result<Saved, Denied> + 'static) {
        self.settle_draft(move |ui| ui.change_now(make));
    }

    /// Makes a change to the panels and saves it. What can't be done, or can't be saved, is said in the window, and then
    /// everything is as it was.
    fn change_now(self: &Rc<Self>, make: impl FnOnce(&Saved) -> Result<Saved, Denied>) {
        let Some(window) = self.editing.borrow().as_ref().map(edit::Editing::window) else { return };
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
            still: Box::new(move |ui| ui.editing.borrow().as_ref().is_some_and(|now| now.window == open)),
            then: Box::new(move |ui, wrote| {
                let panel = ui.stored.borrow().panel().clone();
                if *ui.profile.borrow() != panel {
                    ui.take_over(panel, "panels: another one is in use");
                }
                match wrote {
                    Wrote::Saved => {
                        // First what was done, and then what the list says about how things are now.
                        let said = outcome(&before, &ui.stored.borrow());
                        if let (Some(said), Some(editing)) = (said, &*ui.editing.borrow()) {
                            aloud::say(&editing.window, &said);
                        }
                        ui.show_profiles(None);
                    }
                    // Also when nothing was written: a row that was marked for it is no longer the one in use.
                    Wrote::Theirs | Wrote::Dropped => ui.show_profiles(None),
                    Wrote::Failed(why) => {
                        ui.show_profiles(Some(&format!("Saving didn't work: {why}. Your slates are as they were.")));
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
    }

    #[test]
    fn a_screen_reader_hears_how_a_change_to_the_panels_ended() {
        let start = Saved::start();
        let added = start.with_added(&Profile::browser()).expect("there is room");
        assert_eq!(outcome(&start, &added).as_deref(), Some("\u{201c}Browser 2\u{201d} was added, and is the slate in use now."));
        let deleted = added.without(added.active()).expect("it isn't the last one");
        assert_eq!(
            outcome(&added, &deleted).as_deref(),
            Some(
                format!("\u{201c}Browser 2\u{201d} was deleted. \u{201c}{}\u{201d} is the slate in use now.", deleted.panel().name())
                    .as_str()
            )
        );
        let renamed = start.renamed(start.active(), "Mine").expect("a name that is free");
        assert_eq!(outcome(&start, &renamed).as_deref(), Some("This slate is called \u{201c}Mine\u{201d} now."));
        // The list says which panel is in use, where the keyboard is.
        let other = start.using(1).expect("there are two");
        assert_eq!(outcome(&start, &other), None);
        assert_eq!(outcome(&start, &start), None);
    }
}
