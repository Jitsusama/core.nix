//! Keeps the list of pieces from one look to the next, and lists them
//! again only when the kernel says a unit came or went.
//!
//! A look listed the cgroup the pieces are under and each of its tiers'
//! slices, every second, to be told nearly every time that the same
//! units stood there: on the laptop on 18 December, four folders of 140
//! units. The kernel says a cgroup made or removed to whoever watches the
//! folder it's in, as the census is told (src/census/stirs.rs), so the
//! list is made again only at a look where one of those folders stirred.
//!
//! Where a folder can't be watched, as on a kernel with no watch left to
//! give, the pieces are listed at every look, as they were. And they are
//! listed every [`RELIST`] looks whatever was said, so a unit the kernel
//! never told of is found within a minute.

use std::ffi::c_int;
use std::path::{Path, PathBuf};

use super::pieces;
use crate::census::stirs::Stirs;

/// How many looks the list stands at most before it is made again: a
/// minute of them.
pub const RELIST: u32 = 60;

/// The pieces as last listed.
pub struct Found {
    /// What the kernel says of the folders watched, where it gives a
    /// watch at all.
    stirs: Option<Stirs>,
    /// What each folder listed is asked by, or none where one of them
    /// couldn't be watched.
    watched: Option<Vec<c_int>>,
    /// The drain the list was made at.
    at: u64,
    /// How many looks the list has stood.
    stood: u32,
    pieces: Vec<(String, PathBuf)>,
}

impl Found {
    pub fn new() -> Self {
        Self {
            stirs: Stirs::new(),
            watched: None,
            at: 0,
            stood: 0,
            pieces: Vec::new(),
        }
    }

    /// Each piece under the cgroup at `base`, as [`pieces`] lists them,
    /// and whether they were listed anew at this look.
    pub fn look(&mut self, base: &Path, tiers: &[String]) -> (&[(String, PathBuf)], bool) {
        let drain = self.stirs.as_mut().map_or(0, Stirs::drain);
        let stirred = |watched: &Vec<c_int>| {
            self.stirs
                .as_ref()
                .is_none_or(|stirs| watched.iter().any(|dir| stirs.since(*dir, self.at)))
        };
        let stands = self.stood < RELIST && self.watched.as_ref().is_some_and(|w| !stirred(w));
        if stands {
            self.stood += 1;
            return (&self.pieces, false);
        }
        // Each folder is watched before it is listed, so a unit made as
        // it is listed is said at the next drain and listed then.
        let watch = |dir: &Path| self.stirs.as_ref()?.watch(dir);
        let mut watched = vec![watch(base)];
        watched.extend(tiers.iter().filter_map(|tier| {
            let dir = base.join(tier);
            // A tier with no work yet has no slice, and the cgroup stirs
            // when it gets one.
            dir.is_dir().then(|| watch(&dir))
        }));
        self.watched = watched.into_iter().collect();
        self.at = drain;
        self.stood = 0;
        self.pieces = pieces(base, tiers);
        (&self.pieces, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::fs;

    fn names(found: &[(String, PathBuf)]) -> Vec<&str> {
        found.iter().map(|(unit, _)| unit.as_str()).collect()
    }

    fn tiers() -> Vec<String> {
        vec!["jobs-work-first.slice".to_owned()]
    }

    #[test]
    fn the_pieces_are_listed_at_the_first_look_and_then_stand() {
        let dir = own_dir("jobs-sorter-cache-found-stands");
        fs::create_dir_all(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        fs::create_dir(dir.0.join("b.service")).unwrap();
        let mut found = Found::new();
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!(names(pieces), ["a.scope", "b.service"]);
        assert!(anew, "the first look didn't say it listed the pieces");
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!(names(pieces), ["a.scope", "b.service"]);
        assert!(
            !anew,
            "a look listed the pieces though nothing came or went"
        );
    }

    #[test]
    fn a_unit_that_comes_or_goes_is_listed_at_the_next_look() {
        let dir = own_dir("jobs-sorter-cache-found-stirs");
        fs::create_dir_all(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        let mut found = Found::new();
        found.look(&dir.0, &tiers());
        // One straight in the cgroup, and then one in a tier's slice.
        fs::create_dir(dir.0.join("b.service")).unwrap();
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!((names(pieces), anew), (vec!["a.scope", "b.service"], true));
        fs::create_dir(dir.0.join("jobs-work-first.slice/c.scope")).unwrap();
        let (pieces, _) = found.look(&dir.0, &tiers());
        assert_eq!(names(pieces), ["a.scope", "b.service", "c.scope"]);
        fs::remove_dir(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        let (pieces, _) = found.look(&dir.0, &tiers());
        assert_eq!(names(pieces), ["b.service", "c.scope"]);
    }

    #[test]
    fn a_tier_that_gets_its_slice_later_is_watched_from_then() {
        let dir = own_dir("jobs-sorter-cache-found-tier");
        let mut found = Found::new();
        assert_eq!(names(found.look(&dir.0, &tiers()).0), [""; 0]);
        fs::create_dir(dir.0.join("jobs-work-first.slice")).unwrap();
        assert_eq!(names(found.look(&dir.0, &tiers()).0), [""; 0]);
        fs::create_dir(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        assert_eq!(names(found.look(&dir.0, &tiers()).0), ["a.scope"]);
    }

    #[test]
    fn the_pieces_are_listed_again_within_a_minute_of_looks_whatever_was_said() {
        let dir = own_dir("jobs-sorter-cache-found-relist");
        let mut found = Found::new();
        found.look(&dir.0, &[]);
        let anew = (1..=RELIST + 1).filter(|_| found.look(&dir.0, &[]).1);
        assert_eq!(anew.collect::<Vec<u32>>(), [RELIST + 1]);
    }

    #[test]
    fn a_cgroup_that_isnt_there_is_listed_at_every_look() {
        let dir = own_dir("jobs-sorter-cache-found-gone");
        let base = dir.0.join("jobs-work.slice");
        let mut found = Found::new();
        found.look(&base, &[]);
        let (pieces, anew) = found.look(&base, &[]);
        assert_eq!((names(pieces), anew), (Vec::new(), true));
        fs::create_dir_all(base.join("a.scope")).unwrap();
        assert_eq!(names(found.look(&base, &[]).0), ["a.scope"]);
    }
}
