//! The file that keeps the user's panels between starts, and the steps that replace it.
//!
//! Whatever goes wrong on the way, the folder has the last good file or the new one, never less. A file that can't be
//! read, or that changed behind PointSlate's back, is only replaced when the user says so, and then it is kept under
//! another name.
//!
//! Reading and writing go through [`Files`], so that every step can be made to fail in a test.

use std::io;

use crate::profile::{Profile, Tree};

/// The largest file, in bytes: room for every panel at its own limit.
pub const MAX_SIZE: usize = 1024 * 1024;
/// How many panels a file can have. The app shows one of them so far.
pub const MAX_PANELS: usize = 12;

/// The file in use.
pub const MAIN: &str = "panels.json";
/// The file that was in use before the last save, if that one could be read.
pub const BACKUP: &str = "panels.backup.json";
/// Files that are only there while one is being saved.
const NEW: &str = "panels.new.json";
const NEW_BACKUP: &str = "panels.backup.new.json";

/// What is saved: the panels, which one is in use, and how many times this was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// Goes up with every save. It tells the user and the log which save is which, but whether a file is the one that
    /// was expected is decided by all of its content.
    pub revision: u64,
    active: usize,
    panels: Vec<Profile>,
}

/// Why a file can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// Cut off, changed by hand, or not a file of PointSlate's at all.
    Damaged,
    /// Written by a newer version of PointSlate.
    Newer,
    /// There, but the system doesn't let PointSlate read it.
    NoAccess,
}

/// A folder, as far as saving needs one. Names are those of files directly in it.
pub trait Files {
    /// The file's content, or None if there is no such file. Not more of it than `limit` bytes and one.
    fn read(&self, name: &str, limit: usize) -> io::Result<Option<Vec<u8>>>;
    fn exists(&self, name: &str) -> bool;
    /// Makes or replaces a file, and only returns when its content is on the disk.
    fn write(&self, name: &str, content: &[u8]) -> io::Result<()>;
    /// Gives a file another name, in place of any file that has it. Either that happens, or nothing.
    fn rename(&self, from: &str, to: &str) -> io::Result<()>;
    /// Takes a file away. That there is none is not an error.
    fn remove(&self, name: &str) -> io::Result<()>;
    /// Makes or replaces a file with a copy of another one, with its content on the disk.
    fn copy(&self, from: &str, to: &str) -> io::Result<()>;
    /// Only returns when the names are on the disk too.
    fn sync(&self) -> io::Result<()>;
}

/// What a start finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loaded {
    /// Nothing was saved yet.
    Fresh,
    Saved(Saved),
    /// The file is there, but can't be used. The one from before the last save may still be good.
    Unreadable {
        why: Unreadable,
        backup: Option<Saved>,
    },
}

/// What the file is expected to be, when it is about to be replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected<'a> {
    /// As PointSlate last read or wrote it: this very file, or no file at all.
    Known(Option<&'a Saved>),
    /// Another readable file, which the user was told about and chose to replace.
    Replacing(&'a Saved),
    /// A file that can't be read, which the user chose to replace. It is kept under another name.
    Unreadable,
}

/// Why nothing was saved. The file in use is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The file isn't the one that was expected: somebody else wrote this in the meantime.
    Changed(Box<Saved>),
    /// The file can't be read, and nobody said that it may be replaced.
    Unreadable(Unreadable),
    /// Writing failed. This is the system's reason.
    Failed(String),
}

impl Saved {
    /// One panel, never saved.
    pub fn new(panel: Profile) -> Self {
        Self { revision: 0, active: 0, panels: vec![panel] }
    }

    /// The panel in use.
    pub fn panel(&self) -> &Profile {
        &self.panels[self.active]
    }

    /// The same with another panel in the place of the one in use.
    pub fn with_panel(&self, panel: Profile) -> Self {
        let mut next = self.clone();
        next.panels[next.active] = panel;
        next
    }

    pub fn to_json(&self) -> String {
        let panels: Vec<_> = self.panels.iter().map(|panel| panel.to_json().trim_end().replace('\n', "\n    ")).collect();
        format!(
            "{{\n  \"version\": 1,\n  \"revision\": {},\n  \"active\": {},\n  \"panels\": [\n    {}\n  ]\n}}\n",
            self.revision,
            self.active,
            panels.join(",\n    ")
        )
    }

