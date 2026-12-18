//! Keeps the list of pieces from one look to the next, and makes it
//! again only when the kernel says a unit came or went.
//!
//! A look listed the cgroup the pieces are under and each of its tiers'
//! slices, every second, to be told nearly every time that the same
//! units stood there: on the laptop on 18 December, four folders of 140
//! units. Each folder's list is kept until the kernel says it stirred
//! (src/listed.rs), and the pieces are put together from them again only
//! at a look where one was listed anew.

use std::path::{Path, PathBuf};
use std::time::Instant;

use super::unit_named;
use crate::listed::Listings;

/// The pieces as last found.
pub struct Found {
    listings: Listings,
    pieces: Vec<(String, PathBuf)>,
}

impl Found {
    pub fn new() -> Self {
        Self {
            listings: Listings::new(),
            pieces: Vec::new(),
        }
    }

    /// Each piece of work under the cgroup at `base`, with its folder,
    /// in the order of their names: every unit straight in it but the
    /// `tiers`' slices, and every unit straight in one of those. And
    /// whether they were found anew at this look.
    pub fn look(&mut self, base: &Path, tiers: &[String]) -> (&[(String, PathBuf)], bool) {
        let now = Instant::now();
        let (names, mut anew) = self.listings.names(base, now);
        // A tier with no work yet has no slice, and the cgroup stirs when
        // it gets one.
        let ranked: Vec<PathBuf> = tiers
            .iter()
            .filter(|tier| names.contains(tier))
            .map(|tier| base.join(tier))
            .collect();
        for tier in &ranked {
            anew |= self.listings.names(tier, now).1;
        }
        if !anew {
            return (&self.pieces, false);
        }
        let units = |folder: &Path, listed: &[String]| -> Vec<(String, PathBuf)> {
            let units = listed.iter().filter(|name| unit_named(name));
            units
                .map(|name| (name.clone(), folder.join(name)))
                .collect()
        };
        let mut pieces = units(base, self.listings.names(base, now).0);
        pieces.retain(|(name, _)| !tiers.contains(name));
        for tier in &ranked {
            pieces.extend(units(tier, self.listings.names(tier, now).0));
        }
        pieces.sort();
        self.pieces = pieces;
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
    fn a_piece_is_a_unit_in_the_cgroup_or_in_one_of_its_tiers() {
        let dir = own_dir("jobs-sorter-cache-pieces");
        let base = dir.0.join("jobs-work.slice");
        for unit in [
            "jobs-work-first.slice/jobs-work-first-qest1.slice/work-1-2.scope",
            "jobs-work-unranked.slice/work-3-4.scope",
            "jobs-work-unranked.slice/jobs-work-unranked-qest2.slice",
            "checks-abc.service",
            "pi-spawner-5-6.scope",
            "not-a-unit",
        ] {
            fs::create_dir_all(base.join(unit)).unwrap();
        }
        // The kernel's own files there aren't units.
        fs::write(base.join("memory.high"), "max\n").unwrap();
        let tiers = [
            "jobs-work-first.slice".to_owned(),
            "jobs-work-unranked.slice".to_owned(),
        ];
        let mut found = Found::new();
        let (pieces, _) = found.look(&base, &tiers);
        assert_eq!(
            names(pieces),
            [
                "checks-abc.service",
                "jobs-work-first-qest1.slice",
                "jobs-work-unranked-qest2.slice",
                "pi-spawner-5-6.scope",
                "work-3-4.scope",
            ]
        );
        let folder = base.join("jobs-work-unranked.slice/work-3-4.scope");
        assert_eq!(pieces[4].1, folder);
        // With no tiers, a slice straight in it is a piece whole.
        assert_eq!(
            names(Found::new().look(&base, &[]).0),
            [
                "checks-abc.service",
                "jobs-work-first.slice",
                "jobs-work-unranked.slice",
                "pi-spawner-5-6.scope",
            ]
        );
    }

    #[test]
    fn the_pieces_are_found_at_the_first_look_and_then_stand() {
        let dir = own_dir("jobs-sorter-cache-found-stands");
        fs::create_dir_all(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        fs::create_dir(dir.0.join("b.service")).unwrap();
        let mut found = Found::new();
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!((names(pieces), anew), (vec!["a.scope", "b.service"], true));
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!((names(pieces), anew), (vec!["a.scope", "b.service"], false));
    }

    #[test]
    fn a_unit_that_comes_or_goes_is_found_at_the_next_look() {
        let dir = own_dir("jobs-sorter-cache-found-stirs");
        fs::create_dir_all(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        let mut found = Found::new();
        found.look(&dir.0, &tiers());
        // One straight in the cgroup, and then one in a tier's slice.
        fs::create_dir(dir.0.join("b.service")).unwrap();
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!((names(pieces), anew), (vec!["a.scope", "b.service"], true));
        fs::create_dir(dir.0.join("jobs-work-first.slice/c.scope")).unwrap();
        let (pieces, anew) = found.look(&dir.0, &tiers());
        assert_eq!(
            (names(pieces), anew),
            (vec!["a.scope", "b.service", "c.scope"], true)
        );
        fs::remove_dir(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        let (pieces, _) = found.look(&dir.0, &tiers());
        assert_eq!(names(pieces), ["b.service", "c.scope"]);
    }

    #[test]
    fn a_tier_that_gets_its_slice_later_is_looked_in_from_then() {
        let dir = own_dir("jobs-sorter-cache-found-tier");
        let mut found = Found::new();
        assert_eq!(names(found.look(&dir.0, &tiers()).0), [""; 0]);
        fs::create_dir(dir.0.join("jobs-work-first.slice")).unwrap();
        assert_eq!(names(found.look(&dir.0, &tiers()).0), [""; 0]);
        fs::create_dir(dir.0.join("jobs-work-first.slice/a.scope")).unwrap();
        assert_eq!(names(found.look(&dir.0, &tiers()).0), ["a.scope"]);
    }

    #[test]
    fn a_cgroup_that_isnt_there_is_looked_for_at_every_look() {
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
