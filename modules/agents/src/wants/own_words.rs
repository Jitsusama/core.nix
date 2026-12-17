//! The answers a want offers that lists no choice and takes his own
//! words: none to pick, and a place to say what he would.
//!
//! A question a session closed its turn on offered nothing here, so
//! Joel could only answer it by going to its session and typing
//! (E6N55C, 2026-12-16: "an ask he can only answer by leaving the card
//! is the very thing the card is for"). Its session says it takes his
//! words by an `ask` of no choices that allows another answer; one
//! whose harness is older says no `ask` there, so nothing here sends
//! an answer a session would refuse (LNDDM0, 2026-12-16: "an older
//! harness says no `ask` on such a want").

use serde_json::{Value, json};

/// Whether `ask` is such a one: a list of no choices, and his own
/// words taken. Not one that lists a choice, read or not, so an ask
/// whose choices all failed to read offers nothing as before.
pub(super) fn takes(ask: &Value) -> bool {
    ask["choices"].as_array().is_some_and(Vec::is_empty) && ask["allowOther"] == true
}

/// What such a want offers, under the id its session knows it by: no
/// choices and his own words. None for any other ask.
///
/// Where its ask counts its raising it says the count as `ownRaised`,
/// for his words to name as the raising their row showed (`answer_of`
/// passes it on, and refuses no words for it). Never as `raised`, which
/// a listed ask says: the keep (kept.rs's `same`), the bell and his
/// row's hold (the shell's `WantRaisings.js` and `TalkAnswers.js`)
/// each take two of those for two asks, and a raising of such a line
/// moves where the line does not, so under that name it would ring
/// anew, let go what is kept of it and hold his Return back (VV0WMB's
/// and DM2UB0's rulings, 2026-12-17).
pub(super) fn offered(ask: &Value, want: &str) -> Option<Value> {
    takes(ask).then(|| {
        let mut offered = json!({"want": want, "choices": [], "own": true});
        if let Some(raised) = super::raising(&ask["raised"]) {
            offered["ownRaised"] = json!(raised);
        }
        offered
    })
}

