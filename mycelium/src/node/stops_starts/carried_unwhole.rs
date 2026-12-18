//! How many sessions this machine carried off that no settling says
//! whole elsewhere, as its node says it in its machine's record.
//!
//! A machine whose sessions were all carried off may be stopped only
//! where nothing any of them needs is only on it. The machine's own
//! node is the one that can say: it ordered each carry, it sees
//! where each session runs, and it keeps what `pi-carry` said of
//! each carry, whole or not, as it settled it
//! ([`crate::carry::settle::Settler::unwhole`]). So it counts, of
//! the newest carry of each session carried from here in the week
//! settling looks back, those whose session left and that no
//! settling says whole, and says the count in its record, for
//! whichever node would stop the machine to read there. It stops
//! and holds nothing itself.
//!
//! A session left where it is seen running on the machine its carry
//! named, or where it wrote its done file here since the carry was
//! ordered and is seen neither here nor refusing. One still here,
//! one that refused and one seen back here left nothing behind that
//! isn't in use. A session that left is counted until a settling
//! says it whole, or until its carry is older than the week
//! settling looks back: the count then falls to none of it, unwhole
//! or not, so a count of none says nothing of a carry older than
//! that.
//!
//! The count is made from the kept lines at each reading, never
//! from what a run of the node remembers, and at most once in
//! [`COUNTED_EVERY`], since a record is measured many times a
//! minute: a session that left since the last count isn't in it
//! yet. A node that settles no carries says none, and so does
//! one that can't read its lines: neither is a count of none.

use std::sync::PoisonError;
use std::time::Duration;

use tokio::time::Instant;

use super::Slot;
use crate::carry::kept::{self, State};
use crate::carry::settle;
use crate::node::Shared;
use crate::store::Store;

/// How often a node counts anew.
const COUNTED_EVERY: Duration = Duration::from_secs(10);

/// What a node last counted, and when.
#[derive(Debug, Default)]
pub(super) struct Counted {
    /// When it last counted.
    at: Option<Instant>,
    /// How many it counted then, or none where it couldn't count.
    unwhole: Option<u32>,
}

impl Slot {
    /// What `count` says at `now`, or what it said last where that
    /// was inside [`COUNTED_EVERY`]. It counts with the slot let go,
    /// which the node's measure and its look take too.
    pub(super) fn carried_unwhole(
        &self,
        now: Instant,
        count: impl FnOnce() -> Option<u32>,
    ) -> Option<u32> {
        let held = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let lately = |at: Instant| now.saturating_duration_since(at) < COUNTED_EVERY;
        let last = held().unwhole.at.is_some_and(lately);
        if last {
            return held().unwhole.unwhole;
        }
        let unwhole = count();
        held().unwhole = Counted {
            at: Some(now),
            unwhole,
        };
        unwhole
    }
}

/// Whether a carry that stands as `standing` is of a session that
/// left this machine, which `wrote` its done file here since the
/// carry was ordered or didn't.
fn left(standing: &State, wrote: bool) -> bool {
    match standing {
        State::Arrived => true,
        State::Carrying | State::Failed(_) | State::Stuck(_) => wrote,
        State::Ordered | State::Refused(_) | State::Back => false,
    }
}

impl<S: Store> Shared<S> {
    /// How many sessions this machine carried that left it and that
    /// no settling says whole elsewhere, counted at most once in
    /// [`COUNTED_EVERY`].
    pub(in crate::node) fn carried_unwhole(&self) -> Option<u32> {
        (self.stops_starts).carried_unwhole(Instant::now(), || self.counts_carried_unwhole())
    }

    /// The count [`Self::carried_unwhole`] says, made now from the
    /// kept lines: none where this node settles no carries, or where
    /// its carries or what settling them said can't be read.
    pub(in crate::node) fn counts_carried_unwhole(&self) -> Option<u32> {
        let settler = self.settles.as_ref()?;
        let carries = self.carries_looked_at_read().ok()?;
        let runs_on = self.runs_on();
        let left = |carry: &kept::Kept| {
            let mut seen = self.handed(carry);
            seen.runs_on = runs_on.get(carry.said("session")).cloned();
            carry.said("from") == self.machine && left(&kept::standing(carry, &seen), seen.left)
        };
        let carries = settle::newest_each(carries);
        let unwhole = settler.unwhole(carries.into_iter().filter(left).collect());
        unwhole
            .ok()
            .and_then(|unwhole| u32::try_from(unwhole.len()).ok())
    }

