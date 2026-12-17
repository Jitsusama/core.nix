//! The cases of an answer that may have gone: whichever way it is
//! let go, one the node was handed with no word of it since stands
//! as a record that says so, never that it reached nobody.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::super::super::ended::Listed;
use super::super::*;
use super::{
    AT, Gave, Heard, Kept, NOON, WORDS_AGAIN_MS, YES_STANDS_MS, answered, asked, record, scratch,
    served,
};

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

/// His yes kept for reach and handed the node as another session
/// than the one that asked began under SKIFF's address: it stands
/// thirty seconds for that session and is then let go (MAJWMS's
/// core#14264). Where the node took the handing nothing says which
/// session read it, so its record says it may have gone; where the
/// node said it missed it the yes reached nobody, and its record
/// says the gate is asked no more.
#[test]
fn a_yes_let_go_once_another_session_began_says_whether_it_may_have_gone() {
    let gate = asked("approval");
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
    let other = || HashMap::from([("SKIFF".to_owned(), vec!["session:b".to_owned()])]);
    let let_go = NOON + 33_000;
    let chose = ("answerLabel", "Yes");
    let cases = [
        (Gave::Took, sent(&gate, let_go, chose)),
        (
            Gave::Missed("out".to_owned()),
            record(&gate, BACK_WITHOUT, let_go, chose),
        ),
    ];
    for (gave, stands) in cases {
        let mut kept = Kept::default();
        let made = std::slice::from_ref(&gate);
        let _ = served(&mut kept, made, Heard::Held, NOON);
        kept.said_by("SKIFF", &["session:a".to_owned()]);
        assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
        let _ = served(&mut kept, made, Heard::Held, NOON + 2_000);
        kept.begun(&other(), NOON + 3_000);
        let _ = kept.heard(&[], |_| Heard::Without, NOON + 3_000);
        let _ = kept.given("SKIFF", &gave);
        assert_eq!(
            kept.ungiven().records(),
            Vec::<Value>::new(),
            "a yes that stands for another session begun was let go at once"
        );
        kept.begun(&other(), let_go);
        let _ = kept.heard(&[], |_| Heard::Without, let_go);
        assert_eq!(
            kept.ungiven().records(),
            [stands],
            "a yes let go thirty seconds after another session began stands as no record, \
             or as one that says the wrong thing of whether it may have gone"
        );
    }
}

/// No row says `sent`: the word is a record's alone. A yes the node
/// was handed and never answered for, its session ended and its
/// record not to be written, leaves its ask standing again, and
/// that row says the why it was let go for, `ended`, though the
/// yes may have gone (KP0L6A and DM2UB0, 2026-12-17).
#[test]
fn an_ask_that_stands_again_for_a_yes_that_may_have_gone_says_no_sent() {
    let folder = scratch("no-sent");
    let folder = folder.parent().expect("the case's folder");
    // A file where the records' folder would be: none is written.
    std::fs::write(folder.join("file"), "").expect("a file in the way");
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    kept.ungiven = Ungiven::kept_at(&folder.join("file").join(FILE)).0;
    let holds = Heard::Holding { parked: true };
    let _ = kept.heard(&[], |_| holds, NOON + 1_000);
    assert_eq!(
        kept.to_give(NOON + 1_000).len(),
        1,
        "his yes wasn't handed the node for a session that holds"
    );
    let listed = [Listed {
        address: "SKIFF".to_owned(),
        machine: "skiff".to_owned(),
        chose_end: true,
        near: true,
    }];
    let _ = kept.ended(true, &listed, &HashMap::new(), NOON + 10_000);
    let _ = kept.ended(true, &listed, &HashMap::new(), NOON + 370_000);
    let rows = served(&mut kept, &[], Heard::Unheard, NOON + 370_000);
    assert_eq!(
        (
            rows.first().map(|row| &row["answerRefusedBy"]),
            kept.ungiven().records()
        ),
        (Some(&json!("ended")), Vec::<Value>::new()),
        "an ask that stands again for a yes that may have gone says `sent`, or no kind, \
         on its row, or a record was made beside it"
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
