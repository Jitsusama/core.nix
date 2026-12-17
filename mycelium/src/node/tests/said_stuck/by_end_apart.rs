//! What the end of a link that runs apart from its node heard the
//! far machine say its sessions are stuck on, said to that node
//! beside how its lines fared: kept of the sessions that machine
//! says and of no other, each word in place of all that end said
//! before, let go once the end says nothing for as long as its word
//! of a line counts and as a session goes out of reach, and kept of
//! none where the process isn't proved that link's end or the word
//! is past a bound.
//!
//! A machine that dials another runs its end of that link in its
//! own node, so its node reads what the far node says of a session
//! stuck. The machine it dialled runs its end apart, as SSH starts
//! it: that end heard the word and kept it in its own memory, and
//! its node, which makes the session's record, read none. A worker
//! is dialled by the machine that made it, so no worker's record
//! said what home says of a session stuck there.

use super::super::nowhere::{answers_to, asked, holds_claim, says, skiff_beside_tern};
use super::*;

/// A word as a node says one of a session, of what `of` says.
fn word(of: &str) -> Value {
    json!({"why": "step-silent", "since": 1_797_506_443_470_i64, "by": "session", "of": of})
}

/// Says to the node at `socket`, as the end of a link with `machine`
/// that runs apart from it, that `lines` fared so and that `machine`
/// says `stuck` of its sessions, where it says anything of them;
/// what the node answered.
async fn heard(
    socket: &Path,
    machine: &str,
    lines: &[(&str, &str)],
    stuck: Option<Value>,
) -> Value {
    let lines: Vec<Value> = lines.iter().map(|(id, how)| json!([id, how])).collect();
    let mut said = json!({"machine": machine, "lines": lines});
    if let Some(stuck) = stuck {
        said["stuck"] = stuck;
    }
    asked(socket, json!({ "Fared": said })).await
}

/// What the record the node at `socket` makes of `session` says it
/// is stuck on.
async fn stuck(socket: &Path, session: &str) -> Value {
    let mut client = Speaking::greeted(socket).await;
    let records = records_of(&mut client, 2, "session").await;
    let key = format!("session:{session}");
    (records.iter().find(|record| record["key"] == key.as_str()))
        .map_or(json!("no record of it"), |record| record["stuck"].clone())
}

// Whoever says how lines fare with a machine is proved its link's
// end by the claim it holds, and a word from any other is refused
// whole: nothing it says of a session is kept.
#[tokio::test(start_paused = true)]
async fn what_a_process_that_ends_no_link_says_a_session_is_stuck_on_is_kept_of_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;

    let answer = heard(&socket, "tern", &[], Some(json!({"s-tern": word("a")}))).await;
    assert!(
        answer.get("Err").is_some(),
        "a process that holds no claim on tern is refused: {answer}"
    );
    // Longer than the five seconds a word that is kept is given
    // to come into the record, so one kept would be said by now.
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert_eq!(
        stuck(&socket, "s-tern").await,
        Value::Null,
        "and the record says nothing of what it said"
    );
}

// What is said of the sessions is kept whole or not at all, and how
// the lines fared is noted either way: a word of a session past the
// 1024 bytes a store keeps is no word, and the rest beside it would
// read as all there is.
#[tokio::test(start_paused = true)]
async fn a_word_past_what_is_kept_is_kept_of_no_session_and_its_lines_are_noted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    store.start_elsewhere("s-tern2", "tern", answers_to("s-tern2", "TERN02"));
    holds_claim(&socket, "tern");

    let sent = says(&store, "OWN001", &["@TERN01"]);
    let long = "x".repeat(1024);
    let said = json!({"s-tern": word(&long), "s-tern2": word("a")});
    assert_eq!(
        heard(&socket, "tern", &[(&sent, "sent")], Some(said)).await,
        json!({"Ok": "Noted"}),
        "the word is taken"
    );
    assert_eq!(
        store.far_has(&sent),
        Some(vec![("tern".to_owned(), true)]),
        "and the line it said it sent is noted as sent"
    );
    // Longer than the five seconds a word that is kept is given
    // to come into the record, so one kept would be said by now.
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert_eq!(
        (
            stuck(&socket, "s-tern").await,
            stuck(&socket, "s-tern2").await
        ),
        (Value::Null, Value::Null),
        "no session is said stuck on a part of what was said"
    );
}
