//! Choosing an image for the draft: the desktop's window for the file, and the copy that PointSlate keeps of it.

use super::*;
use crate::editor::Behind;
use crate::images;

impl Ui {
    /// Asks for an image, and puts it behind what the editor asked it for.
    pub(super) fn choose_image(self: &Rc<Self>, behind: Behind) {
        let Some((window, editor)) = self.draft() else { return };
        // One of the desktop's windows at a time.
        if self.choosing.get() {
            return;
        }
        let (pictures, all) = (gtk::FileFilter::new(), gtk::FileFilter::new());
        pictures.set_name(Some("Images"));
        if cfg!(windows) {
            // Its window for files only knows their endings. These are what the libraries there can read: no WebP.
            for ending in ["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff"] {
                pictures.add_suffix(ending);
            }
        } else {
            pictures.add_mime_type("image/*");
        }
        all.set_name(Some("All files"));
        all.add_pattern("*");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&pictures);
        filters.append(&all);
        let chooser = gtk::FileDialog::builder().title("Choose an image").modal(true).accept_label("_Open").filters(&filters).build();
        // The desktop's window is not PointSlate's, and the panel must not lie over its buttons.
        self.choosing.set(true);
        self.draw();
        let ui = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let chosen = chooser.open_future(Some(&window)).await;
            if let Some(ui) = ui.upgrade() {
                ui.choosing.set(false);
                // It counted as one of PointSlate's windows, and may have been the last one open.
                ui.window_closed();
            }
            let result = match chosen {
                Ok(file) => take(&file).await,
                // Closed without a file: nothing was asked for.
                Err(error) if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) => return,
                Err(_) => Err("Your desktop's window for choosing a file didn't work.".to_owned()),
            };
            // The draft may be another one by now, and then nobody is waiting for this.
            if !ui.upgrade().is_some_and(|ui| ui.is_draft(&editor)) {
                return;
            }
            match result {
                Ok(image) => {
                    println!("images: one was chosen");
                    editor.set_image(&behind, Some(image));
                }
                Err(why) => {
                    println!("images: not used");
                    editor.say(&format!("{why} Nothing was changed."));
                }
            }
        });
    }
}

/// Reads the file and keeps a copy. The error is a sentence.
async fn take(file: &gio::File) -> Result<pointslate_core::profile::Image, String> {
    let content = import::read_up_to(file, images::MAX_FILE).await.map_err(|error| {
        // Not the system's words, which have the file's name in them.
        format!("PointSlate couldn't read that file: {}.", import::unread(&error))
    })?;
    let copy = gio::spawn_blocking(move || images::read(&content)).await.unwrap_or(Err(images::Unusable::NoImage));
    let copy = copy.map_err(|why| format!("PointSlate can't use that file: {}.", why.why()))?;
    images::keep(&Folder::of_the_app(), &copy).map_err(|error| format!("The image couldn't be saved: {error}."))?;
    Ok(copy.image)
}
