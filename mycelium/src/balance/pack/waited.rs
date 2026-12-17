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
//! No verdict reads it: it is said for whatever decides whether to
//! make a machine, and nothing here starts one.

use super::reached;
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
