//! The records of each session no cell is kept by now, each kept a
//! while for the session whose log rolled from it.
//!
//! A session's log rolls over into a fresh session as it is compacted,
//! and the session it left goes a moment before the fresh one says the
//! same senses by the same ids ([`crate::node::sensing`]). Were the
//! records of the one that went let go, each sense the fresh one took
//! would be newly taken, at a new count: word to a cell that waits, of
//! nothing that moved, and a move made between would read as where it
//! begins. So the records of a session no cell is kept by wait here,
//! read by nobody, for [`GONE_FOR`]; the first session to name it as
//! the one its log rolled from takes each it says the same of, by the
//! same cell's address, as a record set aside comes back
//! ([`super::aside`]), and what is left of it goes. None is handed on
//! while the session named is kept, none twice, and a session takes
//! only what the one it names held itself. None rests, so a node that
//! starts meanwhile takes each newly.

use std::collections::{BTreeMap, BTreeSet};

use super::Cell;
use super::Kept;
use super::aside::{self, Back};
use super::record::{Record, Stands};
use crate::sense::{Sense, Unit};

/// How long a session's records are kept once no cell is kept by it,
/// in milliseconds: a minute, past the seconds a roll takes.
pub(super) const GONE_FOR: i64 = 60 * 1000;

/// The most sessions whose records are kept so; past it, those that
/// went first go.
const MOST_GONE: usize = 256;

/// The longest a session's id is said in a line, in bytes.
const LONGEST_SAID: usize = 64;

/// A sense's record by the session its cell is kept by and the id
/// its want goes by.
type Key = (String, String);

/// What one session that went left.
struct Went {
    /// When it went, in milliseconds since the epoch.
    at: i64,
    /// Each record of a sense taken, by its want's id, with the
    /// node's count as it went.
    records: BTreeMap<String, (Record, u64)>,
}

/// The sessions no cell is kept by, each by its id, and to which
/// session each handed what it left since they were last kept.
#[derive(Default)]
pub(super) struct Gone {
    went: BTreeMap<String, Went>,
    /// Each session that went and handed on, with the session it
    /// handed to and how many senses it kept.
    handed: BTreeMap<String, (String, usize)>,
}

impl Gone {
    /// The record the session `from` left of `id`, taken out for the
    /// session `to`, where it is of the cell at `cell` and of `sense`
    /// ([`aside::back`]); none where it left none so, or handed what it
    /// left to another session. A record of another cell or sense is
    /// left where it is, for the session that may take it.
    pub(super) fn taken(
        &mut self,
        (from, id): (&str, &str),
        to: &str,
        cell: &str,
        sense: &Sense,
        units: &BTreeMap<Unit, Kept>,
    ) -> Option<Back> {
        let other = self
            .handed
            .get(from)
            .is_some_and(|(handed, _)| handed != to);
        let went = self.went.get_mut(from).filter(|_| !other)?;
        let (left, _) = went.records.get(id)?;
        if !aside::stands(left, cell, sense) {
            return None;
        }
        let (record, since) = went.records.remove(id)?;
        let back = aside::back(record, since, cell, sense, units)?;
        let handed = self.handed.entry(from.to_owned());
        handed.or_insert_with(|| (to.to_owned(), 0)).1 += 1;
        Some(back)
    }

    /// Lets go of what each session that went [`GONE_FOR`] or more
    /// before `now` left, so none of it is handed on.
    pub(super) fn lapse(&mut self, now: i64) {
        let fresh = |went: &Went| (went.at..went.at.saturating_add(GONE_FOR)).contains(&now);
        self.went.retain(|_, went| fresh(went));
    }

    /// Keeps each of `records` of a sense taken whose session no cell
    /// of `cells` is kept by and that `standing` doesn't hold, at the
    /// count `seq`, as gone at `now`; and lets go of what each session
    /// that handed on left, of each session a cell is kept by again,
    /// and of each that went [`GONE_FOR`] or more before `now`.
    /// Answers a line for each session that handed on.
    pub(super) fn keep(
        &mut self,
        records: &mut BTreeMap<Key, Record>,
        (cells, standing): (&BTreeMap<String, Cell>, &BTreeSet<Key>),
        (seq, now): (u64, i64),
    ) -> Vec<String> {
        let handed = std::mem::take(&mut self.handed);
        self.lapse(now);
        let gone = |session: &String| !cells.contains_key(session) && !handed.contains_key(session);
        self.went.retain(|session, _| gone(session));
        let leaving = records
            .keys()
            .filter(|(session, _)| !cells.contains_key(session));
        let leaving: Vec<Key> = leaving
            .filter(|key| !standing.contains(*key))
            .cloned()
            .collect();
        for (session, id) in leaving {
            let Some(record) = records.remove(&(session.clone(), id.clone())) else {
                continue;
            };
            if matches!(record.stands, Stands::Taken(_)) {
                let went = self.went.entry(session).or_insert_with(|| Went {
                    at: now,
                    records: BTreeMap::new(),
                });
                went.records.insert(id, (record, seq));
            }
        }
        while self.went.len() > MOST_GONE {
            let first = self.went.iter().min_by_key(|(_, went)| went.at);
            let Some(first) = first.map(|(session, _)| session.clone()) else {
                break;
            };
            self.went.remove(&first);
        }
        let lines = handed.iter();
        lines
            .map(|(from, (to, kept))| line(to, from, *kept))
            .collect()
    }
}

/// The line saying that the session `to` keeps `kept` senses of the
/// session `from`, the one its log rolled from.
fn line(to: &str, from: &str, kept: usize) -> String {
    let senses = if kept == 1 { "sense" } else { "senses" };
    format!(
        "mycelium: {} keeps {kept} {senses} of {}, the session its log rolled from",
        said(to),
        said(from)
    )
}

/// A session's id as a line says it: escaped, so it can't be made to
/// look like another line, and cut to [`LONGEST_SAID`] bytes.
fn said(session: &str) -> String {
    super::super::sensing::cut(session, LONGEST_SAID)
}