/// Why an answer that picks a `value` is refused where what it is for
/// lists no choice (`offered`), none where it lists one or the answer
/// picks none: only his words answer such a want, and its session
/// would refuse a pick once the words were already gone.
pub(super) fn picked(offered: &Value, said: &Value, address: &str) -> Option<String> {
    let unlisted = offered["choices"].as_array().is_some_and(Vec::is_empty);
    let picks = said["value"]
        .as_str()
        .is_some_and(|value| !value.is_empty());
    (unlisted && picks).then(|| {
        format!("{address} offers no answers to choose from, so only Joel's own words answer it")
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::kept::{Heard, Kept};
    use super::super::{PutOff, answer_of, asks};

    /// A question with no choices that takes his words offers them from
    /// here; one that doesn't say so, or whose choices none could be
    /// read, offers nothing, as before. Who the want is and its sum are
    /// what they were with no `ask`, so no standing question rings anew
    /// or loses its putting off when the daemon starts to serve it
    /// (Y2YBTS, 2026-12-16: "the want's identity must not move").
    #[test]
    fn a_question_with_no_choices_offers_his_own_words_and_stays_the_want_it_was() {
        let bare = json!({"kind": "question", "said": "which trip?",
            "since": "2026-12-16T11:00:00.000Z"});
        let asking = |ask: Value| {
            let mut wants = bare.clone();
            wants["ask"] = ask;
            asks("SKIFF", &wants, (&PutOff::default(), 0))
        };
        let takes = asking(json!({"choices": [], "allowOther": true}));
        assert_eq!(
            takes["answers"],
            json!({"want": "question@2026-12-16T11:00:00.000Z", "choices": [], "own": true}),
            "it offers no choice and his own words, under its session's id for it"
        );
        assert_eq!(
            asking(json!({"choices": [], "allowOther": true, "raised": 3}))["answers"],
            json!({"want": "question@2026-12-16T11:00:00.000Z", "choices": [], "own": true,
                "ownRaised": 3}),
            "the count of its raising isn't served for his words to name, or is served \
             as `raised`, which the keep, the bell and his row's hold tell two asks by"
        );
        for none in [json!("3"), json!(0), json!(1.5)] {
            let ask = json!({"choices": [], "allowOther": true, "raised": none});
            assert_eq!(
                asking(ask)["answers"],
                takes["answers"],
                "{none} is no count"
            );
        }
        for ask in [
            json!({"choices": []}),
            json!({"choices": [], "allowOther": false}),
            json!({"choices": [{"label": "no value"}], "allowOther": true}),
            json!({"allowOther": true}),
        ] {
            assert_eq!(asking(ask.clone())["answers"], Value::Null, "{ask}");
        }
        let without = asks("SKIFF", &bare, (&PutOff::default(), 0));
        assert_eq!(
            (&takes["known"], &takes["sum"]),
            (&without["known"], &without["sum"]),
            "who it is and its sum are as they were with no ask"
        );
    }

    /// His words to such a question go to its session once, as his
    /// answer to the want it asks; no words, and a pick where nothing
    /// was listed, are refused here and nothing is sent (Y2YBTS,
    /// 2026-12-16: "empty words are refused at the daemon").
    #[test]
    fn his_words_answer_a_question_with_no_choices_and_nothing_else_does() {
        let wants = json!({"kind": "question", "said": "which trip?",
            "since": "2026-12-16T11:00:00.000Z",
            "ask": {"choices": [], "allowOther": true}});
        let mut record = asks("SKIFF", &wants, (&PutOff::default(), 0));
        record["address"] = json!("SKIFF");
        let answered = |fields: Value| {
            let mut said = json!({"ask": "answer", "address": "SKIFF"});
            for (part, value) in fields.as_object().into_iter().flatten() {
                said[part] = value.clone();
            }
            answer_of(&said, std::slice::from_ref(&record), 0)
        };
        assert_eq!(
            answered(json!({"other": " Yes, go with your choice: the first trip. "})),
            Some(Ok(json!({"ask": "steer", "address": "SKIFF", "steer": {
                "act": "answer", "want": "question@2026-12-16T11:00:00.000Z",
                "from": "joel", "at": "1970-01-01T00:00:00.000Z",
                "other": "Yes, go with your choice: the first trip."}}))),
            "his words go as his answer to the want its session asks, naming no raising"
        );
        for none in [json!({}), json!({"other": " \n "}), json!({"value": "yes"})] {
            assert!(
                matches!(answered(none.clone()), Some(Err(_))),
                "an answer of {none} wasn't refused"
            );
        }
    }

    /// His words name the raising their row showed and go on naming it,
    /// whatever its session's ask counts by then: which ask they answer
    /// is the session's to read, by the count beside what it asked, and
    /// words turned back here for a count that moved under an ask that
    /// did not were words of his lost (VV0WMB's ruling, 2026-12-17). A
    /// pick naming another raising than the one standing is refused as
    /// ever, and so is a count that is none.
    #[test]
    fn his_words_go_naming_the_raising_they_were_shown_whatever_stands_now() {
        let record = |ask: Value| {
            let wants = json!({"kind": "question", "said": "which trip?",
                "since": "2026-12-16T11:00:00.000Z", "ask": ask});
            let mut record = asks("SKIFF", &wants, (&PutOff::default(), 0));
            record["address"] = json!("SKIFF");
            record
        };
        let words_alone = record(json!({"choices": [], "allowOther": true, "raised": 3}));
        let beside_choices = record(json!({"choices": [{"value": "first"}],
            "allowOther": true, "raised": 3}));
        let named = |record: &Value, fields: Value| {
            let mut said = json!({"ask": "answer", "address": "SKIFF"});
            for (part, value) in fields.as_object().into_iter().flatten() {
                said[part] = value.clone();
            }
            answer_of(&said, std::slice::from_ref(record), 0)
                .map(|sent| sent.map(|ask| ask["steer"].get("raised").cloned()))
        };
        for record in [&words_alone, &beside_choices] {
            for (raised, goes) in [(json!(2), Some(json!(2))), (json!(3), Some(json!(3)))] {
                assert_eq!(
                    named(record, json!({"other": "the first", "raised": raised})),
                    Some(Ok(goes)),
                    "his words naming {raised} weren't steered naming it: {record}"
                );
            }
            assert_eq!(
                named(record, json!({"other": "the first"})),
                Some(Ok(None)),
                "his words naming no raising were steered naming one: {record}"
            );
            assert!(
                matches!(
                    named(record, json!({"other": "the first", "raised": "3"})),
                    Some(Err(_))
                ),
                "words naming a raising that's no count went on: {record}"
            );
        }
        assert_eq!(
            named(&beside_choices, json!({"value": "first", "raised": 2})),
            Some(Err("SKIFF asks something else now".to_owned())),
            "a pick naming a raising since replaced wasn't refused"
        );
    }

    /// The count served here is no part of which ask the keep holds his
    /// words for (DM2UB0's ruling, 2026-12-17): words kept for such a
    /// line while its session was unheard are handed when it says the
    /// line again under a later raising, as a session started again
    /// does, and the line he answered is shown no more. Unheard, it is
    /// served naming no raising, the keep's own offer of his words.
    #[test]
    fn words_kept_for_a_line_are_handed_when_it_is_said_again_under_a_later_raising() {
        const NOON: i64 = 1_797_336_000_000;
        let want = "question@2026-12-16T11:00:00.000Z";
        let said = |raised: u64| {
            let wants = json!({"kind": "question", "said": "which trip?",
                "since": "2026-12-16T11:00:00.000Z",
                "ask": {"choices": [], "allowOther": true, "raised": raised}});
            let mut record = asks("SKIFF", &wants, (&PutOff::default(), 0));
            record["address"] = json!("SKIFF");
            record
        };
        assert_eq!(said(3)["answers"]["ownRaised"], 3, "the line says no count");
        let mut kept = Kept::default();
        let _ = kept.heard(&[said(3)], |_| Heard::Without, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        assert_eq!(
            kept.standing(Vec::new())[0]["answers"],
            json!({"want": want, "choices": [], "own": true}),
            "unheard, the line wasn't served taking his words and naming no raising"
        );
        let words = json!({"want": want, "other": "the first trip"});
        assert!(
            kept.answered("SKIFF", &words, NOON + 2),
            "his words weren't kept"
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
            "his words were let go, shown again or not handed as the talk they are"
        );
    }
}
