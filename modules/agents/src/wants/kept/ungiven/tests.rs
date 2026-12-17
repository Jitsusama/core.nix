//! The cases of an answer that reached nobody: each let-go that
//! leaves no ask makes a record of its own, and what that record
//! says.

use serde_json::{Value, json};

use super::super::tests::{AT, NOON, asks, served};
use super::super::{AT_MOST, Gave, Heard, Kept, WORDS_AGAIN_MS, YES_STANDS_MS, unreached};
use super::*;

/// SKIFF's ask of `kind`, as wants.rs makes it of a session named
/// and saying a line.
fn asked(kind: &str) -> Value {
    let mut asked = asks("SKIFF", AT, "aa");
    asked["wants"] = json!(kind);
    asked["title"] = json!("Mend the Keel");
    asked["asked"] = json!("Run the deploy?");
    asked
}

/// SKIFF's ask `record` kept, its session gone unheard and `answer`
/// to it kept two milliseconds past noon.
fn answered(record: &Value, mut answer: Value) -> Kept {
    let kind = record["wants"].as_str().unwrap_or("");
    answer["want"] = json!(format!("{kind}@{AT}"));
    let mut kept = Kept::default();
    let _ = served(
        &mut kept,
        std::slice::from_ref(record),
        Heard::Unheard,
        NOON,
    );
    let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
    assert!(
        kept.answered("SKIFF", &answer, NOON + 2),
        "his answer wasn't kept"
    );
    kept
}

/// The record served of his answer to SKIFF's `ask`, given two
/// milliseconds past noon and let go at `let_go` for `why`, saying
/// under `said` what he answered.
fn record(ask: &Value, why: &str, let_go: i64, said: (&str, &str)) -> Value {
    let mut ask = ask.clone();
    // Nothing of such a record rings, the ask it bears least of all.
    let _ = ask.as_object_mut().map(|fields| fields.remove("rings"));
    let want = format!("{}@{AT}", ask["wants"].as_str().unwrap_or(""));
    let mut record = json!({
        "kind": "answer-ungiven",
        "key": format!("answer-ungiven:agents:SKIFF:{want}:{}", NOON + 2),
        "address": "SKIFF",
        "ask": ask,
        "answeredAt": NOON + 2,
        "answerRefused": why,
        "letGoAt": let_go,
    });
    record[said.0] = json!(said.1);
    record
}

/// A yes half a day old, its session raising the gate no more: no
/// ask is left to say he answered, so a record of its own says who
/// asked, what, when he answered, why it reached nobody and what he
/// chose, by its label. It is no want and bears no row and no bell.
#[test]
fn an_old_yes_let_go_with_no_gate_left_stands_as_a_record_of_its_own() {
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    let stand = kept.ungiven().records();
    assert_eq!(
        stand,
        [record(&gate, OLD_YES, let_go, ("answerLabel", "Yes"))],
        "an old yes let go with no gate left stands as no record of its own"
    );
    let bare = |field: &str| stand.iter().all(|one| one.get(field).is_none());
    assert!(
        bare("row") && bare("rings"),
        "a record that asks nothing bears a row or a bell: {stand:?}"
    );
}

/// His own words, handed five times and never taken: the record says
/// them, as he typed them, and the journal still says none.
#[test]
fn words_of_his_never_taken_stand_as_a_record_saying_them() {
    let mut line = asked("question");
    line["answers"] = Value::Null;
    let mut kept = answered(&line, json!({"other": "the blue key"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let missed = Gave::Unhanded("no session goes by SKIFF".to_owned());
    for handing in 0..5 {
        let at = NOON + 31_000 + handing * WORDS_AGAIN_MS;
        let _ = served(&mut kept, &[], Heard::Without, at);
        assert_eq!(kept.to_give(at).len(), 1, "handing {handing} wasn't made");
        let _ = kept.given("SKIFF", &missed);
    }
    let last = NOON + 31_000 + 5 * WORDS_AGAIN_MS;
    let lines = kept.heard(&[], |_| Heard::Without, last);
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &line,
            NEVER_TAKEN,
            last,
            ("answerWords", "the blue key")
        )],
        "words never taken stand as no record of their own"
    );
    assert!(
        lines.iter().all(|line| !line.contains("blue")),
        "the journal says what he typed: {lines:?}"
    );
}

