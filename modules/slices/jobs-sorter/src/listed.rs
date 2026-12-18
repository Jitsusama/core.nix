//! Keeps each cgroup's list of the cgroups straight in it, and lists it
//! again only when the kernel says one came or went.
//!
//! A look asks what stands in the same few slices many times over: the
//! windows to sort, the strays to send back, what stirs, the windows to
//! weigh, the hosts to rank, the pieces to give a ceiling. Each asked by
//! listing the slice, a hundred names and each cgroup's own files, to be
//! told what it was told a moment before: on the laptop on 18 December
//! the listings were a twentieth of what the sorter cost. The kernel says a cgroup made or removed to whoever watches the one it's
//! in, as the census is told (src/census/stirs.rs), so a list stands
//! until its cgroup stirs.
//!
//! What the kernel has said is read at every ask, so a cgroup made is in
//! the next list asked for, not the next second's. A cgroup that can't be
//! watched, as on a kernel with no watch left to give, is listed at every
//! ask, as it was. And a list over [`STANDS`] old is made again whatever
//! was said, so a cgroup the kernel never told of is found within a
//! minute.
//!
//! Only directories are listed: a cgroup's units are, and a file made in
//! one is never said.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_int;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::census::stirs::Stirs;

/// How long a list stands at most before it is made again.
pub const STANDS: Duration = Duration::from_secs(60);

/// One directory's list.
struct Listing {
    /// What the kernel is asked of it by.
    watched: c_int,
    /// The drain it was listed at.
    at: u64,
    listed: Instant,
    names: Vec<String>,
}

/// Each directory asked after, as last listed.
pub struct Listings {
    /// What the kernel says of the directories watched, where it gives a
    /// watch at all.
    stirs: Option<Stirs>,
    dirs: HashMap<PathBuf, Listing>,
    /// The list of a directory that couldn't be watched, which nothing
    /// keeps.
    unkept: Vec<String>,
}

impl Listings {
    pub fn new() -> Self {
        Self {
            stirs: Stirs::new(),
            dirs: HashMap::new(),
            unkept: Vec::new(),
        }
    }

    /// The names of the directories straight in `dir` at `now`, in no
    /// order, and whether they were listed anew at this ask.
    pub fn names(&mut self, dir: &Path, now: Instant) -> (&[String], bool) {
        let drain = self.stirs.as_mut().map_or(0, Stirs::drain);
        let stirs = self.stirs.as_ref();
        let stands = self.dirs.get(dir).is_some_and(|listing| {
            now.saturating_duration_since(listing.listed) < STANDS
                && stirs.is_some_and(|stirs| !stirs.since(listing.watched, listing.at))
        });
        if stands {
            return (&self.dirs[dir].names, false);
        }
        // Watched before it is listed, so a directory made as it is
        // listed is said at the next drain and listed then.
        let watched = stirs.and_then(|stirs| stirs.watch(dir));
        let names = list(dir);
        let Some(watched) = watched else {
            self.dirs.remove(dir);
            self.unkept = names;
            return (&self.unkept, true);
        };
        let listing = Listing {
            watched,
            at: drain,
            listed: now,
            names,
        };
        self.dirs.insert(dir.to_owned(), listing);
        (&self.dirs[dir].names, true)
    }
}

