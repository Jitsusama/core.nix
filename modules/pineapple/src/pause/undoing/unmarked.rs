//! What a daemon minds, from one look to the next, in the place of a
//! pause's record that couldn't be written: what an undo left, or a
//! note of its stop alone, a resume read or one struck.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::{RESUME_READ, Tried, id_of, mark_unwritten, reads_resumed, steps, strike, writing};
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
/// minded as that strike is, until a look that tries nothing can
/// write it ([`Unmarked::resume_noted`]). Kept in memory only: a
/// restart undoes what the record still says once more.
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
    /// The try noted by what stood in the record's place as the
    /// first undo left unwritten here began: the record's own, or
    /// none where a strike minded there had struck it.
    noted: Option<u64>,
}

impl Left {
    /// The try a look waits for under this: the one a note says, or
    /// the one noted as the undo that left this began.
    fn retry_at(&self) -> Option<u64> {
        match self.undo {
            Some(one) => one.noted,
            None => self.unwritten["retry_at"].as_u64(),
        }
    }
}

impl Unmarked {
    /// What is minded in the place of `paused`, while that reads as
    /// it did.
    fn left(&self, paused: &Value) -> Option<&Left> {
        let minded = self.0.get(&id_of(paused));
        minded.filter(|left| left.read == *paused)
    }

    /// Whether a look at `at` tries the undo of `paused`: not before
    /// the try noted by what stands in its record's place. A note
    /// minded there is read for it, so a try struck there and
    /// unwritten isn't waited out, by the first undo after or by
    /// one that undo leaves unwritten in turn. An undo minded over
    /// the record alone waits the try that record names, and each
    /// its own minute ([`Unmarked::undo`]).
    pub(in crate::pause) fn due(&self, paused: &Value, at: u64) -> bool {
        let noted = match self.left(paused) {
            Some(left) => left.retry_at(),
            None => paused["retry_at"].as_u64(),
        };
        noted.is_none_or(|retry| retry <= at)
    }

    /// Undoes as [`super::undo`] does, from what is minded in the
    /// place of `paused`: nothing more than the writing where the
    /// last undo here undid everything. Answers none while that
    /// undo's minute waits, noting a resume the look reads all the
    /// same ([`Unmarked::resume_noted`]); one minded ahead of a clock
    /// since stepped back doesn't wait here, though a look still
    /// waits for the try noted by what stands in the record's place
    /// ([`Unmarked::due`]).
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
        let mut noted = paused["retry_at"].as_u64();
        if let Some(left) = self.left(&read) {
            // The writing is a step left here, so it and all else that
            // undo left are tried a minute on, whatever wait its record
            // would have said for machines out of reach.
            let waits = |one: Try| one.at <= at && at < one.at.saturating_add(RETRY_MS);
            if left.undo.is_some_and(waits) {
                self.resume_noted(state, &read);
                return None;
            }
            paused.clone_from(&left.unwritten);
            // A resume a held look noted there since is read of it.
            let unread = left.unwritten[RESUME_READ].is_null();
            unasked = unread && left.undo.is_some_and(|one| one.recordless);
            noted = left.retry_at();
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
                noted,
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

    /// Strikes as [`strike`] does of the stop `paused` names, found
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
        if strike(state, paused, at) {
            let left = Left {
                read,
                unwritten: paused.clone(),
                undo: None,
            };
            self.0.insert(id, left);
        }
    }

    /// Notes that the stop `paused` names reads as resumed
    /// ([`RESUME_READ`]), at a look that tries no undo of it:
    /// another stop holds every undo back, or the try noted in its
    /// record's place, or the minute of an undo minded there, waits.
    /// No try reads the resume at such a look, and the stop's record
    /// may go before one does. Where an undo is minded in the
    /// record's place the note is put there, for the try to come to
    /// write, and the record is left as it reads, so what is minded
    /// stands: a try that only writes reads it there as one with
    /// steps left does ([`Unmarked::undo`]). Else it is written,
    /// with a strike minded there alone, and minded where it can't
    /// be, as a strike is: each such look after writes what is
    /// minded so, until one can, the stop's record read no more.
    /// Nothing is read of a pause that notes one already, and
    /// nothing noted where the stop doesn't read as resumed.
    pub(in crate::pause) fn resume_noted(&mut self, state: &Path, paused: &Value) {
        let id = id_of(paused);
        let minded = self.left(paused);
        let undo = minded.and_then(|left| left.undo);
        let alone = minded.is_some() && undo.is_none();
        let mut unwritten = minded.map_or_else(|| paused.clone(), |left| left.unwritten.clone());
        let noted = !unwritten[RESUME_READ].is_null();
        // Noted in the record itself, or beside an undo minded.
        if noted && !alone {
            return;
        }
        if !noted {
            if !reads_resumed(state, &id) {
                return;
            }
            unwritten[RESUME_READ] = json!(true);
        }
        if undo.is_none() && write_paused(state, &id, &unwritten).is_ok() {
            self.0.remove(&id);
            return;
        }
        let left = Left {
            read: paused.clone(),
            unwritten,
            undo,
        };
        self.0.insert(id, left);
    }
}