/// What he typed is cut at six hundred characters in the record.
#[test]
fn words_of_his_are_cut_at_six_hundred_characters() {
    let mut line = asked("question");
    line["answers"] = Value::Null;
    let long = "é".repeat(601);
    let mut kept = answered(&line, json!({"other": long}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given("SKIFF", &Gave::Refused("SKIFF takes no talk".to_owned()));
    let stand = kept.ungiven().records();
    assert_eq!(
        stand.first().map(|one| &one["answerWords"]),
        Some(&json!("é".repeat(600))),
        "what he typed isn't cut at six hundred characters"
    );
}

/// Words the node refuses as no talk it takes are let go at once:
/// the record says the node's why, on one line, from when they were
/// handed.
#[test]
fn an_answer_refused_as_words_stands_as_a_record_saying_the_nodes_why() {
    let question = asked("question");
    let mut kept = answered(&question, json!({"value": "yes"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given(
        "SKIFF",
        &Gave::Refused("SKIFF takes\nno \"talk\"".to_owned()),
    );
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &question,
            "SKIFF takes no 'talk'",
            NOON + 31_000,
            ("answerLabel", "Yes")
        )],
        "an answer refused as words stands as no record of its own"
    );
}

/// A refusal that says nothing still leaves a why on the record.
#[test]
fn a_refusal_with_no_words_leaves_a_why_that_is_never_empty() {
    let mut kept = answered(&asked("question"), json!({"value": "yes"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given("SKIFF", &Gave::Refused(" \n".to_owned()));
    let stand = kept.ungiven().records();
    assert_eq!(
        stand.first().map(|one| &one["answerRefused"]),
        Some(&json!("no reason was given")),
        "a refusal with no words leaves an empty why"
    );
}

/// A yes kept for reach, let go as its session is heard without the
/// gate or asking something else, stands as a record that says
/// which.
#[test]
fn a_yes_kept_for_reach_let_go_with_no_gate_left_stands_as_a_record_of_its_own() {
    let gate = asked("approval");
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
    let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
    for (said, why) in [(vec![], unreached::NO_MORE), (vec![other], unreached::ELSE)] {
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
        assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
        let _ = kept.heard(&said, |_| Heard::Without, NOON + 61_000);
        assert_eq!(
            kept.ungiven().records(),
            [record(&gate, why, NOON + 61_000, ("answerLabel", "Yes"))],
            "a yes kept for reach let go with no gate left stands as no record of its own"
        );
    }
}

/// An answered ask let go as the oldest past the most kept stands as
/// a record: his answer went with it.
#[test]
fn an_answered_ask_let_go_past_the_most_kept_stands_as_a_record_of_its_own() {
    let since = |at: usize| format!("2026-12-15T12:00:01.{at:03}Z");
    let mut most: Vec<Value> = (1..AT_MOST)
        .map(|at| asks(&format!("S{at}"), &since(at), "aa"))
        .collect();
    let question = asked("question");
    most.push(question.clone());
    let mut kept = Kept::default();
    let _ = kept.heard(&most, |_| Heard::Unheard, NOON);
    let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
    let yes = json!({"want": format!("question@{AT}"), "value": "yes"});
    assert!(
        kept.answered("SKIFF", &yes, NOON + 2),
        "his yes wasn't kept"
    );
    let one_more = [asks("BUOY", "2026-12-15T11:00:00.000Z", "aa")];
    let _ = kept.heard(&one_more, |_| Heard::Unheard, NOON + 3);
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &question,
            PAST_THE_MOST,
            NOON + 3,
            ("answerLabel", "Yes")
        )],
        "an answered ask let go for the count stands as no record of its own"
    );
}

/// An answer let go while its ask stands again is said by that ask
/// (`let_go.rs`), and by no record beside it.
#[test]
fn an_answer_let_go_while_its_ask_stands_makes_no_record() {
    let mut kept = answered(&asked("question"), json!({"value": "yes"}));
    let said = [asked("question")];
    let _ = served(&mut kept, &said, Heard::Held, NOON + 1_000);
    assert_eq!(kept.to_give(NOON + 1_000).len(), 1, "no answer was handed");
    let line = kept.given("SKIFF", &Gave::Refused("it asks that no more".to_owned()));
    assert!(line.is_some(), "the refusal let nothing go");
    assert_eq!(
        kept.ungiven().records(),
        Vec::<Value>::new(),
        "an answer its ask stands again to say made a record beside it"
    );
}

/// The records are served after the wants, in the one listing, and
/// are no part of what stands as asked.
#[test]
fn the_records_are_served_beside_the_wants_and_stand_as_no_ask() {
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    let buoy = asks("BUOY", "2026-12-15T11:00:00.000Z", "aa");
    assert_eq!(
        kept.standing(vec![buoy.clone()]),
        [buoy.clone()],
        "a record that asks nothing stands among the asks"
    );
    assert_eq!(
        kept.served(vec![buoy.clone()]),
        [buoy, record(&gate, OLD_YES, let_go, ("answerLabel", "Yes"))],
        "a record that asks nothing isn't served beside the wants"
    );
}
