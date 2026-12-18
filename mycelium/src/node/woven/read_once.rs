//! The tie records a weaving weighs, each read once.
//!
//! A weaving weighs every tie of the day, and a tie's record is its
//! bytes, parsed to be read. Parsed at each weaving, the records are
//! three parts in ten of what one costs a node of five hundred
//! sessions, though a message heard since the last weaving moves its
//! sender's talk and the ties it makes and no other record. So what
//! each record says is kept beside it while its bytes stand
//! ([`ReadOnce`]): a weaving parses the records that moved, and works
//! out of what is kept how much each tie weighs now and when each
//! cell was last heard.

use std::collections::HashMap;

use serde_json::Value;

use super::{BETWEEN, TIE, Ties};
use crate::daemon;
use crate::networks::woven::{self, Tie};
use crate::node::tie::faded;

#[cfg(test)]
thread_local! {
    /// How many tie records this thread parsed for a weaving, for the
    /// cases that hold a record to one reading while its bytes stand.
    pub(in crate::node) static READ: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// What a tie record between two cells says that a weaving weighs.
pub(super) struct Said {
    /// Its two cells, as its key names them.
    ends: [String; 2],
    /// Its strength as it stood when it was last heard, never under
    /// none.
    strength: f64,
    /// When it was last heard, where it says.
    heard: Option<i64>,
    /// The day's messages on it, both ways.
    today: f64,
}

impl Said {
    /// What `record` says, where it is a tie between two cells. None
    /// for a cell's own record of its talk, or one it can't read.
    pub(super) fn of(record: &Value) -> Option<Self> {
        let (one, other) = record["key"]
            .as_str()?
            .strip_prefix(TIE)?
            .split_once(BETWEEN)?;
        let today: f64 = record["today"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .map(|count| f64::from(u32::try_from(count).unwrap_or(u32::MAX)))
            .sum();
        Some(Self {
            ends: [one.to_owned(), other.to_owned()],
            strength: record["strength"].as_f64().unwrap_or_default().max(0.0),
            heard: record["heard"].as_i64(),
            today,
        })
    }

    /// The tie to weave at `now`: what is left of its strength, and
    /// each of the day's messages on it as a 24th of one, so two cells
    /// that talked all day stay woven through an hour's quiet. The
    /// day's messages add at most the tie's strength again, since a
    /// cell's file is its session's to write and its counts its own
    /// word, and a tie heard after `now`, or that says no time, has
    /// faded none.
    pub(super) fn weighed(&self, now: i64) -> Tie {
        let since = now.saturating_sub(self.heard.unwrap_or(now)).max(0);
        Tie {
            ends: self.ends.clone(),
            weight: self.strength * faded(since) + (self.today / 24.0).min(self.strength),
        }
    }
}

/// Each tie record a weaving last read, in its keys' order, beside
/// what it said ([`Said`]).
#[derive(Default)]
pub(super) struct ReadOnce(Vec<(String, daemon::Record, Option<Said>)>);

impl ReadOnce {
    /// Reads `ties`: what each record says, kept from the reading
    /// before where the record by its key is the one read then, the
    /// very record or one of the same bytes, and parsed where it is
    /// not. What was kept of a record `ties` holds no more is let go.
    pub(super) fn read(&mut self, ties: &Ties) {
        let mut was = std::mem::take(&mut self.0).into_iter().peekable();
        let read = ties.iter().map(|(key, record)| {
            while was.next_if(|(old, _, _)| old < key).is_some() {}
            let kept = was.next_if(|(old, one, _)| old == key && one == record);
            kept.unwrap_or_else(|| {
                #[cfg(test)]
                READ.set(READ.get() + 1);
                (key.clone(), record.clone(), Said::of(&record.value()))
            })
        });
        self.0 = read.collect();
    }

    /// Each tie it read as a tie to weave at `now` ([`Said::weighed`]).
    pub(super) fn weighed(&self, now: i64) -> Vec<Tie> {
        self.said().map(|said| said.weighed(now)).collect()
    }

    /// When each cell's latest tie among those it read was heard, by
    /// the cell. A tie with an end that is no cell's
    /// ([`woven::fed_by`]) is passed over, as the weaving passes over
    /// it: a network was heard when its cells last talked with a
    /// cell, never when one of them was fed.
    pub(super) fn heard(&self) -> HashMap<String, i64> {
        let mut heard: HashMap<String, i64> = HashMap::new();
        for said in self.said() {
            if said.ends.iter().any(|end| woven::fed_by(end)) {
                continue;
            }
            let at = said.heard.unwrap_or_default();
            for cell in &said.ends {
                let latest = heard.entry(cell.clone()).or_insert(at);
                *latest = (*latest).max(at);
            }
        }
        heard
    }

    /// What each tie between two cells it read says.
    fn said(&self) -> impl Iterator<Item = &Said> {
        self.0.iter().filter_map(|(_, _, said)| said.as_ref())
    }
}
