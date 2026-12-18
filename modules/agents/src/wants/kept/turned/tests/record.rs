//! The cases of the record an answer leaves where its session
//! turned it back and no ask is kept to say so: when one is made,
//! and what it says.

use serde_json::{Value, json};

use super::super::super::tests::{AT, NOON, answered_unheard, asks, served};
use super::super::super::{Gave, Heard};
use super::parted::left_answered;
use super::{FIRST, WHY, making, marked, question, steered, went};
use crate::receipts;

/// The sentence a record says of an answer its session turned back,
/// written out so that it can't move unseen under what he reads.
const TURNED: &str = "its session turned the answer back";

/// What a record of SKIFF's question says, part by part: its kind
/// and key, whose ask it was to, when he answered, why that reached
/// nobody, when it was let go, the one word of that why's kind and
/// what he chose.
fn said(record: &Value) -> [Value; 8] {
    [
        "kind",
        "key",
        "address",
        "answeredAt",
        "answerRefused",
        "letGoAt",
        "answerRefusedBy",
        "answerLabel",
    ]
    .map(|part| record[part].clone())
}

/// Those parts as a record of his answer says them, given at
/// `answered`, let go at `let_go` and chosen by `label`: the
/// sentence of a turning back, and no word of its kind, a record's
/// row having one act, to clear it (DM2UB0, 2026-12-18).
fn record(answered: i64, let_go: i64, label: Value) -> [Value; 8] {
    let key = format!("answer-ungiven:agents:SKIFF:{}:{answered}", question());
    [
        json!("answer-ungiven"),
        json!(key),
        json!("SKIFF"),
        json!(answered),
        json!(TURNED),
        json!(let_go),
        Value::Null,
        label,
    ]
}

/// The daemon said an ask left as answered and taken, and its
/// session then turned that answer back: he believes it given, and
/// only a journal line knew otherwise (DM2UB0, 2026-12-18). A
/// record that asks nothing says it, of what was asked and when he
/// answered, the moment the talk of his answer names; it is made
/// once, and stands until he clears it.
#[test]
fn an_answer_turned_back_after_its_ask_left_stands_as_a_record() {
    let mut kept = left_answered();
    let talks = [went(FIRST, "failed", WHY)];
    let _ = making(&mut kept, &[], &talks, NOON + 6);
    let records = kept.ungiven().records();
    assert_eq!(
        records.iter().map(said).collect::<Vec<_>>(),
        [record(NOON + 1, NOON + 6, Value::Null)],
        "an answer turned back after its ask left made no record, or another"
    );
    let asked = &records[0]["ask"];
    assert_eq!(
        (&asked["wants"], &asked["since"], &asked["rings"]),
        (&json!("question"), &json!(AT), &Value::Null),
        "the record doesn't say what was asked, or rings"
    );
    let _ = making(&mut kept, &[], &talks, NOON + 7);
    assert_eq!(
        kept.ungiven().records().len(),
        1,
        "one receipt made a second record"
    );
}

/// Read in the very making its ask left, the turning back is said
/// by its session alone, the ask bearing no row: the same record.
#[test]
fn one_turned_back_as_its_ask_left_stands_as_a_record_too() {
    let (mut kept, _) = steered(FIRST);
    let talks = [went(FIRST, "failed", WHY)];
    let _ = making(&mut kept, &[], &talks, NOON + 5);
    assert_eq!(
        kept.ungiven()
            .records()
            .iter()
            .map(said)
            .collect::<Vec<_>>(),
        [record(NOON + 1, NOON + 5, Value::Null)],
        "an answer turned back as its ask left made no record, or another"
    );
}

/// An answer steered at once is kept by nobody, so the keep is told
/// what he answered as the node takes it and holds that in memory
/// for this alone: its record says what he chose, by its label, or
/// what he typed.
#[test]
fn what_he_answered_at_once_is_said_by_its_record() {
    let said_of = |answer: Value| {
        let (mut kept, _) = steered(FIRST);
        kept.gave("skiff", Some(FIRST), &answer);
        let _ = making(&mut kept, &[], &[], NOON + 5);
        let _ = making(&mut kept, &[], &[went(FIRST, "failed", WHY)], NOON + 6);
        kept.ungiven().records()
    };
    let chose = said_of(json!({"want": question(), "value": "yes"}));
    assert_eq!(
        chose.iter().map(said).collect::<Vec<_>>(),
        [record(NOON + 1, NOON + 6, json!("Yes"))],
        "what he chose at once isn't said by its record"
    );
    let typed = said_of(json!({"want": question(), "other": "the blue key"}));
    assert_eq!(
        (&typed[0]["answerWords"], &typed[0]["answerWordsCut"]),
        (&json!("the blue key"), &json!(false)),
        "what he typed at once isn't said by its record"
    );
}

/// Where the ask stands, its row bears the mark and says it, so no
/// record is made beside it.
#[test]
fn one_turned_back_while_its_ask_stands_makes_no_record() {
    let (kept, _) = marked();
    assert_eq!(
        kept.ungiven().records(),
        Vec::<Value>::new(),
        "an answer its ask stands marked to say made a record beside it"
    );
}

/// Unknown is not failed: one its session took, and one nothing was
/// said of in an hour, make no record.
#[test]
fn one_taken_and_one_nothing_is_said_of_make_no_record() {
    let mut kept = left_answered();
    let _ = making(&mut kept, &[], &[went(FIRST, "delivered", "")], NOON + 6);
    let mut silent = left_answered();
    let _ = making(&mut silent, &[], &[], NOON + 5 + 60 * 60 * 1000);
    assert_eq!(
        (kept.ungiven().records(), silent.ungiven().records()),
        (Vec::new(), Vec::new()),
        "an answer nothing said was turned back made a record"
    );
}

/// An answer kept and handed later is one the daemon holds, so its
/// record says when he gave it and what he chose, by its label.
#[test]
fn a_kept_answer_turned_back_after_its_ask_left_says_what_he_chose() {
    let asked = [asks("SKIFF", AT, "aa")];
    let mut kept = answered_unheard("aa");
    let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
    let _ = kept.given("SKIFF", &Gave::Took);
    let _ = making(&mut kept, &[], &[], NOON + 4);
    let talks = [went(&receipts::minted(NOON + 3), "failed", WHY)];
    let _ = making(&mut kept, &[], &talks, NOON + 5);
    assert_eq!(
        kept.ungiven()
            .records()
            .iter()
            .map(said)
            .collect::<Vec<_>>(),
        [record(NOON + 2, NOON + 5, json!("Yes"))],
        "a kept answer turned back after its ask left made no record, or another"
    );
}
