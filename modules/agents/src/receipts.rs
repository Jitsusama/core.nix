//! What came of an answer of Joel's once its session read it: taken, or
//! refused, with why. The node says an answer was put the moment its steer
//! is written, before its session reads it, and a session refuses one to
//! an ask it has raised again since, or lowered. Until this, nothing came
//! back: the launcher went on saying the answer was sent (#9167's round).
//!
//! An answer's steer names a talk by an `id` its writer mints (the
//! harness's steer, as a typed talk's does), and its session writes how it
//! went as lines of that talk's record: `failed` with `why` where it took
//! nothing, else `delivered` and `replied`. Such a record holds no words
//! of his, so it's no talk the launcher lists (`talks::by_address` passes
//! over it) and no answer to read (`answered`); it's served beside its
//! session's talks as a receipt, `{ id, stage, why }`, its stage `failed`
//! or `taken`. Only an id beginning `answer-` is one, so a talk of
//! another kind that says nothing is never taken for an answer's.

use std::collections::HashMap;

use serde_json::{Value, json};

/// How an answer's talk id begins, which tells its record from a talk's.
pub const BEGINS: &str = "answer-";

/// The most letters an id holds, as the harness takes one.
const LONGEST: usize = 64;

/// How many receipts a session is served, the newest: as many as the
/// answers the launcher keeps of one (TalkAnswers.js's `KEPT`).
pub const KEPT: usize = 3;

/// An answer named a talk whose id the harness wouldn't take, or that
/// isn't an answer's.
#[derive(Debug, PartialEq, Eq)]
pub struct Unfit;

/// The talk id an answer names, its ask's `talk` (the ask's own `id` is
/// the one its reply is told by): none where it names none, as an answer
/// from a shell before this does, and `Unfit` where it names one the
/// harness wouldn't take or that isn't an answer's, so a writer's
/// mistake is refused rather than sent on to be dropped unsaid. The
/// harness takes a letter, digit, `_` or `-`, then up to 63 of those or
/// `.`.
pub fn id_of(said: &Value) -> Result<Option<&str>, Unfit> {
    if said.is_null() {
        return Ok(None);
    }
    let plain = |one: char| one.is_ascii_alphanumeric() || one == '_' || one == '-';
    said.as_str()
        .filter(|id| id.starts_with(BEGINS) && id.len() <= LONGEST)
        .filter(|id| id.chars().all(|one| plain(one) || one == '.'))
        .map(Some)
        .ok_or(Unfit)
}

/// When an answer was sent and which of that moment's it was, from its
/// id, `answer-<ms>-<n>`, so the newest are known without their lines.
fn sent(id: &str) -> (u64, u64) {
    let mut parts = id.strip_prefix(BEGINS).unwrap_or("").split('-');
    let mut number = || parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    (number(), number())
}

/// One talk record as a receipt, where it's an answer's and its session
/// has said how it went.
fn receipt_of(record: &Value) -> Option<Value> {
    let id = record["id"].as_str().filter(|id| id.starts_with(BEGINS))?;
    let lines = record["lines"].as_array()?;
    let failed = lines.iter().rfind(|line| line["stage"] == "failed");
    let taken = lines
        .iter()
        .any(|line| line["stage"] == "delivered" || line["stage"] == "replied");
    match (failed, taken) {
        (Some(line), _) => Some(json!({"id": id, "stage": "failed",
            "why": line["why"].as_str().unwrap_or("")})),
        (None, true) => Some(json!({"id": id, "stage": "taken", "why": ""})),
        (None, false) => None,
    }
}

/// Each session's receipts among the node's talk `records`, by its
/// address in capitals, the newest `KEPT`, newest first.
pub fn by_address<'a>(records: impl Iterator<Item = &'a Value>) -> HashMap<String, Vec<Value>> {
    let mut by: HashMap<String, Vec<Value>> = HashMap::new();
    for record in records {
        let (Some(address), Some(receipt)) = (record["address"].as_str(), receipt_of(record))
        else {
            continue;
        };
        by.entry(address.to_uppercase()).or_default().push(receipt);
    }
    for receipts in by.values_mut() {
        receipts.sort_by_key(|one| std::cmp::Reverse(sent(one["id"].as_str().unwrap_or(""))));
        receipts.truncate(KEPT);
    }
    by
}

