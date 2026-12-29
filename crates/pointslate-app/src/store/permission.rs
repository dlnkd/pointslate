//! The permission to use the keyboard, for a user who doesn't want to be asked at every start.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use super::path_of;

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
}
