//! How often the tray is put to rest, on the helpers of `again.rs`:
//! the file is written whole each time, so a tray said into many
//! times a minute rests once in that minute, and what it held back
//! rests at the first saying past it; one only said the same again
//! is left unwritten.

use std::time::Duration;

use super::again::resting_tray;
use super::*;

/// What the file in `dir` holds of change 12.
fn rests(dir: &tempfile::TempDir) -> Value {
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    rested["units"][0].clone()
}

/// What the file in `dir` holds of change 12's `draft`.
fn rests_draft(dir: &tempfile::TempDir) -> Value {
    rests(dir)["fields"]["draft"].clone()
}

/// What the file in `dir` holds of change 12's `draft`, and the
/// second it says the change was last said at.
fn rests_said(dir: &tempfile::TempDir) -> (Value, Value) {
    let rests = rests(dir);
    let said = rests["said"].as_i64().map(|said| said / 1000);
    (rests["fields"]["draft"].clone(), json!(said))
}

// A node's work tray was written whole, 193 KB, seven times a minute:
// once for each saying of a receptor, moved or not.
#[tokio::test(start_paused = true)]
async fn a_tray_said_into_again_within_a_minute_rests_once_and_again_past_it() {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[TERN]), 1_000);
    found(&tray, &[line(12, json!({"draft": "yes"}))], 2);
    assert_eq!(tray.rested(), None, "it rests, and says nothing of it");
    assert_eq!(rests_draft(&dir), "yes", "the first saying rests at once");
    found(&tray, &[line(12, json!({"draft": "no"}))], 3);
    assert_eq!(tray.rested(), None, "held back, it says nothing either");
    assert_eq!(
        (rests_draft(&dir), tray.unrested()),
        (json!("yes"), true),
        "a move within the minute of a rest waits, and is still to rest"
    );
    tokio::time::advance(Duration::from_secs(59)).await;
    assert_eq!(tray.rested(), None, "nor is anything said a second short");
    assert_eq!(rests_draft(&dir), "yes", "and nothing rests a second short");
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(tray.rested(), None, "past the minute it rests again");
    assert_eq!(
        (rests_draft(&dir), tray.unrested()),
        (json!("no"), false),
        "with what it held back, and nothing is left to rest"
    );
}

// A node at rest was written whole, 316 KB, seven times a minute: a
// saying that moves nothing still stamps when its units were last
// said, and the file holds those stamps.
#[tokio::test(start_paused = true)]
async fn a_tray_only_said_the_same_again_is_left_unwritten_until_it_moves_or_an_hour_on() {
    let minute = Duration::from_secs(61);
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[TERN]), 1_000);
    let (yes, no) = (json!({"draft": "yes"}), json!({"draft": "no"}));
    found(&tray, &[line(12, yes.clone())], 2);
    assert_eq!(tray.rested(), None, "the first saying rests at once");
    tokio::time::advance(minute).await;
    found(&tray, &[line(12, yes)], 63);
    assert_eq!(tray.rested(), None, "left as it is, the file fails nobody");
    assert_eq!(
        (rests_said(&dir), tray.unrested()),
        ((json!("yes"), json!(2)), true),
        "the file holds the same but for when it was said, so it isn't written"
    );
    found(&tray, &[line(12, no.clone())], 64);
    assert_eq!(tray.rested(), None, "a move rests as any does");
    assert_eq!(
        (rests_said(&dir), tray.unrested()),
        ((json!("no"), json!(64)), false),
        "what moves next is written at once, with when it was said"
    );
    tokio::time::advance(minute).await;
    found(&tray, &[line(12, no.clone())], 125);
    assert_eq!(tray.rested(), None, "said the same again, it is left again");
    assert_eq!(
        rests_said(&dir).1,
        64,
        "so the file still says the move's second"
    );
    tokio::time::advance(Duration::from_secs(60 * 60)).await;
    found(&tray, &[line(12, no)], 3_725);
    assert_eq!(
        tray.rested(),
        None,
        "an hour on it rests though nothing moved"
    );
    assert_eq!(
        (rests_said(&dir), tray.unrested()),
        ((json!("no"), json!(3_725)), false),
        "so a node that starts again reads when it was said under an hour behind"
    );
}
