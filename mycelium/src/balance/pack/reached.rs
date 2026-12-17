//! Which machines a reading counts: those that are ready, and one
//! whose link ended a look ago, by the last it said. A node that
//! starts again on a new build is out of reach for a minute. A
//! reading that left its machine out then said a verdict of the
//! others, as one more where they stay as they are with it, and a
//! watch that holds a verdict over ten readings of the same machines
//! began again at each such minute, so nothing was ever held long
//! enough to let a machine go.

use super::super::STALE_SECONDS;
use crate::facts::{Machine, Readiness};

/// Whether what `machine` says was measured at a time it says, no
/// further from `now` than may be placed by ([`STALE_SECONDS`]).
pub(super) fn fresh(machine: &Machine, now: jiff::Timestamp) -> bool {
    let measured = machine.measured_at.parse::<jiff::Timestamp>().ok();
    measured.is_some_and(|at| now.duration_since(at).as_secs().abs() <= STALE_SECONDS)
}

/// Whether `machine` is counted as of `now`: one that is ready, or
/// one out of reach whose last word is [`fresh`] and whose node
/// hasn't said it left, which is counted by that word as if it were
/// ready. Past that it is counted no more, as a machine gone for
/// good isn't, and one stopped never is: its way in said it takes no
/// work, however lately it spoke.
pub(super) fn counted(machine: &Machine, now: jiff::Timestamp) -> bool {
    match machine.state {
        Readiness::Ready => true,
        Readiness::Stopped => false,
        Readiness::Unreachable => {
            let declared = machine.declared.as_ref();
            fresh(machine, now) && !declared.is_some_and(|said| said.has_left(now))
        }
    }
}

/// Whether `machine` is one the pack is of as of `now`: [`counted`],
/// costing money, and within no other machine.
pub(super) fn paid(machine: &Machine, now: jiff::Timestamp) -> bool {
    let costs = |said: &crate::declared::Declared| said.costs_money && said.within.is_none();
    counted(machine, now) && machine.declared.as_ref().is_some_and(costs)
}
