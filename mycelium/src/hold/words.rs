//! How long a hold's end waits on its session's own words.
//!
//! A hold ended for the cell that started it is ended only once the
//! session in it was asked what it learnt and what it leaves undone,
//! and has ended a turn since or [`WITHIN`] is over, or [`TURN`]
//! more where it is in a turn then (the node that holds it asks and
//! waits). Whoever asks such an end
//! of another machine waits that much longer on its answer
//! ([`due`]). No other end waits: the person's is theirs to make at
//! once, and a session says its words before it asks its own.

use std::time::Duration;

use super::end::Asker;

/// How long a session asked for its own words has to end a turn.
#[cfg(not(test))]
pub const WITHIN: Duration = Duration::from_secs(120);

/// As above, cut to what a case can wait out.
#[cfg(test)]
pub const WITHIN: Duration = Duration::from_millis(300);

/// How much longer a session in a turn as [`WITHIN`] runs out has
/// to end that turn: one woken by the question starts its program
/// and reads what it missed first, and a hold ended in a turn has
/// paid for the turn and lost the line.
#[cfg(not(test))]
pub const TURN: Duration = Duration::from_secs(120);

/// As above, cut to what a case can wait out.
#[cfg(test)]
pub const TURN: Duration = Duration::from_millis(300);

/// How long an end `by` asks may wait on a session's own words
/// before its hold is ended: [`WITHIN`] and [`TURN`] for a cell that
/// started it, and no time for any other.
#[must_use]
pub fn due(by: &Asker) -> Duration {
    match by {
        Asker::Starter(_) => WITHIN + TURN,
        Asker::Person | Asker::Session(_) | Asker::Orphaned(_) => Duration::ZERO,
    }
}