    /// As strict as the reader for panel files: nothing may be missing, and nothing may be there that isn't known.
    pub fn from_json(bytes: &[u8]) -> Result<Self, Unreadable> {
        if bytes.len() > MAX_SIZE {
            return Err(Unreadable::Damaged);
        }
        let tree = Tree::parse(bytes).map_err(|_| Unreadable::Damaged)?;
        // Before anything else, because a newer version may look different everywhere.
        if tree.version().is_some_and(|version| version > 1) {
            return Err(Unreadable::Newer);
        }
        let read = || {
            let [version, revision, active, panels] = tree.fields(["version", "revision", "active", "panels"])?;
            version.int().filter(|&version| version == 1)?;
            // The largest number that can be told from larger ones is left out too.
            let revision = u64::try_from(revision.int()?).ok().filter(|&revision| revision < i64::MAX as u64)?;
            let Tree::List(panels) = panels else { return None };
            let panels: Vec<Profile> = panels.into_iter().map(|panel| Profile::from_tree(panel).ok()).collect::<Option<_>>()?;
            let active = usize::try_from(active.int()?).ok().filter(|&active| active < panels.len())?;
            (panels.len() <= MAX_PANELS).then_some(Self { revision, active, panels })
        };
        read().ok_or(Unreadable::Damaged)
    }
}

/// What is in a file, if it is there.
fn look(files: &impl Files, name: &str) -> Option<Result<Saved, Unreadable>> {
    match files.read(name, MAX_SIZE) {
        Ok(found) => found.map(|bytes| Saved::from_json(&bytes)),
        // It may be fine. But it can't be used, and it isn't PointSlate's to replace without a question.
        Err(_) => Some(Err(Unreadable::NoAccess)),
    }
}

/// Reads what was saved. Nothing is written.
pub fn load(files: &impl Files) -> Loaded {
    match look(files, MAIN) {
        None => Loaded::Fresh,
        Some(Ok(saved)) => Loaded::Saved(saved),
        Some(Err(why)) => Loaded::Unreadable { why, backup: backup(files) },
    }
}

/// The save before the last one, if there is one and it can be read.
pub fn backup(files: &impl Files) -> Option<Saved> {
    look(files, BACKUP).and_then(Result::ok)
}

/// Saves `next` in the place of the file in use, and returns it with its new revision.
///
/// The new file is written next to the old one, read back and compared, and only then given its name, which the system
/// does in one step. An old file that could be read becomes the backup after that. If anything fails before the new
/// file has its name, the folder is left as it was, backup included.
pub fn commit(files: &impl Files, expected: Expected, next: &Saved) -> Result<Saved, Refused> {
    let found = look(files, MAIN);
    let on_disk = match (&found, expected) {
        (None, _) => 0,
        (Some(Ok(saved)), Expected::Known(Some(known)) | Expected::Replacing(known)) if saved == known => saved.revision,
        (Some(Ok(saved)), _) => return Err(Refused::Changed(Box::new(saved.clone()))),
        (Some(Err(_)), Expected::Unreadable) => 0,
        (Some(Err(why)), _) => return Err(Refused::Unreadable(*why)),
    };
    // Higher than what is there and than what the app had: a revision never comes twice from the same place.
    let next = Saved { revision: on_disk.max(next.revision) + 1, ..next.clone() };

    // Whatever an earlier try left behind.
    for name in [NEW, NEW_BACKUP] {
        let _ = files.remove(name);
    }
    // A copy of a file that can't be read, to take away again if the save fails after all.
    let mut aside = None;
    let mut moved = None;
    let mut put_in_place = || -> io::Result<()> {
        files.write(NEW, next.to_json().as_bytes())?;
        if look(files, NEW) != Some(Ok(next.clone())) {
            return Err(io::Error::other("what was written doesn't read back as it was meant"));
        }
        match &found {
            // A file that is good becomes the backup, once the new one is in place.
            Some(Ok(_)) => files.copy(MAIN, NEW_BACKUP)?,
            // A file that can't be read is the user's to keep, and never the backup. It is copied, so that there is
            // no moment without a file in use. If it can't even be copied, it gets the other name itself.
            Some(Err(_)) => {
                let name =
                    (1..).map(|n| format!("panels.unreadable-{n}.json")).find(|name| !files.exists(name)).expect("some number is free");
                if files.copy(MAIN, &name).is_ok() {
                    aside = Some(name);
                } else {
                    let _ = files.remove(&name);
                    files.rename(MAIN, &name)?;
                    moved = Some(name);
                }
            }
            None => {}
        }
        files.rename(NEW, MAIN)
    };
    if let Err(error) = put_in_place() {
        // As it was before: nothing of this try stays, and a file that was moved away is back.
        for name in [Some(NEW), Some(NEW_BACKUP), aside.as_deref()].into_iter().flatten() {
            let _ = files.remove(name);
        }
        if let Some(name) = moved {
            let _ = files.rename(&name, MAIN);
        }
        return Err(Refused::Failed(error.to_string()));
    }
    // The new file is in place, so the save counts whatever happens now. If the next step fails, the backup stays the
    // older one. If the last one fails, the save may not survive the computer going off right now.
    if matches!(found, Some(Ok(_))) {
        let _ = files.rename(NEW_BACKUP, BACKUP);
    }
    let _ = files.sync();
    Ok(next)
}
