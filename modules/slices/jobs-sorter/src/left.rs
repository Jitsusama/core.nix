//! Remembers each scope looked at for a stray and left where it is, so a
//! look reads of it only which processes it holds.
//!
//! Every pass looks at each scope beside the windows for one that work in
//! jobs started (`return_stray` in src/main.rs), and read of each its
//! processes' stat lines, six of its limits and the cgroups of what
//! started it: some 160 scopes on 18 December, nearly all of them long
//! looked at and left, since what started a scope and the limits it was
//! made with are settled as it starts.
//!
//! So a scope left where it is, once every process in it is past
//! [`YOUNG`], stays left while it lists the same processes. Three things
//! can still make a stray of one: a process joins it, which changes what
//! it lists; the sorter moves what started it into jobs, after which every
//! scope is looked at whole again ([`Left::forget`]); or something else
//! moves its starter there or lifts its limits, which the whole look every
//! [`ANEW`] looks finds. A young scope is looked at whole each pass, since
//! pi writes what it starts into jobs a moment after starting it, and a
//! scope that process makes at once can be found before its starter is
//! there.

use std::collections::{HashMap, HashSet};

/// How long after its newest process started a scope is looked at whole
/// on every pass, in ticks since boot: ten seconds.
pub const YOUNG: u64 = 1000;

/// How many looks go by before every scope is looked at whole again: a
/// minute of passes.
pub const ANEW: u32 = 60;

/// The scopes left where they are, each with the processes it listed.
#[derive(Debug, Default)]
pub struct Left {
    /// What each scope's cgroup.procs read when it was left, by its name.
    scopes: HashMap<String, String>,
    /// How many looks there have been since every scope was looked at
    /// whole.
    looks: u32,
}

impl Left {
    /// Begins a look over the scopes named `found`: one no longer found is
    /// forgotten, so a name used again is looked at whole, and every
    /// [`ANEW`] looks all are.
    pub fn begin(&mut self, found: &HashSet<String>) {
        self.looks += 1;
        if self.looks >= ANEW {
            self.forget();
        }
        self.scopes.retain(|name, _| found.contains(name));
    }

    /// Whether `scope` was left where it is listing just what it lists
    /// now, so there is nothing more to read of it.
    pub fn stands(&self, scope: &str, listed: &str) -> bool {
        self.scopes.get(scope).is_some_and(|then| then == listed)
    }

    /// Remembers that `scope`, listing `listed`, was looked at whole and
    /// left where it is.
    pub fn leave(&mut self, scope: &str, listed: &str) {
        self.scopes.insert(scope.to_owned(), listed.to_owned());
    }

    /// Forgets every scope, so each is looked at whole at the next look:
    /// what started one may have moved.
    pub fn forget(&mut self) {
        self.looks = 0;
        self.scopes.clear();
    }
}

/// Whether a scope whose processes started at `starts`, in ticks since
/// boot, is past [`YOUNG`] at `now`, so it can be left for good. Without a
/// clock none is.
pub fn settled(starts: impl IntoIterator<Item = u64>, now: Option<u64>) -> bool {
    now.is_some_and(|now| {
        starts
            .into_iter()
            .all(|start| now.saturating_sub(start) >= YOUNG)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(found: &[&str]) -> HashSet<String> {
        found.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn a_scope_left_stands_while_it_lists_the_same_processes() {
        let mut left = Left::default();
        assert!(!left.stands("run-1.scope", "7\n8\n"), "never looked at");
        left.leave("run-1.scope", "7\n8\n");
        assert!(left.stands("run-1.scope", "7\n8\n"), "left as it lists");
        assert!(!left.stands("run-1.scope", "7\n8\n9\n"), "one joined it");
        assert!(!left.stands("run-1.scope", "7\n"), "one left it");
        assert!(!left.stands("run-2.scope", "7\n8\n"), "another scope");
    }

    #[test]
    fn a_scope_no_longer_found_is_forgotten_so_its_name_is_looked_at_anew() {
        let mut left = Left::default();
        left.leave("run-1.scope", "7\n");
        left.leave("run-2.scope", "8\n");
        left.begin(&names(&["run-2.scope"]));
        assert!(!left.stands("run-1.scope", "7\n"), "it was not found");
        assert!(left.stands("run-2.scope", "8\n"), "it was found");
    }

    #[test]
    fn every_scope_is_looked_at_whole_once_the_sorter_moved_work_to_jobs() {
        let mut left = Left::default();
        left.leave("run-1.scope", "7\n");
        left.forget();
        assert!(!left.stands("run-1.scope", "7\n"), "all were forgotten");
    }

    #[test]
    fn every_scope_is_looked_at_whole_within_a_minute_of_looks() {
        let found = names(&["run-1.scope"]);
        let mut left = Left::default();
        left.begin(&found);
        left.leave("run-1.scope", "7\n");
        let mut looks = 1;
        while left.stands("run-1.scope", "7\n") && looks <= ANEW {
            left.begin(&found);
            looks += 1;
        }
        assert_eq!(looks, ANEW);
        // And the minute starts again from the whole look.
        left.leave("run-1.scope", "7\n");
        left.begin(&found);
        assert!(
            left.stands("run-1.scope", "7\n"),
            "left after the whole look"
        );
    }

    #[test]
    fn a_scope_is_settled_once_its_newest_process_is_past_its_first_seconds() {
        assert!(settled([100, 200], Some(200 + YOUNG)), "both are past it");
        assert!(
            !settled([100, 200], Some(199 + YOUNG)),
            "its newest is young"
        );
        assert!(!settled([100], None), "no clock, so none is");
        assert!(settled([], Some(0)), "an empty one has nothing young");
    }
}
