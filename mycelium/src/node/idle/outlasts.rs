//! How long a lane holds its process past the mark before its cells
//! are told of it.
//!
//! A harness parks a session at rest: half an hour after its last
//! turn it ends the session's process, at its own look, which comes
//! each minute. A parked session's presence says so and reads as one
//! that ended ([`crate::mesh::session`]), so nothing is told of it,
//! and nothing should be: it holds no process and costs its machine
//! nothing. But the node's mark is that same half hour
//! ([`IDLE_AFTER`]) and its look comes each minute too, so a node
//! that told at the mark told a cell of a lane that still held its
//! process at the look and parked inside the minute. That started a
//! turn in the cell for a lane with nothing left to end.
//!
//! So a lane is told only once it has held its process
//! [`PARKS_WITHIN`] past the mark, and one that parks meanwhile is
//! told to nobody. Which sessions park is their machine's own switch,
//! which their harness reads and no presence says, so the node can't
//! tell a lane that will park from one that won't: every lane waits
//! the same, and the cells of one no harness parks hear of it that
//! much later.

use super::IDLE_AFTER;

/// How long past [`IDLE_AFTER`] a lane holds its process before its
/// cells are told: five minutes. A harness's look comes within one of
/// them, its park takes seconds, and a link sends word of it within
/// seconds more; the rest is for a machine under load.
const PARKS_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// Whether a lane idle since `since` has, at `now`, held its process
/// past the mark and past the park its harness may make of it there.
pub(super) fn a_park(since: jiff::Timestamp, now: jiff::Timestamp) -> bool {
    now.duration_since(since) >= IDLE_AFTER.saturating_add(PARKS_WITHIN)
}
