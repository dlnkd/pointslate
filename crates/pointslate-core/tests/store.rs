//! Saving: what is written reads back, and no failure on the way leaves less than the last good file.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;

use pointslate_core::edit::{Draft, PRESETS};
use pointslate_core::profile::Profile;
use pointslate_core::store::{
    BACKUP, Denied, Expected, Files, Loaded, MAIN, MAX_PANELS, MAX_SIZE, Refused, Saved, Unreadable, backup, commit, load,
};

/// A folder in memory, in which the nth change can fail, with or without everything after it.
#[derive(Default)]
struct Folder {
    files: RefCell<BTreeMap<String, Vec<u8>>>,
    changes: Cell<usize>,
    fails: Cell<Option<usize>>,
    /// The computer went off at the failure: nothing after it happens either.
    stops: Cell<bool>,
    /// A file that is there, but that the system doesn't let anybody read.
    locked: RefCell<Option<String>>,
}

impl Folder {
    fn change(&self) -> io::Result<()> {
        let n = self.changes.get();
        self.changes.set(n + 1);
        match self.fails.get() {
            Some(at) if n == at || n > at && self.stops.get() => Err(io::Error::other("No space left on device")),
            _ => Ok(()),
        }
    }

    fn put(&self, name: &str, content: &[u8]) {
        self.files.borrow_mut().insert(name.to_owned(), content.to_vec());
    }

    fn get(&self, name: &str) -> Option<Vec<u8>> {
        self.files.borrow().get(name).cloned()
    }

    /// Runs something with the nth change failing, and returns how many changes it tried.
    fn failing<T>(&self, at: usize, stops: bool, run: impl FnOnce() -> T) -> (T, usize) {
        self.changes.set(0);
        self.fails.set(Some(at));
        self.stops.set(stops);
        let result = run();
        self.fails.set(None);
        (result, self.changes.get())
    }
}

impl Files for Folder {
    fn read(&self, name: &str, limit: usize) -> io::Result<Option<Vec<u8>>> {
        if self.locked.borrow().as_deref() == Some(name) {
            return Err(io::Error::other("Permission denied"));
        }
        Ok(self.get(name).map(|mut content| {
            content.truncate(limit + 1);
            content
        }))
    }

    fn exists(&self, name: &str) -> bool {
        self.files.borrow().contains_key(name)
    }

    fn write(&self, name: &str, content: &[u8]) -> io::Result<()> {
        // A write that fails leaves the part that had room.
        self.change().inspect_err(|_| self.put(name, &content[..content.len() / 2]))?;
        self.put(name, content);
        Ok(())
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.change()?;
        let content = self.files.borrow_mut().remove(from).ok_or_else(|| io::Error::other("no such file"))?;
        self.put(to, &content);
        Ok(())
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        // Tidying up isn't a step that is made to fail. But after the computer went off, it doesn't happen either.
        if self.stops.get() && self.fails.get().is_some_and(|at| self.changes.get() > at) {
            return Err(io::Error::other("the computer is off"));
        }
        self.files.borrow_mut().remove(name);
        Ok(())
    }

    fn copy(&self, from: &str, to: &str) -> io::Result<()> {
        if self.locked.borrow().as_deref() == Some(from) {
            return Err(io::Error::other("Permission denied"));
        }
        let content = self.get(from).ok_or_else(|| io::Error::other("no such file"))?;
        self.change().inspect_err(|_| self.put(to, &content[..content.len() / 2]))?;
        self.put(to, &content);
        Ok(())
    }

    fn sync(&self) -> io::Result<()> {
        self.change()
    }
}

/// The Browser example with its nth button turned into a preset.
fn panel(n: usize) -> Profile {
    let mut draft = Draft::new(&Profile::browser());
    draft.apply(n % 6, &PRESETS[n % PRESETS.len()]);
    draft.finish().expect("a panel")
}

fn saved(folder: &Folder) -> Saved {
    match load(folder) {
        Loaded::Saved(saved) => saved,
        other => panic!("{other:?}"),
    }
}

/// A folder with two saves in it, and what they were.
fn two_saves() -> (Folder, Saved, Saved) {
    let folder = Folder::default();
    let first = commit(&folder, Expected::Known(None), &Saved::new(panel(1))).expect("nothing is in the way");
    let second = commit(&folder, Expected::Known(Some(&first)), &first.with_panel(panel(2))).expect("nothing is in the way");
    (folder, first, second)
}

