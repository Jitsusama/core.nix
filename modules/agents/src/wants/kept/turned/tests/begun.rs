//! The cases of an answer turned back where another session began
//! under its address: whose turning back its row says it was.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::super::super::tests::{AT, NOON, asks, served};
use super::super::super::{GIVEN_AGAIN_MS, Gave, Heard, Kept};
use super::{WHY, making, went};
use crate::receipts;

/// SKIFF's gate, which a yes may be kept for where its session is
/// out of reach.
fn gate() -> Value {
    let mut gate = asks("SKIFF", AT, "aa");
    gate["wants"] = json!("approval");
    gate
}

/// The talk his yes kept for SKIFF is handed under.
fn talk() -> String {
    receipts::minted(NOON + 2_000)
}

/// SKIFF's gate and his yes to it, kept for reach, handed the node
/// two seconds past noon and taken by it: the session that asked
/// being the one under its address still, or another having
/// `begun` there before the node took the handing.
fn taken(begun: bool) -> (Kept, Value) {
    let gate = gate();
    let made = std::slice::from_ref(&gate);
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
    let mut kept = Kept::default();
    let _ = served(&mut kept, made, Heard::Held, NOON);
    kept.said_by("SKIFF", &["session:a".to_owned()]);
    assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
    let _ = served(&mut kept, made, Heard::Held, NOON + 2_000);
    if begun {
        let other = HashMap::from([("SKIFF".to_owned(), vec!["session:b".to_owned()])]);
        kept.begun(&other, NOON + 3_000);
    }
    let _ = kept.heard(&[], |_| Heard::Without, NOON + 3_000);
    assert_eq!(
        kept.given("SKIFF", &Gave::Took),
        None,
        "the node's taking of his yes let it go"
    );
    (kept, gate)
}

/// That yes turned back, read four seconds past noon: the row
/// served of its gate.
fn turned_back(begun: bool) -> Value {
    let (mut kept, gate) = taken(begun);
    let made = std::slice::from_ref(&gate);
    let turned = [went(&talk(), "failed", WHY)];
    let (rows, _) = making(&mut kept, made, &turned, NOON + 4_000);
    assert_eq!(rows.len(), 1, "the gate turned back isn't served alone");
    rows[0].clone()
}

/// His yes kept for reach, taken by the node as another session
/// began under SKIFF's address and then turned back: the session
/// that asked may have ended with it, so the row says a new session
/// took its place and turned it back, never that its session did,
/// which nothing knows (VV0WMB, 2026-12-17). The word for its kind
/// is `turned` all the same.
#[test]
fn a_yes_turned_back_once_another_session_began_says_a_new_session_did() {
    let row = turned_back(true);
    assert_eq!(
        row["answerRefused"],
        json!("a new session took its place and turned the answer back"),
        "a yes turned back once another session began says its own session turned it back"
    );
    assert_eq!(
        row["answerRefusedBy"],
        json!("turned"),
        "a yes a new session turned back bears another word than `turned`, or none"
    );
}

/// Where no other session began, the one that asked turned it back,
/// and the row says so as it did.
#[test]
fn a_yes_turned_back_by_the_session_that_asked_says_its_session_did() {
    let row = turned_back(false);
    assert_eq!(
        row["answerRefused"],
        json!("its session turned the answer back"),
        "a yes its own session turned back says something else of who did"
    );
    assert_eq!(
        row["answerRefusedBy"],
        json!("turned"),
        "a yes its session turned back bears another word than `turned`, or none"
    );
}

/// That yes is owed the session begun still, and is handed the node
/// again as its address asks the gate anew. The first handing is
/// read as turned back, a third session begins there, and the node
/// goes silent of the second: its keep ends saying a new session
/// turned it back. The second then receipted as taken, the journal
/// says it was taken after all, once, as it does of an answer let
/// go as its own session's turning back: his row says turned back
/// still, and that line is the only count of it (DM2UB0,
/// 2026-12-17).
#[test]
fn a_yes_a_new_session_turned_back_and_took_after_all_is_said_once() {
    let (mut kept, gate) = taken(true);
    let made = std::slice::from_ref(&gate);
    let again = NOON + 3_500;
    let _ = served(&mut kept, made, Heard::Held, again);
    assert_eq!(
        kept.to_give(again).len(),
        1,
        "his yes owed the session begun wasn't handed the node again"
    );
    let failed = went(&talk(), "failed", WHY);
    let quiet = again + GIVEN_AGAIN_MS;
    let alone = std::slice::from_ref(&failed);
    let _ = making(&mut kept, made, alone, again + 1);
    let third = HashMap::from([("SKIFF".to_owned(), vec!["session:c".to_owned()])]);
    kept.begun(&third, again + 2);
    let (rows, _) = making(&mut kept, made, alone, quiet);
    let both = [
        failed.clone(),
        went(&receipts::minted(again), "delivered", ""),
    ];
    let lines = making(&mut kept, made, &both, quiet + 1).1;
    let later = making(&mut kept, made, &both, quiet + 2).1;
    assert_eq!(
        (rows[0]["answerRefused"].clone(), lines, later),
        (
            json!("a new session took its place and turned the answer back"),
            vec![
                "agents: the person's answer let go for SKIFF as turned back was taken by \
                 its session after all, and what it asks still says it was turned back"
                    .to_owned()
            ],
            Vec::new()
        ),
        "a yes let go as a new session's turning back and then read as taken, as (what \
         its row says, the journal's lines, its lines a making on)"
    );
}
