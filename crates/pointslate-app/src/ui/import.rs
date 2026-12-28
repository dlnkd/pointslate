//! A panel from a file: choosing the file, reading it once and only as far as a panel can be long, and the window that
//! shows what is in it before it is added. Nothing of the file is in use before that, and nothing it has can be pressed.

use pointslate_core::profile::{MAX_SIZE, Media};
use pointslate_core::store::Denied;

use super::*;

/// The kit's words for a name that is taken, and what to do about it.
const TAKEN: &str = "A slate with this name already exists. Give this one another name to add it.";
const UNCHANGED: &str = "Your slates are as they were.";

/// The window that shows a panel from a file.
pub(super) struct Review {
    window: gtk::ApplicationWindow,
    name: gtk::Entry,
    add: gtk::Button,
    /// What is wrong with the name, while something is.
    message: gtk::Label,
    /// What the file has, checked.
    panel: Profile,
}

impl Review {
    pub(super) fn window(&self) -> gtk::ApplicationWindow {
        self.window.clone()
    }
}

/// What a button really does, whatever its label says.
fn resolved(action: Action) -> String {
    match action {
        Action::Chord(chord) => format!("sends {chord}"),
        Action::Media(Media::PlayPause) => "asks a media player to play or pause".to_owned(),
        Action::Media(Media::Next) => "asks a media player for the next track".to_owned(),
        Action::Media(Media::Previous) => "asks a media player for the previous track".to_owned(),
        Action::Move => "drags the slate".to_owned(),
    }
}

/// How long a file may take to be read. A panel is small, so anything slower isn't one.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);

/// Why a file couldn't be read, in PointSlate's own words: the system's would have the file's name in them, which is
/// the user's own, but not PointSlate's to put into a sentence.
pub(super) fn unread(error: &glib::Error) -> &'static str {
    match error.kind::<gio::IOErrorEnum>() {
        Some(gio::IOErrorEnum::NotFound) => "it isn't there any more",
        Some(gio::IOErrorEnum::PermissionDenied) => "you aren't allowed to open it",
        Some(gio::IOErrorEnum::IsDirectory | gio::IOErrorEnum::NotRegularFile) => "it isn't an ordinary file",
        Some(gio::IOErrorEnum::TimedOut) => "it took too long",
        _ => "it couldn't be opened",
    }
}

/// Reads a file from its start, once, but never more of it than one byte over the limit for a panel, and nothing that
/// isn't an ordinary file: something else of that name could keep the reader waiting for ever.
pub(super) async fn read(file: &gio::File) -> Result<Vec<u8>, glib::Error> {
    read_up_to(file, MAX_SIZE).await
}

/// The same with another limit.
pub(super) async fn read_up_to(file: &gio::File, most: usize) -> Result<Vec<u8>, glib::Error> {
    let reading = async {
        let info = file.query_info_future("standard::type", gio::FileQueryInfoFlags::NONE, glib::Priority::DEFAULT).await?;
        if info.file_type() != gio::FileType::Regular {
            return Err(glib::Error::new(gio::IOErrorEnum::NotRegularFile, "not an ordinary file"));
        }
        let stream = file.read_future(glib::Priority::DEFAULT).await?;
        let (mut bytes, limit) = (Vec::new(), most + 1);
        while bytes.len() < limit {
            // A short read of a large image should not allocate the entire remaining limit each time.
            let chunk = (limit - bytes.len()).min(256 * 1024);
            let part = stream.read_bytes_future(chunk, glib::Priority::DEFAULT).await?;
            if part.is_empty() {
                break;
            }
            bytes.extend_from_slice(&part);
        }
        Ok(bytes)
    };
    // Giving up drops what was under way, which stops it.
    match futures_util::future::select(std::pin::pin!(reading), glib::timeout_future(PATIENCE)).await {
        futures_util::future::Either::Left((read, _)) => read,
        futures_util::future::Either::Right(_) => Err(glib::Error::new(gio::IOErrorEnum::TimedOut, "too slow")),
    }
}