#[test]
fn what_is_written_reads_back() {
    for n in 0..60 {
        let panel = panel(n);
        assert_eq!(Profile::from_json(panel.to_json().as_bytes()), Ok(panel.clone()), "{}", panel.to_json());
        let mut saved = Saved::new(panel);
        saved.revision = n as u64 * 1_000_003;
        assert_eq!(Saved::from_json(saved.to_json().as_bytes()), Ok(saved));
    }
    // Names and labels with everything that JSON has to escape.
    let json = Profile::browser().to_json().replace("\"New tab\"", "\"\\\"\\\\ é 日本 🎵\"");
    let odd = Profile::from_json(json.as_bytes()).expect("still a panel");
    assert_eq!(odd.buttons()[0].label.as_str(), "\"\\ é 日本 🎵");
    assert_eq!(Profile::from_json(odd.to_json().as_bytes()), Ok(odd));
}

#[test]
fn a_first_save_and_a_second() {
    let folder = Folder::default();
    assert_eq!((load(&folder), backup(&folder)), (Loaded::Fresh, None));
    let (folder, first, second) = two_saves();
    assert_eq!((first.revision, second.revision), (1, 2));
    assert_eq!((saved(&folder), backup(&folder)), (second.clone(), Some(first)));
    assert_eq!(second.panel(), &panel(2));
    let names: Vec<_> = folder.files.borrow().keys().cloned().collect();
    assert_eq!(names, [BACKUP, MAIN], "nothing else is left behind");
}

#[test]
fn whatever_step_fails_the_folder_is_as_it_was_and_saving_works_again() {
    let (folder, first, second) = two_saves();
    let third = second.with_panel(panel(3));
    let (_, steps) = folder.failing(usize::MAX, false, || commit(&folder, Expected::Known(Some(&second)), &third));
    assert_eq!(steps, 5, "the new file, a copy for the backup, the new file's name, the backup's name, and the disk");
    for at in 0..steps {
        let (folder, _, _) = two_saves();
        let before = folder.files.borrow().clone();
        let (result, _) = folder.failing(at, false, || commit(&folder, Expected::Known(Some(&second)), &third));
        let now = saved(&folder);
        match result {
            Err(Refused::Failed(why)) => {
                assert_eq!(why, "No space left on device");
                assert!(at < 3, "step {at}: once the new file has its name, the save counts");
                assert_eq!(*folder.files.borrow(), before, "step {at}: nothing of the try is left, and the backup is the one from before");
                assert_eq!((now.clone(), backup(&folder)), (second.clone(), Some(first.clone())));
            }
            Ok(done) => {
                assert!(at >= 3, "step {at}");
                assert_eq!((&now, done.revision, done.panel()), (&done, 3, &panel(3)));
                // If only the backup couldn't get its name, it is still the older good one.
                let kept = if at == 3 { &first } else { &second };
                assert_eq!(backup(&folder).as_ref(), Some(kept), "step {at}");
            }
            other => panic!("step {at}: {other:?}"),
        }
        let again = commit(&folder, Expected::Known(Some(&now)), &now.with_panel(panel(4))).expect("the disk works again");
        assert_eq!((saved(&folder), again.panel(), backup(&folder)), (again.clone(), &panel(4), Some(now)));
        let names: Vec<_> = folder.files.borrow().keys().cloned().collect();
        assert_eq!(names, [BACKUP, MAIN], "step {at}: no leftovers after the next save");
    }
}

#[test]
fn if_the_computer_goes_off_at_any_step_the_file_is_the_old_or_the_new_one() {
    for at in 0..5 {
        let (folder, first, second) = two_saves();
        let third = second.with_panel(panel(3));
        let _ = folder.failing(at, true, || commit(&folder, Expected::Known(Some(&second)), &third));
        let now = saved(&folder);
        assert!(now == second || now.panel() == third.panel() && now.revision == 3, "step {at}: {now:?}");
        assert!(matches!(backup(&folder), Some(kept) if kept == first || kept == second), "step {at}: the backup is a good one");
        // Whatever was left lying around, the next start can save.
        let again = commit(&folder, Expected::Known(Some(&now)), &now.with_panel(panel(4))).expect("the computer is on again");
        assert_eq!(saved(&folder), again);
    }
}