    /// How many times this node read the files its count is made
    /// from: a stand-in that says none.
    #[cfg(test)]
    pub(in crate::node) fn unwhole_reads(&self) -> usize {
        0
    }
}

/// One file as a count read it: a stand-in that says no file moved.
#[cfg(test)]
struct Read;

#[cfg(test)]
impl Read {
    /// `path` as it stands.
    fn of(_path: &std::path::Path) -> std::io::Result<Self> {
        Ok(Self)
    }

    /// Whether the file at its path is the one read, unmoved.
    fn stands(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::{fs, io};

    use crate::carry::settle::put_whole;

    use super::*;

    // A file is read anew where it moved: made, added to, gone, or
    // made aside and moved into place, which shows whatever the
    // clock says, though the file put is as long as the one it
    // took the place of and both are written in one tick of it.
    #[test]
    fn a_file_that_moved_since_it_was_read_is_seen_to_have() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("kept.jsonl");
        let read = Read::of(&file).expect("no file is read as none");
        assert!(read.stands(), "no file stands while there is none");
        fs::write(&file, "one\n").expect("the file is made");
        assert!(!read.stands(), "a file made since is seen");
        let read = Read::of(&file).expect("the file is read");
        assert!(read.stands(), "a file untouched stands");
        let mut added = fs::OpenOptions::new().append(true).open(&file).expect("it");
        io::Write::write_all(&mut added, b"two\n").expect("a line more");
        assert!(!read.stands(), "a line added is seen");
        for turn in 0..64 {
            let read = Read::of(&file).expect("the file is read");
            let whole = if turn % 2 == 0 {
                "odd\nodd\n"
            } else {
                "evn\nevn\n"
            };
            put_whole(&file, whole.as_bytes()).expect("a file as long is put in its place");
            assert!(
                !read.stands(),
                "a file put in its place is seen, turn {turn}"
            );
        }
        let read = Read::of(&file).expect("the file is read");
        fs::remove_file(&file).expect("the file goes");
        assert!(!read.stands(), "a file gone is seen");
    }

    // A record is measured many times a minute, and a count reads
    // the node's carries and what settling each came to: so one is
    // made at most once a span, and what couldn't be counted is
    // none for as long.
    #[test]
    fn a_count_is_made_anew_only_once_its_span_is_past() {
        let slot = Slot::default();
        let began = Instant::now();
        let made = Cell::new(0);
        let count = || {
            made.set(made.get() + 1);
            Some(made.get())
        };
        assert_eq!(
            slot.carried_unwhole(began, count),
            Some(1),
            "the first is made"
        );
        let within = began + COUNTED_EVERY - Duration::from_millis(1);
        assert_eq!(
            slot.carried_unwhole(within, count),
            Some(1),
            "inside the span it says what it counted last"
        );
        let past = began + COUNTED_EVERY;
        assert_eq!(
            slot.carried_unwhole(past, count),
            Some(2),
            "and counts anew once the span is past"
        );
        assert_eq!(
            slot.carried_unwhole(past + COUNTED_EVERY, || None),
            None,
            "one that can't be made is none, never the count before it"
        );
        assert_eq!(made.get(), 2, "two counts were made of the four asked");
    }

    // A session left where it is seen running on the machine its
    // carry named, or where it wrote its done file here and is seen
    // neither here nor refusing; any other left nothing by its carry.
    #[test]
    fn a_session_left_where_it_arrived_or_wrote_its_done_file_and_is_gone() {
        let step = || "copy".to_owned();
        for (standing, wrote, wanted) in [
            (State::Arrived, false, true),
            (State::Arrived, true, true),
            (State::Carrying, true, true),
            (State::Failed(step()), true, true),
            (State::Stuck(step()), true, true),
            (State::Carrying, false, false),
            (State::Failed(step()), false, false),
            (State::Ordered, true, false),
            (State::Refused(step()), true, false),
            (State::Back, true, false),
        ] {
            assert_eq!(
                left(&standing, wrote),
                wanted,
                "{standing:?}, its done file written here: {wrote}"
            );
        }
    }
}
