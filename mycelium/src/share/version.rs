//! A shared file's version: how many times each machine has changed it.
//!
//! Two machines write a shared file apart, so neither's clock can order
//! their writes. Each keeps a count per machine instead, and a machine
//! adds one to its own only when it sees the file change on its disk. One
//! version is newer than another when it has seen everything the other
//! has and more; two that have each seen a change the other hasn't were
//! written apart, and both are kept.
//!
//! A node holds a version for every file of every ledger it keeps, for
//! each a machine's copy holds and for each deletion forgotten: some
//! 285,000 in a home of 681 hyphae (`benches/shared/home.rs`), nearly
//! every one naming a machine or two. So a version is held as its
//! machines and their counts in one run, in the order of their names,
//! and nothing more: a map keeps room for eleven machines once it
//! holds one, 368 bytes for each version beside its names.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How many times each machine has changed a file: each machine once,
/// in the order of their names. It is written and read as a map by
/// machine, and reads the last count where one is named twice.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Version(Box<[(Box<str>, u64)]>);

impl fmt::Debug for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let counts: BTreeMap<&str, u64> = self.counts().collect();
        f.debug_tuple("Version").field(&counts).finish()
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.counts())
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let counts = BTreeMap::<Box<str>, u64>::deserialize(deserializer)?;
        Ok(Self(counts.into_iter().collect()))
    }
}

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
    /// The version after `machine` changes the file once more. A count
    /// at its top stays there: a version another machine says is
    /// entered as said, so a count may come as any number, and one
    /// counted past the top would begin again from nothing.
    #[must_use]
    pub fn changed_on(&self, machine: &str) -> Self {
        self.counted(machine, |count| count.saturating_add(1))
    }

    /// The version that has seen every change either has, as a file that
    /// settles two written apart has.
    #[must_use]
    pub fn joined(&self, other: &Self) -> Self {
        let mut counts: BTreeMap<&str, u64> = self.counts().collect();
        for (machine, theirs) in other.counts() {
            let mine = counts.entry(machine).or_default();
            *mine = (*mine).max(theirs);
        }
        let named = |(machine, count): (&str, u64)| (machine.into(), count);
        Self(counts.into_iter().map(named).collect())
    }

    /// The version after `machine` changes the file once more, counted
    /// from above `said` where it said that count of the file before
    /// and holds a lower one now: no version is said of two texts.
    #[must_use]
    pub fn changed_past(&self, machine: &str, said: u64) -> Self {
        self.counted(machine, |count| count.max(said).saturating_add(1))
    }

    /// How many times `machine` has changed the file.
    #[must_use]
    pub fn count_of(&self, machine: &str) -> u64 {
        let held = self.place_of(machine).ok();
        held.and_then(|at| self.0.get(at))
            .map_or(0, |(_, count)| *count)
    }

    /// This version with `machine`'s count no higher than `other`
    /// holds it: what a file is held at once the changes `machine`
    /// entered for it that `other` has not seen prove none.
    #[must_use]
    pub fn seen_of(&self, machine: &str, other: &Self) -> Self {
        let seen = other.count_of(machine);
        let held = |(name, count): (&str, u64)| {
            let count = if name == machine {
                count.min(seen)
            } else {
                count
            };
            (count > 0).then(|| (name.into(), count))
        };
        Self(self.counts().filter_map(held).collect())
    }

    /// Only the changes `machine` made: what a worker's version may add
    /// to this machine's, which takes nothing it says of any other.
    #[must_use]
    pub fn of(&self, machine: &str) -> Self {
        let count = self.count_of(machine);
        let named = self.place_of(machine).is_ok();
        Self(named.then(|| (machine.into(), count)).into_iter().collect())
    }

    /// Whether it names at most `most` machines, each by a name of at
    /// most `longest` bytes: what an end may keep of a version a worker
    /// said, which names what it likes.
    #[must_use]
    pub fn names_within(&self, most: usize, longest: usize) -> bool {
        self.0.len() <= most && self.machines().all(|machine| machine.len() <= longest)
    }

    /// The machines that have changed it, by name.
    pub fn machines(&self) -> impl Iterator<Item = &str> {
        self.counts().map(|(machine, _)| machine)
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
        let machines = self.machines().chain(other.machines());
        let (mut ahead, mut behind) = (false, false);
        for machine in machines {
            match self.count_of(machine).cmp(&other.count_of(machine)) {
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

    /// Each machine named and its count, in the order of their names.
    fn counts(&self) -> impl Iterator<Item = (&str, u64)> {
        self.0.iter().map(|(machine, count)| (&**machine, *count))
    }

    /// Where `machine` is held among the machines named, or where it
    /// would be, the names kept in their order.
    fn place_of(&self, machine: &str) -> Result<usize, usize> {
        self.0.binary_search_by(|(name, _)| (**name).cmp(machine))
    }

    /// This version with `machine`'s count as `counted` makes it of
    /// the count held, which is none for a machine not yet named.
    fn counted(&self, machine: &str, counted: impl FnOnce(u64) -> u64) -> Self {
        let (before, after) = match self.place_of(machine) {
            Ok(at) => (at, at + 1),
            Err(at) => (at, at),
        };
        let count = counted(self.count_of(machine));
        let (below, above) = (self.0.iter().take(before), self.0.iter().skip(after));
        let named = std::iter::once((machine.into(), count));
        Self(below.cloned().chain(named).chain(above.cloned()).collect())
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

    // A version another machine says is entered as said, this
    // machine's own count in it among them, and the count is one
    // number: counted past its top it would begin again from nothing
    // in the command a machine takes, which checks no sum, and every
    // copy held under a count of it would read as the newer.
    #[test]
    fn a_count_at_its_top_is_counted_no_further() {
        let top = format!(r#"{{"skiff":{}}}"#, u64::MAX);
        let top: Version = serde_json::from_str(&top).expect("a version read");
        assert_eq!(
            top.changed_on("skiff").count_of("skiff"),
            u64::MAX,
            "a change past the top count leaves it at the top"
        );
        let past = Version::default().changed_past("skiff", u64::MAX);
        assert_eq!(
            past.count_of("skiff"),
            u64::MAX,
            "and so does a change counted from above a count said at the top"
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
