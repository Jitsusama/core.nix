//! When he gave an answer kept, said to its session as it is handed.
//!
//! An answer kept goes to its session later than he gave it: a
//! minute on where its node was off, hours on where its session
//! moved or started again. The steer that carries it says when it
//! was handed (`at`) and nothing of when he pressed, so its session
//! read it as a line typed that second and acted on a stale answer
//! as a fresh one (his laptop, 2026-12-18: given 06:57:56, handed
//! 06:59:33, read as typed then). So each answer kept is handed
//! saying when he gave it and which asking his row showed him then,
//! under one word of the steer, `kept` (DM2UB0's ruling, 2026-12-18;
//! the word is mycelium's, ruled by DS3FHB):
//!
//! - `given`: when he gave it, written as `at` is.
//! - `since`: the `since` of the ask he answered, letter for letter
//!   as its session said it then. It is that ask's own start, never
//!   since when the answer was kept: a session moved or started
//!   again says the same words under another, which its harness
//!   reads from the two.
//! - `hash`: the sum of what that ask said (wants/summed.rs), under
//!   the name the node's wire gives a hash. The keep hands an answer
//!   only to an ask that sums the same (`said_again`), so it says
//!   what was answered and settles nothing.
//!
//! `since` and `hash` are left out where the keep holds none: an
//! answer kept by a daemon from before the word says neither, and a
//! record that says nothing sums to no hash. How long it was kept is
//! `at` less `given`, which is its session's to say.
//!
//! Only the keep's own handing bears the word (`Give::saying_kept`,
//! called where the daemon makes a kept answer's steer). An answer
//! steered as he presses it bears none, whatever its asker names,
//! since neither road at the daemon's socket reads the word. It
//! grants nothing: a session weighs his answer by it, and one that
//! reads no such word takes the answer as it did.
//!
//! Known wrong: a pick kept for a session this machine only hears of
//! bears no word. The node that told its stub passes on a pick that
//! says only what a pick says and refuses any other for good
//! (mycelium's node/marks/passed.rs), so the word would lose him the
//! answer it dates.

use serde_json::{Map, Value, json};

use super::Give;
use crate::clock;
use crate::wants::relayed;

/// The word of a steer that says its answer was kept and handed
/// later, as the node writes it and the harness reads it.
const WORD: &str = "kept";

/// The field of an answer kept that holds what his row showed him
/// as he gave it: the `since` and the `sum` of the thing answered.
const SHOWED: &str = "showed";

/// How many hex digits a sum is written in (wants/summed.rs).
const HASH_DIGITS: usize = 16;

/// The most letters of an ask's start the node writes: one of more,
/// or of more than a line, has it pass the whole word over (its
/// steer/answering/kept.rs), when he gave the answer with it.
const SINCE_MOST: usize = 200;

/// Lays on `kept`, his answer as the keep holds it, what `thing`,
/// the ask it answers as his row showed it, says of itself: its
/// start and its sum, each only where it says one. Whatever the
/// answer's asker named there goes.
pub(super) fn showed(kept: &mut Value, thing: &Value) {
    let said = |part: &str| thing[part].as_str().filter(|said| !said.is_empty());
    let parts: Map<String, Value> = ["since", "sum"]
        .into_iter()
        .filter_map(|part| Some((part.to_owned(), json!(said(part)?))))
        .collect();
    kept[SHOWED] = Value::Object(parts);
}

/// What `answer`, one kept, is handed saying of its giving: when he
/// gave it, and the start and the sum of the ask his row showed him
/// where the keep holds them, each only as the node writes one: a
/// start on one line of `SINCE_MOST` letters at most, and a sum that
/// is one. Null where the answer says no time.
pub(super) fn said(answer: &Value) -> Value {
    let Some(at) = answer["at"].as_i64() else {
        return Value::Null;
    };
    let showed = &answer[SHOWED];
    let mut word = json!({"given": clock::text_of(at)});
    let written = |since: &&str| {
        let letters = since.chars().count();
        (1..=SINCE_MOST).contains(&letters) && !since.chars().any(char::is_control)
    };
    if let Some(since) = showed["since"].as_str().filter(written) {
        word["since"] = json!(since);
    }
    let summed =
        |sum: &&str| sum.len() == HASH_DIGITS && sum.bytes().all(|digit| digit.is_ascii_hexdigit());
    if let Some(sum) = showed["sum"].as_str().filter(summed) {
        word["hash"] = json!(sum);
    }
    word
}

