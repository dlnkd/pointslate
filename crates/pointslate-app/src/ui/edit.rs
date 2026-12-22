//! The editor window: a draft of the panel, saving it, and what happens to it when PointSlate quits.

use super::*;

impl Ui {
    /// Opens the editor, an ordinary window that takes the keyboard focus, or raises it. It works on a draft, which only
    /// becomes the panel when it is saved.
    pub(super) fn open_editor(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        if let Some(open) = &*self.tiles_window.borrow() {
            open.window.present();
            return;
        }
        let placement = gtk::Button::with_mnemonic("_Placement…");
        // An ordinary window is where the desktop puts it.
        placement.set_visible(self.floating);
        // Short, so that the four fit next to each other.
        let quit = gtk::Button::with_mnemonic("_Quit");
        quit.set_tooltip_text(Some("Quit PointSlate"));
        let cancel = gtk::Button::with_mnemonic("_Cancel");
        let save = gtk::Button::with_mnemonic("_Save panel");
        save.add_css_class("suggested-action");
        save.set_sensitive(false);
        let saving = save.clone();
        // While the saved file can't be read, saving what is shown is the way out, also without a change.
        let unreadable = self.unreadable.get();
        let backup = if unreadable.is_none() { saving::backup(&self.folder).map(|saved| saved.panel().clone()) } else { None };
        let editor = TileEditor::new(&self.profile.borrow(), backup, move |editor| {
            saving.set_sensitive((editor.is_changed() || unreadable.is_some()) && editor.result().is_some());
        });
        if let Some((why, shown)) = unreadable {
            let shown = match shown {
                StandIn::Backup => "the one from before the last save",
                StandIn::Start => "the panel that PointSlate starts with",
                StandIn::InUse => "the panel that you were using",
            };
            editor.say(&format!("{} This is {shown}. Save panel puts it in the file's place.", cant_read(why)));
        }
        // On a small screen the window can be smaller than what is in it.
        let scrolled =
            gtk::ScrolledWindow::builder().child(&editor.root).propagate_natural_width(true).propagate_natural_height(true).build();
        let window = dialog(&self.app, "Edit panel", &[scrolled.upcast_ref()], &[&placement, &quit, &cancel, &save]);
        // As high as what is in it, where the screen has room for that.
        window.set_default_size(DIALOG, -1);
        let ui = Rc::downgrade(self);
        placement.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.open_placement();
            }
        });
        let ui = Rc::downgrade(self);
        quit.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.quit();
            }
        });
        let closing = window.clone();
        cancel.connect_clicked(move |_| closing.close());
        // Set once the draft may go: it was saved, or the user said so.
        let done = Rc::new(Cell::new(false));
        let (ui, draft, closing, finished) = (Rc::downgrade(self), Rc::downgrade(&editor), window.clone(), done.clone());
        save.connect_clicked(move |_| {
            if let (Some(ui), Some(editor)) = (ui.upgrade(), draft.upgrade()) {
                ui.save(&closing, &editor, &finished, None);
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
        self.tiles_window.replace(Some(TilesWindow { window: window.clone(), editor }));
        window.present();
    }

    /// Saves the editor's draft and makes it the panel in use. If the saved file isn't the one that PointSlate last read
    /// or wrote, nothing is written until the user has said what should happen. `answer` is what they said, if they did.
    pub(super) fn save(
        self: &Rc<Self>,
        window: &gtk::ApplicationWindow,
        editor: &Rc<TileEditor>,
        done: &Rc<Cell<bool>>,
        answer: Option<Answer>,
    ) {
        // An answer only counts for the draft that the question was about, in the window that is still open.
        let open = self.tiles_window.borrow().as_ref().is_some_and(|open| open.window == *window);
        let Some(profile) = editor.result().filter(|_| open) else { return };
        let known = self.known.borrow().clone();
        let expected = match &answer {
            None => Expected::Known(known.as_ref()),
            Some(Answer::Replace(theirs)) => Expected::Replacing(theirs),
            Some(Answer::OverUnreadable) => Expected::Unreadable,
        };
        let next = self.stored.borrow().with_panel(profile.clone());
        let ask = |message: &str, detail: &str, buttons: &[&str], answered: Box<dyn Fn(i32)>| {
            let question =
                gtk::AlertDialog::builder().modal(true).message(message).detail(detail).cancel_button(0).default_button(0).build();
            question.set_buttons(buttons);
            question.choose(Some(window), gio::Cancellable::NONE, move |answer| answered(answer.unwrap_or(0)));
        };
        let again = |answer: fn(Saved) -> Answer, theirs: Saved| {
            let (ui, window, editor, done) = (self.clone(), window.clone(), editor.clone(), done.clone());
            move || ui.save(&window, &editor, &done, Some(answer(theirs.clone())))
        };
        match saving::commit(&self.folder, expected, &next) {
            Ok(saved) => {
                println!("panels: saved revision {}", saved.revision);
                self.stored.replace(saved.clone());
                self.known.replace(Some(saved));
                self.unreadable.set(None);
                self.take_over(profile);
                done.set(true);
                window.close();
            }
            Err(Refused::Failed(why)) => {
                println!("panels: not saved: {why}");
                editor.say(&format!("Saving didn't work: {why}. Your last saved panel is unchanged, and this draft is still open."));
            }
            Err(Refused::Changed(theirs)) => {
                println!("panels: not saved: the file is another one now, with revision {}", theirs.revision);
                let replace = again(Answer::Replace, (*theirs).clone());
                let (ui, closing, done) = (self.clone(), window.clone(), done.clone());
                ask(
                    "The saved panel has changed",
                    "Its file isn't the one that PointSlate last read or wrote. Nothing was written. \
                     If you replace it, it is kept as the copy from before the last save.",
                    &["Keep editing", "Use the saved one", "Replace it"],
                    Box::new(move |answer| match answer {
                        1 => {
                            let panel = theirs.panel().clone();
                            ui.stored.replace((*theirs).clone());
                            ui.known.replace(Some((*theirs).clone()));
                            ui.unreadable.set(None);
                            ui.take_over(panel);
                            done.set(true);
                            closing.close();
                        }
                        2 => replace(),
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
                let replace = again(|_| Answer::OverUnreadable, next.clone());
                ask(
                    "The saved panel can't be read",
                    &format!(
                        "{} Saving puts this draft in its place. The file that can't be read is kept next to it, under another name.",
                        cant_read(why)
                    ),
                    &["Keep editing", "Save anyway"],
                    Box::new(move |answer| {
                        if answer == 1 {
                            replace();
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

    /// Makes a finished draft the panel in use. It stays paused: the tiles under the pointer may be other ones now.
    pub(super) fn take_over(self: &Rc<Self>, profile: Profile) {
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let tiles = lay_out(&profile, &self.grid);
        let size = self.spot.borrow().size;
        for tile in &tiles {
            tile.resize(size);
        }
        self.title.set_label(profile.name());
        self.example.set(profile == Profile::browser());
        self.tiles.replace(tiles);
        self.profile.replace(profile);
        self.result.take();
        println!("edit: saved");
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

    /// One of the two ordinary windows closed. The panel can be armed again when both are.
    pub(super) fn window_closed(self: &Rc<Self>) {
        if self.editor.borrow().is_none() && self.tiles_window.borrow().is_none() {
            self.send(Event::CloseEditor);
        } else {
            self.draw();
        }
    }
}
