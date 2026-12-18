//! The cases of a kept yes that passes one gate: when it is spent,
//! when it is owed again, and the line and the record of each
//! passing to a gate raised anew. In a file of their own so that
//! `passed.rs` stays short of the length a file must say why it has.

use serde_json::{Value, json};

use super::super::tests::{AT, NOON, answered_unheard, asks, beside};
// One making of the rows at a moment as the loop makes one, SKIFF
// asking what is named first, the node's talks named next and an
// address that asks nothing standing as the `Heard` says: what is
// served of the wants, and the journal's lines.
use super::super::turned::tests::making_as as making;
use super::super::{GIVEN_AGAIN_MS, Gave, Heard, Kept};
use super::{FILE, Passed, STAND_AT_MOST};
use crate::clock;
use crate::receipts;

/// When SKIFF's session, started again, raises its gate anew.
const LATER: &str = "2026-12-15T12:30:00.000Z";

/// Half an hour past noon and five seconds: when the gate raised
/// anew is heard and the yes handed for it.
const BACK: i64 = NOON + 1_805_000;

/// SKIFF's gate as its session says it from `since`, at its
/// `raising`, in the same words whenever it is raised.
fn gate(since: &str, raising: u64) -> Value {
    let mut gate = asks("SKIFF", since, "aa");
    gate["wants"] = json!("approval");
    gate["known"] = json!(format!("SKIFF approval@{since} raised:{raising}"));
    gate["answers"]["want"] = json!(format!("approval@{since}"));
    gate["answers"]["raised"] = json!(raising);
    gate
}

/// The node's record of the talk `id` names, SKIFF's session
/// having said it took the answer.
fn taken(id: &str) -> Value {
    json!({"address": "skiff", "id": id, "lines": [{"stage": "delivered"}]})
}

/// SKIFF's gate kept, its session unheard, and his yes to it kept
/// two milliseconds past noon.
fn yes_kept() -> Kept {
    let mut kept = Kept::default();
    let asked = [gate(AT, 1)];
    let _ = making(&mut kept, &asked, &[], Heard::Unheard, NOON);
    let _ = making(&mut kept, &[], &[], Heard::Unheard, NOON + 1);
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
    assert!(
        kept.answered("SKIFF", &yes, NOON + 2),
        "his yes wasn't kept"
    );
    kept
}

/// That yes handed its session three milliseconds past noon, as it
/// says the gate again at the raising his row showed, and taken by
/// the node: the line that handing said.
fn handed_once(kept: &mut Kept) -> Option<String> {
    let _ = making(kept, &[gate(AT, 1)], &[], Heard::Unheard, NOON + 3);
    assert_eq!(
        kept.to_give(NOON + 3).len(),
        1,
        "his yes wasn't handed the gate said again"
    );
    kept.given("SKIFF", &Gave::Took)
}

/// The talk that first handing went under.
fn first() -> String {
    receipts::minted(NOON + 3)
}

/// The line of SKIFF's gate leaving as answered and taken.
fn left_taken() -> String {
    format!("agents: SKIFF's approval at {AT} left: answered by the person and taken")
}

/// The line of his yes passing the gate raised anew at `raising`,
/// handed at `BACK`, ending as `ends` says.
fn passed_line(raising: u64, ends: &str) -> String {
    format!(
        "agents: a kept yes passed a gate raised anew: the person's yes to what SKIFF asked \
         (approval) at \"{AT}\", raising 1, given at {}, was handed the node at {}, which \
         took it, for the gate it raises at \"{LATER}\", raising {raising}, 1804 s after \
         they gave it{ends}",
        clock::text_of(NOON + 2),
        clock::text_of(BACK)
    )
}

/// The record served of that passing.
fn passed_record(raising: u64, again: bool) -> Value {
    let mut ask = gate(LATER, raising);
    let _ = ask.as_object_mut().map(|ask| ask.remove("rings"));
    let mut record = json!({
        "kind": "answer-passed",
        "key": format!("answer-passed:agents:SKIFF:approval@{LATER}:{BACK}"),
        "address": "SKIFF",
        "ask": ask,
        "answeredAt": NOON + 2,
        "passedAt": BACK,
        "shownSince": AT,
        "shownRaised": 1,
        "answerLabel": "Yes",
    });
    if again {
        record["handedAgain"] = json!(true);
    }
    record
}

/// The gate raised anew as it is served bare, saying when the yes
/// its session read was handed.
fn asked_anew(used_at: i64) -> Value {
    used(gate(LATER, 1), used_at)
}

/// A `gate` served saying a yes to one that summed the same was
/// handed at `used_at` and read.
fn used(mut gate: Value, used_at: i64) -> Value {
    gate["yesUsedAt"] = json!(used_at);
    gate
}

