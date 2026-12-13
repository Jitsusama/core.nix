//! What a daemon minds, from one look to the next, in the place of a
//! pause's record that couldn't be written: what an undo left, or a
//! note of its stop alone, a resume read or one struck.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::{RESUME_READ, Tried, id_of, mark_unwritten, reads_resumed, rested, steps, writing};
use crate::pause::{Plan, RETRY_MS, Runs, write_paused};

/// What each resumed stop's record would say had its last undo been
/// written, by the stop's id, with the record that undo read and when
/// it was, as the daemon minds it from one look to the next. Where a
/// record can't be written this stands for it until it can: what was
/// undone isn't undone again, what was left is tried again each
/// minute, and so is the writing. It stands only while the record
/// still reads as that undo read it: one written since, as by a resume
/// typed or by the daemon once it can, is taken as it is, and what
/// was held of it stays, unread, while the daemon runs. Nor does it
/// stand once a look finds the stop standing, which holds again what
/// it names and writes nothing where it can't: all that is minded of
/// such a stop is a strike of its record that couldn't be written
/// ([`Unmarked::rested`]). A resume a look read and couldn't note is
/// minded as that strike is ([`Unmarked::resume_noted`]). Kept in
/// memory only: a restart undoes what the record still says once
/// more.
#[derive(Default)]
pub(in crate::pause) struct Unmarked(BTreeMap<String, Left>);

/// What is minded in one record's place.
struct Left {
    /// The record as it read when this was left.
    read: Value,
    /// The record as it would have been written.
    unwritten: Value,
    /// The undo that left it: none where no undo was tried, a note
    /// of its stop alone left unwritten.
    undo: Option<Try>,
}

/// The undo that left a record unwritten.
#[derive(Clone, Copy)]
struct Try {
    /// When it was, in milliseconds.
    at: u64,
    /// Whether no resume asked it.
    recordless: bool,
}

impl Unmarked {
    /// What is minded in the place of `paused`, while that reads as
    /// it did.
    fn left(&self, paused: &Value) -> Option<&Left> {
        let minded = self.0.get(&id_of(paused));
        minded.filter(|left| left.read == *paused)
    }

    /// Whether a look at `at` tries the undo of `paused`: not before
    /// the try its record notes. A note minded in the record's place
    /// is read for it, so a try struck there and unwritten isn't
    /// waited out. An undo minded isn't: it waits the try the record
    /// names, and its own minute ([`Unmarked::undo`]).
    pub(in crate::pause) fn due(&self, paused: &Value, at: u64) -> bool {
        let noted = match self.left(paused) {
            Some(left) if left.undo.is_none() => &left.unwritten,
            _ => paused,
        };
        noted["retry_at"].as_u64().is_none_or(|retry| retry <= at)
    }

    /// Undoes as [`super::undo`] does, from what is minded in the
    /// place of `paused`: nothing more than the writing where the
    /// last undo here undid everything. Answers none while that
    /// undo's minute waits; one minded ahead of a clock since stepped
    /// back doesn't wait here, though a look still waits for a retry
    /// the record itself names.
    pub(in crate::pause) fn undo(
        &mut self,
        plan: &Plan,
        state: &Path,
        paused: &mut Value,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
    ) -> Option<Tried> {
        let id = id_of(paused);
        let read = paused.clone();
        let mut unasked = false;
        if let Some(left) = self.left(&read) {
            // The writing is a step left here, so it and all else that
            // undo left are tried a minute on, whatever wait its record
            // would have said for machines out of reach.
            let waits = |one: Try| one.at <= at && at < one.at.saturating_add(RETRY_MS);
            if left.undo.is_some_and(waits) {
                return None;
            }
            paused.clone_from(&left.unwritten);
            unasked = left.undo.is_some_and(|one| one.recordless);
        }
        let mut tried = if paused["undone"].is_null() {
            steps(plan, state, paused, host, at, runs)
        } else {
            writing(state, host, &id, unasked)
        };
        if let Err(why) = write_paused(state, &id, paused) {
            tried.took[0].failed.push(mark_unwritten(&why.to_string()));
            // As after any step left here, the wait for machines out
            // of reach starts at the minute over once it is written.
            let mut unwritten = paused.clone();
            unwritten["retry_wait"] = Value::Null;
            let undo = Try {
                at,
                recordless: tried.recordless,
            };
            let left = Left {
                read,
                unwritten,
                undo: Some(undo),
            };
            self.0.insert(id, left);
        }
        Some(tried)
    }

    /// Strikes as [`rested`] does of the stop `paused` names, found
    /// standing, and forgets what was minded of it: what it holds
    /// again is owed an undo whole, whatever was undone at a look
    /// that took it for resumed, as one that found its own record
    /// torn does. A strike that couldn't be written is minded in the
    /// record's place while that reads as it did: the record still
    /// notes a resume read, and an undo that finds the stop's record
    /// gone after isn't that resume's; and it may note a try far
    /// off, which the resume to come doesn't wait out
    /// ([`Unmarked::due`]).
    pub(in crate::pause) fn rested(&mut self, state: &Path, paused: &mut Value, at: u64) {
        let (id, read) = (id_of(paused), paused.clone());
        self.0.remove(&id);
        if rested(state, paused, at) {
            let left = Left {
                read,
                unwritten: paused.clone(),
                undo: None,
            };
            self.0.insert(id, left);
        }
    }

    /// Notes that the stop `paused` names reads as resumed
    /// ([`RESUME_READ`]), at a look that undoes nothing of it yet,
    /// another stop holding every undo back: no try reads the resume
    /// while that one stands, and the stop's record may go before
    /// one does. Where something is minded in the record's place the
    /// note is put there, for the try to come to write, and the
    /// record is left as it reads, so what is minded stands. Else
    /// it is written, and minded where it can't be, as a strike is.
    /// Nothing is read of a pause that notes one already, and
    /// nothing noted where the stop doesn't read as resumed.
    pub(in crate::pause) fn resume_noted(&mut self, state: &Path, paused: &Value) {
        let id = id_of(paused);
        let minded = self.0.get_mut(&id).filter(|left| left.read == *paused);
        let now = minded.as_ref().map_or(paused, |left| &left.unwritten);
        if !now[RESUME_READ].is_null() || !reads_resumed(state, &id) {
            return;
        }
        if let Some(left) = minded {
            left.unwritten[RESUME_READ] = json!(true);
            return;
        }
        let mut unwritten = paused.clone();
        unwritten[RESUME_READ] = json!(true);
        if write_paused(state, &id, &unwritten).is_err() {
            let left = Left {
                read: paused.clone(),
                unwritten,
                undo: None,
            };
            self.0.insert(id, left);
        }
    }
}
