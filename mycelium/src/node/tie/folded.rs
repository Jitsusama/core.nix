//! The day's messages folded into the ties once, and kept: handed to
//! every ask while nothing they are folded of moved, and where only a
//! message came, having heard that message.
//!
//! The ties, the hubs and each weaving are all made of one fold of the
//! day's messages, which reads every one of them. Folded anew at each
//! ask, it was a fifth of a busy node, though between two asks no
//! message had come; folded anew at each message, a twentieth, though
//! a message sent after the last one folded changes only its sender's
//! talk and the ties it makes. So the last fold is kept with its talk
//! ([`Standing`]) and how much each cell was heard, which the hubs
//! read of it, and the day is read again only where a fold of it
//! would say otherwise than the one kept does once it heard what
//! came.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use super::standing::Standing;
use crate::daemon;
use crate::node::hub;
use crate::node::woven::{Ties, Who};
use crate::state::{Taken, Wordless};

/// How long a fold is kept at most, in milliseconds. A message leaves
/// a tie's hour or its day as time passes, which the ties' watches are
/// told each minute, as the fold kept is let go ([`Folded::spent`]);
/// a fold is held to the same minute by its own clock as well, so it
/// never rests on that telling.
const KEPT: i64 = 60_000;

/// What a fold is made of, as a node holds it.
pub trait Day {
    /// How many carries were noted and how many arrivals read: what
    /// moves the ties that is no message, and no change of a name.
    fn told(&self) -> [u64; 2];

    /// The messages held that were sent after `last`, or every one.
    fn taken(&self, last: Option<&Wordless>) -> Taken;

    /// Lays over `ties` what the cells that arrived brought, at `now`,
    /// and says whether any was laid.
    fn brought(&self, ties: &mut BTreeMap<String, daemon::Record>, now: i64) -> bool;
}

/// One fold of the day's messages.
pub struct Fold {
    /// The tie records it made, shared, so a weaving knows the very
    /// ones it was woven of.
    pub ties: Arc<Ties>,
    /// How much each cell was heard lately, by the cell, as
    /// [`hub::heard`] reads its own record of talk.
    pub heard: HashMap<String, f64>,
}

/// A fold kept, and what it was folded of.
struct Kept {
    /// What [`Day::told`] said when it was begun.
    told: [u64; 2],
    /// When the day was folded.
    at: i64,
    /// The names each cell went by.
    who: Who,
    /// Its talk, which hears what comes.
    talk: Standing,
    /// Whether what arrived laid any of its records.
    brought: bool,
    fold: Arc<Fold>,
}

/// The last fold, held while the next is folded, so two asking at once
/// take turns and the second takes the first's.
#[derive(Default)]
pub struct Folded(Mutex<Option<Kept>>);

impl Folded {
    /// The ties at `now`, each cell going by the names `who` says. The
    /// fold kept, where `day` tells what it did when that was begun,
    /// every cell goes by the very names it did, `now` is within a
    /// minute after it, and every message that came since can be
    /// heard by it ([`Standing::follows`]), which it then is; or else
    /// a fold of the day whole. What `day` tells is asked once this
    /// fold's turn comes and before the messages are taken: a node
    /// counts a change after it holds it, so a fold kept at a count
    /// holds at least what was counted, and one that waited its turn
    /// takes the fold made meanwhile. A clock stepped back folds anew.
    pub fn at(&self, (who, now): (&Who, i64), day: &impl Day) -> Arc<Fold> {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let told = day.told();
        let stands = |kept: &&mut Kept| {
            kept.told == told
                && kept.who == *who
                && (kept.at..kept.at.saturating_add(KEPT)).contains(&now)
        };
        let heard = (last.as_mut().filter(stands)).and_then(|kept| kept.hears(now, day));
        if let Some(fold) = heard {
            return fold;
        }
        #[cfg(test)]
        crate::node::FOLDS.set(crate::node::FOLDS.get() + 1);
        let talk = Standing::of(day.taken(None), who, now);
        let mut ties = talk.records().clone();
        let brought = day.brought(&mut ties, now);
        let heard = heard_in(&ties);
        let ties = Arc::new(ties);
        let fold = Arc::new(Fold { ties, heard });
        *last = Some(Kept {
            told,
            at: now,
            who: who.clone(),
            talk,
            brought,
            fold: Arc::clone(&fold),
        });
        fold
    }