#[test]
fn a_file_that_is_not_the_one_last_read_is_not_replaced_unasked() {
    let (folder, _, second) = two_saves();
    // Somebody else saved in between.
    let theirs = commit(&folder, Expected::Known(Some(&second)), &second.with_panel(panel(7))).expect("nothing is in the way");
    let before = folder.files.borrow().clone();
    let mine = second.with_panel(panel(8));
    assert_eq!(commit(&folder, Expected::Known(Some(&second)), &mine), Err(Refused::Changed(Box::new(theirs.clone()))));
    assert_eq!(commit(&folder, Expected::Known(None), &mine), Err(Refused::Changed(Box::new(theirs.clone()))), "nor a file where none was");
    assert_eq!(
        commit(&folder, Expected::Unreadable, &mine),
        Err(Refused::Changed(Box::new(theirs.clone()))),
        "nor one that can be read after all"
    );
    // The same number doesn't make it the same file.
    let mut twin = second.with_panel(panel(9));
    twin.revision = theirs.revision;
    assert_eq!(commit(&folder, Expected::Known(Some(&twin)), &mine), Err(Refused::Changed(Box::new(theirs.clone()))));
    // Replacing another one than the one the user was asked about is refused too.
    assert_eq!(commit(&folder, Expected::Replacing(&second), &mine), Err(Refused::Changed(Box::new(theirs.clone()))));
    assert_eq!(*folder.files.borrow(), before, "nothing was written by any of these");
    let done = commit(&folder, Expected::Replacing(&theirs), &mine).expect("the user said so");
    assert_eq!((done.revision, done.panel(), saved(&folder)), (4, &panel(8), done.clone()));
    assert_eq!(backup(&folder), Some(theirs), "theirs is kept as the backup");
    // A file that went away is no reason to ask.
    folder.files.borrow_mut().remove(MAIN);
    let back = commit(&folder, Expected::Known(Some(&done)), &done).expect("there is nothing to lose");
    assert_eq!((back.revision, saved(&folder)), (5, back.clone()));
}

#[test]
fn a_file_that_cannot_be_read_is_never_replaced_unasked_and_is_kept() {
    let (folder, first, second) = two_saves();
    let good = folder.get(MAIN).expect("it was saved");
    let text = String::from_utf8_lossy(&good).into_owned();
    let cases = [
        (good[..good.len() / 2].to_vec(), Unreadable::Damaged),
        (Vec::new(), Unreadable::Damaged),
        (b"{}".to_vec(), Unreadable::Damaged),
        (text.replacen("\"version\": 1", "\"version\": 2", 1).into_bytes(), Unreadable::Newer),
        (text.replacen("\"active\": 0", "\"active\": 1", 1).into_bytes(), Unreadable::Damaged),
        (text.replacen("\"revision\": 2", "\"revision\": -2", 1).into_bytes(), Unreadable::Damaged),
        (text.replacen("\"revision\": 2", "\"revision\": 9223372036854775807", 1).into_bytes(), Unreadable::Damaged),
        (text.replacen("\"revision\": 2", "\"revision\": 18446744073709551615", 1).into_bytes(), Unreadable::Damaged),
        (text.replacen("\"active\"", "\"more\": 1, \"active\"", 1).into_bytes(), Unreadable::Damaged),
        ([good.clone(), vec![b' '; MAX_SIZE]].concat(), Unreadable::Damaged),
    ];
    for (n, (broken, why)) in cases.into_iter().enumerate() {
        folder.put(MAIN, &broken);
        assert_eq!(load(&folder), Loaded::Unreadable { why, backup: Some(first.clone()) }, "case {n}: the backup is still offered");
        let before = folder.files.borrow().clone();
        let mine = second.with_panel(panel(9));
        for expected in [Expected::Known(Some(&second)), Expected::Known(None), Expected::Replacing(&second)] {
            assert_eq!(commit(&folder, expected, &mine), Err(Refused::Unreadable(why)), "case {n}");
        }
        assert_eq!(*folder.files.borrow(), before, "case {n}: nothing was written");
        // With the user's word, but on a disk that fails at each step in turn.
        let aside = format!("panels.unreadable-{}.json", n + 1);
        for at in 0..3 {
            let (result, _) = folder.failing(at, false, || commit(&folder, Expected::Unreadable, &mine));
            match result {
                // The new file couldn't be written, or couldn't get its name: the unreadable file stays, alone.
                Err(Refused::Failed(_)) => assert_eq!(*folder.files.borrow(), before, "case {n}, step {at}: no half copies are left"),
                // The copy failed: then the file itself gets the other name, and the save goes on.
                Ok(done) => assert_eq!((at, saved(&folder), folder.get(&aside)), (1, done, Some(broken.clone())), "case {n}"),
                other => panic!("case {n}, step {at}: {other:?}"),
            }
            folder.files.replace(before.clone());
        }
        let done = commit(&folder, Expected::Unreadable, &mine).expect("the user said so");
        assert_eq!((saved(&folder), done.revision), (done.clone(), 3));
        assert_eq!(
            folder.get(&format!("panels.unreadable-{}.json", n + 1)),
            Some(broken),
            "case {n}: the unreadable file is kept, next to the earlier ones"
        );
        assert_eq!(backup(&folder), Some(first.clone()), "and it didn't become the backup");
        // Back to two good saves for the next case.
        folder.put(MAIN, &good);
    }
}

