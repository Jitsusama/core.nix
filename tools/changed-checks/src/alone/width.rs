//! How many checks a keep traces alone at once: few beside the gates a
//! builder is busy with, and more on cores nothing else keeps busy. A
//! record that stands at a gate's base spares the gate most of its
//! evaluating: of fifteen runs with their base kept on 16 and 17 December,
//! those whose record was at the base or within three merges evaluated
//! 122 to 287 checks in 231 to 373 s, and those 11 to 31 merges behind
//! 914 to 1,677 in 473 to 657 s, while a record reached a machine 25 to
//! 30 minutes after its head merged. A run that traces the head it takes
//! closes that distance only if its trace is short, and on 5 December a
//! keep with nothing beside it traced 285 to 300 checks in 131 to 187 s
//! at twenty at once.

use crate::checks;

/// How many checks are traced at once, each in a process of its own, far
/// lighter than a chunk's, off a builder made for the run and fewest on
/// one.
pub const AT_ONCE: usize = 16;

/// The most checks traced at once on a builder made for the run whose
/// cores other work keeps busy: on 14 November, beside tracing on a lent
/// builder's 64 cores, a gate's 8 chunks of 40 checks took a median 114 s
/// at 16 at once, 112 s at 20 and 124 s at 24, and 76 to 82 s with
/// nothing beside in an earlier run. Gates are what sessions wait on, so
/// tracing may slow one by no more than a tenth.
const AT_ONCE_MOST: usize = 20;

/// The most checks traced at once on cores nothing else keeps busy. Past
/// twenty-four none was measured by 17 December: a trace keeps about one
/// core busy, as a chunk's evaluation does, and 24 of those at once took
/// a fifth more between them than 8 did (`checks::AT_ONCE_MOST`).
const AT_ONCE_IDLE: usize = 48;

/// The memory one trace is given room for: an evaluation holds about
/// 2 GiB of its own, and one check little more (`checks::WEIGHT`).
const MEMORY_EACH: u64 = 2 << 30;

/// How many checks to trace at once on a builder made for the run with
/// these cores, `busy` of them kept busy by other work, and this much
/// memory available. Whatever is busy, as many as a third of its cores
/// have room for, between `AT_ONCE` and `AT_ONCE_MOST`, leaving the rest
/// to the gates beside a keep during 98% of its tracing: on 14 November
/// keeps spent 150 to 1090 s tracing, and beside a gate a lent builder
/// finished 3 to 26% more traces a second at 20 at once than at 16. Past
/// that, one for each two cores left idle, up to `AT_ONCE_IDLE`, so half
/// of what is idle is still there for a gate that begins meanwhile. Never
/// more than half its memory has room for, nor fewer than `AT_ONCE`.
pub fn at_once(cores: usize, busy: usize, available: u64) -> usize {
    let by_memory = usize::try_from(available / 2 / MEMORY_EACH).unwrap_or(usize::MAX);
    let beside_any = (cores / 3).clamp(AT_ONCE, AT_ONCE_MOST);
    let by_idle = (cores.saturating_sub(busy) / 2).min(AT_ONCE_IDLE);
    beside_any.max(by_idle).min(by_memory).max(AT_ONCE)
}

/// How many checks this machine traces at once, by `at_once` on a builder
/// made for the run, from what was busy as the run first asked
/// (`checks::busy_here`), and `AT_ONCE` elsewhere.
pub fn here() -> usize {
    if std::env::var_os(crate::HERE).is_none() {
        return AT_ONCE;
    }
    let (cores, available) = checks::room_here();
    at_once(cores, checks::busy_here(), available)
}

#[cfg(test)]
mod tests;
