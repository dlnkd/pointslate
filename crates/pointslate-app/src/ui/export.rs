//! A panel as a file to pass on: the desktop's window for where it goes, and writing it there. The file has the panel
//! and nothing else, and nothing of PointSlate changes by writing it.

use super::*;

const UNCHANGED: &str = "PointSlate's own slates are as they were.";

/// The sentence for a copy of a saved panel that was written.
fn written(panel: &Profile) -> String {
    format!("A copy of \u{201c}{}\u{201d} is in the file you chose.{} {UNCHANGED}", panel.name(), without_images(panel))
}

/// What the file doesn't have, if the panel does.
fn without_images(panel: &Profile) -> &'static str {
    if panel.images().next().is_some() { " Its images aren't in it: those stay on this computer." } else { "" }
}

/// The same for the editor's draft, which is neither saved by this nor the panel of that name.
fn draft_written(draft: &Profile) -> String {
    format!("A copy of this draft is in the file you chose.{} The draft itself is still not saved.", without_images(draft))
}

/// Why a file couldn't be written, in PointSlate's own words: the system's would have the file's name in them.
fn unwritten(error: &glib::Error) -> &'static str {
    match error.kind::<gio::IOErrorEnum>() {
        Some(gio::IOErrorEnum::PermissionDenied) => "you aren't allowed to write there",
        Some(gio::IOErrorEnum::NoSpace) => "there is no room left there",
        Some(gio::IOErrorEnum::ReadOnly) => "nothing can be written there",
        Some(gio::IOErrorEnum::IsDirectory | gio::IOErrorEnum::WouldMerge) => "there is a folder of that name",
        Some(gio::IOErrorEnum::NotFound) => "the folder for it isn't there any more",
        Some(gio::IOErrorEnum::InvalidFilename | gio::IOErrorEnum::FilenameTooLong) => "that name can't be used for a file there",
        _ => "the file couldn't be written",
    }
}

/// A name for the file, from the panel's name: the same, without what a file's name can't have on some disk or
/// shouldn't start with. The user can change it in the desktop's window.
fn file_name(panel: &str) -> String {
    let odd = |c: char| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control();
    let kept: String = panel.chars().map(|c| if odd(c) { ' ' } else { c }).collect();
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept = kept.trim_start_matches(['.', ' ']).trim_end_matches(['.', ' ']);
    format!("{}.json", if kept.is_empty() { "slate" } else { kept })
}

/// Writes a file so that there is never less than before: the content goes into a new file next to it, and only when
/// all of it is there does that file get the name, in the place of one that had it. If anything fails, the new file is
/// taken away again and a file of that name is as it was. The system's own way of replacing a file doesn't promise
/// that: where it can't make its new file, it empties the old one first.
async fn write(file: &gio::File, content: &[u8]) -> Result<(), glib::Error> {
    let priority = glib::Priority::DEFAULT;
    let folder = file.parent().ok_or_else(|| glib::Error::new(gio::IOErrorEnum::NotFound, "no folder"))?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let part = folder.child(format!(".pointslate-{:x}-{stamp:x}.part", std::process::id()));
    // Only if there is no such file yet: nothing of anybody's is written over here.
    let stream = part.create_future(gio::FileCreateFlags::NONE, priority).await?;
    let wrote = match stream.write_all_future(content.to_vec(), priority).await {
        Ok((_, _, None)) => Ok(()),
        Ok((_, _, Some(error))) | Err((_, error)) => Err(error),
    };
    // Closed either way. An error at closing is one of writing: the last of the content may not have got there.
    let closed = stream.close_future(priority).await;
    let moved = match wrote.and(closed) {
        // One step of the system's, in the same folder: there is no moment with half a file under that name.
        Ok(()) => part.move_(file, gio::FileCopyFlags::OVERWRITE, gio::Cancellable::NONE, None),
        Err(error) => Err(error),
    };
    if moved.is_err() {
        let _ = part.delete_future(priority).await;
    }
    moved
}

impl Ui {
    /// Exports the panel in use, from the list of panels.
    pub(super) fn export(self: &Rc<Self>) {
        let Some(parent) = self.editing.borrow().as_ref().map(edit::Editing::window) else { return };
        let panel = self.stored.borrow().panel().clone();
        // What an earlier export said is about another file.
        self.show_profiles(None);
        let (open, done) = (parent.clone(), written(&panel));
        self.save_copy(&parent, panel, done, move |ui, message| {
            // In the list, if it is still the one that asked. Otherwise on the panel, so that it isn't lost.
            if ui.editing.borrow().as_ref().is_some_and(|now| now.window() == open) {
                ui.show_profiles(Some(message));
            } else {
                ui.note_result(message);
            }
        });
    }

    /// Exports the editor's draft. The draft and what is saved stay as they are.
    pub(super) fn export_draft(self: &Rc<Self>) {
        let Some((window, editor)) = self.draft() else { return };
        let Some(draft) = editor.result() else { return };
        let done = draft_written(&draft);
        self.save_copy(&window, draft, done, move |ui, message| {
            if ui.is_draft(&editor) {
                editor.say(message);
            } else {
                ui.note_result(message);
            }
        });
    }

