//! Which raising an ask is, said beside it where it offers no answers.
//!
//! The count of an ask's raising was served only among the answers it
//! offers (`answers.raised`), so an ask that offers none here said no
//! count at all, though its session counts every one: an approval of
//! a session this machine only hears of, an ask of such a session
//! whose pick doesn't cross, and an ask that lists no choice that can
//! be read. A want keeps its id through every ask of its kind raised
//! while another stands, so the count alone tells one ask from the
//! next, and the shell's bell, which is rung once for an ask, took an
//! answerless ask that came in a counted one's place for that one
//! said again, and one served bare and then with its answers for two
//! (SC06B8's finding, 2026-12-18).
//!
//! So such an ask says its count beside what it offers, as
//! `bareRaised`: the very number `answers.raised` would say were its
//! choices served, there only where its `answers` are none. It is for
//! the bell's ear alone (DM2UB0's ruling, 2026-12-18). Who the ask is
//! and what it sums to don't move for it, so nothing the person put
//! off comes back, and the keep reads it nowhere (kept.rs's `same`):
//! what makes an ask another ask at the person's side is what it
//! asks, never how many times its session raised it. What is kept of
//! an ask bears the count it was last made with, whole, through a
//! start of the daemon and while its session is unheard, so no start
//! reads as a raising.
//!
//! A line that takes only the person's words says none here, as it
//! says `ownRaised` and never `raised` where its words are served
//! (`own_words.rs`): a raising of such a line moves where the line
//! does not. Nor does the mark a session leaves for a panel that went
//! unanswered (unanswered.rs), which says no ask and so no count.

use serde_json::{Value, json};

/// The word such an ask says its count by.
const WORD: &str = "bareRaised";

