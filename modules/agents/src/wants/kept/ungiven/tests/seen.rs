//! The cases of a seen: a look the person marked seen answered
//! nothing, so however it is let go it makes no record of an answer
//! that reached nobody, and its line says no answer and nothing
//! never given (DM2UB0, 2026-12-17).

use std::collections::HashMap;

use serde_json::{Value, json};

use super::super::super::ended::Listed;
use super::{AT, AT_MOST, Heard, Kept, NOON, asks, served};

/// A look as SKIFF's session shows it: served as an approval, with
/// the one answer that it was seen, and no bell.
fn look() -> Value {
    let mut look = asks("SKIFF", AT, "aa");
    look["wants"] = json!("approval");
    look["rings"] = json!(false);
    look["title"] = json!("Charts");
    look["said"] = json!("Look: the chart");
    look["answers"] = json!({"want": format!("approval@{AT}"), "raised": 1,
        "choices": [{"value": "seen", "label": "Seen"}], "own": false});
    look
}

/// The person's seen of that look.
fn seen() -> Value {
    json!({"want": format!("approval@{AT}"), "value": "seen"})
}

/// The line of that seen let go for `why`, the keep holding it no
/// more.
fn unkept(why: &str) -> String {
    format!(
        "agents: SKIFF's look at {AT} that the person marked seen is kept no more, so the \
         seen is let go: {why}"
    )
}

/// A seen kept for an unheard session that falls past the most asks
/// kept goes with its look, and is no answer never given: no record
/// stands, and the line is a seen's.
#[test]
fn a_seen_let_go_past_the_most_kept_makes_no_record_and_says_no_answer() {
    let since = |at: usize| format!("2026-12-15T12:00:01.{at:03}Z");
    let mut most: Vec<Value> = (1..AT_MOST)
        .map(|at| asks(&format!("S{at}"), &since(at), "aa"))
        .collect();
    most.push(look());
    let mut kept = Kept::default();
    let _ = kept.heard(&most, |_| Heard::Unheard, NOON);
    let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
    assert!(
        kept.answered("SKIFF", &seen(), NOON + 2),
        "his seen wasn't kept"
    );
    let one_more = [asks("BUOY", "2026-12-15T11:00:00.000Z", "aa")];
    let lines = kept.heard(&one_more, |_| Heard::Unheard, NOON + 3);
    assert_eq!(
        (kept.ungiven().records(), lines),
        (
            Vec::<Value>::new(),
            vec![unkept(
                "it was the oldest of the asks kept, past the 64 kept at most"
            )]
        ),
        "a seen let go for the count stands as a record of an answer, or its line says \
         an answer never given"
    );
}

/// A seen kept for a session that then ends goes with its look: no
/// record stands, the look is shown no more, the line is a seen's
/// and no count of his answers let go rises.
#[test]
fn a_seen_whose_session_ended_makes_no_record_and_says_no_answer() {
    let listed = [Listed {
        address: "SKIFF".to_owned(),
        machine: "skiff".to_owned(),
        chose_end: true,
        near: true,
    }];
    let unsaid = HashMap::new();
    let mut kept = Kept::default();
    let _ = served(&mut kept, &[look()], Heard::Unheard, NOON);
    let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
    assert!(
        kept.answered("SKIFF", &seen(), NOON + 2),
        "his seen wasn't kept"
    );
    let _ = kept.ended(true, &listed, &unsaid, NOON + 1_000);
    let ended = NOON + 361_000;
    let lines = kept.ended(true, &listed, &unsaid, ended);
    let shown = served(&mut kept, &[], Heard::Unheard, ended);
    assert_eq!(
        (kept.ungiven().records(), lines, shown),
        (
            Vec::<Value>::new(),
            vec![unkept("its session ended")],
            Vec::<Value>::new()
        ),
        "a seen whose session ended stands as a record of an answer, its line says an \
         answer never given, or its look is shown still"
    );
    assert_eq!(
        kept.gone.said(ended + 86_400_000),
        None,
        "a seen let go was counted among his answers let go"
    );
}

/// A seen the node refused to hand on that finds no look to be kept
/// for answered nothing either: no record of it stands.
#[test]
fn a_seen_that_finds_no_look_makes_no_record() {
    let mut refused = seen();
    refused["unreached"] = json!("skiff is out of reach");
    let mut kept = Kept::default();
    let (laid, _) = kept.laid("SKIFF", &refused, NOON + 2);
    assert_eq!(
        (laid, kept.ungiven().records()),
        (false, Vec::<Value>::new()),
        "a seen that found no look was kept, or stands as a record of an answer"
    );
}
