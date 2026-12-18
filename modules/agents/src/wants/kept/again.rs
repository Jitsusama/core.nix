//! An ask raised again after a word of his ended the one before, and
//! the mark kept of that one that his answer reached no session.
//!
//! A reply ends the want his word was given to, and one that ends on
//! the same ask raises it anew: another start, so another id, saying
//! when the ask first stood (`firstSince`, wants.rs). The harness
//! writes that on a question or a block only where a word of his
//! ended the one before, a line he typed there or an answer given at
//! his side, and its session asks again. An approval says it where
//! its session was cut off with the gate unanswered, no word of his
//! behind it, so none is read on one.
//!
//! An answer the node took leaves by itself when its want comes back
//! under another id: the ask raised again is kept as a record of its
//! own, and the one before leaves as answered and taken
//! (`Stood::said_beside`). What lingered was the mark that an answer
//! of his went with the daemon that held it (`lost_at`, with no
//! why): the ask raised again is found by what it says (its `sum`),
//! as one a session moved or started again raises anew is, and the
//! mark went with it. So the ask said that his answer was lost before
//! its session got it, which no daemon started since can know, while
//! its session had taken a word of his, replied and asked again,
//! which reads as the system losing his answer twice. A yes of his is
//! asked for once (his words, 2026-12-18): the mark ends there, and
//! the ask says only that it is asked again, which the shell reads
//! from the record's own fields (Y2YBTS's ruling, that day).
//!
//! An answer let go, never given, is another matter: the daemon let
//! it go itself and says why (`lost_why`, `let_go.rs`), so that it
//! reached no session is true of it whatever its session did after,
//! and where he gave it in words the ask bears them back
//! (`let_words.rs`). That mark, its why and his words stand on the ask
//! raised again, as they did: no let-go of an answer of his is
//! silent, and his own words are dropped for nothing (MJ1XJC's read
//! of this file, 2026-12-18, on VV0WMB's word of the day before).
//!
//! It ends by fields alone: the record made is a question or a block
//! under another id than the one kept, saying the same, whose
//! `firstSince` is no later than the kept one's start and whose own
//! start is later. Not by `firstSince` being that start: raised anew
//! a second time it is the first start still. An answer still owed,
//! never taken, is no mark and is left: it is handed to the ask that
//! says the same, as before.

use serde_json::Value;

use super::{Kept, Stood, address, id, quoted, sums_alike};
use crate::clock;

/// The kinds of ask that say when they first stood only after a word
/// of his ended the one before.
const KINDS: [&str; 2] = ["question", "blocked"];

/// Whether `made`, a record or a thing beside one, is the ask `kept`
/// was, raised again after a word of his ended it: a question or a
/// block under another id that says the same, first stood no later
/// than `kept` began and began later itself.
fn raised_past(kept: &Value, made: &Value) -> bool {
    let kind = made["wants"].as_str();
    let times = (
        clock::ms_of(&made["firstSince"]),
        clock::ms_of(&kept["since"]),
        clock::ms_of(&made["since"]),
    );
    let (Some(first), Some(began), Some(since)) = times else {
        return false;
    };
    kind.is_some_and(|kind| KINDS.contains(&kind))
        && id(kept) != id(made)
        && sums_alike(kept, made)
        && first <= began
        && began < since
}

impl Stood {
    /// Takes off the mark that his answer went with the daemon that
    /// held it where `made` is this ask raised again after a word of
    /// his ended it (`raised_past`), and gives the journal's line of
    /// it. None where it bears no such mark, where the mark is of an
    /// answer let go, never given, which says why and stands, or
    /// where an answer of his is kept for it still.
    fn asked_past(&mut self, made: &Value) -> Option<String> {
        let with_a_daemon = self.lost_at.is_some() && self.lost_why.is_none();
        if self.answer.is_some() || !with_a_daemon || !raised_past(&self.record, made) {
            return None;
        }
        self.lost_at = None;
        Some(format!(
            "agents: the answer kept for {} is no longer marked as having reached no \
             session, since its session asks again at {}, after a word of his ended what \
             it asked at {}",
            self.address,
            quoted(made["since"].as_str().unwrap_or("")),
            quoted(self.record["since"].as_str().unwrap_or(""))
        ))
    }
}

