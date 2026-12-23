//! The editor window: a draft of the panel, saving it, and what happens to it when PointSlate quits.

use super::*;

impl Ui {
    /// Opens the editor, an ordinary window that takes the keyboard focus, or raises it. It works on a draft, which only
    /// becomes the panel when it is saved.
    pub(super) fn open_editor(self: &Rc<Self>) {
        // The draft is of the panel in use, which stays that one while the editor is open.
        self.close_profiles();
        self.send(Event::OpenEditor);
        if let Some(open) = &*self.tiles_window.borrow() {
            open.window.present();
            return;
        }
        let restore = gtk::Button::with_mnemonic("Restore _previous save");
        restore.set_tooltip_text(Some("Puts the panel from before the last save into this draft"));
        let cancel = gtk::Button::with_mnemonic("_Cancel");
        let save = gtk::Button::with_mnemonic("_Save panel");
        save.add_css_class("suggested-action");
        save.set_sensitive(false);
        // For a draft that can't be saved: it appears when saving has failed.
        let export = gtk::Button::builder().label("E_xport draft…").use_underline(true).visible(false).build();
        export.set_tooltip_text(Some("A copy of this draft as a file, which Import in the list of panels can add later"));
        let (saving, restoring, exporting) = (save.clone(), restore.clone(), export.clone());
        // While the saved file can't be read, saving what is shown is the way out, also without a change.
        let unreadable = self.unreadable.get();
        // Of this panel, which is the one of this name. A panel that was renamed since then has none to go back to.
        let name = self.profile.borrow().name().to_owned();
        let before = |saved: Saved| saved.panels().iter().find(|panel| panel.name() == name).cloned();
        let backup = if unreadable.is_none() { saving::backup(&self.folder).and_then(before) } else { None };
        let editor = TileEditor::new(&self.profile.borrow(), backup, move |editor| {
            saving.set_sensitive((editor.is_changed() || unreadable.is_some()) && editor.result().is_some());
            restoring.set_sensitive(editor.can_restore());
            exporting.set_sensitive(editor.result().is_some());
        });
        if let Some((why, shown)) = unreadable {
            let shown = match shown {
                StandIn::Backup => "the one from before the last save",
                StandIn::Start => "the panel that PointSlate starts with",
                StandIn::InUse => "the panel that you were using",
            };
            editor.say(&format!("{} This is {shown}. Save panel puts it in the file's place.", cant_read(why)));
        }
        let window = dialog(&self.app, "Edit panel", &[editor.root.upcast_ref()], &[&export, &restore, &cancel, &save]);
        let ui = Rc::downgrade(self);
        export.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.export_draft();
            }
        });
        let draft = Rc::downgrade(&editor);
        restore.connect_clicked(move |_| {
            if let Some(editor) = draft.upgrade() {
                editor.restore();
            }
        });
        let closing = window.clone();
        cancel.connect_clicked(move |_| closing.close());
        // Set once the draft may go: it was saved, or the user said so.
        let done = Rc::new(Cell::new(false));
        let (ui, draft, closing, finished) = (Rc::downgrade(self), Rc::downgrade(&editor), window.clone(), done.clone());
        save.connect_clicked(move |_| {
            if let (Some(ui), Some(editor)) = (ui.upgrade(), draft.upgrade()) {
                ui.save(&closing, &editor, &finished);
            }
        });
        let (ui, draft) = (Rc::downgrade(self), Rc::downgrade(&editor));
        window.connect_close_request(move |window| {
            if draft.upgrade().is_some_and(|editor| editor.is_changed()) && !done.get() {
                let question = gtk::AlertDialog::builder()
                    .modal(true)
                    .message("Discard your changes?")
                    .detail("The panel stays as it was.")
                    .buttons(["Keep editing", "Discard"])
                    .cancel_button(0)
                    .default_button(0)
                    .build();
                let (closing, done) = (window.clone(), done.clone());
                question.choose(Some(window), gio::Cancellable::NONE, move |answer| {
                    if answer == Ok(1) {
                        done.set(true);
                        closing.close();
                    }
                });
                return glib::Propagation::Stop;
            }
            if let Some(ui) = ui.upgrade() {
                ui.tiles_window.replace(None);
                ui.window_closed();
            }
            glib::Propagation::Proceed
        });
        self.follow_size(&window);
        // What the editor has to say when it opens, such as why the saved panel isn't the one shown.
        let draft = Rc::downgrade(&editor);
        say_when_active(&window, move || draft.upgrade().map(|editor| editor.says()).unwrap_or_default());
        // Escape ends a move wherever the keyboard is in the window, also on the window's own buttons, before it
        // closes anything.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let draft = Rc::downgrade(&editor);
        keys.connect_key_pressed(move |_, key, _, _| match draft.upgrade() {
            Some(editor) if key == gdk::Key::Escape && editor.give_up_move() => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        window.add_controller(keys);
        self.tiles_window.replace(Some(TilesWindow { window: window.clone(), editor, export }));
        // The panel makes room now.
        self.draw();
        window.present();
    }

    /// Saves the editor's draft and makes it the panel in use.
    pub(super) fn save(self: &Rc<Self>, window: &gtk::ApplicationWindow, editor: &Rc<TileEditor>, done: &Rc<Cell<bool>>) {
        let Some(profile) = editor.result() else { return };
        let next = self.stored.borrow().with_panel(profile);
        let (open, closing, editor, done) = (window.clone(), window.clone(), editor.clone(), done.clone());
        let asker = Asker {
            window: window.clone(),
            keep: "Keep editing",
            // An answer only counts for the draft that the question was about, in the window that is still open.
            still: Box::new(move |ui| ui.tiles_window.borrow().as_ref().is_some_and(|now| now.window == open)),
            then: Box::new(move |ui, wrote| match wrote {
                Wrote::Saved | Wrote::Theirs => {
                    let panel = ui.stored.borrow().panel().clone();
                    ui.take_over(panel, "edit: saved");
                    done.set(true);
                    closing.close();
                }
                Wrote::Failed(why) => {
                    // The draft doesn't have to be lost with it: the button for that is named, because it is new here.
                    editor.say(&format!(
                        "Saving didn't work: {why}. With Export draft you can keep the draft as a file. Your last saved panel is unchanged, and this draft is still open."
                    ));
                    if let Some(open) = &*ui.tiles_window.borrow() {
                        open.export.set_visible(true);
                    }
                }
                Wrote::Dropped => {}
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
                    "The saved panel has changed",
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
                    "The saved panel can't be read",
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
        let open = self.tiles_window.borrow().as_ref().filter(|open| open.editor.is_changed()).map(|open| open.window.clone());
        let Some(window) = open else {
            self.app.quit();
            return;
        };
        window.present();
        let question = gtk::AlertDialog::builder()
            .modal(true)
            .message("Quit without saving?")
            .detail("The panel stays as it was, and your changes are lost.")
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

    /// Makes a finished draft, or another panel, the panel in use. It stays paused: the tiles under the pointer may be
    /// other ones now. `why` goes into the log.
    pub(super) fn take_over(self: &Rc<Self>, profile: Profile, why: &str) {
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let tiles = lay_out(&profile, &self.grid);
        let size = self.spot.borrow().size;
        for tile in &tiles {
            tile.resize(size);
        }
        self.title.set_label(profile.name());
        self.choose.update_property(&[gtk::accessible::Property::Label(&profiles::spoken(profile.name()))]);
        self.example.set(profile.buttons() == Profile::browser().buttons());
        self.tiles.replace(tiles);
        self.profile.replace(profile);
        self.result.take();
        println!("{why}");
        // What is where, for the checks: two ways of arranging have to end in the same panel.
        let profile = self.profile.borrow();
        let mut places: Vec<_> = profile.buttons().iter().collect();
        places.sort_by_key(|button| button.slot.number());
        let places = places.iter().map(|button| {
            let action = match button.action {
                Action::Chord(chord) => chord.to_string(),
                Action::Media(media) => media.name().to_owned(),
            };
            format!(
                "{}x{} {} [{} {} {action}]",
                button.slot.number(),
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
    }

    /// One of the ordinary windows closed. The panel can be armed again when all of them are.
    pub(super) fn window_closed(self: &Rc<Self>) {
        let open = [self.editor.borrow().is_some(), self.tiles_window.borrow().is_some(), self.chooser.borrow().is_some()];
        // The desktop's window for choosing a file counts: it was opened from one of PointSlate's.
        if !open.contains(&true) && self.profiles.borrow().is_none() && !self.choosing.get() {
            self.send(Event::CloseEditor);
        } else {
            self.draw();
        }
    }
}
