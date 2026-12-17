//! An answer of the person's that its session turned back: the mark
//! an ask bears of it.

use serde_json::Value;

use super::Kept;

/// What ties an ask kept to the answers handed for it, and the mark
/// of one turned back.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Tie;

impl Tie {
    /// Takes that the node took an answer steered at once, which
    /// named `talk`.
    pub(super) fn answered(&mut self, talk: Option<&str>) {
        let _ = (self, talk);
    }
}

/// The turnings back read at this making and not said yet.
#[derive(Clone, Debug, Default)]
pub(super) struct Unsaid;

impl PartialEq for Unsaid {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Kept {
    /// Reads how each answer went among the node's talk `records`
    /// at `now_ms`.
    pub fn turned_back<'a>(&mut self, records: impl Iterator<Item = &'a Value>, now_ms: i64) {
        let _ = (records.count(), now_ms, &self.unsaid);
    }

    /// The journal's lines of what `turned_back` read.
    #[must_use = "its lines are the journal's"]
    pub fn turned_said(&mut self) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, answered_unheard, asks, served, started_again};
    use super::super::{Gave, Heard, Kept};
    use crate::receipts;

    /// Two answers as the launcher names their talks.
    const FIRST: &str = "answer-1797336000001-1";
    const SECOND: &str = "answer-1797336000009-2";

    /// Why a session took nothing of one, eighteen letters.
    const WHY: &str = "raised again since";

    /// The want SKIFF's question goes by.
    fn question() -> String {
        format!("question@{AT}")
    }

    /// The node's record of the talk `id` names, SKIFF's session
    /// having said `stage` of it, and `why`.
    fn went(id: &str, stage: &str, why: &str) -> Value {
        json!({"address": "skiff", "id": id, "lines": [{"stage": stage, "why": why}]})
    }

    /// SKIFF asking while it is heard, his answer steered at once
    /// under `talk` and taken by the node; and what it asks.
    fn steered(talk: &str) -> (Kept, [Value; 1]) {
        let made = [asks("SKIFF", AT, "aa")];
        let mut kept = Kept::default();
        let _ = served(&mut kept, &made, Heard::Without, NOON);
        kept.took("SKIFF", &question(), Some(talk));
        (kept, made)
    }

    /// One making of the rows at `now_ms`, SKIFF asking `made` and
    /// the node's talks being `talks`: what is served and the
    /// journal's lines, the receipts read before any leaving is said.
    fn making(
        kept: &mut Kept,
        made: &[Value],
        talks: &[Value],
        now_ms: i64,
    ) -> (Vec<Value>, Vec<String>) {
        kept.turned_back(talks.iter(), now_ms);
        let mut lines = kept.heard(made, |_| Heard::Without, now_ms);
        lines.extend(kept.turned_said());
        (kept.standing(made.to_vec()), lines)
    }

    /// SKIFF's ask marked once, his answer under `FIRST` turned back
    /// and read five milliseconds past noon.
    fn marked() -> (Kept, [Value; 1]) {
        let (mut kept, made) = steered(FIRST);
        let _ = making(&mut kept, &made, &[went(FIRST, "failed", WHY)], NOON + 5);
        (kept, made)
    }

    /// His answer kept for SKIFF unheard, handed at its return three
    /// milliseconds past noon and taken by the node, then handed
    /// again and taken two on, its session having gone and come
    /// back; and what it asks.
    fn handed_twice() -> (Kept, [Value; 1]) {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        let _ = kept.given("SKIFF", &Gave::Took);
        (kept, asked)
    }

    /// The node says an answer was put the moment its steer is
    /// written, and its session may still take nothing of it: one
    /// raised again since, say. Only the launcher's memory said so,
    /// and it forgot at a restart, so a row he had answered stood
    /// there as if he never had (DM2UB0, 2026-12-17). The ask bears
    /// it now: when, why and how many times, said once in the journal
    /// without the session's own letters, and it leaves as one its
    /// session asks no more, never as answered.
    #[test]
    fn an_answer_its_session_turned_back_marks_its_ask_and_is_said_once() {
        let (mut kept, made) = steered(FIRST);
        let talks = [went(FIRST, "failed", WHY)];
        let (rows, lines) = making(&mut kept, &made, &talks, NOON + 5);
        assert_eq!(
            lines,
            [format!(
                "agents: SKIFF's question at {AT} had the person's answer turned back: 18 \
                 letters of why"
            )],
            "an answer its session turned back was said otherwise, or not at all"
        );
        assert_eq!(
            rows[0]["turnedBack"],
            json!({"at": NOON + 5, "why": WHY, "times": 1}),
            "the ask doesn't say his answer was turned back"
        );
        let (rows, lines) = making(&mut kept, &made, &talks, NOON + 6);
        assert_eq!(
            (lines, &rows[0]["turnedBack"]),
            (Vec::new(), &json!({"at": NOON + 5, "why": WHY, "times": 1})),
            "one receipt read again was said again, or counted again"
        );
        let (rows, lines) = making(&mut kept, &[], &talks, NOON + 7);
        assert_eq!(
            (rows, lines),
            (
                Vec::new(),
                vec![format!(
                    "agents: SKIFF's question at {AT} left: its session asks it no more"
                )]
            ),
            "an ask whose answer was turned back left as answered, or said more than that"
        );
    }

    /// Each answer turned back is counted once, by its talk: the mark
    /// keeps when the first was, and says the newest why. A session
    /// that gives no why is said to give none.
    #[test]
    fn a_second_answer_turned_back_raises_the_count_and_keeps_when_the_first_was() {
        let (mut kept, made) = marked();
        kept.took("SKIFF", &question(), Some(SECOND));
        let talks = [went(FIRST, "failed", WHY), went(SECOND, "failed", " ")];
        let (rows, lines) = making(&mut kept, &made, &talks, NOON + 9);
        assert_eq!(
            lines,
            [format!(
                "agents: SKIFF's question at {AT} had the person's answer turned back again, \
                 2 times: no why given"
            )],
            "a second answer turned back was said as the first, or not at all"
        );
        assert_eq!(
            rows[0]["turnedBack"],
            json!({"at": NOON + 5, "why": "", "times": 2}),
            "the mark doesn't count the second, or moved when the first was"
        );
    }

    /// The mark is kept in the file, with the talk last counted, so a
    /// daemon started again serves it as it stood and counts the same
    /// receipt no second time.
    #[test]
    fn a_mark_is_read_back_as_it_was_written_and_counts_no_receipt_twice() {
        let (mut kept, made) = marked();
        let (mut read, lines, written) = started_again(&mut kept, "agents-turned-back");
        assert_eq!(
            (&written["talk"], &written["turned"]),
            (
                &json!(FIRST),
                &json!({"at": NOON + 5, "why": WHY, "times": 1, "last": FIRST})
            ),
            "the file doesn't keep the talk tied to the ask, or its mark"
        );
        let talks = [went(FIRST, "failed", WHY)];
        let (rows, said) = making(&mut read, &made, &talks, NOON + 60_000);
        assert_eq!(
            (lines, said, &rows[0]["turnedBack"]),
            (
                Vec::new(),
                Vec::new(),
                &json!({"at": NOON + 5, "why": WHY, "times": 1})
            ),
            "a start said a line of a mark, counted its receipt again, or lost the mark"
        );
    }

    /// The mark is the ask's, not one raising's: raised again since
    /// is the very reason a session turns an answer back, so it stays
    /// through a new count. An ask that says otherwise, or goes by
    /// another id, is another ask, which no answer of his was turned
    /// back from.
    #[test]
    fn a_mark_stays_through_a_new_raising_and_goes_where_the_ask_says_otherwise() {
        let talks = [went(FIRST, "failed", WHY)];
        let shown = |now: Value| {
            let (mut kept, _) = marked();
            let (rows, _) = making(&mut kept, &[now], &talks, NOON + 6);
            rows[0]["turnedBack"]["times"].clone()
        };
        let mut again = asks("SKIFF", AT, "aa");
        again["answers"]["raised"] = json!(2);
        let later = asks("SKIFF", "2026-12-15T12:05:00.000Z", "aa");
        assert_eq!(
            [again, asks("SKIFF", AT, "bb"), later].map(shown),
            [json!(1), Value::Null, Value::Null],
            "how many times the ask says his answer was turned back, once it is raised \
             again, says otherwise, and goes by another id"
        );
    }

    /// Once a later answer of his to that ask is taken by its
    /// session, nothing of his is turned back any more, and the mark
    /// goes, from the file too.
    #[test]
    fn a_later_answer_its_session_took_takes_the_mark_off() {
        let (mut kept, made) = marked();
        let before = kept.standing(made.to_vec())[0]["turnedBack"]["times"].clone();
        kept.took("SKIFF", &question(), Some(SECOND));
        let talks = [went(FIRST, "failed", WHY), went(SECOND, "delivered", "")];
        let (rows, lines) = making(&mut kept, &made, &talks, NOON + 9);
        let (_, _, written) = started_again(&mut kept, "agents-turned-back-taken");
        assert_eq!(
            (before, lines, &rows[0]["turnedBack"], &written["turned"]),
            (json!(1), Vec::new(), &Value::Null, &Value::Null),
            "how many times the ask said his answer was turned back, and what it says, \
             serves and keeps once its session took a later answer of his"
        );
    }

    /// An answer kept and handed later named no talk, so its session
    /// wrote no receipt and a turning back of it could not be known.
    /// It names one of the daemon's own minting, new at each
    /// handing: a talk reads failed for good by any line, so one id
    /// handed twice would read the second by the first.
    #[test]
    fn an_answer_kept_names_a_talk_of_the_daemons_own_at_each_handing() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let first = kept.to_give(NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        let second = kept.to_give(NOON + 5);
        assert_eq!(
            [&first[0].ask["talk"], &second[0].ask["talk"]],
            [
                &json!(receipts::minted(NOON + 3)),
                &json!(receipts::minted(NOON + 5))
            ],
            "an answer kept was handed naming no talk, or one talk twice"
        );
    }

    /// An answer handed twice, the second refused because its session
    /// had the first, is no turning back: nothing is marked and
    /// nothing said. Where the first was never taken by its session,
    /// the second's refusal is one.
    #[test]
    fn a_later_handing_refused_once_an_earlier_was_taken_is_no_turning_back() {
        let (first, second) = (receipts::minted(NOON + 3), receipts::minted(NOON + 5));
        let read = |talks: &[Value]| {
            let (mut kept, asked) = handed_twice();
            let (_, lines) = making(&mut kept, &asked, talks, NOON + 6);
            let (_, _, written) = started_again(&mut kept, "agents-turned-back-twice");
            (lines, written["turned"]["times"].clone())
        };
        let took = went(&first, "delivered", "");
        let refused = went(&second, "failed", "answered already");
        assert_eq!(
            read(&[took, refused.clone()]),
            (Vec::new(), Value::Null),
            "a second handing refused for the first having been taken read as a turning back"
        );
        assert_eq!(
            read(&[refused]),
            (
                vec![format!(
                    "agents: SKIFF's question at {AT} had the person's answer turned back: \
                     16 letters of why"
                )],
                json!(1)
            ),
            "a kept answer its session turned back, no earlier handing taken, wasn't marked"
        );
    }

    /// A session that lowered its ask as it turned his answer back
    /// has no row to mark, and his answer still reached nobody: one
    /// line says so, by the session alone, and the ask leaves as one
    /// its session asks no more, his answer steered at once or kept
    /// and handed later.
    #[test]
    fn an_answer_turned_back_to_an_ask_asked_no_more_is_said_in_one_line() {
        let left = vec![
            format!("agents: SKIFF's question at {AT} left: its session asks it no more"),
            "agents: SKIFF turned back an answer of the person's to an ask it asks no more: \
             18 letters of why"
                .to_owned(),
        ];
        let (mut kept, _) = steered(FIRST);
        let (rows, lines) = making(&mut kept, &[], &[went(FIRST, "failed", WHY)], NOON + 5);
        assert_eq!(
            (rows, lines),
            (Vec::new(), left.clone()),
            "an answer steered at once and turned back to an ask lowered"
        );
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let talks = [went(&receipts::minted(NOON + 3), "failed", WHY)];
        let (rows, lines) = making(&mut kept, &[], &talks, NOON + 4);
        assert_eq!(
            (rows, lines),
            (Vec::new(), left),
            "an answer kept, handed later and turned back to an ask lowered"
        );
    }
}
