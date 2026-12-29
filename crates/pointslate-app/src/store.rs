//! Remembers the panel's placement between starts, in the app's own folder for local state.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use gtk::glib;
use pointslate_core::placement::{MAX_SIZE, Placement};

/// In a Flatpak, this is inside `~/.var/app/com.dlnkd.PointSlate`.
fn path() -> PathBuf {
    path_of("placement.json")
}

fn path_of(name: &str) -> PathBuf {
    let folder = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    folder.unwrap_or_else(|| glib::home_dir().join(".local/state")).join("pointslate").join(name)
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

const PERMISSION: &str = "permission";
/// The desktops' tokens are far shorter.
const LONGEST_TOKEN: usize = 1024;

/// What lets PointSlate use the keyboard after its next start without a question. There only is one if the user wanted
/// that. It isn't printed anywhere, so it has no Debug.
#[derive(Clone, PartialEq, Eq)]
pub struct Permission {
    /// The desktop's word for it. Each start uses it up and gives the next one, which can be the same again.
    pub token: String,
    /// The desktop didn't say which keyboard layout is on when that was tested. It can only be tested while a window of
    /// PointSlate has the keyboard, and a start without a question has none.
    pub silent: bool,
}

/// The permission that is remembered, if there is one that can be used.
pub fn permission() -> Option<Permission> {
    permission_from(&path_of(PERMISSION))
}

fn permission_from(path: &Path) -> Option<Permission> {
    let mut text = String::new();
    File::open(path).ok()?.take(2 * LONGEST_TOKEN as u64).read_to_string(&mut text).ok()?;
    let (token, rest) = text.split_once('\n')?;
    let silent = match rest {
        "silent\n" => true,
        "reports\n" => false,
        _ => return None,
    };
    is_token(token).then(|| Permission { token: token.to_owned(), silent })
}

fn is_token(token: &str) -> bool {
    (1..=LONGEST_TOKEN).contains(&token.len()) && !token.chars().any(char::is_control)
}

pub fn keep_permission(permission: &Permission) -> io::Result<()> {
    keep_permission_in(&path_of(PERMISSION), permission)
}

/// Nobody else on this computer can read the file.
fn keep_permission_in(path: &Path, permission: &Permission) -> io::Result<()> {
    if !is_token(&permission.token) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "the desktop's token has an unknown form"));
    }
    fs::create_dir_all(path.parent().expect("it is in a folder"))?;
    let new = path.with_extension("new");
    forget_in(&new)?;
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    writeln!(file, "{}\n{}", permission.token, if permission.silent { "silent" } else { "reports" })?;
    file.sync_all()?;
    fs::rename(&new, path)
}

pub fn forget_permission() -> io::Result<()> {
    forget_in(&path_of(PERMISSION))
}

fn forget_in(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use pointslate_core::placement::{Corner, Place};

    use super::*;

    #[test]
    fn a_permission_comes_back_and_is_for_nobody_else() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("pointslate-permission-{}", std::process::id()));
        let path = folder.join("permission");
        assert!(permission_from(&path).is_none());
        for (token, silent) in [("6f1b7c0a-1d1c-4e0e-9f0e-2f6c0a7f5b11", false), ("another form: é", true)] {
            // One that was left over, open to all.
            fs::create_dir_all(&folder).expect("a folder");
            fs::write(folder.join("permission.new"), "old").expect("a file");
            let kept = Permission { token: token.to_owned(), silent };
            keep_permission_in(&path, &kept).expect("there is room");
            assert!(permission_from(&path) == Some(kept));
            assert_eq!(fs::metadata(&path).expect("it is there").permissions().mode() & 0o777, 0o600);
        }
        for bad in ["", "token", "token\n", "\nsilent\n", "token\nloud\n", "token\nsilent\nmore", "to\tken\nsilent\n"] {
            fs::write(&path, bad).expect("a file");
            assert!(permission_from(&path).is_none(), "{bad:?}");
        }
        fs::write(&path, format!("{}\nsilent\n", "x".repeat(LONGEST_TOKEN + 1))).expect("a file");
        assert!(permission_from(&path).is_none(), "too long");
        for bad in [String::new(), "two\nlines".to_owned(), "x".repeat(LONGEST_TOKEN + 1)] {
            assert!(keep_permission_in(&path, &Permission { token: bad, silent: false }).is_err());
        }
        forget_in(&path).expect("it can be deleted");
        forget_in(&path).expect("and it is gone already");
        assert!(!path.exists());
        fs::remove_dir_all(folder).expect("nothing else uses it");
    }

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