impl Give {
    /// `steer`, the node's ask that hands this answer, saying when he
    /// gave it (`WORD`), beside when it is handed. As it was for a
    /// pick that goes to a session this machine only hears of, and
    /// where the keep says nothing of the giving.
    #[must_use]
    pub fn saying_kept(&self, mut steer: Value) -> Value {
        if self.kept.is_object() && relayed::of(&self.record).is_none() {
            steer["steer"][WORD] = self.kept.clone();
        }
        steer
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, served};
    use super::super::{Heard, Kept};
    use super::said;
    use crate::clock;

    /// A sum as the daemon writes one.
    const SUM: &str = "00000000000000aa";

    /// SKIFF's ask, said at `AT` and summing `sum`, answered yes at
    /// two past noon while its session was unheard.
    fn answered(sum: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, sum)], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let yes = json!({"want": format!("question@{AT}"), "value": "yes",
            "showed": {"since": "an asker's own word", "sum": "ffffffffffffffff"}});
        assert!(
            kept.answered("SKIFF", &yes, NOON + 2),
            "his yes wasn't kept"
        );
        kept
    }

    /// What the one answer handed at `now_ms` says of its giving,
    /// with the want it goes to.
    fn handed(kept: &Kept, now_ms: i64) -> Vec<(Value, Value)> {
        let give = kept.to_give(now_ms);
        give.into_iter()
            .map(|give| (give.kept, give.ask["want"].clone()))
            .collect()
    }

    /// An answer he gave at 06:57:56 while its session's node was off
    /// was handed at 06:59:33 saying that second alone, and read as a
    /// line typed then (his laptop, 2026-12-18). Kept through a move
    /// or a start again, it goes to the ask said under another start
    /// (kept.rs), which the record handed with it says and nothing
    /// else did. So what is handed says when he gave it and the start
    /// and the sum of the ask his row showed him, whatever start the
    /// ask it goes to says, and nothing its asker named of them.
    #[test]
    fn an_answer_kept_is_handed_saying_when_he_gave_it_and_the_ask_his_row_showed() {
        let mut kept = answered(SUM);
        let later = "2026-12-15T13:37:00.000Z";
        let hours_on = NOON + 97 * 60_000;
        let _ = served(
            &mut kept,
            &[asks("SKIFF", later, SUM)],
            Heard::Unheard,
            hours_on,
        );
        assert_eq!(
            handed(&kept, hours_on),
            [(
                json!({"given": clock::text_of(NOON + 2), "since": AT, "hash": SUM}),
                json!(format!("question@{later}"))
            )],
            "what an answer kept through a start again is handed saying of its giving, \
             with the want it goes to"
        );
    }

    /// A sum that is none, as a record that says nothing bears, is no
    /// hash, and an answer kept by a daemon from before the word says
    /// nothing of what his row showed: each part is left out where the
    /// keep holds none, and when he gave it is said all the same.
    #[test]
    fn what_the_keep_holds_no_word_of_is_left_out_of_what_is_handed() {
        let mut kept = answered("aa");
        let _ = served(
            &mut kept,
            &[asks("SKIFF", AT, "aa")],
            Heard::Unheard,
            NOON + 5,
        );
        let given = clock::text_of(NOON + 2);
        let before = json!({"want": "question@t", "value": "yes", "at": NOON + 2});
        assert_eq!(
            (
                handed(&kept, NOON + 5).first().map(|(word, _)| word),
                said(&before),
                said(&json!({"want": "question@t", "value": "yes"}))
            ),
            (
                Some(&json!({"given": given, "since": AT})),
                json!({"given": given}),
                Value::Null
            ),
            "what is handed of an answer whose ask sums to no hash, of one kept before \
             the word, and of one that says no time"
        );
    }

    /// What his row showed is held with his answer, which the service
    /// manager is handed whole and hands back to the daemon it starts
    /// next (owed.rs): an answer kept past a start says as much of its
    /// giving as one that wasn't.
    #[test]
    fn what_his_row_showed_is_handed_the_manager_with_his_answer() {
        let stored = answered(SUM).answers_said();
        assert_eq!(
            stored["answers"][0]["answer"],
            json!({"want": format!("question@{AT}"), "value": "yes", "at": NOON + 2,
                "showed": {"since": AT, "sum": SUM}}),
            "the answer the manager is handed doesn't say what his row showed"
        );
    }
}
