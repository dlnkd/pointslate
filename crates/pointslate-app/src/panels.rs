//! The folder that keeps the user's panels, in the app's own place for its settings. The steps of saving are in
//! pointslate_core::store.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::PathBuf;

use gtk::glib;
use pointslate_core::store::Files;

pub struct Folder(PathBuf);

impl Folder {
    /// In a Flatpak, this is inside `~/.var/app/com.dlnkd.PointSlate`.
    pub fn of_the_app() -> Self {
        Self(glib::user_config_dir().join("pointslate"))
    }

    #[cfg(test)]
    pub fn at(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Files for Folder {
    fn read(&self, name: &str, limit: usize) -> io::Result<Option<Vec<u8>>> {
        let file = match File::open(self.0.join(name)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let mut content = Vec::new();
        file.take(limit as u64 + 1).read_to_end(&mut content)?;
        Ok(Some(content))
    }

    fn exists(&self, name: &str) -> bool {
        // Also for something that is there but can't be looked at.
        self.0.join(name).symlink_metadata().is_ok()
    }

    fn write(&self, name: &str, content: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let mut file = File::create(self.0.join(name))?;
        file.write_all(content)?;
        file.sync_all()
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        fs::rename(self.0.join(from), self.0.join(to))
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        match fs::remove_file(self.0.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn copy(&self, from: &str, to: &str) -> io::Result<()> {
        fs::copy(self.0.join(from), self.0.join(to))?;
        // Windows only writes out a file that was opened for writing.
        File::options().read(true).write(cfg!(windows)).open(self.0.join(to))?.sync_all()
    }

    fn sync(&self) -> io::Result<()> {
        // Windows has no such thing for a folder, and keeps a record of its own of what files are called.
        if cfg!(windows) {
            return Ok(());
        }
        File::open(&self.0)?.sync_all()
    }
}

#[cfg(test)]
mod tests {
    use pointslate_core::profile::Profile;
    use pointslate_core::store::{BACKUP, Expected, Loaded, MAIN, Saved, backup, commit, load};

    use super::*;

    #[test]
    fn a_real_folder_keeps_what_is_saved_and_the_save_before() {
        let folder = Folder(std::env::temp_dir().join(format!("pointslate-panels-{}", std::process::id())));
        assert_eq!(load(&folder), Loaded::Fresh, "the folder isn't even there yet");
        let first = commit(&folder, Expected::Known(None), &Saved::new(Profile::browser())).expect("the folder is made as needed");
        // An interrupted save left its new file behind.
        fs::write(folder.0.join("panels.new.json"), "{\"vers").expect("the folder is there");
        let second = commit(&folder, Expected::Known(Some(&first)), &first).expect("it replaces the leftover");
        folder.sync().expect("the names are written out");
        assert_eq!((load(&folder), backup(&folder)), (Loaded::Saved(second), Some(first)));
        let mut names: Vec<_> = fs::read_dir(&folder.0).expect("it is there").map(|entry| entry.expect("readable").file_name()).collect();
        names.sort();
        assert_eq!(names, [BACKUP, MAIN]);
        assert!(folder.exists(MAIN) && !folder.exists("panels.unreadable-1.json"));
        fs::remove_dir_all(&folder.0).expect("nothing else uses it");
    }
}