/// The served talks' `records` (`inboxes::records`), each with its
/// session's receipts, and a record of receipts alone, keyed and placed
/// as theirs are (`key_of`), for a session with no talk to show.
pub fn joined<S: std::hash::BuildHasher>(
    mut records: Vec<Value>,
    receipts: &HashMap<String, Vec<Value>, S>,
    key_of: &dyn Fn(&str) -> Value,
) -> Vec<Value> {
    let mut left: Vec<&String> = receipts.keys().collect();
    for record in &mut records {
        let address = record["address"].as_str().unwrap_or("").to_owned();
        if let Some(theirs) = receipts.get(&address) {
            record["receipts"] = json!(theirs);
            left.retain(|one| **one != address);
        }
    }
    left.sort();
    for address in left {
        let mut record = key_of(address);
        record["talks"] = json!([]);
        record["receipts"] = json!(receipts[address]);
        records.push(record);
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(address: &str, id: &str, lines: &Value) -> Value {
        json!({"address": address, "id": id, "lines": lines})
    }

    #[test]
    fn an_answer_names_a_talk_only_by_an_id_the_harness_takes() {
        let named = [
            (json!(null), Ok(None)),
            (
                json!("answer-1796800000000-1"),
                Ok(Some("answer-1796800000000-1")),
            ),
            (json!("answer-a.b_c"), Ok(Some("answer-a.b_c"))),
            (json!("talk-1796800000000-1"), Err(Unfit)),
            (json!("answer-a/b"), Err(Unfit)),
            (json!("answer-a b"), Err(Unfit)),
            (json!(7), Err(Unfit)),
            (json!(""), Err(Unfit)),
            (json!(format!("answer-{}", "a".repeat(58))), Err(Unfit)),
        ];
        for (said, meant) in named {
            assert_eq!(id_of(&said), meant, "an answer naming {said} as its talk");
        }
        let longest = format!("answer-{}", "a".repeat(57));
        assert_eq!(
            id_of(&json!(longest)),
            Ok(Some(longest.as_str())),
            "one of 64 letters is the longest taken"
        );
    }

    #[test]
    fn a_session_is_served_how_its_newest_answers_went() {
        let failed = json!([{"stage": "failed", "why": "nothing here waits for it",
            "at": "2026-12-09T15:00:00.000Z"}]);
        let taken = json!([{"stage": "delivered", "session": "s-1", "text": ""},
            {"stage": "replied", "text": "Taken: this session has the answer."}]);
        // A talk said both ways took nothing: a refusal is never read as taken.
        let both = json!([{"stage": "delivered", "session": "s-1", "text": ""},
            {"stage": "failed", "why": "nothing here waits for it"}]);
        let records = [
            record("skiff", "answer-5-1", &failed),
            record("SKIFF", "answer-7-2", &taken),
            record("SKIFF", "answer-7-10", &taken),
            record("SKIFF", "answer-6-1", &both),
            record("SKIFF", "answer-9-1", &json!([])),
            record("SKIFF", "talk-8-1", &failed),
            record("REEF", "answer-1-1", &json!([{"stage": "reading"}])),
        ];
        let by = by_address(records.iter());
        assert_eq!(
            by.keys().collect::<Vec<_>>(),
            vec!["SKIFF"],
            "a session with nothing said of an answer's talk has no receipt"
        );
        assert_eq!(
            json!(by["SKIFF"]),
            json!([
                {"id": "answer-7-10", "stage": "taken", "why": ""},
                {"id": "answer-7-2", "stage": "taken", "why": ""},
                {"id": "answer-6-1", "stage": "failed", "why": "nothing here waits for it"},
            ]),
            "the newest three by when they were sent, a talk's record never one, nor one \
             with no line of how it went"
        );
    }

    #[test]
    fn receipts_ride_their_sessions_talks_or_a_record_of_their_own() {
        let key_of = |address: &str| {
            json!({"key": format!("talks:agents:{address}"),
            "kind": "talks", "address": address})
        };
        let receipts: HashMap<String, Vec<Value>> = [
            ("SKIFF".to_owned(), vec![json!({"id": "answer-1-1"})]),
            ("REEF".to_owned(), vec![json!({"id": "answer-2-1"})]),
        ]
        .into();
        let talks = vec![
            json!({"key": "talks:agents:SKIFF", "kind": "talks", "address": "SKIFF",
                "talks": [{"id": "talk-1"}]}),
            json!({"key": "talks:agents:WHARF", "kind": "talks", "address": "WHARF",
                "talks": []}),
        ];
        assert_eq!(
            json!(joined(talks, &receipts, &key_of)),
            json!([
                {"key": "talks:agents:SKIFF", "kind": "talks", "address": "SKIFF",
                    "talks": [{"id": "talk-1"}], "receipts": [{"id": "answer-1-1"}]},
                {"key": "talks:agents:WHARF", "kind": "talks", "address": "WHARF",
                    "talks": []},
                {"key": "talks:agents:REEF", "kind": "talks", "address": "REEF",
                    "talks": [], "receipts": [{"id": "answer-2-1"}]},
            ]),
            "a session's receipts beside its talks, one with none left as it was, and one \
             with receipts alone given a record"
        );
    }
}
