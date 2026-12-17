//! The runs nodes say they turned away for want of cores or memory,
//! summed for a reading's pack: what was asked of the realm's
//! machines that none of them took.
//!
//! The node a run was asked of counts it, and that node's machine
//! need cost nothing, so every machine a reading counts
//! ([`reached::counted`]) that says it is summed, weighed or not: one
//! out of reach for a look, as while its node starts again, by the
//! last it said, so the sum doesn't dip at each such start. It is
//! what machines say: one silent, on a build that says no such
//! thing, or stopped counts as none, so the sum is a floor. A wait
//! is said only a minute and a half past its last turning away, so a
//! machine whose facts are older than may be placed by
//! ([`reached::fresh`]) says runs that, by its own count, wait no
//! more, and it counts as none too.
//!
//! A run is said only where its node sent it nowhere at its last
//! asking, so while any is said no machine is let go: one fewer
//! isn't said. Its cores are what it asked, whole, where a placer
//! counts a run at half a machine at the most, so they join no sum
//! a verdict weighs.
//!
//! A node reads a machine as taken whose door has a run waiting,
//! whatever its load, so a run turned away is no word that the
//! machines are full. One first turned away [`WAITED_LONG`] ago
//! asks for a machine only where no machine has space for more as
//! the pack reads it, and then for one, though the placers' lists
//! are short of none ([`asking`]): those lists hold no run a node
//! sent nowhere. Where a machine has space the run was a placer's
//! to place, a machine more would sit idle beside it, and the
//! sentence says so ([`Pack::turned_away`]).
//!
//! The space is read at this look alone, not at each look of the
//! wait, and `since` is by the node's clock: one set far from this
//! one's reads a wait as longer or shorter than it is.

use super::unplaced::WAITED_LONG;
use super::{Pack, Verdict, reached};
use crate::facts::{Machine, Waited};

/// What those of `machines` that are counted as of `now`, their
/// facts measured no further from it than may be placed by, say
/// waited, summed, the second the one that has waited longest was
/// first turned away among them. None where none says it.
pub(super) fn read(machines: &[Machine], now: jiff::Timestamp) -> Option<Waited> {
    let counts = |one: &&Machine| reached::counted(one, now) && reached::fresh(one, now);
    let mut said = (machines.iter().filter(counts)).filter_map(|one| one.waited.as_deref());
    let first = said.next()?.clone();
    Some(said.fold(first, |sum, one| Waited {
        runs: sum.runs.saturating_add(one.runs),
        cores: sum.cores.saturating_add(one.cores),
        since: sum.since.min(one.since),
        for_memory: sum.for_memory.saturating_add(one.for_memory),
    }))
}

/// How many seconds before `now` the run of `waited` that has
/// waited longest was first turned away: none where its node's
/// clock says a second after `now`.
fn seconds(waited: &Waited, now: jiff::Timestamp) -> u64 {
    u64::try_from(now.as_second().saturating_sub(waited.since)).unwrap_or(0)
}

/// `pack`, read as of `now`, asking for one machine at the least
/// where it says one more, a run it says waited was first turned
/// away [`WAITED_LONG`] ago and no machine has space for more,
/// `shut`. Such runs raise the number no higher, and it is as it
/// was everywhere else.
pub(super) fn asking(shut: bool, mut pack: Pack, now: jiff::Timestamp) -> Pack {
    let long = |waited: &Waited| seconds(waited, now) >= WAITED_LONG;
    if shut && pack.verdict == Some(Verdict::OneMore) && pack.waited.as_ref().is_some_and(long) {
        pack.more = pack.more.max(Some(1));
    }
    pack
}

impl Pack {
    /// What the runs nodes turned away say after a verdict's
    /// figures, read at `at` with `spare` machines that have space
    /// for more: how many, how long ago the first was turned away,
    /// and what follows: that it asks for a machine, that it asks
    /// for none though the wait is long, or that none is let go.
    /// Nothing where none waited.
    pub(in crate::balance) fn turned_away(&self, spare: usize, at: &str) -> String {
        let Some(waited) = &self.waited else {
            return String::new();
        };
        let ago = at.parse().map_or(0, |now| seconds(waited, now));
        let runs = match waited.runs {
            1 => "1 run was turned away by its node".to_owned(),
            runs => format!("{runs} runs were turned away by their nodes"),
        };
        let first = if waited.runs == 1 {
            "first"
        } else {
            "the first"
        };
        let follows = match spare {
            _ if ago < WAITED_LONG => ", so no machine is let go".to_owned(),
            0 if self.more.is_some_and(|more| more > 0) => {
                ", and no machine has room, so that asks for one".to_owned()
            }
            0 => String::new(),
            spare => {
                let have = if spare == 1 {
                    "machine has"
                } else {
                    "machines have"
                };
                format!(", though {spare} {have} room, so that asks for none: a placer's to mend")
            }
        };
        format!("; {runs} for want of cores or memory, {first} {ago} s ago{follows}")
    }
}
