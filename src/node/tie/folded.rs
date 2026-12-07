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
        // A pair's record says nothing of one cell's talk, and the pairs
        // are the many, so only a cell's own is parsed, by its key.
        let heard = ties
            .iter()
            .filter(|(key, _)| !key.contains('~'))
            .filter_map(|(_, record)| hub::heard(&record.value()))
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use serde_json::json;

    use super::super::KIND;
    use super::*;

    /// What [`Folded::at`] is asked at `now`, by the counts `told` holds,
    /// each fold counted in `folds` and run through `folding` first.
    fn ask(folded: &Folded, told: &Cell<[u64; 2]>, now: i64, folding: impl FnOnce()) -> Arc<Fold> {
        let who = Who::from([("KELP01".to_owned(), "KELP01".to_owned())]);
        folded.at(
            || told.get(),
            (&who, now),
            || {
                folding();
                BTreeMap::new()
            },
        )
    }

    // Keeping by a count rests on this: a node holds a change before it
    // counts it, so a fold that read the count first may hold a change
    // not yet counted, and never lacks one that was.
    #[test]
    fn a_change_counted_while_a_fold_is_made_is_folded_at_the_next_ask() {
        let folded = Folded::default();
        let told = Cell::new([7, 0]);
        let folds = Cell::new(0);
        let fold = || folds.set(folds.get() + 1);
        ask(&folded, &told, 1_000, || {
            fold();
            // A message comes, and is counted, while this fold is made.
            told.set([8, 0]);
        });
        ask(&folded, &told, 1_001, fold);
        assert_eq!(
            folds.get(),
            2,
            "a fold begun before a change was counted may lack it, so the next ask folds"
        );
        ask(&folded, &told, 1_002, fold);
        assert_eq!(folds.get(), 2, "and what was folded at the count is kept");
        told.set([8, 1]);
        ask(&folded, &told, 1_003, fold);
        assert_eq!(
            folds.get(),
            3,
            "until a carry is noted, which no watch is told of"
        );
    }

    #[test]
    fn a_fold_is_kept_for_a_minute_after_it_and_never_before_it() {
        let folded = Folded::default();
        let told = Cell::new([7, 0]);
        let folds = Cell::new(0);
        let fold = || folds.set(folds.get() + 1);
        ask(&folded, &told, 1_000, fold);
        ask(&folded, &told, 999, fold);
        assert_eq!(folds.get(), 2, "a clock stepped back folds anew");
        ask(&folded, &told, 999 + KEPT - 1, fold);
        assert_eq!(
            folds.get(),
            2,
            "a fold stands through its minute's last moment"
        );
        ask(&folded, &told, 999 + KEPT, fold);
        assert_eq!(folds.get(), 3, "and no longer");
    }

    // The council's round on the change that kept the fold: every fold
    // then parsed every tie record to read how much a cell was heard,
    // the pairs' too, which are the many and say nothing of it, where
    // before only an ask for the hubs did.
    #[test]
    fn a_fold_reads_how_much_a_cell_was_heard_of_the_cells_own_records_alone() {
        let talk = |id: &str, hour: u32, today: u32| {
            let fields = json!({"hour": hour, "today": today});
            let record = daemon::Record::from(daemon::record(KIND, id, 1, fields));
            (daemon::key(KIND, id), record)
        };
        let ties = BTreeMap::from([
            talk("KELP01", 2, 24),
            talk("KELP01~TERN01", 2, 24),
            talk("TERN01", 0, 12),
        ]);
        let who = Who::from([("KELP01".to_owned(), "KELP01".to_owned())]);
        let before = hub::HEARD_ASKED.get();
        let fold = Folded::default().at(|| [7, 0], (&who, 1_000), || ties);
        assert_eq!(
            fold.heard,
            HashMap::from([("KELP01".to_owned(), 3.0), ("TERN01".to_owned(), 0.5)]),
            "each cell is heard as its own record says, an hour's whole and a day's by 24"
        );
        assert_eq!(
            hub::HEARD_ASKED.get() - before,
            2,
            "and no pair's record is parsed to find it says nothing of one"
        );
    }
}
