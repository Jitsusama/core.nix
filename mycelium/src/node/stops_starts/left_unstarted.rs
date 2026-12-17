//! Why an armed node starts no machine it keeps as one another
//! stopped at a look: of each machine root's file names that left
//! the node's records and that it keeps to start ([`super::left`]),
//! that it left, and the one thing that holds its start then
//! ([`super::unstarted::Start`]), said in the look's kept line as a machine that
//! reads stopped says it ([`super::unstarted`]). Such a machine is
//! else one the reading weighs no row of, which says nothing of
//! whether the node would start it, or when.
//!
//! It reads what the node already holds and asks nothing: which
//! machines it keeps and when it found each gone ([`Leaving`]), and
//! the list a start asks by, those the node stopped or a record
//! proves stopped and then those that left ([`left::before`]). So a
//! machine found gone less than [`super::acts::ASKED_AGAIN_AFTER`] ago is
//! none a start may ask, and says its stop unproved; one the taints
//! file sets aside says the same, and so does every one while that
//! file was never read.

use std::path::Path;

use jiff::Timestamp;
use tokio::time::Instant;

use super::super::Shared;
use super::armed::May;
use super::left::{self, Leaving};
use super::unstarted::{Held, order};
use super::whys::Entry;
use super::{Line, starts};
use crate::facts;
use crate::node::demand::Tainted;
use crate::store::Store;

/// The machines a start may ask, the first to ask first, with those
/// that left: `rest` being those the node stopped or a record
/// proves stopped, in that order ([`order`]), and `gone` those kept
/// that are due ([`Leaving::due`]), each asked after all the rest,
/// the last gone first, and none of them where [`left::before`]
/// asks none.
fn with_gone(
    rest: Vec<String>,
    gone: Vec<String>,
    by: (&[facts::Machine], &Tainted),
) -> Vec<String> {
    let first_last = rest.into_iter().rev().collect();
    let all = left::before(gone, by, first_last);
    all.into_iter().rev().collect()
}

impl<S: Store> Shared<S> {
    /// Says of each of `machines` the node keeps as having left its
    /// records (`left`, with when the look is made) that it left,
    /// where the look's reading weighs no row of it, and what holds
    /// its start at the look that made `line` ([`Held::holds`]), by
    /// what the node `held` as the look began and the list a start
    /// asks by. A machine the look says anything else of is left as
    /// it was said. No start is said where the node's file of the
    /// machines it stopped, in `folder`, can't be read, which its
    /// log is told as a start is next judged.
    pub(super) async fn left_unstarted(
        &self,
        line: &Line,
        may: &May,
        (held, left, now): (&Held, &Leaving, Instant),
        folder: &Path,
        machines: &mut [Entry],
    ) {
        let kept = left.kept();
        let gone: Vec<&mut Entry> = (machines.iter_mut())
            .filter(|entry| kept.iter().any(|one| one == entry.machine()))
            .filter_map(|entry| entry.left().then_some(entry))
            .collect();
        if gone.is_empty() {
            return;
        }
        let within = folder.to_owned();
        let read = tokio::task::spawn_blocking(move || starts::stopped(&within));
        let Ok(Ok(stopped)) = read.await else {
            return;
        };
        let others = self.others();
        let rest = order(&self.machine, may, &others, &stopped, Timestamp::now());
        let tainted = self.demand.tainted();
        let asked = with_gone(rest, left.due(now), (&others, &tainted));
        for entry in gone {
            let (start, of) = held.holds(entry.machine(), line, &asked);
            entry.unstarted(start, of);
        }
    }
}
