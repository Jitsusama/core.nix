//! A shared file's version: how many times each machine has changed it.
//!
//! Two machines write a shared file apart, so neither's clock can order
//! their writes. Each keeps a count per machine instead, and a machine
//! adds one to its own only when it sees the file change on its disk. One
//! version is newer than another when it has seen everything the other
//! has and more; two that have each seen a change the other hasn't were
//! written apart, and both are kept.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// How many times each machine has changed a file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version(BTreeMap<String, u64>);

/// How one version stands against another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Both have seen the same changes.
    Same,
    /// This one has seen every change the other has, and more.
    Newer,
    /// The other has seen every change this one has, and more.
    Older,
    /// Each has seen a change the other hasn't: written apart.
    Apart,
}

impl Version {
    /// The version after `machine` changes the file once more.
    #[must_use]
    pub fn changed_on(&self, machine: &str) -> Self {
        let mut counts = self.0.clone();
        *counts.entry(machine.to_owned()).or_default() += 1;
        Self(counts)
    }

    /// The version that has seen every change either has, as a file that
    /// settles two written apart has.
    #[must_use]
    pub fn joined(&self, other: &Self) -> Self {
        let mut counts = self.0.clone();
        for (machine, &count) in &other.0 {
            let mine = counts.entry(machine.clone()).or_default();
            *mine = (*mine).max(count);
        }
        Self(counts)
    }

    /// The version after `machine` changes the file once more, counted
    /// from above `said` where it said that count of the file before
    /// and holds a lower one now: no version is said of two texts.
    #[must_use]
    pub fn changed_past(&self, machine: &str, said: u64) -> Self {
        let mut counts = self.0.clone();
        let count = counts.entry(machine.to_owned()).or_default();
        *count = (*count).max(said) + 1;
        Self(counts)
    }

    /// How many times `machine` has changed the file.
    #[must_use]
    pub fn count_of(&self, machine: &str) -> u64 {
        self.0.get(machine).copied().unwrap_or_default()
    }

    /// This version with `machine`'s count no higher than `other`
    /// holds it: what a file is held at once the changes `machine`
    /// entered for it that `other` has not seen prove none.
    #[must_use]
    pub fn seen_of(&self, machine: &str, other: &Self) -> Self {
        let seen = other.0.get(machine).copied().unwrap_or_default();
        let mut counts = self.0.clone();
        counts.retain(|name, count| {
            if name == machine {
                *count = (*count).min(seen);
            }
            *count > 0
        });
        Self(counts)
    }

    /// Only the changes `machine` made: what a worker's version may add
    /// to this machine's, which takes nothing it says of any other.
    #[must_use]
    pub fn of(&self, machine: &str) -> Self {
        Self(
            self.0
                .get_key_value(machine)
                .map(|(machine, &count)| (machine.clone(), count))
                .into_iter()
                .collect(),
        )
    }

    /// Whether it names at most `most` machines, each by a name of at
    /// most `longest` bytes: what an end may keep of a version a worker
    /// said, which names what it likes.
    #[must_use]
    pub fn names_within(&self, most: usize, longest: usize) -> bool {
        self.0.len() <= most && self.0.keys().all(|machine| machine.len() <= longest)
    }

    /// The machines that have changed it, by name.
    pub fn machines(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// Whether no machine has changed it yet, as for a file never seen.
    #[must_use]
    pub fn is_unchanged(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether this version has seen every change `other` has.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        matches!(self.against(other), Standing::Same | Standing::Newer)
    }

    /// How this version stands against `other`.
    #[must_use]
    pub fn against(&self, other: &Self) -> Standing {
        let machines = self.0.keys().chain(other.0.keys());
        let (mut ahead, mut behind) = (false, false);
        for machine in machines {
            match self.count(machine).cmp(&other.count(machine)) {
                Ordering::Greater => ahead = true,
                Ordering::Less => behind = true,
                Ordering::Equal => {}
            }
        }
        match (ahead, behind) {
            (false, false) => Standing::Same,
            (true, false) => Standing::Newer,
            (false, true) => Standing::Older,
            (true, true) => Standing::Apart,
        }
    }

    fn count(&self, machine: &str) -> u64 {
        self.0.get(machine).copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_makes_a_version_newer() {
        let first = Version::default().changed_on("skiff");
        let second = first.changed_on("kestrel");
        assert_eq!(
            second.against(&first),
            Standing::Newer,
            "a change on top of a version is newer than it"
        );
        assert_eq!(
            first.against(&second),
            Standing::Older,
            "a version is older than a change on top of it"
        );
        assert_eq!(
            first.against(&first.clone()),
            Standing::Same,
            "a version is the same as itself"
        );
    }

    #[test]
    fn changes_made_apart_are_apart_until_joined() {
        let shared = Version::default().changed_on("skiff");
        let here = shared.changed_on("skiff");
        let there = shared.changed_on("kestrel");
        assert_eq!(
            here.against(&there),
            Standing::Apart,
            "two changes on one version, each on its own machine, are apart"
        );
        let settled = here.joined(&there).changed_on("skiff");
        assert_eq!(
            settled.against(&here),
            Standing::Newer,
            "the settled version is newer than this machine's"
        );
        assert_eq!(
            settled.against(&there),
            Standing::Newer,
            "the settled version is newer than the other machine's"
        );
    }
}
