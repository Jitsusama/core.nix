//! A park dated before now that a surface the node proves asks of
//! DOZING, steered to skiff's node itself. Where DOZING rests parked
//! the park is written nowhere, so no line bears who asked and the
//! answer names no surface; where a wake file stands for it the park
//! is written, its line bears who asked and the answer names the
//! surface.

use super::*;
use crate::node::tests::sprout_said::surface::skiff_proving;

/// What skiff answers a park the launcher asks of DOZING, the answer
/// whole, as the line a client reads.
async fn parked_by_the_launcher(skiff: &Shared<Memory>) -> Value {
    let park = json!({"act": "park", "at": PAST, "from": "person"});
    let asked = json!({"Steer": {"address": "DOZING", "surface": "launcher", "steer": park}});
    let asked = serde_json::from_value::<Request>(asked).expect("a steer may say its surface");
    let answer = tokio::time::timeout(PATIENCE, answered(skiff, Ok(asked))).await;
    serde_json::to_value(answer.expect("a park is answered in time")).expect("a line of JSON")
}

#[tokio::test]
async fn a_park_written_nowhere_is_answered_no_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    skiff.steers = dir.join("steer");
    let wake = hold::wake(&skiff.held, "e0r1");
    let presence = json!({"session": "s-dozing", "addresses": ["DOZING"], "wake": wake,
                          "state": "parked", "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here("s-dozing", presence, false);
    let _let_go = held_parked(&skiff.held, "e0r1");
    skiff.read_sessions();
    let inbox = skiff.steers.join("DOZING");

    let answer = parked_by_the_launcher(&skiff).await;
    assert_eq!(
        held_in(&inbox),
        Vec::<Value>::new(),
        "no file is kept of a park that asks what is already so"
    );
    assert_eq!(
        answer,
        json!({"Ok": {"Steered": {"machine": "skiff"}}}),
        "no line bears who asked, so the answer names no surface"
    );

    fs::write(&wake, "").expect("a wake is left for its holder");
    let answer = parked_by_the_launcher(&skiff).await;
    let written = held_in(&inbox);
    assert_eq!(written.len(), 1, "the park is written: {written:?}");
    assert_eq!(
        written[0]["asked"]["surface"],
        json!("launcher"),
        "its line bears who asked: {written:?}"
    );
    assert_eq!(
        answer,
        json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}}),
        "and the answer names the surface"
    );
}
