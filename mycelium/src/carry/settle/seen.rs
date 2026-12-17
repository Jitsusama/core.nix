//! What a node keeps, at its own look, of where it saw a carried
//! session: kept on the node's loop, so it waits on the lines' lock
//! only a little.
//!
//! Settling takes a carry as arrived only where its node saw the
//! session on the machine the carry took it to. Seen by one run of the
//! node alone, that went with the run: a session carried on from there
//! before its day was up then ran nowhere a node started since had
//! seen it, its carry stood carrying for good, and the trees it left
//! stayed. So a look that finds a carry arrived with no line of it
//! keeps one saying so ([`ARRIVED`]), which a node started afresh reads
//! as it reads any line of a carry: as arrived, until its session is
//! seen back here.

use std::io;
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::{Value, json};

use super::{LOCK_WAITED, Settler, came_back, gave_up};
use crate::carry::kept::Kept;

/// What a line says its carry `did` where it says only that this node
/// saw the carried session where the carry took it.
pub(super) const ARRIVED: &str = "arrived";

/// Whether `line`, one of `settles.jsonl`, is of the carry `id`. A line
/// that reads as no JSON is of none, as every reader of the file takes
/// it.
fn of(line: &str, id: &str) -> bool {
    serde_json::from_str::<Value>(line).is_ok_and(|line| line["carry"] == id)
}

impl Settler {
    /// Keeps `id`'s carry for good, since its session came back here, or
    /// says in the log that it can't, to be tried again at the next look.
    /// A look is made on the node's loop, so it waits on the lines' lock
    /// [`LOCK_WAITED`] and no more; and once one gave up on it, each
    /// after asks for it once, until one keeps or fails another way, so
    /// a lock stuck held costs the loop that wait once, not at each
    /// carry seen back nor at each look.
    pub(super) fn close_held(&self, carry: &Kept) {
        let line = came_back(carry.said("from")).said();
        if let Err(error) = self.keep_at_a_look(&carry.id, line, |_| true) {
            said!(
                "{}'s carry, its session back here, can't be kept for good ({error}); it is \
                 tried again at the next look",
                carry.said("address").escape_debug()
            );
        }
    }

    /// Keeps that this node saw `carry`'s session where the carry took
    /// it, as a line that says so with `again`, so its carry is looked
    /// at until `pi-carry` answers of it or its session is seen back; or
    /// says in the log that it can't, to be tried again at the next look
    /// that finds it arrived with no line. It is kept as a carry seen
    /// back is ([`Self::close_held`]), and only where the file holds no
    /// line of the carry: an answer a settling kept since the look read
    /// the lines stands, and the arrival is never written over it.
    pub(super) fn keep_arrived(&self, carry: &Kept) {
        let line = json!({"did": ARRIVED, "again": true});
        let first = |held: &str| !held.lines().any(|line| of(line, &carry.id));
        if let Err(error) = self.keep_at_a_look(&carry.id, line, first) {
            said!(
                "{}'s carry, its session seen on {}, can't be kept as arrived ({error}); it \
                 is tried again at the next look",
                carry.said("address").escape_debug(),
                carry.said("to").escape_debug()
            );
        }
    }

    /// Keeps `line` of the carry `id` on the node's loop, where `fits`
    /// says so of the lines held: waiting on their lock [`LOCK_WAITED`]
    /// at most, and not at all once a keeping gave up on it, until one
    /// has it again.
    fn keep_at_a_look(&self, id: &str, line: Value, fits: impl Fn(&str) -> bool) -> io::Result<()> {
        let stuck = self.lock_stuck.load(Ordering::Relaxed);
        let waited = if stuck { Duration::ZERO } else { LOCK_WAITED };
        let kept = self.keep_line(id, line, waited, fits);
        self.lock_stuck
            .store(kept.as_ref().is_err_and(gave_up), Ordering::Relaxed);
        kept
    }
}