    /// Lets the fold kept go, so the next ask folds the day: as a
    /// minute passes, in which a message may have left a tie's hour
    /// or its day.
    pub fn spent(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

impl Kept {
    /// This fold once it heard every message that came since it, at
    /// `now`, or none where one of them can't be heard by it.
    fn hears(&mut self, now: i64, day: &impl Day) -> Option<Arc<Fold>> {
        let taken = day.taken(self.talk.last());
        if !self.talk.follows(&taken, now) {
            return None;
        }
        if taken.messages.is_empty() {
            return Some(Arc::clone(&self.fold));
        }
        let cells = self.talk.hear(taken, &self.who, now);
        let mut ties = self.talk.records().clone();
        let brought = day.brought(&mut ties, now);
        // What arrived says its own of a cell's talk, so where any of
        // it is laid, now or before, every cell is read again.
        let heard = if brought || self.brought {
            heard_in(&ties)
        } else {
            let mut heard = self.fold.heard.clone();
            let records = cells.iter().filter_map(|key| ties.get(key));
            heard.extend(records.filter_map(|record| hub::heard(&record.value())));
            heard
        };
        self.brought = brought;
        let ties = Arc::new(ties);
        self.fold = Arc::new(Fold { ties, heard });
        Some(Arc::clone(&self.fold))
    }
}

/// How much each cell of `ties` was heard, by the cell. A pair's
/// record says nothing of one cell's talk, and the pairs are the
/// many, so only a cell's own is parsed, by its key.
fn heard_in(ties: &BTreeMap<String, daemon::Record>) -> HashMap<String, f64> {
    ties.iter()
        .filter(|(key, _)| !key.contains('~'))
        .filter_map(|(_, record)| hub::heard(&record.value()))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use serde_json::json;

    use super::*;
    use crate::node::FOLDS;
    use crate::record::Message;
    use crate::state::{KEPT_MESSAGES, State};

    /// When the one message of these tests was sent, in milliseconds
    /// since the epoch.
    const SENT: i64 = 1_795_435_200_000;

    /// A day of one message, KELP01's to TERN01, that tells `told`,
    /// has nothing arrive and runs `taking` as its messages are taken.
    struct Lake<'a> {
        state: State,
        told: &'a Cell<[u64; 2]>,
        taking: &'a dyn Fn(),
    }

    impl<'a> Lake<'a> {
        fn telling(told: &'a Cell<[u64; 2]>, taking: &'a dyn Fn()) -> Self {
            let sent = jiff::Timestamp::from_millisecond(SENT).expect("a time of this age");
            let said = json!({"id": "m-1", "at": sent.to_string(), "from": "KELP01",
                "groups": ["peer.tern01"], "text": "words that stay here"});
            let mut state = State::default();
            state.add_message(serde_json::from_value(said).expect("a message"));
            Self {
                state,
                told,
                taking,
            }
        }

        /// The ties asked of `folded` this long after the message.
        fn asked(&self, folded: &Folded, after: i64) -> Arc<Fold> {
            let who = Who::from([("KELP01".to_owned(), "KELP01".to_owned())]);
            folded.at((&who, SENT + after), self)
        }
    }

    impl Day for Lake<'_> {
        fn told(&self) -> [u64; 2] {
            self.told.get()
        }

        fn taken(&self, last: Option<&Wordless>) -> Taken {
            (self.taking)();
            last.map_or_else(|| self.state.taken(), |last| self.state.taken_after(last))
        }

        fn brought(&self, _: &mut BTreeMap<String, daemon::Record>, _: i64) -> bool {
            false
        }
    }

    // Keeping by a count rests on this: a node holds a change before it
    // counts it, so a fold that read the count first may hold a change
    // not yet counted, and never lacks one that was.
    #[test]
    fn a_change_counted_while_a_fold_is_made_is_folded_at_the_next_ask() {
        let folded = Folded::default();
        let told = Cell::new([7, 0]);
        // A carry is noted, and counted, while the first fold is made.
        let noted = || {
            if told.get() == [7, 0] {
                told.set([8, 0]);
            }
        };
        let lake = Lake::telling(&told, &noted);
        let before = FOLDS.get();
        lake.asked(&folded, 1_000);
        lake.asked(&folded, 1_001);
        assert_eq!(
            FOLDS.get() - before,
            2,
            "a fold begun before a change was counted may lack it, so the next ask folds"
        );
        lake.asked(&folded, 1_002);
        assert_eq!(
            FOLDS.get() - before,
            2,
            "and what was folded at the count is kept"
        );
        told.set([8, 1]);
        lake.asked(&folded, 1_003);
        assert_eq!(
            FOLDS.get() - before,
            3,
            "until an arrival is read, which no message says"
        );
    }