#[test]
fn a_file_that_the_system_does_not_let_anybody_read_is_asked_about_and_moved() {
    let (folder, first, second) = two_saves();
    let content = folder.get(MAIN).expect("it was saved");
    folder.locked.replace(Some(MAIN.to_owned()));
    assert_eq!(load(&folder), Loaded::Unreadable { why: Unreadable::NoAccess, backup: Some(first) });
    let mine = second.with_panel(panel(5));
    assert_eq!(commit(&folder, Expected::Known(Some(&second)), &mine), Err(Refused::Unreadable(Unreadable::NoAccess)));
    // It can't be copied, so it gets the other name itself. If the new file then can't take its place, it comes back.
    let before = folder.files.borrow().clone();
    let (result, _) = folder.failing(2, false, || commit(&folder, Expected::Unreadable, &mine));
    assert!(matches!(result, Err(Refused::Failed(_))), "{result:?}");
    assert_eq!(*folder.files.borrow(), before);
    commit(&folder, Expected::Unreadable, &mine).expect("the user said so");
    folder.locked.take();
    assert_eq!((saved(&folder).panel(), folder.get("panels.unreadable-1.json")), (&panel(5), Some(content)));
}

#[test]
fn a_backup_that_cannot_be_read_is_not_offered() {
    let (folder, _, second) = two_saves();
    folder.put(BACKUP, b"nonsense");
    assert_eq!((backup(&folder), saved(&folder)), (None, second));
    folder.put(MAIN, b"nonsense");
    assert_eq!(load(&folder), Loaded::Unreadable { why: Unreadable::Damaged, backup: None });
}

/// The names of the panels, with a star at the one in use.
fn names(saved: &Saved) -> Vec<String> {
    saved
        .panels()
        .iter()
        .enumerate()
        .map(|(at, panel)| format!("{}{}", panel.name(), if at == saved.active() { "*" } else { "" }))
        .collect()
}

/// As many panels as there is room for, each with other buttons, so that they can be told apart.
fn full() -> Saved {
    let mut saved = Saved::new(panel(0));
    for n in 1..MAX_PANELS {
        saved = saved.with_added(&panel(n)).expect("there is room");
    }
    saved
}

#[test]
fn a_start_has_the_two_panels_that_pointslate_comes_with() {
    let start = Saved::start();
    assert_eq!(names(&start), ["Browser*", "Listening"]);
    assert_eq!((start.panel(), &start.panels()[1], start.revision), (&Profile::browser(), &Profile::listening(), 0));
    assert_eq!(Saved::from_json(start.to_json().as_bytes()), Ok(start));
}

#[test]
fn another_panel_can_be_put_in_use_and_nothing_else_changes() {
    let start = Saved::start();
    let other = start.using(1).expect("there are two");
    assert_eq!(names(&other), ["Browser", "Listening*"]);
    assert_eq!((other.panels(), other.revision, other.panel()), (start.panels(), start.revision, &Profile::listening()));
    assert_eq!(other.using(0), Ok(start.clone()));
    assert_eq!(start.using(2), Err(Denied::Missing));
    // What the editor saves goes into the panel in use, and leaves the other one alone.
    let edited = other.with_panel(panel(3));
    assert_eq!((&edited.panels()[0], edited.panel()), (&Profile::browser(), &panel(3)));
}

#[test]
fn a_new_panel_goes_last_is_in_use_and_gets_a_name_of_its_own() {
    let start = Saved::start();
    let more = start.with_added(&Profile::browser()).expect("there is room");
    assert_eq!(names(&more), ["Browser", "Listening", "Browser 2*"]);
    assert_eq!(more.panel().buttons(), Profile::browser().buttons());
    let more = more.with_added(&Profile::browser()).expect("there is room");
    assert_eq!(names(&more), ["Browser", "Listening", "Browser 2", "Browser 3*"]);
    assert_eq!(&more.panels()[..2], start.panels());
}