/// His yes passed its gate: the node took it and its session said
/// it read it, then went. Started again, that session raises a
/// gate in the same words, and the yes was handed it a second
/// time, so what the gate held ran twice on one yes (VV0WMB and
/// DM2UB0, 2026-12-18). The yes is spent at the reading: its ask
/// leaves as answered once its session goes, and the gate raised
/// anew is a new ask of his, handed nothing, which says when the
/// spent yes was handed.
#[test]
fn a_yes_its_session_read_is_spent_and_the_gate_raised_anew_is_handed_nothing() {
    let mut kept = yes_kept();
    assert_eq!(
        handed_once(&mut kept),
        None,
        "a yes handed the raising his row showed said a line"
    );
    let talks = [taken(&first())];
    let gone = making(&mut kept, &[], &talks, Heard::Unheard, NOON + 4);
    assert_eq!(
        gone,
        (Vec::new(), vec![left_taken()]),
        "a yes its session read stayed kept once that session went, or left otherwise"
    );
    let anew = [gate(LATER, 1)];
    let back = making(&mut kept, &anew, &talks, Heard::Unheard, BACK);
    assert_eq!(
        (back, kept.to_give(BACK), kept.passed()),
        (
            (vec![asked_anew(NOON + 3)], Vec::new()),
            Vec::new(),
            Vec::new()
        ),
        "the gate raised anew after a yes its session read (what is served and said, \
         what is handed the node, the passings served)"
    );
    // An ask he answered is said held and so kept off what waits on
    // him (answer_held.rs): the gate raised anew is no such ask.
    assert!(
        kept.served_with_held(anew.to_vec())
            .iter()
            .all(|one| one["kind"] != "answer-held"),
        "the gate raised anew after a spent yes was said held, so off what waits on him"
    );
}

/// What its session asked beside a gate is his to answer still
/// once the yes to that gate is spent and the session gone: it
/// stands on as an ask of its own, where the whole record leaving
/// would take a question he never answered off his list.
#[test]
fn what_a_session_asks_beside_a_gate_stands_on_once_its_yes_is_spent() {
    let second = beside("2026-12-15T12:00:05.000Z", "bb");
    let mut asked = [gate(AT, 1)];
    asked[0]["also"] = json!([second]);
    let mut kept = Kept::default();
    let _ = making(&mut kept, &asked, &[], Heard::Unheard, NOON);
    let _ = making(&mut kept, &[], &[], Heard::Unheard, NOON + 1);
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
    assert!(
        kept.answered("SKIFF", &yes, NOON + 2),
        "his yes wasn't kept"
    );
    let _ = making(&mut kept, &asked, &[], Heard::Unheard, NOON + 3);
    let _ = kept.given("SKIFF", &Gave::Took);
    let gone = making(&mut kept, &[], &[taken(&first())], Heard::Unheard, NOON + 4);
    let mut stands = second.clone();
    for (part, said) in [
        ("key", json!("want:agents:SKIFF")),
        ("kind", json!("want")),
        ("address", json!("SKIFF")),
        ("asked", second["said"].clone()),
        ("also", json!([])),
        ("unheard", json!(true)),
        ("rings", json!(false)),
    ] {
        stands[part] = said;
    }
    assert_eq!(
        gone,
        (vec![stands], vec![left_taken()]),
        "what stood beside a gate whose yes is spent, once its session went (what is \
         served, the lines)"
    );
}

/// The word that its session read the yes may come after that
/// session went, the yes owed again by then: read at the very
/// making the gate is raised anew, it still spends the yes, and
/// nothing is handed.
#[test]
fn a_yes_read_as_its_gate_is_raised_anew_is_handed_nothing() {
    let mut kept = yes_kept();
    let _ = handed_once(&mut kept);
    let _ = making(&mut kept, &[], &[], Heard::Unheard, NOON + 4);
    let anew = [gate(LATER, 1)];
    let back = making(&mut kept, &anew, &[taken(&first())], Heard::Unheard, BACK);
    assert_eq!(
        (back, kept.to_give(BACK)),
        ((vec![asked_anew(NOON + 3)], vec![left_taken()]), Vec::new()),
        "a yes read as its gate is raised anew was handed that gate, or its ask stands \
         hidden behind it"
    );
}

