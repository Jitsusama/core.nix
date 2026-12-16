//! How often the tray is put to rest, on the helpers of `again.rs`:
//! the file is written whole each time, so a tray said into many
//! times a minute rests once in that minute, and what it held back
//! rests at the first saying past it.

use std::time::Duration;

use super::again::resting_tray;
use super::*;

/// What the file in `dir` holds of change 12's `draft`.
fn rests_draft(dir: &tempfile::TempDir) -> Value {
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    rested["units"][0]["fields"]["draft"].clone()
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
