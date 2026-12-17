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
/// choices and his own words. None for any other ask. It names no
/// raising: its session finds the want by that id alone (LNDDM0,
/// 2026-12-16), and a count here would make it another raising to
/// what is kept of it (kept.rs's `same`).
pub(super) fn offered(ask: &Value, want: &str) -> Option<Value> {
    takes(ask).then(|| json!({"want": want, "choices": [], "own": true}))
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
            takes["answers"],
            "and names no raising, its session finding the want by that id alone"
        );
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
}
