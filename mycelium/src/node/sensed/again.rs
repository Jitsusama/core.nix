//! What rested of the records a node before this one held, each
//! until its sense is said again or it has waited long enough.
//!
//! A record rests by the session and want it goes by
//! ([`Record::resting`]) and is believed in nothing here: whether one
//! stands as it stood is judged as its sense is said again
//! ([`Record::taken_again`]). One no sense takes up rests on as it
//! was, through a node that starts again too, with the time it was
//! first left untaken beside it, and goes [`RESTED_FOR`] after that
//! time whichever node then holds it: a start renews no record's
//! wait.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::record::Record;

/// How long a record that rested waits for its sense to be said
/// again, in milliseconds, from the first gathering of the first node
/// that held it untaken: ten minutes, past which the senses of a
/// machine have all been taken, however many wait their turn. One
/// not taken up by then is let go, and its sense said later is newly
/// taken.
pub(super) const RESTED_FOR: i64 = 10 * 60 * 1000;

/// The most records that rest, and the most their text takes, in
/// bytes: a record past either is made afresh by the node that starts
/// next.
pub(super) const MOST_RECORDS: usize = 4096;
pub(super) const RECORDS_TAKE: usize = 4 << 20;

/// The most one record's text takes as it rests, in bytes: one told
/// of as many units as a record holds takes a part of this, and one
/// past it is none a node rests or takes up.
pub(super) const RECORD_TAKES: usize = 64 << 10;

/// Where a record that rests on says when it was first left untaken.
const UNTAKEN: &str = "untaken";

/// The records that rested, yet to be taken up, and how those no
/// longer waiting went.
#[derive(Default)]
pub(super) struct Again {
    waiting: BTreeMap<(String, String), Value>,
    /// How many the file held as this node started, and how many of
    /// them were none a node rests: unnamed, too long or past the
    /// most that rest.
    rested: usize,
    unread: usize,
    /// How many stood as they rested, were newly taken though one
    /// rested, and were let go untaken.
    stood: usize,
    newly: usize,
    gone: usize,
    /// Whether how they went was said.
    said: bool,
}

impl Again {
    /// What `records`, the records a file says rested, hold to be
    /// taken up: each of the first [`MOST_RECORDS`] that says the
    /// session and want it goes by, once, and takes no more than
    /// [`RECORD_TAKES`].
    pub(super) fn of(records: &[Value]) -> Self {
        let mut again = Self {
            rested: records.len(),
            ..Self::default()
        };
        for record in records.iter().take(MOST_RECORDS) {
            let named = |name: &str| Some(record.get(name)?.as_str()?.to_owned());
            let (Some(session), Some(want)) = (named("session"), named("want")) else {
                continue;
            };
            if record.to_string().len() <= RECORD_TAKES {
                again.waiting.insert((session, want), record.clone());
            }
        }
        again.unread = again.rested - again.waiting.len();
        again
    }

    /// How many wait to be taken up.
    pub(super) fn len(&self) -> usize {
        self.waiting.len()
    }

    /// Lets go, at `now` (milliseconds since the epoch), of each that
    /// was first left untaken a [`RESTED_FOR`] ago or more, or after
    /// `now`, as only a planted file or a clock since set back says;
    /// one that says no such time was first left at `now`. Whether
    /// any went or was given its time, what rests then being no
    /// longer what is held.
    pub(super) fn let_go(&mut self, now: i64) -> bool {
        let before = self.waiting.len();
        let mut stamped = false;
        self.waiting.retain(|_, record| {
            let since = record.get(UNTAKEN).and_then(Value::as_i64);
            let since = since.unwrap_or_else(|| {
                record[UNTAKEN] = json!(now);
                stamped = true;
                now
            });
            (since..since.saturating_add(RESTED_FOR)).contains(&now)
        });
        self.gone += before - self.waiting.len();
        stamped || before != self.waiting.len()
    }

    /// The record that rested by `key`, a session and a want, as
    /// `believed` judges it: the record it stands as, or none where
    /// nothing rested by that key or what did is believed in nothing,
    /// its sense then being newly taken. Either way it waits no
    /// longer.
    pub(super) fn taken(
        &mut self,
        key: &(String, String),
        believed: impl FnOnce(&Value) -> Option<Record>,
    ) -> Option<Record> {
        let record = believed(&self.waiting.remove(key)?);
        if record.is_some() {
            self.stood += 1;
        } else {
            self.newly += 1;
        }
        record
    }

    /// Each that waits, as it rests on.
    pub(super) fn resting(&self) -> impl Iterator<Item = &Value> {
        self.waiting.values()
    }

    /// How the records that rested went, said once, when none waits
    /// any longer; nothing where none rested.
    pub(super) fn line(&mut self) -> Option<String> {
        if self.said || self.rested == 0 || !self.waiting.is_empty() {
            return None;
        }
        self.said = true;
        Some(format!(
            "mycelium: records of what cells sense that rested as this node started: {}, of \
             them taken up as rested {}, newly taken {}, let go untaken {}, not ones a node \
             rests {}",
            self.rested, self.stood, self.newly, self.gone, self.unread
        ))
    }
}