/// The node taking a yes is no word that its session read it: with
/// no such word the yes stays owed and is handed the gate raised
/// anew, since dropped it would be an answer of his not delivered.
/// That passing says one line with when he gave it and when it was
/// handed, ending on what is not known, and is served as a record
/// that says so too.
#[test]
fn a_yes_no_word_says_was_read_is_handed_again_and_the_passing_says_so() {
    let mut kept = yes_kept();
    let _ = handed_once(&mut kept);
    let _ = making(&mut kept, &[], &[], Heard::Unheard, NOON + 4);
    let anew = [gate(LATER, 1)];
    let back = making(&mut kept, &anew, &[], Heard::Unheard, BACK);
    let handed: Vec<Value> = kept
        .to_give(BACK)
        .into_iter()
        .map(|give| give.ask)
        .collect();
    assert_eq!(
        (back, handed),
        (
            (Vec::new(), Vec::new()),
            vec![
                json!({"ask": "answer", "address": "SKIFF", "want": format!("approval@{LATER}"),
                "value": "yes", "talk": receipts::minted(BACK)})
            ]
        ),
        "a yes the node took that nothing says was read wasn't handed the gate raised anew"
    );
    let line = kept.given("SKIFF", &Gave::Took);
    assert_eq!(
        (line, kept.passed()),
        (
            Some(passed_line(
                1,
                ": handed again, its first handing unread by any word"
            )),
            vec![passed_record(1, true)]
        ),
        "the passing of a yes handed a second time (its line, the records served)"
    );
}

/// A yes never handed before, its session back with the gate at
/// another raising than his row showed: the passing says its line
/// with nothing after the seconds, and its record says no second
/// handing. Each record is served after the wants.
#[test]
fn a_kept_yes_handed_a_gate_raised_anew_says_one_line_and_is_served() {
    let mut kept = yes_kept();
    let anew = [gate(LATER, 2)];
    let _ = making(&mut kept, &anew, &[], Heard::Unheard, BACK);
    assert_eq!(
        kept.to_give(BACK).len(),
        1,
        "the yes wasn't handed the gate raised anew"
    );
    let line = kept.given("SKIFF", &Gave::Took);
    assert_eq!(
        (line, kept.served(anew.to_vec())),
        (Some(passed_line(2, "")), vec![passed_record(2, false)]),
        "the first passing of a yes to a gate raised anew (its line, what is served)"
    );
}

/// A receipt read while a second handing is with the node calls
/// nothing back, and is read at all only while the gate goes by
/// the id it had, the talks of an ask being let go as it takes
/// another. Where the node takes that handing, the line says the
/// first was read; where it doesn't, the yes is spent all the same
/// and the gate raised anew is asked of him.
#[test]
fn a_yes_read_while_a_second_handing_is_with_the_node_ends_as_that_handing_does() {
    let mut kept = yes_kept();
    let _ = handed_once(&mut kept);
    let _ = making(&mut kept, &[], &[], Heard::Unheard, NOON + 4);
    let anew = [gate(AT, 2)];
    let _ = making(&mut kept, &anew, &[], Heard::Unheard, BACK);
    let talks = [taken(&first())];
    let _ = making(&mut kept, &anew, &talks, Heard::Unheard, BACK + 1);
    let mut refused = kept.clone();
    let read_since = ": handed again as its session read the first handing";
    assert_eq!(
        kept.given("SKIFF", &Gave::Took),
        Some(passed_line(2, read_since).replace(LATER, AT)),
        "a second handing the node took after the first was read said otherwise"
    );
    let line = refused.given("SKIFF", &Gave::Refused("it asks that no more".to_owned()));
    let rows = making(&mut refused, &anew, &talks, Heard::Unheard, BACK + 2);
    assert_eq!(
        (line, rows, refused.to_give(BACK + 2)),
        (
            None,
            (vec![used(gate(AT, 2), NOON + 3)], Vec::new()),
            Vec::new()
        ),
        "a second handing refused after the first was read (its line, what is served \
         and said after, what is handed)"
    );
}

/// His pick for a gate held through a park is handed at once, and
/// once more where its session says the gate still, five seconds
/// past its wake. Where that session said it read the pick, it is
/// handed no second time.
#[test]
fn a_yes_its_session_read_at_its_wake_is_not_handed_once_more() {
    let parked = Heard::Holding { parked: true };
    let made = [gate(AT, 1)];
    let mut kept = Kept::default();
    let _ = making(&mut kept, &made, &[], Heard::Without, NOON);
    let _ = making(&mut kept, &[], &[], parked, NOON + 1_000);
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
    assert!(
        kept.answered("SKIFF", &yes, NOON + 2_000),
        "his pick wasn't kept"
    );
    let _ = making(&mut kept, &[], &[], parked, NOON + 2_001);
    assert_eq!(
        kept.to_give(NOON + 2_001).len(),
        1,
        "his pick wasn't handed at once"
    );
    let _ = kept.given("SKIFF", &Gave::Took);
    let talks = [taken(&receipts::minted(NOON + 2_001))];
    let woke = NOON + 3_000;
    let _ = making(&mut kept, &made, &talks, Heard::Without, woke);
    let late = woke + GIVEN_AGAIN_MS;
    let rows = making(&mut kept, &made, &talks, Heard::Without, late);
    assert_eq!(
        (rows, kept.to_give(late)),
        ((Vec::new(), Vec::new()), Vec::new()),
        "a pick its session read was handed once more past its wake, or its gate is \
         shown him again"
    );
}

