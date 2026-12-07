//! The day's messages folded into the ties once for every ask, until
//! what they are folded of moves.
//!
//! The ties, the hubs and each weaving are all made of one fold of the
//! day's messages, which reads every one of them. Folded anew at each
//! ask, it was a fifth of a busy node (7 December), though between two
//! asks no message had come. So the last fold is kept, with how much
//! each cell was heard, which the hubs read of it, and handed to every
//! ask while it says what a fold now would.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use crate::daemon;
use crate::node::hub;
use crate::node::woven::Who;

/// How long a fold is kept at most, in milliseconds. A message leaves
/// a tie's hour or its day as time passes, which the ties' watches are
/// told each minute; a fold is held to the same minute by its own
/// clock, so it never rests on that telling.
const KEPT: i64 = 60_000;

/// One fold of the day's messages.
pub struct Fold {
    /// What the ties' watches had been told when it was begun, and how
    /// many carries had been noted, each of which lets a cell that
    /// arrived go with no watch told until the cells are next read.
    told: [u64; 2],
    /// When it was folded.
    at: i64,
    /// The names each cell went by.
    who: Who,
    /// The tie records it made.
    pub ties: BTreeMap<String, daemon::Record>,
    /// How much each cell was heard lately, by the cell, as
    /// [`hub::heard`] reads its own record of talk.
    pub heard: HashMap<String, f64>,
}

/// The last fold, held while the next is folded, so two asking at once
/// take turns and the second takes the first's.
#[derive(Default)]
pub struct Folded(Mutex<Option<Arc<Fold>>>);

impl Folded {
    /// The ties at `now`, each cell going by the names `who` says: the
    /// last fold, where `told` says what it did when that was begun,
    /// every cell goes by the very names it did, and `now` is within a
    /// minute after it; or else what `fold` makes. `told` is what the
    /// ties' watches were told and how many carries were noted, and
    /// is asked once this fold's turn comes and before `fold` takes
    /// the messages: a node counts a change after it holds it, so a
    /// fold kept at a count holds at least what was counted, and one
    /// that waited its turn takes the fold made meanwhile. A clock
    /// stepped back folds anew.
    pub fn at(
        &self,
        told: impl FnOnce() -> [u64; 2],
        (who, now): (&Who, i64),
        fold: impl FnOnce() -> BTreeMap<String, daemon::Record>,
    ) -> Arc<Fold> {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let told = told();
        let kept = last.as_ref().filter(|kept| {
            kept.told == told
                && kept.who == *who
                && (kept.at..kept.at.saturating_add(KEPT)).contains(&now)
        });
        if let Some(kept) = kept {
            return Arc::clone(kept);
        }
        let ties = fold();
        let heard = ties
            .values()
            .filter_map(|record| hub::heard(&record.value()))
            .collect();
        let fold = Arc::new(Fold {
            told,
            at: now,
            who: who.clone(),
            ties,
            heard,
        });
        *last = Some(Arc::clone(&fold));
        fold
    }
}
