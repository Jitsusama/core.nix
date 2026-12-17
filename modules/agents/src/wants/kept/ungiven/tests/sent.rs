//! The cases of an answer that may have gone: whichever way it is
//! let go, one the node was handed with no word of it since stands
//! as a record that says so, never that it reached nobody.

use serde_json::{Value, json};

use super::super::*;
use super::{Gave, Heard, NOON, WORDS_AGAIN_MS, YES_STANDS_MS, answered, asked, record, served};

/// The record `ask`'s answer makes where it may have gone, let go at
/// `let_go`, saying under `said` what he answered.
fn sent(ask: &Value, let_go: i64, said: (&str, &str)) -> Value {
    let mut sent = record(ask, MAY_HAVE_GONE, let_go, said);
    sent["answerRefusedBy"] = json!("sent");
    sent
}

/// A yes twelve hours old that the node was handed, how that went
/// never heard: it is let go for its age, and may have gone all the
/// same, so its record says that and not its age (MJ1XJC,
/// 2026-12-17).
#[test]
fn an_old_yes_the_node_was_handed_and_never_answered_for_may_have_gone() {
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    let holds = Heard::Holding { parked: true };
    let _ = kept.heard(&[], |_| holds, NOON + 1_000);
    assert_eq!(
        kept.to_give(NOON + 1_000).len(),
        1,
        "his yes wasn't handed the node for a session that holds"
    );
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    assert_eq!(
        kept.ungiven().records(),
        [sent(&gate, let_go, ("answerLabel", "Yes"))],
        "an old yes the node never answered for stands as a record that says it reached \
         nobody for sure"
    );
}

/// His words handed five times, the fifth never answered: they may
/// have gone with it, so the record says that and not that they
/// were never taken.
#[test]
fn words_whose_last_handing_was_never_answered_may_have_gone() {
    let mut line = asked("question");
    line["answers"] = Value::Null;
    let mut kept = answered(&line, json!({"other": "the blue key"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let missed = Gave::Unhanded("no session goes by SKIFF".to_owned());
    for handing in 0..5 {
        let at = NOON + 31_000 + handing * WORDS_AGAIN_MS;
        let _ = served(&mut kept, &[], Heard::Without, at);
        assert_eq!(kept.to_give(at).len(), 1, "handing {handing} wasn't made");
        if handing < 4 {
            let _ = kept.given("SKIFF", &missed);
        }
    }
    let last = NOON + 31_000 + 5 * WORDS_AGAIN_MS;
    let _ = kept.heard(&[], |_| Heard::Without, last);
    assert_eq!(
        kept.ungiven().records(),
        [sent(&line, last, ("answerWords", "the blue key"))],
        "words whose last handing was never answered stand as a record that says they \
         reached nobody for sure"
    );
}