impl Kept {
    /// Takes that mark off each ask kept of the session `record` is
    /// of that the record, or a thing it says beside its first, is
    /// the raising again of (`Stood::asked_past`), before the record
    /// is weighed against what is kept, and gives the journal's lines.
    pub(super) fn asked_again(&mut self, record: &Value) -> Vec<String> {
        let address = address(record);
        let beside = record["also"].as_array().map_or(&[][..], Vec::as_slice);
        let things = || std::iter::once(record).chain(beside);
        self.asks
            .iter_mut()
            .filter(|one| one.address == address)
            .filter_map(|one| things().find_map(|thing| one.asked_past(thing)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, served, started_again, words};
    use super::super::{Gave, Heard, Kept, let_go};

    /// A case of a mark that stands: what it is, the ask kept bearing
    /// the mark, and the record its session then says.
    type Case = (&'static str, fn() -> Kept, Value);

    /// When SKIFF asks again, and again after that.
    const AGAIN: &str = "2026-12-15T12:05:00.000Z";
    const THIRD: &str = "2026-12-15T12:10:00.000Z";

    /// What SKIFF `asked`, kept with the mark that he answered it at
    /// two past noon and the answer went with the daemon that held
    /// it, which started again over a file in a folder named `name`.
    fn lost_of(asked: Value, name: &str) -> Kept {
        let answer = json!({"want": asked["answers"]["want"], "value": "yes"});
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asked], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "the answer wasn't kept"
        );
        let (read, ..) = started_again(&mut kept, &format!("wants-again-{name}"));
        read
    }

    /// The same of SKIFF's question begun at `since`.
    fn lost(since: &str, name: &str) -> Kept {
        lost_of(asks("SKIFF", since, "aa"), name)
    }

    /// `record` as an approval, its answers offered under that kind.
    fn gate(mut record: Value) -> Value {
        record["wants"] = json!("approval");
        let since = record["since"].as_str().unwrap_or("").to_owned();
        record["answers"]["want"] = json!(format!("approval@{since}"));
        record
    }

    /// SKIFF's question begun at `since`, saying it first stood at
    /// `first`: the one before raised again after a word of his.
    fn raised(since: &str, first: &str) -> Value {
        let mut again = asks("SKIFF", since, "aa");
        again["firstSince"] = json!(first);
        again
    }

    /// The line of the mark taken off as SKIFF asks again at `since`
    /// what it asked at `before`.
    fn taken_off(since: &str, before: &str) -> String {
        format!(
            "agents: the answer kept for SKIFF is no longer marked as having reached no \
             session, since its session asks again at {since}, after a word of his ended \
             what it asked at {before}"
        )
    }

    /// The mark that his answer reached no session ends as its ask is
    /// raised again after a word of his: the ask stands bare of it,
    /// the journal says so once, and nothing is handed the node. So
    /// too at a second raising, whose `firstSince` is the first start
    /// still and no start of the one kept.
    #[test]
    fn a_mark_that_his_answer_reached_no_session_ends_as_its_ask_is_raised_again() {
        let mut kept = lost(AT, "first");
        let marked = served(&mut kept, &[], Heard::Unheard, NOON + 5);
        assert_eq!(
            marked.first().map(|one| &one["answeredAt"]),
            Some(&json!(NOON + 2)),
            "the ask kept didn't say he had answered it: {marked:?}"
        );
        let again = raised(AGAIN, AT);
        let lines = kept.heard(std::slice::from_ref(&again), |_| Heard::Without, NOON + 9);
        assert_eq!(
            (
                kept.standing(vec![again.clone()]),
                lines.iter().filter(|line| line.contains("marked")).count(),
                lines.contains(&taken_off(AGAIN, AT)),
                kept.to_give(NOON + 9).len()
            ),
            (vec![again.clone()], 1, true, 0),
            "an ask raised again after his word said his answer reached no session, the \
             journal didn't say the mark was taken off, once, or something was handed \
             the node: {lines:?}"
        );
        let on = kept.heard(std::slice::from_ref(&again), |_| Heard::Without, NOON + 10);
        assert!(
            !on.iter().any(|line| line.contains("marked")),
            "a mark taken off was said again as the ask stood on: {on:?}"
        );

        let mut second = lost(AGAIN, "second");
        let third = raised(THIRD, AT);
        let lines = second.heard(std::slice::from_ref(&third), |_| Heard::Without, NOON + 9);
        assert_eq!(
            (
                second.standing(vec![third.clone()]),
                lines.contains(&taken_off(THIRD, AGAIN))
            ),
            (vec![third], true),
            "raised again a second time, saying the first start, it kept the mark: {lines:?}"
        );
    }

    /// The mark stands, as before, on every ask that is no raising
    /// again after a word of his: one its session, moved, raises anew
    /// saying no first standing; one said in place under the id it
    /// had; one that first stood after the kept one began, which is
    /// another ask's; and an approval, which says when it first stood
    /// where its session was cut off with the gate unanswered.
    #[test]
    fn the_mark_stands_on_an_ask_no_word_of_his_raised_again() {
        let marked = |mut record: Value| {
            record["answeredAt"] = json!(NOON + 2);
            record
        };
        let moved = asks("SKIFF", AGAIN, "aa");
        let in_place = raised(AT, "2026-12-15T11:00:00.000Z");
        let later = raised(THIRD, AGAIN);
        let question = || lost(AT, "stands");
        let approval = || lost_of(gate(asks("SKIFF", AT, "aa")), "stands");
        let cases: [Case; 4] = [
            ("one raised anew by a session that moved", question, moved),
            ("one said in place under its id", question, in_place),
            ("one that first stood after it began", question, later),
            (
                "an approval that says when it first stood",
                approval,
                gate(raised(AGAIN, AT)),
            ),
        ];
        for (what, kept, made) in cases {
            let mut kept = kept();
            let lines = kept.heard(std::slice::from_ref(&made), |_| Heard::Unheard, NOON + 9);
            assert_eq!(
                (
                    kept.standing(vec![made.clone()]),
                    lines.iter().any(|line| line.contains("marked"))
                ),
                (vec![marked(made)], false),
                "{what} lost the mark that he answered, or a line said so: {lines:?}"
            );
        }
        // One raised again that says otherwise is another ask, as
        // before: the one kept leaves with its mark by the road it
        // always did, and no line says a mark was taken off.
        let mut kept = lost(AT, "stands");
        let mut other = raised(AGAIN, AT);
        other["sum"] = json!("bb");
        let lines = kept.heard(std::slice::from_ref(&other), |_| Heard::Unheard, NOON + 9);
        assert_eq!(
            (
                kept.standing(vec![other.clone()]),
                lines.iter().any(|line| line.contains("marked"))
            ),
            (vec![other], false),
            "an ask raised again saying otherwise bore the mark, or a line said one was \
             taken off: {lines:?}"
        );
    }

    /// An answer let go, never given, reached no session whatever its
    /// session did after, and the daemon knows it: the ask raised
    /// again after another word of his says so still, when he gave
    /// it and why it could not be given, and bears his own words of
    /// it, which are dropped for nothing (VV0WMB, 2026-12-17). No
    /// line says a mark was taken off.
    #[test]
    fn an_answer_let_go_never_given_stands_with_his_words_on_the_ask_raised_again() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "other": "the blue key"});
        assert!(kept.answered("SKIFF", &answer, NOON + 2), "no words kept");
        // Its session says otherwise under the same id, which lets his
        // answer go as given to what changed.
        let other = asks("SKIFF", AT, "bb");
        let _ = kept.heard(std::slice::from_ref(&other), |_| Heard::Unheard, NOON + 3);

        let mut again = raised(AGAIN, AT);
        again["sum"] = json!("bb");
        let lines = kept.heard(std::slice::from_ref(&again), |_| Heard::Without, NOON + 9);
        let stood = kept.standing(vec![again]);
        let said = |field: &str| stood.first().map(|one| one[field].clone());
        assert_eq!(
            (
                stood.len(),
                said("answeredAt"),
                said("answerRefused"),
                said("answerWords"),
                lines.iter().any(|line| line.contains("marked"))
            ),
            (
                1,
                Some(json!(NOON + 2)),
                Some(json!(let_go::REWORDED)),
                Some(json!("the blue key")),
                false
            ),
            "an answer let go, never given, as (the asks standing, when the ask raised \
             again says he answered, why it could not be given, his words, whether a \
             line said a mark was taken off): {lines:?}"
        );
    }

    /// His answer the node took leaves with its want as that comes
    /// back under another id, raised again after his word: the ask
    /// raised again is the one record kept and served, bare, the one
    /// before leaves as answered and taken, and nothing is handed the
    /// node for a raising he never saw.
    #[test]
    fn an_answer_the_node_took_leaves_as_its_ask_is_raised_again_under_another_id() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(kept.answered("SKIFF", &answer, NOON + 2), "no answer kept");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let hidden = served(&mut kept, &asked, Heard::Without, NOON + 4);
        assert!(
            hidden.is_empty(),
            "an ask he answered was shown: {hidden:?}"
        );

        let again = raised(AGAIN, AT);
        let lines = kept.heard(std::slice::from_ref(&again), |_| Heard::Without, NOON + 9);
        let left =
            format!("agents: SKIFF's question at {AT} left: answered by the person and taken");
        assert_eq!(
            (
                kept.standing(vec![again.clone()]),
                kept.records().cloned().collect::<Vec<_>>(),
                lines.contains(&left),
                kept.to_give(NOON + 9).len()
            ),
            (vec![again.clone()], vec![again], true, 0),
            "the ask raised again was hidden or said answered, the one before stood on \
             beside it or left otherwise than as answered and taken, or his answer went \
             to a raising he never saw: {lines:?}"
        );
    }

    /// An answer still owed, never taken, is no mark and is left as
    /// it was: it is handed to the ask raised again that says the
    /// same, and one whose ask simply ended, none raised again, goes
    /// as words once its session has stood quiet, as before.
    #[test]
    fn an_answer_still_owed_is_left_as_it_was() {
        let owed = || {
            let mut asked = asks("SKIFF", AT, "aa");
            asked["asked"] = json!("Ship the fix?");
            let mut kept = Kept::default();
            let _ = served(&mut kept, &[asked], Heard::Unheard, NOON);
            let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
            let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
            assert!(kept.answered("SKIFF", &answer, NOON + 2), "no answer kept");
            kept
        };
        let mut kept = owed();
        let mut again = raised(AGAIN, AT);
        again["asked"] = json!("Ship the fix?");
        let lines = kept.heard(std::slice::from_ref(&again), |_| Heard::Without, NOON + 9);
        let given = kept.to_give(NOON + 9);
        assert_eq!(
            (
                given.len(),
                given.first().map(|give| give.ask["ask"].clone()),
                lines
            ),
            (1, Some(json!("answer")), Vec::<String>::new()),
            "an answer still owed wasn't handed to the ask raised again that says the same"
        );

        let mut ended = owed();
        let _ = served(&mut ended, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut ended, &[], Heard::Without, NOON + 31_000);
        assert!(
            words(&ended, NOON + 31_000).is_some_and(|said| said.contains("Ship the fix?")),
            "an answer kept for an ask that simply ended didn't go as words"
        );
    }
}
