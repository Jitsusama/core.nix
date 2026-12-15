//! A link's drop, marked no earlier than the link was let in where
//! that is less than a keep ahead of it, and marked for a link that
//! did not mark its own; and since when a sweep marks out of reach
//! a machine whose link marked none, by when the store last stood
//! linked with it.

use std::io;

use super::{Store, out_of_reach};
use crate::facts::Readiness;
use crate::link::{KEEP_EVERY, millis};

/// Marks `machine`'s link ended and its sessions out of reach as of `at`,
/// as this running node sees it, for a link the node ended before it
/// could mark itself left, so long as no other link holds `machine`'s
/// claim, whose link it is to mark, and `machine` still stands ready:
/// one out of reach, as a link ended between its dials leaves it, had
/// its ending marked as it dropped.
pub fn ended_unmarked(store: &impl Store, machine: &str, at: i64) {
    match store.claim(machine) {
        Ok(Some(_claim)) => {
            let stood = store
                .machines()
                .iter()
                .any(|one| one.name == machine && one.state == Readiness::Ready);
            if !stood {
                return;
            }
            if let Err(error) = mark_dropped(store, machine, at) {
                said!("couldn't mark {machine}'s link ended: {error}");
            }
            out_of_reach(store, machine, at, Some(at), at);
        }
        Ok(None) => {}
        Err(error) => said!("couldn't claim {machine} to mark it out of reach: {error}"),
    }
}

/// When this store last stood linked with `machine`, if it ever did: the
/// link's mark ([`Store::linked_until`]), or when a link was last let in
/// where that is later. A new link keeps the mark where the last left
/// it, maybe days back, until its catch-up has stood, so the next link
/// reaches as far; a node stopped or killed before then would otherwise
/// read the machine as out of reach since those days.
pub fn last_linked(store: &impl Store, machine: &str) -> Option<i64> {
    let until = store.linked_until(machine);
    let admitted = store.admitted_at(machine);
    until.max(admitted)
}

/// Since when a sweep at the clock `now` marks out of reach the
/// sessions of `machine`, whose link marked no drop: since it was
/// last linked ([`last_linked`]), or since `now` where none is kept.
///
/// A last link read from `now` to under a keep (`KEEP_EVERY`) ahead
/// of it is held to `now`. That is as a rule the lead of a link let
/// in just past a drop marked ahead of the clock
/// (`crate::link::leaving::past_each_drop`), under which the node
/// was stopped or killed: a mark dated from it would read ahead of
/// the clock, and one more than a look ahead holds no stub of the
/// machine's sessions (`crate::link::stubs`), so each would be told
/// as ended wherever its stub stood, for the rest of the lead. A
/// link's own mark that a clock set back since leaves under a keep
/// ahead is held the same: its mark is dated by the clock as it
/// reads, under a keep before that link.
///
/// One read a keep or more ahead is dated from that link as it
/// reads. No link is let in that far ahead of the clock, so the
/// clock was set back since that link: by a keep or more where the
/// link was dated by the clock, and a mark dated by a clock wrongly
/// set back so far would be let go that much before its day was up
/// once the clock was put right. A sweep can't tell that from a
/// clock that ran fast and was put right, nor from a link let in
/// ahead and a clock set back again by the rest of a keep: there
/// the mark reads ahead of the clock still and holds no stub.
pub(super) fn swept_since(store: &impl Store, machine: &str, now: i64) -> i64 {
    let lead = now..now.saturating_add(millis(KEEP_EVERY));
    last_linked(store, machine)
        .filter(|last| !lead.contains(last))
        .unwrap_or(now)
}

/// Marks that the link with `machine` dropped at `at`, or when the
/// last link with it was let in ([`Store::admitted_at`]) where that
/// is later by less than a keep (`KEEP_EVERY`): a link let in just
/// past a drop marked ahead of the clock is let in ahead of the
/// clock too, and a drop marked before then would read as none since
/// it was let in, so the link would read as standing once gone.
///
/// A letting in a keep or more ahead of `at` moves no drop: every
/// link is let in less than a keep ahead of the clock
/// (`crate::link::leaving::past_each_drop`, whose reach this one is,
/// to the millisecond), so the clock was set back since, or `at` was
/// read before a wait of a look or longer in which that link was
/// let in (`crate::link::leaving::End::leave`), and a drop marked
/// that far ahead would have each link let in after it read as
/// dropped while it stood, until the clock came within a keep of
/// it. Such a drop is marked at `at`, and the link that left reads
/// as standing until the next is let in. So does one let in ahead
/// of `at` whose letting in the store couldn't read as it dropped;
/// one let in no later reads as dropped all the same. Where none is
/// kept no link reads as standing, whatever is marked.
///
/// The letting in read is the last the store keeps, which is the
/// dropping link's own but where two links met. A newer link that
/// ends before it is let in marks the drop the older left to it
/// (`crate::link::leaving::Owed`), by the older's letting in. And
/// where a newer link was let in and killed outright while the
/// older waited to hand its machine over
/// (`crate::link::leaving::End::taken_up`), the older marks its
/// drop by the newer's letting in: at it, or at `at` where that is
/// no earlier, so the machine reads as dropped, both links gone.
/// But the older read `at` before it waited, a look or longer, so
/// the newer may be let in a keep or more past `at`, as one let in
/// ahead of its own clock by all of a keep but the time since `at`
/// is: that drop is marked at `at`, and the machine reads as
/// standing, both links gone, until the next is let in.
///
/// # Errors
///
/// When the mark can't be written ([`Store::mark_ended`]).
pub fn mark_dropped(store: &impl Store, machine: &str, at: i64) -> io::Result<()> {
    let within = at..=at.saturating_add(millis(KEEP_EVERY) - 1);
    let let_in = store
        .admitted_at(machine)
        .filter(|let_in| within.contains(let_in));
    store.mark_ended(machine, let_in.unwrap_or(at))
}