    #[test]
    fn a_fold_is_kept_for_a_minute_after_it_and_never_before_it() {
        let folded = Folded::default();
        let told = Cell::new([7, 0]);
        let lake = Lake::telling(&told, &|| {});
        let before = FOLDS.get();
        lake.asked(&folded, 1_000);
        lake.asked(&folded, 999);
        assert_eq!(FOLDS.get() - before, 2, "a clock stepped back folds anew");
        lake.asked(&folded, 999 + KEPT - 1);
        assert_eq!(
            FOLDS.get() - before,
            2,
            "a fold stands through its minute's last moment"
        );
        lake.asked(&folded, 999 + KEPT);
        assert_eq!(FOLDS.get() - before, 3, "and no longer");
        folded.spent();
        lake.asked(&folded, 999 + KEPT + 1);
        assert_eq!(
            FOLDS.get() - before,
            4,
            "nor once it is let go, as the node does each minute"
        );
    }

    // The council's round on the change that kept the fold: every fold
    // then parsed every tie record to read how much a cell was heard,
    // the pairs' too, which are the many and say nothing of it, where
    // before only an ask for the hubs did.
    #[test]
    fn a_fold_reads_how_much_a_cell_was_heard_of_the_cells_own_records_alone() {
        let told = Cell::new([7, 0]);
        let lake = Lake::telling(&told, &|| {});
        let before = hub::HEARD_ASKED.get();
        let fold = lake.asked(&Folded::default(), 1_000);
        assert_eq!(
            fold.heard,
            HashMap::from([
                ("KELP01".to_owned(), 1.0 + 1.0 / 24.0),
                ("TERN01".to_owned(), 0.0)
            ]),
            "each cell is heard as its own record says, an hour's whole and a day's by 24"
        );
        assert_eq!(
            hub::HEARD_ASKED.get() - before,
            2,
            "and no pair's record is parsed to find it says nothing of one"
        );
    }

    /// KELP01's message `id` to TERN01, sent `after` milliseconds
    /// after [`SENT`].
    fn said(id: &str, after: i64) -> Message {
        let sent = jiff::Timestamp::from_millisecond(SENT + after).expect("a time of this age");
        let said = json!({"id": id, "at": sent.to_string(), "from": "KELP01",
            "groups": ["peer.tern01"], "text": "words that stay here"});
        serde_json::from_value(said).expect("a message")
    }

    // A node that holds as many messages as it keeps whatever their
    // age, fifty thousand, holds fifteen hours of a day of seventy
    // thousand: each message that comes lets go one sent within the
    // day, which a fold kept can't hear, so every message has the day
    // folded whole, 35 times a minute. A node holds the day whole, so
    // the message that comes lets none of it go.
    #[test]
    fn a_message_come_to_a_node_that_holds_a_busy_day_is_heard_by_the_fold_kept() {
        let told = Cell::new([7, 0]);
        let mut lake = Lake::telling(&told, &|| {});
        // A second apart before the one it holds, under fourteen hours.
        let before = (1..KEPT_MESSAGES).map(|nth| {
            let ago = i64::try_from(nth).expect("a small count") * 1000;
            said(&format!("m-before-{nth}"), -ago)
        });
        lake.state.add_messages(before.collect());
        let folded = Folded::default();
        let folds = FOLDS.get();
        lake.asked(&folded, 1_000);

        lake.state.add_message(said("m-come", 500));
        let kept = lake.asked(&folded, 1_001);

        assert_eq!(
            FOLDS.get() - folds,
            1,
            "the fold kept hears the message that comes, and the day is not folded again"
        );
        let whole = lake.asked(&Folded::default(), 1_001);
        assert!(
            kept.ties == whole.ties,
            "and its ties say what a fold of the day whole says"
        );
    }
}