/// The names of the directories straight in `dir`.
fn list(dir: &Path) -> Vec<String> {
    // One that can't be listed, as a slice with nothing in it yet has no
    // cgroup, holds nothing.
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

thread_local! {
    /// The lists the thread's looks share, so each part of a look that
    /// asks after a slice is told from the one list.
    static SHARED: RefCell<Listings> = RefCell::new(Listings::new());
}

/// What `with` makes of the names of the directories straight in `dir`,
/// from the list the thread keeps of it.
pub fn under<R>(dir: &Path, with: impl FnOnce(&[String]) -> R) -> R {
    SHARED.with_borrow_mut(|shared| with(shared.names(dir, Instant::now()).0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;

    fn sorted(names: &[String]) -> Vec<&str> {
        let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn a_directory_is_listed_at_the_first_ask_and_then_stands() {
        let dir = own_dir("jobs-sorter-listed-stands");
        fs::create_dir(dir.0.join("a.scope")).unwrap();
        fs::write(dir.0.join("cgroup.procs"), "").unwrap();
        let mut listings = Listings::new();
        let now = Instant::now();
        let (names, anew) = listings.names(&dir.0, now);
        assert_eq!((sorted(names), anew), (vec!["a.scope"], true));
        let (names, anew) = listings.names(&dir.0, now);
        assert_eq!((sorted(names), anew), (vec!["a.scope"], false));
    }

    #[test]
    fn a_directory_made_or_removed_is_in_the_next_list_asked_for() {
        let dir = own_dir("jobs-sorter-listed-stirs");
        let mut listings = Listings::new();
        let now = Instant::now();
        assert_eq!(sorted(listings.names(&dir.0, now).0), [""; 0]);
        fs::create_dir(dir.0.join("a.scope")).unwrap();
        fs::create_dir(dir.0.join("b.service")).unwrap();
        let (names, anew) = listings.names(&dir.0, now);
        assert_eq!((sorted(names), anew), (vec!["a.scope", "b.service"], true));
        fs::remove_dir(dir.0.join("a.scope")).unwrap();
        assert_eq!(sorted(listings.names(&dir.0, now).0), ["b.service"]);
        assert!(
            !listings.names(&dir.0, now).1,
            "a list was made again though nothing came or went since"
        );
    }

    #[test]
    fn each_directory_keeps_a_list_of_its_own() {
        let dir = own_dir("jobs-sorter-listed-each");
        let (app, agents) = (dir.0.join("app.slice"), dir.0.join("agents.slice"));
        fs::create_dir_all(app.join("a.scope")).unwrap();
        fs::create_dir_all(agents.join("b.scope")).unwrap();
        let mut listings = Listings::new();
        let now = Instant::now();
        assert_eq!(sorted(listings.names(&app, now).0), ["a.scope"]);
        assert_eq!(sorted(listings.names(&agents, now).0), ["b.scope"]);
        fs::create_dir(agents.join("c.scope")).unwrap();
        assert!(
            !listings.names(&app, now).1,
            "a slice was listed again for a unit made in another"
        );
        assert_eq!(
            sorted(listings.names(&agents, now).0),
            ["b.scope", "c.scope"]
        );
    }

    #[test]
    fn a_list_is_made_again_once_it_has_stood_a_minute() {
        let dir = own_dir("jobs-sorter-listed-old");
        let mut listings = Listings::new();
        let now = Instant::now();
        listings.names(&dir.0, now);
        let nearly = now + STANDS / 2;
        assert!(
            !listings.names(&dir.0, nearly).1,
            "a list under a minute old was made again"
        );
        assert!(
            listings.names(&dir.0, now + STANDS).1,
            "a list a minute old stood"
        );
        assert!(
            !listings.names(&dir.0, nearly + STANDS).1,
            "a list made again didn't stand from then"
        );
    }

    #[test]
    fn a_directory_that_isnt_there_is_listed_at_every_ask() {
        let dir = own_dir("jobs-sorter-listed-gone");
        let slice = dir.0.join("jobs-work.slice");
        let mut listings = Listings::new();
        let now = Instant::now();
        listings.names(&slice, now);
        let (names, anew) = listings.names(&slice, now);
        assert_eq!((sorted(names), anew), (Vec::new(), true));
        fs::create_dir_all(slice.join("a.scope")).unwrap();
        assert_eq!(sorted(listings.names(&slice, now).0), ["a.scope"]);
        // And one removed is listed at every ask from then.
        fs::remove_dir_all(&slice).unwrap();
        let (names, anew) = listings.names(&slice, now);
        assert_eq!((sorted(names), anew), (Vec::new(), true));
    }

    #[test]
    fn the_threads_own_lists_answer_what_is_there_now() {
        let dir = own_dir("jobs-sorter-listed-shared");
        fs::create_dir(dir.0.join("a.scope")).unwrap();
        assert_eq!(under(&dir.0, <[String]>::len), 1);
        fs::create_dir(dir.0.join("b.scope")).unwrap();
        assert_eq!(under(&dir.0, <[String]>::len), 2);
    }
}
