//! Whether a newer portal is installed than the one this window
//! runs. A window runs the program it was opened with until it is
//! closed, and an update of the machine puts another where `portal`
//! is found without a word to it. So a thing he asked for could be
//! on his machine and not before him, with nothing on his screen to
//! say so: he was told by whoever else knew, or not at all.
//!
//! What is installed is the file `portal` names in the folders his
//! login looks for programs in, with every link followed. It is
//! read as the window opens and again no oftener than each minute
//! he does something in it, and where it has come to be another
//! file the line says so at its right for as long as it is so
//! ([`crate::line`]). A folder the login names from wherever he
//! stands, as `.` or an empty step does, is passed over: what is
//! found there is whatever the folder a window was opened from
//! holds, which is no installed program, and a window that begins
//! again of itself would run it with nobody looking
//! ([`crate::again`]). Nothing is asked of the node, and no folder
//! of any one system is named: a login that finds no `portal` in
//! its folders, as a program run from where it was built, is told
//! nothing. One started as `ostiole`, the program's other name, is
//! looked for by that name.

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::called::called;

/// How long what was read stands before it is read again: an update
/// is minutes in the making, and a read is a few folders looked in.
pub(crate) const EVERY: Duration = Duration::from_secs(60);

/// What `portal` was as the window opened, and whether it is another
/// now.
#[derive(Debug, Default)]
pub struct Newer {
    /// The folders programs are looked for in, as the login names
    /// them; none where it names none, and nothing is read then.
    folders: Option<OsString>,
    /// The file `portal` was as the window opened.
    began: Option<PathBuf>,
    /// When it was last read again.
    read: Option<Instant>,
    /// Whether it is another file now.
    stands: bool,
}

impl Newer {
    /// What is installed now in `folders`, the login's own list of
    /// where programs are looked for, to be held against later.
    #[must_use]
    pub fn among(folders: Option<OsString>) -> Self {
        let began = folders.as_deref().and_then(installed);
        Self {
            folders,
            began,
            ..Self::default()
        }
    }

    /// Reads what is installed again, where a minute has gone since
    /// it last was, and gives the file found where this is the read
    /// that first finds another than the window opened with. One
    /// installed again as it was says so no more.
    pub fn read(&mut self, now: Instant) -> Option<PathBuf> {
        let lately = |read: Instant| now.saturating_duration_since(read) < EVERY;
        if self.read.is_some_and(lately) {
            return None;
        }
        self.read = Some(now);
        // None found now is an update half made, or a login that
        // never found one: what stood is left as it was.
        let found = self.folders.as_deref().and_then(installed)?;
        let began = self.began.as_ref()?;
        let newer = *began != found;
        let first = newer && !self.stands;
        self.stands = newer;
        first.then_some(found)
    }

    /// Whether another portal than this window's is installed, by
    /// the last read.
    #[must_use]
    pub fn stands(&self) -> bool {
        self.stands
    }
}

