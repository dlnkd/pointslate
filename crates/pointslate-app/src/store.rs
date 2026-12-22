//! Remembers the panel's placement between starts, in the app's own folder for local state.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use gtk::glib;
use pointslate_core::placement::{MAX_SIZE, Placement};

/// In a Flatpak, this is inside `~/.var/app/com.dlnkd.PointSlate`.
fn path() -> PathBuf {
    let folder = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    folder.unwrap_or_else(|| glib::home_dir().join(".local/state")).join("pointslate").join("placement.json")
}

/// The saved placement, or the normal one if there is none, or none that can be read.
pub fn load() -> Placement {
    load_from(&path())
}

fn load_from(path: &Path) -> Placement {
    let mut bytes = Vec::new();
    match File::open(path).and_then(|file| file.take(MAX_SIZE as u64 + 1).read_to_end(&mut bytes)) {
        Ok(_) => Placement::from_json(&bytes).unwrap_or_else(|| {
            println!("placement: the saved one can't be used, so the panel goes to its normal place");
            Placement::default()
        }),
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                println!("placement: can't read the saved one: {error}");
            }
            Placement::default()
        }
    }
}

pub fn save(placement: &Placement) -> io::Result<()> {
    save_to(&path(), placement)
}

/// The old file stays until the new one is complete, so an interruption leaves one of the two.
fn save_to(path: &Path, placement: &Placement) -> io::Result<()> {
    let folder = path.parent().expect("it is in a folder");
    fs::create_dir_all(folder)?;
    let new = path.with_extension("new");
    let mut file = File::create(&new)?;
    file.write_all(placement.to_json().as_bytes())?;
    file.sync_all()?;
    fs::rename(&new, path)
}

#[cfg(test)]
mod tests {
    use pointslate_core::placement::{Corner, Shown, Size};

    use super::*;

    #[test]
    fn a_placement_survives_a_restart_and_a_broken_file_does_no_harm() {
        let folder = std::env::temp_dir().join(format!("pointslate-test-{}", std::process::id()));
        let path = folder.join("state").join("placement.json");
        assert_eq!(load_from(&path), Placement::default(), "there is no file yet");
        let first = Placement { corner: Corner::TopLeft, size: Size::Large, shown: Shown::Handle, screen: Some("DP-1".to_owned()) };
        save_to(&path, &first).expect("the folder is made as needed");
        assert_eq!(load_from(&path), first);
        // An interrupted attempt left something behind.
        fs::write(path.with_extension("new"), "{\"vers").expect("the folder is there");
        assert_eq!(load_from(&path), first);
        let second = Placement { corner: Corner::TopRight, ..first };
        save_to(&path, &second).expect("it replaces the leftover");
        assert_eq!(load_from(&path), second);
        fs::write(&path, "nonsense").expect("the folder is there");
        assert_eq!(load_from(&path), Placement::default());
        save_to(&path, &second).expect("a broken file can be replaced");
        assert_eq!(load_from(&path), second);
        fs::remove_dir_all(folder).expect("nothing else uses it");
    }
}
