//! A carry a run of the node told and kept no end of, the node
//! having stopped while it carried the carry on.
//!
//! A carry is carried on from the memory of the node that told it, so
//! a stop of that node between the telling and the carry's end leaves
//! a line with no failure beside it and nothing that reads it again:
//! the session leaves, and runs on no machine. These cases hold the
//! node started again to what it does of such a carry at a look, by
//! what the handover says the stopped run had reached.

use super::super::carry_failed::{carried_on, given_and_held, said_to, told_kept, word_left};
use super::left_standing::{failures, handover, marked, told_by_a_run_before};
use super::*;

/// Waits until skiff's record keeps that its node told of HARBOR's
/// carry ordered at `began`, which a look that brings a session back
/// keeps only once that is done.
async fn told_of(skiff: &Shared<Memory>, began: jiff::Timestamp) {
    while told_kept(skiff, began) == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// What a carry kept as failed at its push step by a node started
/// again says of why.
const UNSHARED: &str = "skiff's node was stopped before it shared this carry's work with \
                        tern, so no start was asked there";

// A session told its own carry leaves once its turn is over, which
// may be after the node that told it has stopped: the node started
// again carried nothing on, so the session's work sat in the
// handover and it ran on no machine. Its line says it asked the
// carry of itself and in which fence, so the node started again
// keeps the carry as failed before any share, leaves its word in the
// handover beside the done file and starts the session again here
// on that word, once, as an agent in that fence.
#[tokio::test]
async fn a_session_whose_own_carry_a_stopped_node_kept_no_end_of_runs_here_again_at_a_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    let itself = json!({"itself": true, "asker": "s-harbour", "fence": "fence"});
    told_by_a_run_before(&skiff, &itself);
    skiff.settle_carries();
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "as an agent in the fence its line keeps: {given:?}"
    );
    let word = word_left(&skiff, "s-harbour").expect("a word is left in its handover");
    assert_eq!(
        (&word["step"], &word["to"]),
        (&json!("push"), &json!("tern")),
        "the word its harness opens the log on, beside its done file: {word}"
    );
    assert!(
        handover(&skiff).join("s-harbour.done.json").exists(),
        "its done file stands where the start finds it"
    );
    skiff.settle_carries();
    let kept = failures(&skiff);
    let [failure] = kept.as_slice() else {
        panic!("one failure is kept, however many looks follow: {kept:?}");
    };
    assert_eq!(
        (&failure["step"], &failure["why"]),
        (&json!("push"), &json!(UNSHARED)),
        "kept as failed before any share: {failure}"
    );
    assert_eq!(
        failure["asked"],
        json!({"by": {"Agent": "fence"}, "charged": "s-harbour"}),
        "with who asked, as its line says: {failure}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    for words in [
        "failed at its push step, with nothing started on tern",
        "You run again here, on skiff, from your log",
    ] {
        assert!(asked.text.contains(words), "{words}: {}", asked.text);
    }
    assert_eq!(told_kept(&skiff, began), 1, "and the record keeps it once");
}

// A carry the node made itself, to ease its machine or for a
// program that asked it, says on its line as whom its session
// starts again, so its session comes back the same with no word
// of who asked kept beside the failure.
#[tokio::test]
async fn a_session_the_nodes_own_carry_left_with_no_end_across_a_stop_runs_here_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    told_by_a_run_before(&skiff, &json!({}));
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let kept = failures(&skiff);
    let [failure] = kept.as_slice() else {
        panic!("one failure is kept: {kept:?}");
    };
    assert_eq!(
        failure["step"],
        json!("push"),
        "before any share: {failure}"
    );
    assert_eq!(
        failure.get("asked"),
        None,
        "its line says as whom it starts again, so nothing more is kept: {failure}"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "on the word left in its handover"
    );
}

// Once a carry has marked that it goes to a machine it shares, and a
// start may be asked after the share: the stopped run kept nothing
// of whether it asked one. The node started again keeps such a carry
// as failed at its start step, with who asked, and starts nothing
// here: whether anything began is the other machine's to say, as of
// any carry failed at that step. The cell that started its session
// is told, in words that say the node was stopped as it carried the
// carry on.
#[tokio::test]
async fn a_carry_a_stopped_node_left_after_its_share_began_is_kept_failed_at_its_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    let itself = json!({"itself": true, "asker": "s-harbour", "fence": "fence",
                        "starter": "KESTRL"});
    told_by_a_run_before(&skiff, &itself);
    marked(&skiff, ".going");
    skiff.settle_carries();
    skiff.settle_carries();
    let kept = failures(&skiff);
    let [failure] = kept.as_slice() else {
        panic!("one failure is kept, however many looks follow: {kept:?}");
    };
    assert_eq!(
        (&failure["step"], &failure["why"]),
        (
            &json!("start"),
            &json!(
                "skiff's node was stopped after it began to share this carry's work with \
                 tern, and kept nothing of whether it asked a start there"
            )
        ),
        "kept as failed at the step by which a start may have been asked: {failure}"
    );
    assert_eq!(
        failure["asked"],
        json!({"by": {"Agent": "fence"}, "charged": "s-harbour"}),
        "with who asked, for the start that brings it back once tern says none began"
    );
    let told = said_to(&skiff, "KESTRL");
    let [told] = told.as_slice() else {
        panic!("its starter is told once: {told:?}");
    };
    let said = failure["said"].as_str().expect("it says when");
    let opens = format!(
        "skiff's node was stopped as it carried a carry on and kept no end of it, and \
         keeps that carry as failed at {said} now that it runs again. "
    );
    assert!(told.text.starts_with(&opens), "{opens}: {}", told.text);
    let words = "A start may have been asked on tern by that step, so skiff's node starts \
                 nothing again: `mycelium sessions` shows where each runs.";
    assert!(told.text.ends_with(words), "{words}: {}", told.text);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(word_left(&skiff, "s-harbour"), None, "and no word is left");
    assert_eq!(told_kept(&skiff, began), 1, "and the record keeps it once");
}
