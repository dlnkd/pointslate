//! The editing window: the list of panels, a draft of the one that is marked there, and what the panel on the screen is
//! like. Also saving, and what happens to a draft when PointSlate quits.

use super::*;
use pointslate_core::profile::Ink;

/// The one window that changes anything about the panels. It is an ordinary window, which takes the keyboard focus.
pub(super) struct Editing {
    pub(super) window: gtk::ApplicationWindow,
    /// The list of panels. The marked one is on the screen, and the draft is of it.
    pub(super) profiles: profiles::Profiles,
    /// Where the draft's controls are.
    pane: gtk::Box,
    /// What the panel on the screen is like. It is under the draft's picture, whichever draft that is.
    settings: gtk::Box,
    draft: RefCell<Option<Rc<TileEditor>>>,
    save: gtk::Button,
    restore: gtk::Button,
    /// Only shown once saving has failed: then the draft can at least be kept as a file.
    export: gtk::Button,
    pub(super) controls: Controls,
    /// Says which player the media buttons are for.
    pub(super) media: gtk::Label,
}

impl Editing {
    pub(super) fn window(&self) -> gtk::ApplicationWindow {
        self.window.clone()
    }
}

impl Ui {
    /// Opens the editing window, or raises it. The panel's buttons do nothing while it is open.
    pub(super) fn open_editor(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        // What the desktop gave with the click that asked for this, so that the window comes to the front.
        let token = self.token.take();
        if let Some(open) = &*self.editing.borrow() {
            if let Some(token) = token {
                open.window.set_startup_id(&token);
            }
            open.window.present();
            return;
        }
        let intro = gtk::Label::builder()
            .label(
                "The marked slate is the one on the screen, and the one you edit here. Its buttons do nothing while this window is open.",
            )
            .wrap(true)
            .max_width_chars(80)
            .xalign(0.0)
            .build();
        let profiles = self.list_panels();
        let pane = gtk::Box::new(gtk::Orientation::Vertical, 0);
        pane.set_hexpand(true);
        let columns = gtk::Box::new(gtk::Orientation::Horizontal, 24);
        // More width is for the draft and its controls.
        profiles.root.set_hexpand(false);
        columns.append(&profiles.root);
        columns.append(&gtk::Separator::new(gtk::Orientation::Vertical));
        columns.append(&pane);

        let ui = Rc::downgrade(self);
        let choose = move |screen| {
            if let Some(ui) = ui.upgrade() {
                ui.arrange(|placement| placement.screen = screen);
            }
        };
        let ui = Rc::downgrade(self);
        let controls = Controls::new(choose, move |padding| {
            if let Some(ui) = ui.upgrade() {
                ui.arrange(|placement| placement.padding = padding);
            }
        });
        let reset = gtk::Button::builder().label("Reset size and p_osition").use_underline(true).halign(gtk::Align::Start).build();
        reset.set_tooltip_text(Some(
            "Puts the slate back to the bottom right of the screen, at its normal size. To change both, drag the slate, and pull a corner of it",
        ));
        let place = gtk::Box::new(gtk::Orientation::Vertical, 8);
        place.append(&controls.root);
        place.append(&reset);
        // An ordinary window is where the desktop puts it.
        place.set_visible(self.floating);
        let media = gtk::Label::builder().wrap(true).max_width_chars(24).xalign(0.0).hexpand(true).css_classes(["two-lines"]).build();
        let players = gtk::Button::with_mnemonic("Media pla_yer…");
        let media_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        media_row.append(&media);
        media_row.append(&players);
        players.set_valign(gtk::Align::Center);
        let settings = gtk::Box::new(gtk::Orientation::Vertical, 14);
        settings.append(&place);
        settings.append(&media_row);
        // Only there while there is something to forget.
        let permission = gtk::Label::builder()
            .label("PointSlate doesn't ask for the keyboard when it starts.")
            .wrap(true)
            .max_width_chars(24)
            .xalign(0.0)
            .hexpand(true)
            .build();
        let forget = gtk::Button::with_mnemonic("For_get permission");
        forget.set_tooltip_text(Some("The next start of PointSlate asks for the permission again"));
        forget.set_valign(gtk::Align::Center);
        let permission_row = gtk::Box::builder().spacing(12).visible(store::permission().is_some()).build();
        permission_row.append(&permission);
        permission_row.append(&forget);
        settings.append(&permission_row);
        let (ui, next) = (Rc::downgrade(self), players.downgrade());
        forget.connect_clicked(move |forget| {
            let Some(ui) = ui.upgrade() else { return };
            ui.forget_permission();
            if store::permission().is_some() {
                permission.set_label("The permission couldn't be forgotten.");
                aloud::say(&permission, "The permission couldn't be forgotten.");
                return;
            }
            permission.set_label("PointSlate asks for the keyboard at its next start.");
            aloud::say(&permission, "PointSlate asks for the keyboard at its next start.");
            // The keyboard was on the button that goes.
            if let Some(next) = next.upgrade() {
                next.grab_focus();
            }
            forget.set_visible(false);
        });

        // For a draft that can't be saved: it appears when saving has failed.
        let export = gtk::Button::builder().label("Export dra_ft…").use_underline(true).visible(false).build();
        export.set_tooltip_text(Some("A copy of this draft as a file, which Import can add later"));
        let restore = gtk::Button::with_mnemonic("Restore _previous save");
        restore.set_tooltip_text(Some("Puts the slate from before the last save into this draft"));
        let quit = gtk::Button::with_mnemonic("_Quit PointSlate");
        let close = gtk::Button::with_mnemonic("_Close");
        let save = gtk::Button::with_mnemonic("_Save slate");
        save.add_css_class("suggested-action");
        let parts = [intro.upcast_ref::<gtk::Widget>(), columns.upcast_ref()];
        let window = dialog(&self.app, "Edit slates", &parts, &[&quit, &export, &restore, &close, &save]);
        // It has lists that are better with more room. It opens as large as the user left it.
        window.set_resizable(true);
        if let Some((width, height)) = store::window_size() {
            window.set_default_size(width, height);
        }
        // Only a size that the user gave it is kept: the one that it gets by itself can differ the next time.
        let opened = Rc::new(Cell::new(None));
        let first = opened.clone();
        window.connect_map(move |window| {
            let (window, first) = (window.downgrade(), first.clone());
            glib::timeout_add_local_once(Duration::from_millis(500), move || {
                first.set(window.upgrade().map(|window| window.default_size()))
            });
        });

        let on = |button: &gtk::Button, act: fn(&Rc<Self>)| {
            let ui = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(ui) = ui.upgrade() {
                    act(&ui);
                }
            });
        };
        on(&reset, |ui| ui.arrange(|placement| *placement = Placement { padding: placement.padding, ..Placement::default() }));
        on(&players, Self::open_players);
        on(&export, Self::export_draft);
        on(&restore, |ui| {
            if let Some((_, editor)) = ui.draft() {
                editor.restore();
            }
        });
        on(&quit, Self::quit);
        on(&save, |ui| ui.save(|_| {}));
        closes(&close, &window);
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |window| {
            let Some(ui) = ui.upgrade() else { return glib::Propagation::Proceed };
            if ui.draft().is_some_and(|(_, editor)| editor.is_changed()) {
                let question = gtk::AlertDialog::builder()
                    .modal(true)
                    .message("Discard your changes?")
                    .detail("The slate stays as it was.")
                    .buttons(["Keep editing", "Discard"])
                    .cancel_button(0)
                    .default_button(0)
                    .build();
                let (ui, closing) = (Rc::downgrade(&ui), window.clone());
                question.choose(Some(window), gio::Cancellable::NONE, move |answer| {
                    if answer == Ok(1)
                        && let Some(ui) = ui.upgrade()
                    {
                        ui.start_draft();
                        closing.close();
                    }
                });
                return glib::Propagation::Stop;
            }
            if opened.get().is_some_and(|size| size != window.default_size()) {
                store::save_window_size(window.default_size());
            }
            // A panel from a file is added through this window, so it goes with it.
            ui.close_review();
            ui.editing.replace(None);
            ui.window_closed();
            glib::Propagation::Proceed
        });
        // What the window has to say when it opens: why the saved panels aren't the ones shown, why the panel isn't as
        // large as chosen, and why there is no deleting at one panel, or no adding at twelve.
        let ui = Rc::downgrade(self);
        say_when_active(&window, move || {
            let Some(ui) = ui.upgrade() else { return String::new() };
            let draft = ui.draft().map(|(_, editor)| editor.says()).unwrap_or_default();
            let editing = ui.editing.borrow();
            let Some(editing) = editing.as_ref() else { return draft };
            [draft, editing.controls.says(), editing.profiles.message.text().into()]
                .into_iter()
                .find(|text| !text.is_empty())
                .unwrap_or_default()
        });
        // Escape ends a move wherever the keyboard is in the window, also on the window's own buttons, before it
        // closes anything.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let ui = Rc::downgrade(self);
        keys.connect_key_released(move |keys, _, _, _| {
            if let Some((_, editor)) = ui.upgrade().and_then(|ui| ui.draft()) {
                editor.key_released(keys);
            }
        });
        let ui = Rc::downgrade(self);
        window.connect_is_active_notify(move |window| {
            if let Some((_, editor)) = ui.upgrade().and_then(|ui| ui.draft()).filter(|_| !window.is_active()) {
                editor.lost_keyboard();
            }
        });
        let ui = Rc::downgrade(self);
        keys.connect_key_pressed(move |keys, key, _, _| match ui.upgrade().and_then(|ui| ui.draft()) {
            // A shortcut that is being recorded comes before everything that keys do in this window.
            Some((_, editor)) if editor.record_key(keys) => glib::Propagation::Stop,
            Some((_, editor)) if key == gdk::Key::Escape && editor.give_up_move() => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        window.add_controller(keys);
        let editing =
            Editing { window: window.clone(), profiles, pane, settings, draft: RefCell::default(), save, restore, export, controls, media };
        self.editing.replace(Some(editing));
        self.start_draft();
        self.show_profiles(None);
        self.show_players();
        self.show_placement();
        // The panel makes room now, if it has to.
        self.draw();
        if let Some(token) = token {
            window.set_startup_id(&token);
        }
        window.present();
    }

    /// The panel was clicked with the right button: that edits it, and the button that is there, if one is.
    pub(super) fn edit_at(self: &Rc<Self>, (x, y): (f64, f64)) {
        let (width, height) = self.spot.borrow().panel;
        let inside = (0.0..f64::from(width)).contains(&x) && (0.0..f64::from(height)).contains(&y);
        // Not in the middle of a drag, and not if it was let go somewhere else.
        if self.drag.get().is_some() || !inside {
            return;
        }
        let button = self.any_tile_at(x, y).map(|tile| self.button(tile));
        println!("edit: asked for on the panel");
        self.open_editor();
        if let (Some(button), Some((_, editor))) = (button, self.draft()) {
            editor.select(button.id.as_str());
        }
    }

    /// The draft that is open, and the window that it is in.
    pub(super) fn draft(&self) -> Option<(gtk::ApplicationWindow, Rc<TileEditor>)> {
        let editing = self.editing.borrow();
        let editing = editing.as_ref()?;
        let editor = editing.draft.borrow().clone()?;
        Some((editing.window(), editor))
    }

    /// Whether this is still the draft that is open.
    pub(super) fn is_draft(&self, editor: &Rc<TileEditor>) -> bool {
        self.draft().is_some_and(|(_, now)| Rc::ptr_eq(&now, editor))
    }

    /// Puts a new draft of the panel in use into the window, in the place of the one that is there.
    pub(super) fn start_draft(self: &Rc<Self>) {
        let editing = self.editing.borrow();
        let Some(editing) = editing.as_ref() else { return };
        let (saving, restoring, exporting) = (editing.save.clone(), editing.restore.clone(), editing.export.clone());
        // While the saved file can't be read, saving what is shown is the way out, also without a change.
        let unreadable = self.unreadable.get();
        // Of this panel, which is the one of this name. A panel that was renamed since then has none to go back to.
        let name = self.profile.borrow().name().to_owned();
        let before = |saved: Saved| saved.panels().iter().find(|panel| panel.name() == name).cloned();
        let backup = if unreadable.is_none() { saving::backup(&self.folder).and_then(before) } else { None };
        let ui = Rc::downgrade(self);
        let choose = move |behind| {
            if let Some(ui) = ui.upgrade() {
                ui.choose_image(behind);
            }
        };
        let editor = TileEditor::new(&self.profile.borrow(), backup, choose, move |editor| {
            saving.set_sensitive((editor.is_changed() || unreadable.is_some()) && editor.result().is_some());
            restoring.set_sensitive(editor.can_restore());
            exporting.set_sensitive(editor.result().is_some());
        });
        if let Some((why, shown)) = unreadable {
            let shown = match shown {
                StandIn::Backup => "the one from before the last save",
                StandIn::Start => "the slate that PointSlate starts with",
                StandIn::InUse => "the slate that you were using",
            };
            editor.say(&format!("{} This is {shown}. Save slate puts it in the file's place.", cant_read(why)));
        }
        editing.export.set_visible(false);
        if let Some(old) = &*editing.draft.borrow() {
            old.below.remove(&editing.settings);
            editing.pane.remove(&old.root);
        }
        editor.below.append(&editing.settings);
        editing.pane.append(&editor.root);
        editing.draft.replace(Some(editor));
    }

    /// Does what would put another draft in the place of the open one. If that one has changes, the user says first what
    /// becomes of them, and can also keep on editing: then nothing is done.
    pub(super) fn settle_draft(self: &Rc<Self>, then: impl FnOnce(&Rc<Self>) + 'static) {
        let Some((window, editor)) = self.draft().filter(|(_, editor)| editor.is_changed()) else {
            then(self);
            return;
        };
        let question = gtk::AlertDialog::builder()
            .modal(true)
            .message(format!("Save your changes to \u{201c}{}\u{201d} first?", self.profile.borrow().name()))
            .detail("They would be lost otherwise.")
            .cancel_button(0)
            .default_button(0)
            .build();
        // A draft with something in it that can't be saved can only be finished or given up.
        if editor.result().is_some() {
            question.set_buttons(&["Keep editing", "Discard them", "Save them"]);
        } else {
            question.set_buttons(&["Keep editing", "Discard them"]);
        }
        let ui = Rc::downgrade(self);
        question.choose(Some(&window), gio::Cancellable::NONE, move |answer| {
            let Some(ui) = ui.upgrade().filter(|ui| ui.is_draft(&editor)) else { return };
            match answer {
                Ok(1) => {
                    ui.start_draft();
                    then(&ui);
                }
                Ok(2) => ui.save(then),
                // The list may have another panel marked by now.
                _ => ui.show_profiles(None),
            }
        });
    }

    /// Saves the draft and makes it the panel in use, and then does what was waiting for that.
    pub(super) fn save(self: &Rc<Self>, then: impl FnOnce(&Rc<Self>) + 'static) {
        let Some((window, editor)) = self.draft() else { return };
        let Some(profile) = editor.result() else { return };
        let next = self.stored.borrow().with_panel(profile);
        // The draft that comes after this one is about the same button.
        let selected = editor.selected_id();
        let (open, then) = (editor.clone(), Cell::new(Some(then)));
        let asker = Asker {
            window,
            keep: "Keep editing",
            // An answer only counts for the draft that the question was about.
            still: Box::new(move |ui| ui.is_draft(&open)),
            then: Box::new(move |ui, wrote| {
                let theirs = matches!(wrote, Wrote::Theirs);
                match wrote {
                    Wrote::Saved | Wrote::Theirs => {
                        let panel = ui.stored.borrow().panel().clone();
                        ui.take_over(panel, "edit: saved");
                        if let (Some(selected), Some((_, next))) = (&selected, ui.draft()) {
                            next.select(selected);
                        }
                        ui.show_profiles(None);
                        if let Some(editing) = &*ui.editing.borrow() {
                            aloud::say(&editing.window, if theirs { "The saved slates are in use now." } else { "Saved." });
                        }
                        // What was asked for was about the panels that were here. With other ones, it isn't done.
                        if let Some(then) = then.take().filter(|_| !theirs) {
                            then(ui);
                        }
                    }
                    Wrote::Failed(why) => {
                        // The draft doesn't have to be lost with it: the button for that is named, because it is new here.
                        editor.say(&format!(
                            "Saving didn't work: {why}. With Export draft you can keep the draft as a file. Your last saved slate is unchanged, and this draft is still open."
                        ));
                        if let Some(editing) = &*ui.editing.borrow() {
                            editing.export.set_visible(true);
                        }
                        ui.show_profiles(None);
                    }
                    Wrote::Dropped => ui.show_profiles(None),
                }
            }),
        };
        self.write(next, None, Rc::new(asker));
    }

    /// Puts `next` in the place of what is saved, and tells the one who asked how that ended. If the saved file isn't
    /// the one that PointSlate last read or wrote, nothing is written until the user has said what should happen.
    /// `answer` is what they said, if they did.
    pub(super) fn write(self: &Rc<Self>, next: Saved, answer: Option<Answer>, asker: Rc<Asker>) {
        if !(asker.still)(self) {
            return;
        }
        let known = self.known.borrow().clone();
        let expected = match &answer {
            None => Expected::Known(known.as_ref()),
            Some(Answer::Replace(theirs)) => Expected::Replacing(theirs),
            Some(Answer::OverUnreadable) => Expected::Unreadable,
        };
        let ask = |message: &str, detail: &str, buttons: &[&str], answered: Box<dyn Fn(i32)>| {
            let question =
                gtk::AlertDialog::builder().modal(true).message(message).detail(detail).cancel_button(0).default_button(0).build();
            question.set_buttons(buttons);
            question.choose(Some(&asker.window), gio::Cancellable::NONE, move |answer| answered(answer.unwrap_or(0)));
        };
        let adopt = |saved: Saved| {
            self.stored.replace(saved.clone());
            self.known.replace(Some(saved));
            self.unreadable.set(None);
        };
        match saving::commit(&self.folder, expected, &next) {
            Ok(saved) => {
                println!("panels: saved revision {}", saved.revision);
                adopt(saved);
                (asker.then)(self, Wrote::Saved);
            }
            Err(Refused::Failed(why)) => {
                println!("panels: not saved: {why}");
                (asker.then)(self, Wrote::Failed(why));
            }
            Err(Refused::Changed(theirs)) => {
                println!("panels: not saved: the file is another one now, with revision {}", theirs.revision);
                let (ui, asker) = (self.clone(), asker.clone());
                ask(
                    "The saved slate has changed",
                    "Its file isn't the one that PointSlate last read or wrote. Nothing was written. \
                     If you replace it, it is kept as the copy from before the last save.",
                    &[asker.keep, "Use the saved one", "Replace it"],
                    Box::new(move |answer| match answer {
                        1 if (asker.still)(&ui) => {
                            ui.stored.replace((*theirs).clone());
                            ui.known.replace(Some((*theirs).clone()));
                            ui.unreadable.set(None);
                            (asker.then)(&ui, Wrote::Theirs);
                        }
                        2 => ui.write(next.clone(), Some(Answer::Replace((*theirs).clone())), asker.clone()),
                        _ if (asker.still)(&ui) => (asker.then)(&ui, Wrote::Dropped),
                        _ => {}
                    }),
                );
            }
            Err(Refused::Unreadable(why)) => {
                println!("panels: not saved: the file can't be read");
                // If this is news, the panel that is shown is the one that was in use.
                if self.unreadable.get().is_none() {
                    self.unreadable.set(Some((why, StandIn::InUse)));
                    self.known.replace(None);
                    self.draw();
                }
                let (ui, asker) = (self.clone(), asker.clone());
                ask(
                    "The saved slate can't be read",
                    &format!(
                        "{} Saving puts what you have here in its place. The file that can't be read is kept next to it, under another name.",
                        cant_read(why)
                    ),
                    &[asker.keep, "Save anyway"],
                    Box::new(move |answer| {
                        if answer == 1 {
                            ui.write(next.clone(), Some(Answer::OverUnreadable), asker.clone());
                        } else if (asker.still)(&ui) {
                            (asker.then)(&ui, Wrote::Dropped);
                        }
                    }),
                );
            }
        }
    }

    /// Ends PointSlate. A draft with changes isn't dropped without a question.
    pub(super) fn quit(self: &Rc<Self>) {
        let Some((window, _)) = self.draft().filter(|(_, editor)| editor.is_changed()) else {
            self.app.quit();
            return;
        };
        window.present();
        let question = gtk::AlertDialog::builder()
            .modal(true)
            .message("Quit without saving?")
            .detail("The slate stays as it was, and your changes are lost.")
            .buttons(["Keep editing", "Quit without saving"])
            .cancel_button(0)
            .default_button(0)
            .build();
        let app = self.app.clone();
        question.choose(Some(&window), gio::Cancellable::NONE, move |answer| {
            if answer == Ok(1) {
                app.quit();
            }
        });
    }

    /// Makes a finished draft, or another panel, the panel in use. A tap in progress ends: the tiles under the pointer may
    /// be other ones now. `why` goes into the log.
    pub(super) fn take_over(self: &Rc<Self>, profile: Profile, why: &str) {
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let tiles = lay_out(&profile, &self.grid);
        self.tiles.replace(tiles);
        self.scaled.show(&profile.background);
        self.profile.replace(profile);
        // It can have more buttons, or fewer.
        self.stop_drag();
        self.resize();
        self.place();
        println!("{why}");
        // What is where, for the checks: two ways of arranging have to end in the same panel.
        let profile = self.profile.borrow();
        let mut places: Vec<_> = profile.buttons().iter().collect();
        places.sort_by_key(|button| button.slot);
        let places = places.iter().map(|button| {
            let action = match button.action {
                Action::Chord(chord) => chord.to_string(),
                Action::Media(media) => media.name().to_owned(),
                Action::Move => "move".to_owned(),
            };
            let fill = &button.fill;
            let ink = button.ink.map(|ink| if ink == Ink::Dark { " dark-text" } else { " light-text" });
            let looks = [(!button.hint).then_some(" no-hint"), ink, fill.image.as_ref().map(|_| " image")];
            let looks: String = looks.into_iter().flatten().collect();
            let through = if fill.opacity < 100 { format!(" {}%", fill.opacity) } else { String::new() };
            format!(
                "{}x{} {} [{} {} {action}{looks}{through}]",
                button.slot.number(profile.columns()),
                button.span.cells(),
                // Not its label, which is the user's own words.
                button.id.as_str(),
                button.color.name(),
                button.icon.name()
            )
        });
        println!("layout: {}", places.collect::<Vec<_>>().join(" | "));
        drop(profile);
        self.send(Event::Replaced);
        self.start_draft();
    }

    /// One of the ordinary windows closed. The panel works again when all of them are.
    pub(super) fn window_closed(self: &Rc<Self>) {
        // The desktop's window for choosing a file counts: it was opened from one of PointSlate's.
        let open = self.editing.borrow().is_some() || self.chooser.borrow().is_some() || self.about.borrow().is_some();
        if !open && !self.choosing.get() {
            self.send(Event::CloseEditor);
        } else {
            self.draw();
        }
    }
}