impl Ui {
    /// Asks for a file, and shows the panel in it. A file that isn't a panel changes nothing, and the list says why.
    pub(super) fn import(self: &Rc<Self>) {
        let Some(parent) = self.editing.borrow().as_ref().map(edit::Editing::window) else { return };
        // One at a time.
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
        let chooser = gtk::FileDialog::builder().title("Import a slate").modal(true).accept_label("_Open").filters(&filters).build();
        // The desktop's window for choosing a file is not PointSlate's, and the panel must not lie over its buttons.
        self.choosing.set(true);
        self.draw();
        let ui = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let chosen = chooser.open_future(Some(&parent)).await;
            if let Some(ui) = ui.upgrade() {
                ui.choosing.set(false);
                // It counted as one of PointSlate's windows, and may have been the last one open.
                ui.window_closed();
            }
            let file = match chosen {
                Ok(file) => file,
                // Closed without a file: nothing was asked for.
                Err(error) if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) => return,
                Err(_) => {
                    println!("import: no chooser");
                    if let Some(ui) = ui.upgrade() {
                        ui.show_profiles(Some(&format!("Your desktop's window for choosing a file didn't work. {UNCHANGED}")));
                    }
                    return;
                }
            };
            let read = read(&file).await;
            let Some(ui) = ui.upgrade() else { return };
            // The list may have been closed in the meantime, and then nobody is waiting for this.
            if !ui.editing.borrow().as_ref().is_some_and(|open| open.window() == parent) {
                return;
            }
            let panel = match read.map(|bytes| Profile::from_json(&bytes)) {
                Ok(Ok(panel)) => panel,
                Ok(Err(refusal)) => {
                    println!("import: refused: {}", refusal.reason.code());
                    ui.show_profiles(Some(&format!("That file isn't a slate that PointSlate can add. {refusal} {UNCHANGED}")));
                    return;
                }
                Err(error) => {
                    println!("import: not read");
                    ui.show_profiles(Some(&format!("PointSlate couldn't read that file: {}. {UNCHANGED}", unread(&error))));
                    return;
                }
            };
            println!("import: a panel with {} buttons", panel.buttons().len());
            ui.show_profiles(None);
            ui.open_review(&parent, panel);
        });
    }

    /// Shows a panel from a file: what it looks like, what each of its buttons really does, and the name it would get.
    fn open_review(self: &Rc<Self>, parent: &gtk::ApplicationWindow, panel: Profile) {
        self.close_review();
        let intro = gtk::Label::builder()
            .label("This is the slate in the file. Nothing of it is in use until you add it, and its buttons can't be pressed here.")
            .wrap(true)
            .max_width_chars(48)
            .xalign(0.0)
            .build();
        // The picture, as the panel would show it. Its tiles are no buttons: the list below says what they are.
        let grid = gtk::Grid::builder().column_homogeneous(true).row_homogeneous(true).column_spacing(GAP).row_spacing(GAP).build();
        for (tile, button) in lay_out_as(&panel, &grid, gtk::AccessibleRole::Presentation).iter().zip(panel.buttons()) {
            tile.draw(button, false, false, None, None);
        }
        let scaled = Scaled::new(&grid, gtk::AccessibleRole::Img);
        scaled.slate.update_property(&[gtk::accessible::Property::Label("A picture of the slate in the file")]);
        scaled.show(&panel.background);
        scaled.resize(tile::picture_scale(grid_of(&panel)), grid_of(&panel), placement::PADDING);
        let picture = tile::picture_frame(&scaled);
        // Whatever a label says, this is what the button does. The two are in columns of their own, so that no label
        // can pass for a part of what PointSlate says.
        let does = gtk::Grid::builder().column_spacing(16).row_spacing(4).accessible_role(gtk::AccessibleRole::List).build();
        does.update_property(&[gtk::accessible::Property::Label("What its buttons do")]);
        let heading = gtk::Label::builder().label("What its buttons do").xalign(0.0).css_classes(["heading"]).build();
        does.attach(&heading, 0, 0, 2, 1);
        let mut places: Vec<_> = panel.buttons().iter().collect();
        places.sort_by_key(|button| button.slot);
        let mut spoken = Vec::new();
        for (row, button) in places.into_iter().enumerate() {
            let action = resolved(button.action);
            spoken.push(format!("\u{201c}{}\u{201d} {action}", button.label.as_str()));
            // On one line whatever is in it: the format allows characters that start a new one, and a second line under
            // a label could pass for another button. Neither column makes the window wider than PointSlate's others.
            let label = gtk::Label::builder()
                .label(button.label.as_str())
                .xalign(0.0)
                .yalign(0.0)
                .single_line_mode(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(18)
                .css_classes(["heading"])
                .build();
            let action = gtk::Label::builder().label(action).xalign(0.0).yalign(0.0).hexpand(true).wrap(true).max_width_chars(26).build();
            does.attach(&label, 0, row as i32 + 1, 1, 1);
            does.attach(&action, 1, row as i32 + 1, 1, 1);
        }
        let name = gtk::Entry::builder().max_length(32).hexpand(true).text(panel.name()).build();
        let label = gtk::Label::with_mnemonic("_Name");
        label.set_mnemonic_widget(Some(&name));
        let naming = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        naming.append(&label);
        naming.append(&name);
        // Always there, with room for two lines, so that the window keeps its size when there is something to say.
        let message = gtk::Label::builder().wrap(true).max_width_chars(48).xalign(0.0).yalign(0.0).css_classes(["two-lines"]).build();
        let cancel = gtk::Button::with_mnemonic("_Cancel");
        let add = gtk::Button::with_mnemonic("_Add slate");
        add.add_css_class("suggested-action");
        // The keyboard starts in the name. A screen reader gets what the buttons do with the button that adds them.
        add.update_property(&[gtk::accessible::Property::Description(&format!("Its buttons: {}.", spoken.join("; ")))]);
        let parts = [intro.upcast_ref::<gtk::Widget>(), picture.upcast_ref(), does.upcast_ref(), naming.upcast_ref(), message.upcast_ref()];
        let window = dialog(&self.app, "Import a slate", &parts, &[&cancel, &add]);
        window.set_transient_for(Some(parent));
        window.set_modal(true);
        window.set_destroy_with_parent(true);

        let closing = window.clone();
        cancel.connect_clicked(move |_| closing.close());
        let ui = Rc::downgrade(self);
        add.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.add_reviewed();
            }
        });
        let ui = Rc::downgrade(self);
        name.connect_changed(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.show_review();
            }
        });
        let ui = Rc::downgrade(self);
        name.connect_activate(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.add_reviewed();
            }
        });
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.review.replace(None);
                ui.draw();
            }
            glib::Propagation::Proceed
        });
        // GTK would put it on the part that scrolls, where typing does nothing.
        name.grab_focus();
        self.review.replace(Some(Review { window: window.clone(), name, add, message, panel }));
        self.show_review();
        window.present();
    }

    /// Whether the panel can be added under the name in the field, and why not if it can't.
    fn show_review(&self) {
        let review = self.review.borrow();
        let Some(review) = review.as_ref() else { return };
        let problem = self.stored.borrow().with_imported(&review.panel, &review.name.text()).err();
        review.add.set_sensitive(problem.is_none());
        let text = problem.map(|denied| if denied == Denied::Taken { TAKEN } else { profiles::why(denied) });
        // For a screen reader the reason is with the field that it is about, for when the keyboard comes to it. While
        // the keyboard is in it, the reason is said when it changes: Orca doesn't always say that for a field by
        // itself, where the desktop's clock changes its own description every second.
        if review.message.text() != text.unwrap_or_default() {
            aloud::say(&review.window, text.unwrap_or_default());
        }
        review.message.set_label(text.unwrap_or_default());
        review.name.update_property(&[gtk::accessible::Property::Description(text.unwrap_or_default())]);
    }

    /// Adds the panel that is shown, under the name in the field. This is the user's yes.
    fn add_reviewed(self: &Rc<Self>) {
        let reviewed = self
            .review
            .borrow()
            .as_ref()
            .filter(|review| review.add.is_sensitive())
            .map(|review| (review.window.clone(), review.panel.clone(), review.name.text()));
        let Some((window, panel, name)) = reviewed else { return };
        window.close();
        // Saved like every change to the panels. If that fails, the list says so, and nothing was added.
        println!("import: confirmed");
        self.change(move |saved| saved.with_imported(&panel, &name));
    }

    /// Closes the window with a panel from a file, which is then forgotten.
    pub(super) fn close_review(self: &Rc<Self>) {
        let window = self.review.borrow().as_ref().map(Review::window);
        if let Some(window) = window {
            window.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use pointslate_core::profile::{Key, Letter};

    use super::*;

    #[test]
    fn reads_across_chunks_and_stops_one_byte_past_the_limit() {
        let (file, stream) = gio::File::new_tmp(Some("pointslate-read-XXXXXX")).unwrap();
        let data = vec![42; 300_000];
        stream.output_stream().write_all(&data, gio::Cancellable::NONE).unwrap();
        stream.close(gio::Cancellable::NONE).unwrap();
        let context = glib::MainContext::new();
        context
            .with_thread_default(|| {
                for limit in [0, 262_144, data.len() - 1, data.len(), data.len() + 1] {
                    let bytes = context.block_on(read_up_to(&file, limit)).unwrap();
                    assert_eq!(bytes.len(), (limit + 1).min(data.len()));
                    assert!(bytes == data[..bytes.len()]);
                }
            })
            .unwrap();
        file.delete(gio::Cancellable::NONE).unwrap();
    }

    #[test]
    fn what_a_button_does_is_said_whatever_its_label_is() {
        let quit = Action::Chord(Chord::ctrl(false, Key::Letter(Letter::new('Q').expect("a capital"))));
        assert_eq!(resolved(quit), "sends Ctrl+Q");
        let tab = Action::Chord(Chord::ctrl(true, Key::TAB));
        assert_eq!(resolved(tab), "sends Ctrl+Shift+Tab");
        let all: std::collections::BTreeSet<_> = Media::ALL.iter().map(|&media| resolved(Action::Media(media))).collect();
        assert_eq!(all.len(), Media::ALL.len());
        assert!(all.iter().all(|text| text.starts_with("asks a media player ")));
    }
}
