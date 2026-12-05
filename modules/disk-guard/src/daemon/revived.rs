//! What the guard does with the store's dead paths Nix called alive since
//! the listing: how long each is held out of every batch, and how what's
//! past its hold is offered in one batch after all the others.

use super::Guard;
use crate::garbage::{Batch, Listing};
use crate::survey::named;
use std::collections::{BTreeMap, HashMap, HashSet};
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
pub(super) fn revived_hold(again: u32) -> f64 {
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

/// The paths of `revived` still held out at `now`, `gave_up` being when the
/// step began whose batch of them gave up: each within its own hold, and
/// after that give-up every one for a first hold, so the batch costs four
/// looks for roots a hold at most, as when its every path was held. Past
/// that, the four it met stay out while any other `there` is due, so the
/// next try reaches what it never did, however a root leaving set their
/// holds back, and they wait on nothing gone.
pub(super) fn held_at(
    revived: &BTreeMap<String, (f64, u32)>,
    gave_up: Option<f64>,
    now: f64,
    there: impl Fn(&str) -> bool,
) -> Vec<&String> {
    let holding = move |&(at, again): &(f64, u32)| now - at < revived_hold(again);
    let Some(gave_up) = gave_up else {
        let held = revived.iter().filter(|(_, alive)| holding(alive));
        return held.map(|(path, _)| path).collect();
    };
    if now - gave_up < REVIVED_HOLD {
        return revived.keys().collect();
    }
    let met = move |&(at, _): &(f64, u32)| at >= gave_up;
    let due = |(path, alive): (&String, &(f64, u32))| {
        !met(alive) && !holding(alive) && there(path.as_str())
    };
    let others = revived.iter().any(due);
    let out = |alive: &(f64, u32)| holding(alive) || (others && met(alive));
    let held = revived.iter().filter(|(_, alive)| out(alive));
    held.map(|(path, _)| path).collect()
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
    pub(super) fn alive_held(&self, now: f64) -> Vec<&String> {
        let there = |path: &str| Path::new(path).symlink_metadata().is_ok();
        held_at(&self.revived, self.alive_gave_up, now, there)
    }

    /// Whether `taken` names the batch of what Nix called alive, after the
    /// others, whose delete meeting more of it says nothing of the listing.
    pub(super) fn is_alive_batch(&self, taken: &Path) -> bool {
        taken == named(&self.config.nix.store, ALIVE_BATCH)
    }

    /// Moves what Nix called alive, past its hold, and the dead paths that
    /// refers to, which Nix refuses while it lives, into one batch after
    /// all others that pays nothing for them: a GiB come alive let small
    /// garbage through a rest beside it. A delete meeting a fourth there
    /// gives up, the guard's own limit, holding the four longer, and the
    /// next try, a first hold on, offers the rest without them: each try
    /// names live ones the last didn't, and a dead one is reached once fewer
    /// than four are left, rather than waiting on a listing that may be an
    /// hour off or failing. Says whether there was any.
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