#[test]
fn a_copy_goes_right_after_its_panel_and_is_in_use() {
    let start = Saved::start();
    let copied = start.with_copy(0).expect("there is room");
    assert_eq!(names(&copied), ["Browser", "Browser 2*", "Listening"]);
    assert_eq!(copied.panel().buttons(), Profile::browser().buttons());
    // A copy of a copy counts on, and a gap is filled.
    assert_eq!(names(&copied.with_copy(1).expect("there is room")), ["Browser", "Browser 2", "Browser 3*", "Listening"]);
    assert_eq!(names(&copied.with_copy(0).expect("there is room")), ["Browser", "Browser 3*", "Browser 2", "Listening"]);
    assert_eq!(start.with_copy(2), Err(Denied::Missing));
}

#[test]
fn a_name_that_is_taken_gets_the_next_free_number() {
    let saved = Saved::start();
    assert_eq!(saved.free_name("Work").as_str(), "Work");
    assert_eq!(saved.free_name("Browser").as_str(), "Browser 2");
    // Not a number of its own making.
    let odd = saved.renamed(1, "Browser 007").expect("a name");
    assert_eq!(odd.free_name("Browser 007").as_str(), "Browser 007 2");
    let nine = saved.renamed(1, "Take 9").expect("a name");
    assert_eq!(nine.free_name("Take 9").as_str(), "Take 10");
    // A name at the limit is cut to make room for the number, and stays within the limit.
    let long = "a".repeat(32);
    let saved = saved.renamed(0, &long).expect("32 characters are allowed");
    let next = saved.free_name(&long);
    assert_eq!(next.as_str(), format!("{} 2", "a".repeat(30)));
    assert_eq!(next.as_str().chars().count(), 32);
    let wide = "é".repeat(32);
    assert_eq!(saved.renamed(1, &wide).expect("32 characters").free_name(&wide).as_str(), format!("{} 2", "é".repeat(30)));
    // With every panel a copy of the same one, each has its own name.
    let mut all = Saved::new(Profile::browser());
    for _ in 1..MAX_PANELS {
        all = all.with_copy(0).expect("there is room");
    }
    let mut seen: Vec<_> = all.panels().iter().map(Profile::name).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), MAX_PANELS);
}

#[test]
fn a_panel_can_be_renamed_to_any_name_that_is_one_and_is_free() {
    let start = Saved::start();
    let renamed = start.renamed(1, "  Music  ").expect("a name");
    assert_eq!(names(&renamed), ["Browser*", "Music"]);
    assert_eq!(renamed.panels()[1].buttons(), Profile::listening().buttons());
    assert_eq!(start.renamed(0, "Browser"), Ok(start.clone()), "its own name is free for it");
    assert_eq!(start.renamed(1, "Browser"), Err(Denied::Taken));
    assert_eq!(start.renamed(1, " Browser "), Err(Denied::Taken));
    for name in ["", "   ", &"a".repeat(33), "one\ntwo", "a\u{202e}b"] {
        assert_eq!(start.renamed(0, name), Err(Denied::NoName), "{name:?}");
    }
    assert!(start.renamed(0, &"a".repeat(32)).is_ok());
    assert_eq!(start.renamed(2, "Music"), Err(Denied::Missing));
}

#[test]
fn a_panel_can_be_removed_but_never_the_last_one() {
    let three = Saved::start().with_added(&panel(1)).expect("there is room").renamed(2, "Third").expect("a name");
    assert_eq!(names(&three), ["Browser", "Listening", "Third*"]);
    assert_eq!(names(&three.without(2).expect("three")), ["Browser", "Listening*"], "the one in use: the one before it");
    assert_eq!(names(&three.without(0).expect("three")), ["Listening", "Third*"], "one before the one in use");
    let first = three.using(0).expect("there");
    assert_eq!(names(&first.without(0).expect("three")), ["Listening*", "Third"], "the first one, in use: the new first");
    assert_eq!(names(&first.without(2).expect("three")), ["Browser*", "Listening"], "one after the one in use");
    assert_eq!(three.without(3), Err(Denied::Missing));
    let one = Saved::new(panel(1));
    assert_eq!(one.without(0), Err(Denied::Last));
    assert_eq!(first.without(1).and_then(|two| two.without(1)).and_then(|one| one.without(0)), Err(Denied::Last));
}

