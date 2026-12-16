//! What the guard does with the store's dead paths Nix called alive since
//! the listing: how long each is held out of every batch, and how what's
//! past its hold is offered in one batch after all the others.

use super::Guard;
use crate::garbage::{self, Batch, Listing};
use crate::pass::{HELD_BY_RUNNING, Outcome, REFUSED_BY_SYSTEM};
use crate::survey::named;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

/// What the guard keeps of the batch of what Nix called alive giving up at
/// the fourth it met, until a try of it is [`judged`] or a listing comes.
#[derive(Clone, Debug)]
pub(super) struct GaveUp {
    /// When the step of the last give-up began and ended.
    pub(super) began: f64,
    pub(super) ended: f64,
    /// Every path those give-ups met, by name: Nix names the first alive it
    /// meets, so the next try, without them, reaches what none of them did.
    pub(super) met: BTreeSet<String>,
}

impl GaveUp {
    /// The mark after a give-up met `met` in the step from `began` to
    /// `ended`, keeping those that gave up before since a try of the batch
    /// last judged it: dropping them let eight live paths swap in fours
    /// ahead of a dead one, which was then never tried.
    pub(super) fn again(before: Option<Self>, (began, ended): (f64, f64), met: &[String]) -> Self {
        let mut kept = before.map(|before| before.met).unwrap_or_default();
        kept.extend(met.iter().cloned());
        GaveUp {
            began,
            ended,
            met: kept,
        }
    }
}

/// Whether a try of the batch of what came alive, ending in `outcome`,
/// judged its paths, which ends a give-up's names: taken, failed short of
/// a give-up, or kept as running programs or the system hold all of it, so
/// a rest of the batch that can't go doesn't hold the four out until a
/// listing. One kept before any delete ran, for the deletes' rest, a writer
/// of Nix's database, a stale listing or a stop, only put the try off, and
/// the names stay, as the rest of the batch wasn't reached.
pub(super) fn judged(outcome: &Outcome) -> bool {
    match outcome {
        Outcome::Reclaimed => true,
        Outcome::Kept(why) => why == HELD_BY_RUNNING || why == REFUSED_BY_SYSTEM,
        Outcome::Failed(why) => !garbage::stale(why),
    }
}

/// The paths of `revived` still held out at `now`: each within its own
/// hold, and from the start of the step `gave_up` last gave up in to a
/// first hold after its end every one, so neither the step's own later
/// tries nor any after cost more than four looks for roots a hold, as when
/// its every path was held. After that, while `met_out`, those the give-ups
/// met stay out too, so the next try reaches what none of them did however
/// a root leaving set their holds back, rather than in a slot of time a
/// rest of the deletes or the garbage's own can cover. A clock set back
/// before the step leaves each path its own hold until it passes it again.
pub(super) fn held_at<'a>(
    revived: &'a BTreeMap<String, (f64, u32)>,
    gave_up: Option<&GaveUp>,
    now: f64,
    met_out: bool,
) -> Vec<&'a String> {
    let holding = move |&(at, again): &(f64, u32)| now - at < revived_hold(again);
    let out = |path: &String, alive: &(f64, u32)| match gave_up {
        Some(mark) if now < mark.began => holding(alive),
        Some(mark) if now < mark.ended + REVIVED_HOLD => true,
        Some(mark) if met_out => mark.met.contains(path) || holding(alive),
        _ => holding(alive),
    };
    let held = revived.iter().filter(|(path, alive)| out(path, alive));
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

    /// The paths Nix called alive that are still held out at `now`, those
    /// the batch of them gave up meeting among them while `met_out`.
    pub(super) fn alive_held(&self, now: f64, met_out: bool) -> Vec<&String> {
        held_at(&self.revived, self.alive_gave_up.as_ref(), now, met_out)
    }

    /// The listing's dead paths that stay out of every batch at `now`:
    /// what's gone, and each path `held`, called alive by Nix and still
    /// held out, refused by the system or written since the listing, with
    /// every dead path it refers to. Nix deletes no path while one
    /// outside the delete refers to it, dead or not, and each refusal
    /// costs its whole look for roots, so what's left out holds back
    /// what it refers to.
    pub(super) fn left_out<'a>(
        &self,
        listing: &'a Listing,
        mut held: HashSet<String>,
        now: f64,
        met_out: bool,
    ) -> HashSet<&'a str> {
        held.extend(self.alive_held(now, met_out).into_iter().cloned());
        held.extend(self.refused.iter().cloned());
        let mut gone: Vec<&str> = Vec::new();
        for dead in &listing.dead {
            match Path::new(&dead.path).symlink_metadata() {
                Ok(meta) if super::nix_garbage::written_since(&meta, listing.listed_at) => {
                    held.insert(dead.path.clone());
                }
                Ok(_) => {}
                Err(_) => gone.push(&dead.path),
            }
        }
        let mut out = listing.held_back(&held);
        out.extend(gone);
        out
    }

    /// Whether, at `now`, what the batch of what Nix called alive gave up
    /// meeting stays out by name, past the first hold after its give-up.
    pub(super) fn alive_met_out(&self, now: f64) -> bool {
        let past = |mark: &GaveUp| now >= mark.ended + REVIVED_HOLD && !mark.met.is_empty();
        self.alive_gave_up.as_ref().is_some_and(past)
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
    /// next try, a first hold on, offers the rest without them: it names
    /// live ones the last didn't, and a dead one is reached once fewer than
    /// four are left, rather than waiting on a listing that may be an hour
    /// off or failing. Says whether there was any.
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
