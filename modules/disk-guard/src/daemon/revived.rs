//! What the guard does with the store's dead paths Nix called alive since
//! the listing: how long each is held out of every batch, and how what's
//! past its hold is offered in one batch after all the others.

use super::Guard;
use crate::garbage::{Batch, Listing};
use crate::survey::named;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// How long a path Nix called alive is held out of every batch, with what
/// it refers to, before it's offered again: each refusal costs a delete
/// Nix's whole look for roots, minutes on a laptop, so offered every pass
/// it spent that each time, while held until a listing a dead one waited
/// on one an hour off, or failing.
const REVIVED_HOLD: f64 = 900.0;

/// What the batch of what Nix called alive, after the others, is named.
const ALIVE_BATCH: &str = "garbage-alive";

/// How long a path Nix has refused `again` times more since it was first
/// held is held out: doubling from [`REVIVED_HOLD`] to four hours, since a
/// path a root keeps alive stays so until a listing drops it, six hours
/// apart on a healthy disk, and each look at it costs Nix its roots.
fn revived_hold(again: u32) -> f64 {
    REVIVED_HOLD * f64::from(1_u32 << again.min(4))
}

/// What the batch at `order` of the listing's is named, `last` being the
/// batch of what Nix called alive when there is one.
pub(super) fn batch_name(order: usize, last: Option<usize>) -> String {
    if Some(order) == last {
        ALIVE_BATCH.to_owned()
    } else {
        format!("{}-{order}", super::GARBAGE)
    }
}

impl Guard {
    /// Holds each of `paths` out from `at` as one Nix called alive, for
    /// longer each time it does again before a listing.
    pub(super) fn held_alive(&mut self, paths: impl IntoIterator<Item = String>, at: f64) {
        for path in paths {
            let held = self.revived.entry(path).or_insert((at, 0));
            if held.0 < at {
                *held = (at, held.1 + 1);
            }
        }
    }

    /// Holds each of `paths` Nix called alive before out again from `at`,
    /// as long as its last hold: a delete that gave the batch of them up
    /// at the fourth Nix named never reached these, and offered again each
    /// pass beside the four, they would cost four looks for roots a pass.
    /// Nix refused none of them, so none is held longer for it, and one
    /// dead since goes a hold on rather than two. Any other path is left
    /// as it is, since only a hold that ran out is held again.
    pub(super) fn held_again(&mut self, paths: impl IntoIterator<Item = String>, at: f64) {
        for path in paths {
            if let Some(held) = self.revived.get_mut(&path) {
                held.0 = held.0.max(at);
            }
        }
    }

    /// Sets every hold on what Nix called alive back to the first, from its
    /// last refusal, as an indirect root whose target went or a process
    /// that ended may be what kept it alive: only those two are heard, and
    /// a link a build points elsewhere or a generation removed by hand go
    /// unheard and wait the hold out. The first hold stays a floor, so
    /// roots coming and going all day cost each path a look at most every
    /// [`REVIVED_HOLD`], as before holds grew.
    pub(super) fn alive_let_go(&mut self) {
        for held in self.revived.values_mut() {
            held.1 = 0;
        }
    }

    /// The paths Nix called alive that are still held out at `now`.
    pub(super) fn alive_held(&self, now: f64) -> impl Iterator<Item = &String> {
        let holding = move |&(at, again): &(f64, u32)| now - at < revived_hold(again);
        let held = self.revived.iter().filter(move |(_, alive)| holding(alive));
        held.map(|(path, _)| path)
    }

    /// Whether `taken` names the batch of what Nix called alive, after the
    /// others, whose delete meeting more of it says nothing of the listing.
    pub(super) fn is_alive_batch(&self, taken: &Path) -> bool {
        taken == named(&self.config.nix.store, ALIVE_BATCH)
    }

    /// Moves what Nix called alive, past its hold, and the dead paths that
    /// refers to, which Nix refuses while it lives, into one batch after
    /// all others that pays nothing for them: a GiB come alive let small
    /// garbage through a rest beside it, and a delete meeting a fourth gives
    /// its batch up as stale, the guard's own limit. Each still goes once it dies, rather than
    /// waiting on a listing that may be an hour off or failing. Says
    /// whether there was any.
    pub(super) fn alive_goes_last(&self, listing: &Listing, batches: &mut Vec<Batch>) -> bool {
        if self.revived.is_empty() {
            return false;
        }
        let revived: HashSet<String> = self.revived.keys().cloned().collect();
        let alive = listing.held_back(&revived);
        let sizes: HashMap<&str, u64> = (listing.dead.iter())
            .filter(|dead| alive.contains(dead.path.as_str()))
            .map(|dead| (dead.path.as_str(), dead.size))
            .collect();
        let mut last = Batch {
            paths: Vec::new(),
            size: 0,
            newest: f64::MIN,
            kept: false,
        };
        for batch in &mut *batches {
            let paths = std::mem::take(&mut batch.paths).into_iter();
            let in_last = |path: &String| sizes.contains_key(path.as_str());
            let (moved, stay): (Vec<_>, _) = paths.partition(in_last);
            batch.paths = stay;
            if moved.is_empty() {
                continue;
            }
            let unpaid: u64 = moved.iter().map(|path| sizes[path.as_str()]).sum();
            batch.size = batch.size.saturating_sub(unpaid);
            last.newest = last.newest.max(batch.newest);
            // Kept while any of it would be, as young garbage a healthy
            // disk keeps isn't let go for older beside it.
            last.kept |= batch.kept;
            last.paths.extend(moved);
        }
        batches.retain(|batch| !batch.paths.is_empty());
        let any = !last.paths.is_empty();
        batches.extend(any.then_some(last));
        any
    }
}
