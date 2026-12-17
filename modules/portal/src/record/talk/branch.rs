//! The one branch of a record that its newest entry ends, walked
//! back from there: each entry given names the one owed next, and
//! whatever holds the record's lines hands them over a piece at a
//! time, the newest piece first. A log on this machine and a node
//! that says another machine's are walked the same, so the talk a
//! window shows is the same branch from either.
//!
//! A long session's log holds only what its model still saw when
//! the harness rolled it over: the entries it carried from the
//! log before, each made to follow the one before it and the
//! first to follow none, then a record that names that log and
//! the entry its talk had come to. So where the walk comes to a
//! first entry in a log whose record it has met, the entry owed
//! is the one the record names, in the log before, and what was
//! carried is passed over there, since it has been given.

use std::borrow::Cow;
use std::collections::HashSet;

use serde_json::Value;

use super::{Before, Entry, Reads};
use crate::wrote;

/// The entry the oldest one given follows, which the walk back
/// looks for next.
#[derive(Debug)]
enum Owed {
    /// None: the oldest given is the talk's first.
    Nothing,
    /// The entry of this id.
    Entry(String),
    /// Whichever entry the record holds before the oldest given,
    /// which named none: as every entry did before pi kept
    /// branches. The newest of a talk is owed so too.
    Before,
}

/// A branch as far back as it is walked.
pub(in crate::record) struct Branch {
    /// The session whose log the one walked says it carried on
    /// from, and the entry that log's talk had come to, once the
    /// walk has come by where it says so.
    pub(super) rolled: Option<(String, String)>,
    /// The entries walked since a rollover's record was met: those
    /// a log carried from the one before, which holds each again,
    /// and with them the rest of the piece that held the record,
    /// which no log before holds.
    carried: HashSet<String>,
    owed: Owed,
}

impl Default for Branch {
    fn default() -> Self {
        let (rolled, carried) = (None, HashSet::new());
        Self {
            rolled,
            carried,
            owed: Owed::Before,
        }
    }
}

impl Branch {
    /// Walks the branch back through `lines`, whole lines of the
    /// record in the order written that end where the last walked
    /// began, and gives the newest entry they hold and those of
    /// the branch that hold anything, the oldest first. Each line
    /// is read as `read` reads one.
    pub(in crate::record) fn walk<'line>(
        &mut self,
        lines: impl Iterator<Item = Cow<'line, str>>,
        read: Reads,
    ) -> (Option<String>, Vec<Entry>) {
        let (mut newest, mut held, mut rolled) = (None, Vec::new(), None);
        for line in lines {
            rolled = rolled_at(&line).or(rolled);
            if let Some(entry) = read(&line, newest.as_deref()) {
                newest = Some(entry.id.clone());
                // The first of them was given none to follow:
                // whether it names none or says nothing of it is
                // read from its line.
                let unsaid = held.is_empty() && entry.follows.is_none() && unsaid(&line);
                held.push((entry, unsaid));
            }
        }
        // A log carried on by the last rollover it records, which
        // walked back is the first one met.
        self.rolled = self.rolled.take().or(rolled);
        let mut entries = Vec::new();
        for (entry, unsaid) in held.into_iter().rev() {
            let owed = match &self.owed {
                Owed::Before => true,
                Owed::Entry(id) => *id == entry.id,
                Owed::Nothing => false,
            };
            if !owed {
                continue;
            }
            self.owed = match (&entry.follows, &self.rolled) {
                (Some(follows), _) => Owed::Entry(follows.clone()),
                (None, _) if unsaid => Owed::Before,
                // The first a log carried: the talk goes on in the
                // log before, from the entry it had come to.
                (None, Some((_, leaf))) => Owed::Entry(leaf.clone()),
                (None, None) => Owed::Nothing,
            };
            // An entry carried is met again in the log before.
            let given = self.carried.contains(&entry.id);
            if self.rolled.is_some() {
                self.carried.insert(entry.id.clone());
            }
            if !given && !entry.parts.is_empty() {
                entries.push(entry);
            }
        }
        entries.reverse();
        (newest, entries)
    }

    /// What there is of the talk before the oldest entry given,
    /// where what is walked holds `more` before it or doesn't.
    pub(in crate::record) fn before(&self, more: bool) -> Before {
        match self.owed {
            Owed::Nothing => Before::Nothing,
            _ if more => Before::More,
            // An entry named that nothing walked holds is talk
            // that is lacked.
            Owed::Entry(_) => Before::Missing,
            Owed::Before => Before::Nothing,
        }
    }

    /// Takes the talk to start at the oldest entry given.
    pub(super) fn starts(&mut self) {
        self.owed = Owed::Nothing;
    }
}

/// The session a rollover's record says its log carried on from,
/// and the entry that log's talk had come to, where `line` is such
/// a record: the harness takes one that names no entry for none.
/// Such a line is read twice, and no other is.
fn rolled_at(line: &str) -> Option<(String, String)> {
    let session = wrote::rolled_from(line)?;
    let record: Value = serde_json::from_str(line).ok()?;
    let leaf = record["data"]["parentLeaf"].as_str()?;
    Some((session, leaf.to_owned()))
}

/// Whether the entry `line` is says nothing of what it follows.
fn unsaid(line: &str) -> bool {
    let entry = serde_json::from_str::<Value>(line);
    entry.is_ok_and(|entry| entry.get("parentId").is_none())
}
