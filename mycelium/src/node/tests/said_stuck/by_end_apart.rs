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

/// What the record of `session` comes to say it is stuck on: `wanted`,
/// or what it still says five seconds on.
async fn comes_to(socket: &Path, session: &str, wanted: &Value) -> Value {
    let mut said = stuck(socket, session).await;
    for _ in 0..50 {
        if said == *wanted {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        said = stuck(socket, session).await;
    }
    said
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

// The harm: home's node says a session of its own stuck on a
// silent step, and a worker's record of that session says nothing.
// Home dials its workers, so the worker's end of that link runs
// apart from the worker's node and hears the word where that node
// never reads. The end says it to its node, and the record says it
// whole, as a word an end of the node's own heard is said.
#[tokio::test(start_paused = true)]
async fn what_an_end_apart_heard_a_far_session_is_stuck_on_is_said_in_its_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");

    let mut said = word("bash: cd /tmp; command -v dt");
    said["seen"] = json!({"by": "a later build"});
    assert_eq!(
        heard(&socket, "tern", &[], Some(json!({"s-tern": said}))).await,
        json!({"Ok": "Noted"}),
        "the node takes the word of the process that holds tern's claim"
    );
    assert_eq!(
        comes_to(&socket, "s-tern", &said).await,
        said,
        "the record of tern's session says it whole, a key this build knows nothing of in it"
    );
    assert_eq!(
        stuck(&socket, "s-own").await,
        Value::Null,
        "skiff's own session is said stuck on nothing"
    );
}

// A word is a machine's claim of a session that machine says, so it
// is read beside a presence that machine says and beside no other:
// not a session of this machine's, whose own node says what it is
// stuck on, nor one a third machine says.
#[tokio::test(start_paused = true)]
async fn a_word_is_read_only_of_a_session_whose_presence_its_machine_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let mut own = answers_to("s-own", "OWN001");
    own["stuck"] = json!({"why": "peer-silent", "since": 1_797_500_000_000_i64,
                          "by": "session", "of": "a question to REEF01"});
    store.start_here("s-own", own, true);
    holds_claim(&socket, "tern");

    let all = json!({"s-tern": word("a"), "s-wren": word("b"), "s-own": word("c")});
    assert_eq!(
        heard(&socket, "tern", &[], Some(all)).await,
        json!({"Ok": "Noted"}),
        "the word is taken"
    );
    assert_eq!(
        comes_to(&socket, "s-tern", &word("a")).await,
        word("a"),
        "tern's own session is said stuck as tern's end heard"
    );
    assert_eq!(
        stuck(&socket, "s-wren").await,
        Value::Null,
        "a session wren says is said stuck on nothing by tern's word"
    );
    let own = stuck(&socket, "s-own").await;
    assert_eq!(
        (&own["why"], &own["of"]),
        (&json!("peer-silent"), &json!("a question to REEF01")),
        "and skiff's own session as skiff's node says, not as tern's end did"
    );
}

// What an end says of the sessions is all its far machine says now:
// it takes the place of all that end said before, so a session it
// names no more is stuck no more. A word that says nothing of them,
// as an end from before the key says its lines, leaves what was said.
#[tokio::test(start_paused = true)]
async fn each_word_of_an_end_apart_takes_the_place_of_all_it_said_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    store.start_elsewhere("s-tern2", "tern", answers_to("s-tern2", "TERN02"));
    holds_claim(&socket, "tern");

    heard(&socket, "tern", &[], Some(json!({"s-tern": word("a")}))).await;
    assert_eq!(
        comes_to(&socket, "s-tern", &word("a")).await,
        word("a"),
        "the first is said"
    );
    heard(&socket, "tern", &[], Some(json!({"s-tern2": word("b")}))).await;
    assert_eq!(
        comes_to(&socket, "s-tern2", &word("b")).await,
        word("b"),
        "then the second"
    );
    assert_eq!(
        comes_to(&socket, "s-tern", &Value::Null).await,
        Value::Null,
        "and the first, named no more, is stuck no more"
    );
    heard(&socket, "tern", &[], None).await;
    // Longer than the five seconds a change is given to come into
    // the record, so a word let go would be gone from it by now.
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert_eq!(
        stuck(&socket, "s-tern2").await,
        word("b"),
        "a word that says nothing of the sessions leaves what was said"
    );
    heard(&socket, "tern", &[], Some(json!({}))).await;
    assert_eq!(
        comes_to(&socket, "s-tern2", &Value::Null).await,
        Value::Null,
        "and one that says none is stuck takes it all back"
    );
}

// A word of stuck that outlives who said it is worse than none. An
// end says a word each minute while its link stands, so what it
// said of the sessions is kept for as long as its word of a line
// held back counts, two minutes, and let go then.
#[tokio::test(start_paused = true)]
async fn what_an_end_apart_heard_is_let_go_once_it_says_nothing_for_two_minutes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");

    let said = json!({"s-tern": word("a")});
    heard(&socket, "tern", &[], Some(said.clone())).await;
    assert_eq!(
        comes_to(&socket, "s-tern", &word("a")).await,
        word("a"),
        "the word is said"
    );
    // A minute, as an end goes between two words while nothing moves.
    tokio::time::sleep(Duration::from_secs(60)).await;
    heard(&socket, "tern", &[], Some(said)).await;
    // Less than the two minutes the node keeps what an end said,
    // counted from that end's last word and not from its first.
    tokio::time::sleep(Duration::from_secs(100)).await;
    assert_eq!(
        stuck(&socket, "s-tern").await,
        word("a"),
        "it stands a hundred seconds after the end's last word"
    );
    // Past those two minutes, with the hundred seconds before it.
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert_eq!(
        comes_to(&socket, "s-tern", &Value::Null).await,
        Value::Null,
        "and is let go once the end said nothing for two minutes"
    );
}

// A link that drops leaves its far machine's sessions reading out
// of reach, and nothing that machine said of one holds from then:
// its word is let go, not kept for when the session is in reach
// again, when only a word said since then is read.
#[tokio::test(start_paused = true)]
async fn what_an_end_apart_heard_of_a_session_is_let_go_as_it_goes_out_of_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");

    let said = json!({"s-tern": word("a")});
    heard(&socket, "tern", &[], Some(said.clone())).await;
    assert_eq!(
        comes_to(&socket, "s-tern", &word("a")).await,
        word("a"),
        "the word is said"
    );
    let now = jiff::Timestamp::now().as_millisecond();
    store
        .mark_unreachable("s-tern", "tern", now, None, now)
        .expect("the session is marked out of reach");
    assert_eq!(
        comes_to(&socket, "s-tern", &Value::Null).await,
        Value::Null,
        "out of reach, it is said stuck on nothing"
    );
    store
        .put_presence("s-tern", "tern", &answers_to("s-tern", "TERN01"))
        .expect("tern says its session again");
    // Longer than the five seconds a change is given to come into
    // the record, so a word read again would be said by now.
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert_eq!(
        stuck(&socket, "s-tern").await,
        Value::Null,
        "in reach again, what was said before it went is not read"
    );
    heard(&socket, "tern", &[], Some(said)).await;
    assert_eq!(
        comes_to(&socket, "s-tern", &word("a")).await,
        word("a"),
        "and what the end says since is"
    );
}