/// An answer to a question is no yes: read by its session, it is
/// still handed the same words asked anew, his words running
/// nothing (DM2UB0, 2026-12-18). The journal says one line of it,
/// naming the kind, and no record is made.
#[test]
fn a_read_answer_to_a_question_is_handed_again_and_says_one_line() {
    let mut kept = answered_unheard("aa");
    let asked = [asks("SKIFF", AT, "aa")];
    let _ = making(&mut kept, &asked, &[], Heard::Unheard, NOON + 3);
    let _ = kept.given("SKIFF", &Gave::Took);
    let talks = [taken(&first())];
    let _ = making(&mut kept, &[], &talks, Heard::Unheard, NOON + 4);
    let anew = [asks("SKIFF", LATER, "aa")];
    let _ = making(&mut kept, &anew, &talks, Heard::Unheard, BACK);
    assert_eq!(
        kept.to_give(BACK).len(),
        1,
        "a read answer to a question wasn't handed the same words asked anew"
    );
    let line = kept.given("SKIFF", &Gave::Took);
    let said = format!(
        "agents: a read answer to a question was handed again: the person's answer to what \
         SKIFF asked (question) at \"{AT}\", raising 1, given at {}, was handed the node at \
         {}, which took it, for what it asks at \"{LATER}\", raising 1, 1804 s after they \
         gave it",
        clock::text_of(NOON + 2),
        clock::text_of(BACK)
    );
    assert_eq!(
        (line, kept.passed()),
        (Some(said), Vec::new()),
        "a read answer to a question handed again (its line, the passings served)"
    );
}

/// That its session read his yes is held with the answer, in what
/// the service manager is handed, so a daemon started again knows
/// a spent yes as one.
#[test]
fn that_a_yes_was_read_goes_with_the_answer_past_a_start() {
    let mut kept = yes_kept();
    let _ = handed_once(&mut kept);
    let _ = making(
        &mut kept,
        &[gate(AT, 1)],
        &[taken(&first())],
        Heard::Unheard,
        NOON + 4,
    );
    let said = kept.answers_said();
    assert_eq!(
        (
            &said["answers"][0]["taken"],
            &said["answers"][0]["answer"]["read"]
        ),
        (&json!(true), &json!(true)),
        "what the manager is handed of a yes its session read (taken, read)"
    );
}

/// The passings and the spent yeses are read back as they were
/// written, the newest of each past the most that stand, and a
/// gate that sums as a spent yes's did says when that was handed.
#[test]
fn the_passings_are_read_back_as_written_and_held_to_the_newest() {
    let folder = std::env::temp_dir().join(format!("agents-passed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let path = folder.join(FILE);
    let (mut passed, lines) = Passed::kept_at(&path);
    assert!(lines.is_empty(), "a file not there was said: {lines:?}");
    let most = i64::try_from(STAND_AT_MOST).unwrap_or(0);
    for nth in 0..most + 2 {
        let mut kept = yes_kept();
        kept.passed = passed;
        let anew = [gate(LATER, 2)];
        let _ = making(&mut kept, &anew, &[], Heard::Unheard, BACK + nth);
        let _ = kept.given("SKIFF", &Gave::Took);
        let talks = [taken(&receipts::minted(BACK + nth))];
        let _ = making(&mut kept, &anew, &talks, Heard::Unheard, BACK + nth + 1);
        passed = kept.passed;
    }
    passed.keep();
    let (read, lines) = Passed::kept_at(&path);
    let _ = std::fs::remove_dir_all(&folder);
    let newest = |records: &[Value]| {
        let at = |one: &Value| one["passedAt"].as_i64();
        (records.len(), records.first().and_then(at))
    };
    let mut anew = gate(LATER, 3);
    read.says_used(&mut anew);
    assert_eq!(
        (
            lines,
            newest(&read.records()),
            read.records(),
            &anew["yesUsedAt"]
        ),
        (
            Vec::new(),
            (STAND_AT_MOST, Some(BACK + 2)),
            passed.records(),
            &json!(BACK + most + 1)
        ),
        "the passings read back (the lines, how many and the oldest, each record, when \
         a gate summing the same says its spent yes was handed)"
    );
}
