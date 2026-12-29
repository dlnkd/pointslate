//! Remembers the panel's placement between starts, in the app's own folder for local state.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use gtk::glib;
use pointslate_core::placement::{MAX_SIZE, Placement};

#[cfg(target_os = "linux")]
mod permission;

fn path() -> PathBuf {
    path_of("placement.json")
}

fn path_of(name: &str) -> PathBuf {
    folder().join(name)
}

/// In a Flatpak, this is inside `~/.var/app/com.dlnkd.PointSlate`.
#[cfg(target_os = "linux")]
fn folder() -> PathBuf {
    let folder = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    folder.unwrap_or_else(|| glib::home_dir().join(".local/state")).join("pointslate")
}

/// `%LOCALAPPDATA%\\pointslate`, where the panels are too.
#[cfg(windows)]
pub fn folder() -> PathBuf {
    glib::user_config_dir().join("pointslate")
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

const WINDOW: &str = "window-size";

/// How large the user made the editing window, if they did.
pub fn window_size() -> Option<(i32, i32)> {
    size_from(&fs::read_to_string(path_of(WINDOW)).ok()?)
}

fn size_from(text: &str) -> Option<(i32, i32)> {
    let (width, height) = text.trim().split_once(' ')?;
    let side = |text: &str| text.parse().ok().filter(|side| (200..=20_000).contains(side));
    Some((side(width)?, side(height)?))
}

/// Nothing depends on it, so it does no harm if this doesn't work.
pub fn save_window_size((width, height): (i32, i32)) {
    let path = path_of(WINDOW);
    let text = format!("{width} {height}\n");
    if size_from(&text).is_some() && window_size() != Some((width, height)) {
        let folder = path.parent().expect("it is in a folder");
        if let Err(error) = fs::create_dir_all(folder).and_then(|()| fs::write(&path, text)) {
            println!("edit: can't save the window's size: {error}");
        }
    }
}

#[cfg(target_os = "linux")]
pub use permission::{Permission, forget_permission, keep_permission, permission};

#[cfg(test)]
mod tests {
    use pointslate_core::placement::{Corner, Place};

    use super::*;

    #[test]
    fn only_a_size_that_a_window_can_have_is_used() {
        assert_eq!(size_from("1300 900\n"), Some((1300, 900)));
        for bad in ["", "1300", "1300 0", "-1 -1", "9 9", "1300 900 1", "99999999999 900", "wide high"] {
            assert_eq!(size_from(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_placement_survives_a_restart_and_a_broken_file_does_no_harm() {
        let folder = std::env::temp_dir().join(format!("pointslate-test-{}", std::process::id()));
        let path = folder.join("state").join("placement.json");
        assert_eq!(load_from(&path), Placement::default(), "there is no file yet");
        let first = Placement { place: Place::At(40, 300), scale: 1260, padding: 30, screen: Some("DP-1".to_owned()) };
        save_to(&path, &first).expect("the folder is made as needed");
        assert_eq!(load_from(&path), first);
        // An interrupted attempt left something behind.
        fs::write(path.with_extension("new"), "{\"vers").expect("the folder is there");
        assert_eq!(load_from(&path), first);
        let second = Placement { place: Place::Corner(Corner::TopRight), ..first };
        save_to(&path, &second).expect("it replaces the leftover");
        assert_eq!(load_from(&path), second);
        fs::write(&path, "nonsense").expect("the folder is there");
        assert_eq!(load_from(&path), Placement::default());
        save_to(&path, &second).expect("a broken file can be replaced");
        assert_eq!(load_from(&path), second);
        fs::remove_dir_all(folder).expect("nothing else uses it");
    }
}