/// Says on `record`, what is served of `wants`, which raising it is,
/// where the record offers no answers and its session's ask counts
/// one (`raising`); nothing for an ask that takes only the person's
/// words, and nothing on a record that offers answers, which says
/// its count among them. Asked again once what a record offers is
/// taken from it, as for a session this machine only hears of
/// (relayed.rs's `served`).
pub(super) fn said(record: &mut Value, wants: &Value) {
    let ask = &wants["ask"];
    if !record["answers"].is_null() || super::own_words::takes(ask) {
        return;
    }
    if let Some(raised) = super::raising(&ask["raised"]) {
        record[WORD] = json!(raised);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{Value, json};

    use super::super::kept::{FILE, Heard, Kept};
    use super::super::{PutOff, answer_of, asks, records};
    use crate::joels::JoelCan;
    use crate::session::Session;

    /// When each ask in these cases began, and noon that day in
    /// milliseconds.
    const SINCE: &str = "2026-12-18T11:00:00.000Z";
    const NOON: i64 = 1_797_595_200_000;

    /// What is served of a yes SKIFF asks here, saying `ask`.
    fn yes(ask: &Value) -> Value {
        let mut wants = json!({"kind": "approval", "said": "Run the tide tables?",
            "since": SINCE});
        if !ask.is_null() {
            wants["ask"] = ask.clone();
        }
        let mut record = asks("SKIFF", &wants, (&PutOff::default(), 0));
        record["address"] = json!("SKIFF");
        record
    }

    /// A session as the node lists the row of a stub: running, on
    /// kestrel, leading with `wants`, a pick crossing to it or not.
    fn stub(wants: &Value, crosses: &Value) -> Value {
        json!({"standing": "running", "here": false, "machine": "kestrel",
            "picks_cross": crosses,
            "presence": {"addresses": ["SKIFF"], "title": "Sounding the Bar",
                "relayedFrom": "kestrel", "wants": wants}})
    }

    /// The want records served of `sessions`.
    fn served(sessions: &[Value]) -> Vec<Value> {
        let sessions: Vec<Session> = sessions.iter().map(Session).collect();
        records(&sessions, &JoelCan::default(), (&PutOff::default(), 0))
    }

    /// A question of two choices at its fourth raising.
    fn question() -> Value {
        json!({"kind": "question", "said": "which tide?", "since": SINCE,
            "ask": {"choices": [{"value": "neap"}, {"value": "spring"}], "raised": 4}})
    }

    /// An ask here that offers no answers says which raising it is
    /// beside them: one that lists no choice, and one whose choices
    /// none could be read. Served with no count, an answerless ask
    /// that took a counted one's place under one start read to the
    /// bell as that one said again. A count that is none says none.
    #[test]
    fn an_ask_that_offers_no_answers_says_which_raising_it_is() {
        for ask in [
            json!({"choices": [], "raised": 7}),
            json!({"choices": [], "allowOther": false, "raised": 7}),
            json!({"choices": [{"label": "no value"}], "allowOther": true, "raised": 7}),
        ] {
            let record = yes(&ask);
            assert_eq!(
                (&record["answers"], &record["bareRaised"]),
                (&Value::Null, &json!(7)),
                "{ask} offers an answer, or doesn't say which raising it is beside none"
            );
        }
        for none in [json!("7"), json!(0), json!(1.5), Value::Null] {
            let record = yes(&json!({"choices": [], "raised": none}));
            assert_eq!(record.get("bareRaised"), None, "{none} is no count");
        }
        assert_eq!(
            yes(&Value::Null).get("bareRaised"),
            None,
            "an ask whose session says no ask said a count"
        );
    }

    /// The count moves nothing else an answerless ask says: who it is,
    /// its sum and whether it rings are as they were, at one raising
    /// and the next, so nothing the person put off comes back and the
    /// keep, which tells an ask by its sum, holds the two for one.
    #[test]
    fn the_count_beside_an_answerless_ask_moves_nothing_else_it_says() {
        let bare = yes(&json!({"choices": []}));
        for raised in [7, 8] {
            let mut counted = yes(&json!({"choices": [], "raised": raised}));
            let said = counted.as_object_mut().expect("a record");
            assert_eq!(
                said.remove("bareRaised"),
                Some(json!(raised)),
                "the ask at raising {raised} says no count"
            );
            assert_eq!(counted, bare, "raising {raised} moved more than the count");
        }
    }

    /// An ask that offers answers says its count among them and never
    /// beside them, and a line that takes only the person's words
    /// says `ownRaised` there and nothing beside: two counts on one
    /// ask would be two readings of which it is.
    #[test]
    fn an_ask_that_offers_answers_says_no_count_beside_them() {
        let listed = yes(&json!({"choices": [{"value": "yes"}], "raised": 7}));
        assert_eq!(
            (&listed["answers"]["raised"], listed.get("bareRaised")),
            (&json!(7), None),
            "an ask that lists a choice says its count elsewhere than among its answers"
        );
        let words = yes(&json!({"choices": [], "allowOther": true, "raised": 7}));
        assert_eq!(
            (&words["answers"]["ownRaised"], words.get("bareRaised")),
            (&json!(7), None),
            "a line that takes only the person's words says a count beside them"
        );
    }

    /// A thing a session asks beside its first says its count the
    /// same way, on its own entry: each is rung for by itself.
    #[test]
    fn a_thing_asked_beside_the_first_says_its_raising_too() {
        let beside = json!({"kind": "approval", "said": "Run the tide tables?",
            "since": "2026-12-18T11:05:00.000Z", "forPerson": true,
            "ask": {"choices": [], "raised": 9}});
        let session = json!({"standing": "running", "presence": {"addresses": ["SKIFF"],
            "title": "Sounding the Bar", "wants": question(), "wanting": [beside]}});
        let made = served(&[session]);
        assert_eq!(
            (made[0].get("bareRaised"), &made[0]["also"][0]["bareRaised"]),
            (None, &json!(9)),
            "the first, which offers answers, says a count beside them, or the thing \
             beside it, which offers none, says none"
        );
    }

    /// A yes asked by a session this machine only hears of offers
    /// nothing here, a yes being given on the machine that asks it,
    /// and says which raising it is beside that: every such session's
    /// approval said no count, so one raised in another's place under
    /// one start rang no bell.
    #[test]
    fn a_yes_asked_on_another_machine_says_which_raising_it_is() {
        let yes = json!({"kind": "approval", "said": "Run it", "since": SINCE,
            "ask": {"choices": [{"value": "yes"}, {"value": "no"}], "raised": 5}});
        let made = served(&[stub(&yes, &json!(true))]);
        assert_eq!(
            (
                &made[0]["answers"],
                &made[0]["bareRaised"],
                &made[0]["relayedFrom"]
            ),
            (&Value::Null, &json!(5), &json!("kestrel")),
            "a yes asked on another machine offers an answer here, or doesn't say which \
             raising it is"
        );
    }

    /// An ask of another machine's session whose pick doesn't cross
    /// says which raising it is beside the nothing it offers: where
    /// the node says no pick crosses, says nothing of it, or a choice
    /// bids of a post in the person's name. The count is the one its
    /// answers say once a pick does cross, so the ask served bare and
    /// then with its answers is one ask to whoever reads both, and one
    /// whose pick crosses says it among its answers alone. A line of
    /// such a session that takes only the person's words says none.
    #[test]
    fn an_ask_whose_pick_does_not_cross_says_which_raising_it_is() {
        for crosses in [json!(false), Value::Null] {
            let made = served(&[stub(&question(), &crosses)]);
            assert_eq!(
                (&made[0]["answers"], &made[0]["bareRaised"]),
                (&Value::Null, &json!(4)),
                "a row whose node says {crosses} of a pick crossing offers an answer, or \
                 doesn't say which raising it is"
            );
        }
        let mut bids = question();
        bids["ask"]["choices"][0]["bid"] = json!({"change": "core#1", "mode": "post"});
        let made = served(&[stub(&bids, &json!(true))]);
        assert_eq!(
            (&made[0]["answers"], &made[0]["bareRaised"]),
            (&Value::Null, &json!(4)),
            "an ask whose choice bids offers an answer here, or doesn't say which \
             raising it is"
        );
        let made = served(&[stub(&question(), &json!(true))]);
        assert_eq!(
            (&made[0]["answers"]["raised"], made[0].get("bareRaised")),
            (&json!(4), None),
            "an ask whose pick crosses says another count than the one it said bare, \
             or says one beside its answers"
        );
        let words = json!({"kind": "question", "said": "which trip?", "since": SINCE,
            "ask": {"choices": [], "allowOther": true, "raised": 4}});
        let made = served(&[stub(&words, &json!(true))]);
        assert_eq!(
            (&made[0]["answers"], made[0].get("bareRaised")),
            (&Value::Null, None),
            "a line of another machine's session that takes only the person's words \
             says a count"
        );
    }

    /// What is kept of an answerless ask bears the count it was last
    /// made with, whole: while its session is unheard, and read back
    /// by a daemon started since, so no start reads as a raising. An
    /// unheard question served taking the person's words keeps it
    /// beside the answers laid over it (DM2UB0's ruling, 2026-12-18).
    #[test]
    fn what_is_kept_of_an_answerless_ask_bears_its_count_through_a_start() {
        let folder = std::env::temp_dir().join(format!("wants-bare-{}", std::process::id()));
        let path = folder.join(FILE);
        let wants = json!({"kind": "question", "said": "which trip?", "since": SINCE,
            "ask": {"choices": [], "raised": 7}});
        let mut made = asks("SKIFF", &wants, (&PutOff::default(), 0));
        made["address"] = json!("SKIFF");
        let mut kept = Kept::default();
        let _ = kept.heard(std::slice::from_ref(&made), |_| Heard::Without, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let (read, lines) = Kept::read(&path);
        assert!(lines.is_empty(), "the file was read with lines: {lines:?}");
        for (kept, when) in [(&kept, "before a start"), (&read, "after one")] {
            let stood = kept.standing(Vec::new());
            assert_eq!(
                (&stood[0]["bareRaised"], &stood[0]["answers"]),
                (
                    &json!(7),
                    &json!({"want": format!("question@{SINCE}"), "choices": [], "own": true})
                ),
                "{when}, the unheard ask doesn't say the count it was made with, or \
                 doesn't take the person's words"
            );
        }
        let _ = fs::remove_dir_all(&folder);
    }

    /// The keep reads the count nowhere (DM2UB0's ruling, 2026-12-18):
    /// what makes an ask another ask at the person's side is what it
    /// asks. Words kept for an answerless question while its session
    /// was unheard are handed when it says that question again at a
    /// later raising, as a session started again does, and not let go
    /// as words to another ask.
    #[test]
    fn the_keep_holds_two_raisings_of_an_answerless_ask_for_one_ask() {
        let said = |raised: u64| {
            let wants = json!({"kind": "question", "said": "which trip?", "since": SINCE,
                "ask": {"choices": [], "raised": raised}});
            let mut record = asks("SKIFF", &wants, (&PutOff::default(), 0));
            record["address"] = json!("SKIFF");
            record
        };
        let mut kept = Kept::default();
        let _ = kept.heard(&[said(3)], |_| Heard::Without, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        let words = json!({"want": format!("question@{SINCE}"), "other": "the first trip"});
        assert!(
            kept.answered("SKIFF", &words, NOON + 2),
            "the person's words weren't kept"
        );
        let lines = kept.heard(&[said(4)], |_| Heard::Without, NOON + 1_000);
        let handed: Vec<Value> = kept
            .to_give(NOON + 1_000)
            .into_iter()
            .map(|give| give.ask)
            .collect();
        assert_eq!(
            (lines, kept.standing(vec![said(4)]), handed),
            (
                Vec::new(),
                Vec::new(),
                vec![
                    json!({"ask": "talk", "address": "SKIFF", "text": "the first trip",
                    "at": crate::clock::text_of(NOON + 2)})
                ]
            ),
            "words kept for an answerless ask were let go, shown again or not handed \
             once it was said again at a later raising"
        );
    }

    /// No answer is steered by the count said bare: an ask that
    /// offers nothing here is answered in its session's window, and a
    /// press naming it is refused as before.
    #[test]
    fn an_ask_that_says_its_count_bare_takes_no_answer_here() {
        let record = yes(&json!({"choices": [], "raised": 7}));
        let said = json!({"ask": "answer", "address": "SKIFF", "value": "yes", "raised": 7});
        assert_eq!(
            answer_of(&said, std::slice::from_ref(&record), 0),
            Some(Err("SKIFF asks Joel nothing he can answer here".to_owned())),
            "an answer to an ask that offers none was sent"
        );
    }
}