#[test]
fn twelve_panels_are_the_limit_and_all_of_them_stay_as_they_are() {
    let full = full();
    assert_eq!(full.panels().len(), MAX_PANELS);
    assert!(full.is_full());
    assert_eq!(full.with_added(&Profile::browser()), Err(Denied::Full));
    assert_eq!(full.with_copy(3), Err(Denied::Full));
    for (n, saved) in full.panels().iter().enumerate() {
        assert_eq!(saved.buttons(), panel(n).buttons(), "panel {n}");
    }
    // Everything else still works, and one less makes room again.
    assert!(full.using(11).is_ok() && full.renamed(11, "Last").is_ok());
    let less = full.without(5).expect("twelve");
    assert!(!less.is_full());
    assert_eq!(less.with_copy(0).expect("there is room").panels().len(), MAX_PANELS);
    // It is written and read back whole.
    assert_eq!(Saved::from_json(full.to_json().as_bytes()), Ok(full.clone()));
    let folder = Folder::default();
    let saved = commit(&folder, Expected::Known(None), &full).expect("nothing is in the way");
    assert_eq!((saved.panels(), load(&folder)), (full.panels(), Loaded::Saved(saved.clone())));
}

#[test]
fn putting_another_panel_in_use_does_not_cost_the_copy_from_before() {
    let folder = Folder::default();
    let first = commit(&folder, Expected::Known(None), &Saved::start()).expect("nothing is in the way");
    let edited = commit(&folder, Expected::Known(Some(&first)), &first.with_panel(panel(4))).expect("nothing is in the way");
    assert_eq!(backup(&folder), Some(first.clone()));
    // There and back again.
    let other = commit(&folder, Expected::Known(Some(&edited)), &edited.using(1).expect("two")).expect("nothing is in the way");
    let back = commit(&folder, Expected::Known(Some(&other)), &other.using(0).expect("two")).expect("nothing is in the way");
    assert_eq!((other.revision, back.revision, saved(&folder)), (3, 4, back.clone()));
    assert_eq!(backup(&folder), Some(first), "still the panel from before the edit");
    assert!(!folder.files.borrow().keys().any(|name| name.contains("new")), "nothing is left lying around");
    // Any other change is a save like the editor's.
    let renamed = commit(&folder, Expected::Known(Some(&back)), &back.renamed(1, "Music").expect("a name")).expect("nothing is in the way");
    assert_eq!(backup(&folder), Some(back));
    let fewer = commit(&folder, Expected::Known(Some(&renamed)), &renamed.without(1).expect("two")).expect("nothing is in the way");
    assert_eq!(backup(&folder), Some(renamed));
    assert_eq!(fewer.panels().len(), 1);
}

#[test]
fn a_panel_from_a_file_is_added_under_a_name_of_the_users_choice_and_replaces_nothing() {
    let start = Saved::start();
    let theirs = panel(7);
    assert_eq!(theirs.name(), "Browser");
    // Its own name is taken, and no number is put on it without being asked.
    assert_eq!(start.with_imported(&theirs, "Browser"), Err(Denied::Taken));
    assert_eq!(start.with_imported(&theirs, "  Listening "), Err(Denied::Taken));
    for name in ["", "  ", &"a".repeat(33), "a\u{202e}b"] {
        assert_eq!(start.with_imported(&theirs, name), Err(Denied::NoName), "{name:?}");
    }
    let added = start.with_imported(&theirs, " From a friend ").expect("a free name");
    assert_eq!(names(&added), ["Browser", "Listening", "From a friend*"]);
    assert_eq!((added.panel().buttons(), &added.panels()[..2]), (theirs.buttons(), start.panels()));
    // A name that only looks like one that is taken is taken too.
    for name in ["Browser\u{200b}", "\u{feff}Listening", "Brow\u{ad}ser", "Browser\u{200e}"] {
        assert_eq!(start.with_imported(&theirs, name), Err(Denied::Taken), "{name:?}");
        // For a panel that isn't the one of that name.
        let other = usize::from(name.contains("Brow"));
        assert_eq!(start.renamed(other, name), Err(Denied::Taken), "{name:?}");
    }
    assert_eq!(
        start.renamed(0, "Browser\u{200b}").map(|renamed| names(&renamed)),
        Ok(vec!["Browser\u{200b}*".to_owned(), "Listening".to_owned()]),
        "its own name"
    );
    assert_eq!(full().with_imported(&theirs, "One more"), Err(Denied::Full));
    assert_eq!(full().with_imported(&theirs, ""), Err(Denied::Full), "that there is no room comes first");
}