    /// Asks where a panel should go as a file, and writes it there. `tell` gets how that ended: `done` if the file is
    /// there as it was meant, or what went wrong. It gets nothing if the user closed the desktop's window without
    /// choosing. Where a file is replaced, the desktop's window asks first: that is its part, and the user's doing.
    fn save_copy(self: &Rc<Self>, parent: &gtk::ApplicationWindow, panel: Profile, done: String, tell: impl Fn(&Rc<Self>, &str) + 'static) {
        // One of the desktop's windows at a time.
        if self.choosing.get() {
            return;
        }
        let (json, all) = (gtk::FileFilter::new(), gtk::FileFilter::new());
        json.set_name(Some("Slates"));
        json.add_pattern("*.json");
        json.add_pattern("*.JSON");
        all.set_name(Some("All files"));
        all.add_pattern("*");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&json);
        filters.append(&all);
        let chooser = gtk::FileDialog::builder()
            .title("Export a slate")
            .modal(true)
            .accept_label("_Save")
            .initial_name(file_name(panel.name()))
            .filters(&filters)
            .build();
        // The desktop's window is not PointSlate's, and the panel must not lie over its buttons.
        self.choosing.set(true);
        self.draw();
        let (ui, parent) = (Rc::downgrade(self), parent.clone());
        glib::spawn_future_local(async move {
            let chosen = chooser.save_future(Some(&parent)).await;
            let Some(ui) = ui.upgrade() else { return };
            ui.choosing.set(false);
            // It counted as one of PointSlate's windows, and may have been the last one open.
            ui.window_closed();
            let file = match chosen {
                Ok(file) => file,
                // Closed without a place for the file: nothing was asked for.
                Err(error) if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) => return,
                Err(_) => {
                    println!("export: no chooser");
                    tell(&ui, "Your desktop's window for choosing a file didn't work. Nothing was written.");
                    return;
                }
            };
            // What the format has, with the buttons in the order of their places. The reader that checks files from
            // elsewhere has to take it as this panel, or it isn't written.
            let content = panel.portable();
            let same =
                |read: Profile| read.name() == panel.name() && read.buttons().len() == panel.buttons().len() && read.portable() == content;
            if !Profile::from_json(content.as_bytes()).is_ok_and(same) {
                println!("export: not a panel");
                tell(
                    &ui,
                    &format!("Exporting didn't work: PointSlate couldn't make a file of this slate. Nothing was written, and {UNCHANGED}"),
                );
                return;
            }
            if let Err(error) = write(&file, content.as_bytes()).await {
                println!("export: not written");
                let why = unwritten(&error);
                tell(&ui, &format!("Exporting didn't work: {why}. Nothing was written: a file of that name is as it was. {UNCHANGED}"));
                return;
            }
            // Read once more: a file that isn't what was meant is said, and not passed on as a good copy.
            match import::read(&file).await {
                Ok(bytes) if bytes == content.as_bytes() => {
                    println!("export: a panel with {} buttons, {} bytes", panel.buttons().len(), content.len());
                    tell(&ui, &done);
                }
                Ok(_) => {
                    println!("export: not as written");
                    tell(&ui, &format!("Exporting didn't work: the file isn't what PointSlate wrote. Don't pass it on. {UNCHANGED}"));
                }
                Err(_) => {
                    println!("export: not checked");
                    tell(&ui, &format!("The file was written, but PointSlate couldn't read it again to check it. {UNCHANGED}"));
                }
            }
        });
    }

    /// Puts a sentence where the answer to a tap goes, for something that ended after its window was closed.
    fn note_result(self: &Rc<Self>, message: &str) {
        self.answer(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_named_after_its_panel_without_what_a_name_can_not_have() {
        assert_eq!(file_name("Browser"), "Browser.json");
        assert_eq!(file_name("Play / pause"), "Play pause.json");
        assert_eq!(file_name("..\\..\\etc/passwd"), "etc passwd.json");
        assert_eq!(file_name("a:b"), "a b.json");
        assert_eq!(file_name("What? <now> \"this\" | *that*"), "What now this that.json");
        assert_eq!(file_name(".hidden"), "hidden.json");
        assert_eq!(file_name("ends with dots..."), "ends with dots.json");
        assert_eq!(file_name("  two   words "), "two words.json");
        assert_eq!(file_name("日本 🎵"), "日本 🎵.json");
        for nothing in ["", " ", "...", "/", "\\/:", "?*"] {
            assert_eq!(file_name(nothing), "slate.json", "{nothing:?}");
        }
    }

    #[test]
    fn what_is_said_fits_what_was_exported() {
        assert_eq!(
            written(&Profile::browser()),
            "A copy of \u{201c}Browser\u{201d} is in the file you chose. PointSlate's own slates are as they were."
        );
        // A draft isn't the panel of that name, and it isn't saved by being exported.
        let mut draft = Profile::browser();
        assert!(!draft_written(&draft).contains('\u{201c}') && !draft_written(&draft).contains("images"));
        draft.background.image = pointslate_core::profile::Image::new("0".repeat(32));
        assert!(draft_written(&draft).contains("images") && draft_written(&draft).ends_with("still not saved."));
    }
}