/// The file the program's name, as this run was started by it
/// (called.rs), names in the first of `folders` that holds one,
/// every link followed, as an update moves a link and no file. A
/// folder named from wherever he stands is none of them.
pub(crate) fn installed(folders: &OsStr) -> Option<PathBuf> {
    let whole = env::split_paths(folders).filter(|folder| folder.is_absolute());
    let file = whole
        .map(|folder| folder.join(called()))
        .find(|file| file.is_file())?;
    // A link that leads nowhere is an update half made, which is
    // read as nothing found and is no fault to tell.
    file.canonicalize().ok()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use super::{EVERY, Newer, installed};
    use crate::last::State;

    /// A folder of programs under `state` whose `portal` is a link to
    /// the build named `first`, and the folder the builds are in.
    fn profile(state: &State, first: &str) -> (PathBuf, PathBuf) {
        let (bin, store) = (state.0.join("profile/bin"), state.0.join("store"));
        fs::create_dir_all(&bin).expect("a folder of programs");
        for build in ["one", "two"] {
            fs::create_dir_all(store.join(build)).expect("a build's folder");
            fs::write(store.join(build).join("portal"), build).expect("a program");
        }
        symlink(store.join(first).join("portal"), bin.join("portal")).expect("its link");
        (bin, store)
    }

    /// Has the folder's `portal` name the build `next`, as an update
    /// does.
    fn updated(bin: &Path, store: &Path, next: &str) {
        fs::remove_file(bin.join("portal")).expect("the link is taken");
        symlink(store.join(next).join("portal"), bin.join("portal")).expect("its link");
    }

    #[test]
    fn another_portal_installed_is_told_once_and_stands_until_it_is_as_it_was() {
        let state = State::of("newer-told");
        let (bin, store) = profile(&state, "one");
        let empty = state.0.join("empty");
        fs::create_dir_all(&empty).expect("a folder with no program");
        // The first folder that holds one is the one that counts.
        let folders = std::env::join_paths([&empty, &bin]).expect("a list of folders");
        let mut newer = Newer::among(Some(folders));
        let opened = Instant::now();
        assert_eq!(newer.read(opened), None, "told of the one it opened with");
        assert!(!newer.stands(), "its own program read as another");
        updated(&bin, &store, "two");
        // Within the minute nothing is read again.
        let soon = opened + EVERY / 2;
        assert_eq!(newer.read(soon), None, "read again within the minute");
        assert!(!newer.stands(), "said before it was read");
        let later = opened + EVERY;
        let found = newer.read(later).expect("another is found");
        assert_eq!(
            found,
            store.join("two/portal").canonicalize().expect("a file")
        );
        assert!(newer.stands(), "another installed wasn't said");
        // It is told once, and stands for as long as it is so.
        assert_eq!(newer.read(later + EVERY), None, "told a second time");
        assert!(newer.stands(), "it stood for one read alone");
        updated(&bin, &store, "one");
        assert_eq!(newer.read(later + EVERY * 2), None, "told of its own again");
        assert!(!newer.stands(), "it stood past the one it opened with");
    }

    #[test]
    fn a_folder_named_from_where_he_stands_is_passed_over() {
        let state = State::of("newer-relative");
        let (bin, store) = profile(&state, "one");
        let stood = std::env::current_dir().expect("a folder the tests run in");
        // The same folder of programs, named from here: up to the
        // root, and down from it.
        let up = "../".repeat(stood.components().count());
        let down = bin.strip_prefix("/").expect("a whole path");
        let from_here = PathBuf::from(up).join(down);
        assert!(from_here.join("portal").is_file(), "it names no program");
        let found = |folders: &[&Path]| {
            let folders = std::env::join_paths(folders).expect("a list of folders");
            installed(&folders)
        };
        assert_eq!(found(&[&from_here]), None, "found from where he stands");
        let built = store.join("one/portal").canonicalize().ok();
        assert_eq!(found(&[&from_here, &bin]), built, "the whole one unfound");
        let none = Path::new("");
        assert_eq!(found(&[none, Path::new(".")]), None, "found in no folder");
    }

    #[test]
    fn a_login_that_finds_no_portal_is_told_nothing() {
        let state = State::of("newer-none");
        let (bin, store) = profile(&state, "one");
        let now = Instant::now();
        // No list of folders, and a list in which none holds one.
        let mut unnamed = Newer::among(None);
        assert_eq!(unnamed.read(now), None, "found with no folders named");
        let nowhere = state.0.join("nowhere").into_os_string();
        let mut unfound = Newer::among(Some(nowhere));
        let mut newer = Newer::among(Some(bin.clone().into_os_string()));
        updated(&bin, &store, "two");
        assert_eq!(unfound.read(now), None, "found where none is");
        assert!(!unnamed.stands() && !unfound.stands(), "said of no program");
        // A link that leads nowhere, as an update half made, leaves
        // what stood.
        fs::remove_file(store.join("two/portal")).expect("the build is taken");
        assert_eq!(newer.read(now), None, "a link to nothing read as another");
        assert!(!newer.stands(), "a link to nothing said as newer");
    }

    #[test]
    fn one_started_by_its_other_name_is_looked_for_by_that_name() {
        let state = State::of("newer-other-name");
        let (bin, store) = profile(&state, "one");
        // The other name leads to another build than `portal` does.
        symlink(store.join("two/portal"), bin.join("ostiole")).expect("its link");
        let found = |name| crate::called::started_by(name, || installed(bin.as_os_str()));
        let build = |build: &str| store.join(build).join("portal").canonicalize().ok();
        assert_eq!(found("ostiole"), build("two"), "by its other name");
        assert_eq!(found("portal"), build("one"), "by its first name");
    }
}
