//! What a start of the daemon alone makes of a to-do, which is never
//! a rising (DM2UB0, 2026-12-18: a to-do's bell has one keeper, and
//! the record is that keeper only once no start sets `rose`).
//!
//! A daemon that starts tells some rows otherwise than it left them,
//! by nothing the person or a session did:
//!
//! - One made ready by a check is held until that check first ends,
//!   and a done owed its session is late only a minute after. So a row
//!   the book read had under now, told as not there yet with nothing
//!   of its ask or his word moved, stays in the book as it was until
//!   it is told under now or told otherwise ([`rests`]).
//! - His put-off on a far to-do is kept in the daemon's memory alone
//!   (acts.rs), so a start tells that to-do under now until a surface
//!   that keeps the put-off gives it anew. So a far to-do the book
//!   read had put off, told under now with no word of his and nothing
//!   else moved, stays in the book as it was, and its record bears no
//!   `rose`, until it is told put off again or told otherwise
//!   ([`forgot`]).
//! - Where no book was read, what is told first stood before it. One
//!   a check makes ready is held then, so it is told under now only
//!   later; it stood before the book all the same, as long as that
//!   check's first end is what brought it ([`Start::stood`]).
//!
//! What it does not do: a far to-do whose put-off no surface gives
//! anew stands under now with no `rose` until its ask moves or it is
//! raised again, which no notice is given for by this record.

use std::collections::{BTreeMap, BTreeSet};

use super::{Entry, Told};

/// Whether `now`, told after a start, says only what a start makes of
/// `was`, which stood under now as the daemon stopped: it is not
/// there yet, with nothing of its ask moved and his word as it was,
/// or his done on it standing again where the row was back for that
/// done unsent, which a start owes anew.
fn rests(was: &Entry, now: &Told) -> bool {
    let entry = &now.entry;
    let owed = was.rose.as_ref().is_some_and(|rose| rose.why == "owed");
    let word = was.word == entry.word || (owed && entry.word.as_deref() == Some("done"));
    let same = was.far == entry.far && was.raised == entry.raised && was.asks_as(entry);
    entry.state != "now" && same && word && now.anew.is_none() && now.changed.is_empty()
}

/// Whether `was` is a far to-do the person had put off.
fn put_off(was: &Entry) -> bool {
    was.far && was.state == "later" && was.word.as_deref() == Some("not now")
}

/// Whether `now`, told after a start, says only what a start makes of
/// `was`, a far to-do he had put off: under now with no word of his,
/// raised when it was, asking the same, and no done of his turned
/// back or owed on it.
fn forgot(was: &Entry, now: &Told) -> bool {
    let entry = &now.entry;
    let same = entry.far && was.raised == entry.raised && was.asks_as(entry);
    let bare = entry.word.is_none() && now.anew.is_none() && now.changed.is_empty() && !now.owed;
    put_off(was) && entry.state == "now" && same && bare && was.turned == entry.turned
}

/// The to-dos this run of the daemon may still tell as a start alone
/// makes them, by key.
#[derive(Default)]
pub(super) struct Start {
    /// Each the book read had under now that this run has not told
    /// there yet, nor told otherwise than a start does.
    carried: BTreeSet<String>,
    /// Each far one the book read had put off that this run has not
    /// told put off yet, nor told otherwise than a start does.
    put: BTreeSet<String>,
    /// Each told, as no book was read, held by a check of which
    /// nothing is found yet.
    unjudged: BTreeSet<String>,
}

impl Start {
    /// What a start may tell otherwise of the to-dos `book` holds, as
    /// it was read.
    pub(super) fn of(book: &BTreeMap<String, Entry>) -> Start {
        let keys = |which: fn(&Entry) -> bool| {
            let stands = |(_, entry): &(&String, &Entry)| entry.left.is_none() && which(entry);
            let stand = book.iter().filter(stands);
            stand.map(|(key, _)| key.clone()).collect()
        };
        Start {
            carried: keys(|entry| entry.state == "now"),
            put: keys(put_off),
            unjudged: BTreeSet::new(),
        }
    }

    /// Whether the to-do `key`, the book's `was`, is told as `now` by
    /// a start alone, so the book keeps it as it was; told otherwise,
    /// a start says nothing of it any more.
    pub(super) fn keeps(&mut self, key: &str, was: Option<&Entry>, now: &Told) -> bool {
        let carried = self.carried.remove(key) && was.is_some_and(|was| rests(was, now));
        let put = self.put.remove(key) && was.is_some_and(|was| forgot(was, now));
        if carried {
            self.carried.insert(key.to_owned());
        }
        if put {
            self.put.insert(key.to_owned());
        }
        carried || put
    }

    /// Whether the to-do `key`, told as `now`, comes under now only
    /// for the first end of a check that held it as a book began with
    /// none read (`fresh`, at that first telling): it stood before the
    /// book. One whose check is found to say it waits is held by a
    /// start no longer.
    pub(super) fn stood(&mut self, key: &str, now: &Told, fresh: bool) -> bool {
        let held = self.unjudged.remove(key);
        if now.unjudged && (fresh || held) {
            self.unjudged.insert(key.to_owned());
        }
        held && !now.unjudged && now.entry.state == "now"
    }

    /// Takes that the to-do `key` is told no longer.
    pub(super) fn gone(&mut self, key: &str) {
        self.carried.remove(key);
        self.put.remove(key);
        self.unjudged.remove(key);
    }
}
