//! A session's entries asked as a session, of a node that judges no
//! such ask: refused whole, in words that name the session that
//! asked, the machine whose node answers and the session asked for,
//! with no reader hearing of it; and an ask in no ask's shape
//! refused first, in that shape's own words.

use super::*;

/// The line a link's end writes its node for such an ask and, after
/// it, the line a node that judges none answers: one text for this
/// file's case and a link's.
const LINES: &str = include_str!("../../../wire/tests/entries_as.jsonl");

/// Hands `node` the ask `line` on a connection of its own, as the
/// end of a link writes it, and answers what the node says there.
async fn handed(node: &Shared<Memory>, line: &str) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    asking
        .write_all(format!("{line}\n").as_bytes())
        .await
        .expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// Asks `node` for what `entries` names as the session `asker`, as
/// the end of tern's link writes the ask, proven and made, and
/// answers what the node says there.
async fn asked_as(node: &Shared<Memory>, asker: &str, entries: Value) -> Said {
    let ask = json!({"EntriesAs": {
        "from": MAKER,
        "asker": asker,
        "asked": entries,
        "proven": true,
        "made": true,
    }});
    handed(node, &ask.to_string()).await
}

// A node that judges no ask made as a session answers none: its
// refusal names the session that asked, its own machine and the
// session asked for, and ends on who to ask.
#[tokio::test]
async fn entries_asked_as_a_session_are_refused_whole_and_no_reader_hears() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    reads(&mut node, dir.path(), "true", &entry("e1"));
    let mut kept = LINES.lines();
    let ask = kept.next().expect("the kept text opens on the ask");
    let refusal = kept.next().expect("the kept text holds the refusal next");
    let refusal: Value = serde_json::from_str(refusal).expect("the kept refusal is JSON");
    let mut said = handed(&node, ask).await;
    assert_eq!(
        next(&mut said).await,
        refusal,
        "wanted skiff's node to answer the kept ask by the kept refusal, whole"
    );
    let mut said = asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"})).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "entries asked as session s-osprey-01 aren't judged by skiff's node, so \
                       none were read; ask session s-tern-02's quest for them"}),
        "wanted skiff's node to refuse the ask whole, naming itself"
    );
    node.machine = "osprey".to_owned();
    let mut said = asked_as(&node, "s-kite-07", json!({"session": "s-gull-09"})).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "entries asked as session s-kite-07 aren't judged by osprey's node, so \
                       none were read; ask session s-gull-09's quest for them"}),
        "wanted osprey's node to refuse the ask whole, naming itself"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of any of the three"
    );
}

/// The line a node on `machine` refuses the session `asker` the
/// entries of `session` by.
fn unjudged(asker: &str, machine: &str, session: &str) -> Value {
    json!({"Err": format!(
        "entries asked as session {asker} aren't judged by {machine}'s node, so none were \
         read; ask session {session}'s quest for them"
    )})
}

// The refusal says back two ids and a machine's name, each as long
// as it comes: 206 characters where both ids are the 36 a harness
// makes and the name is 34, and whole where each id is the
// longest its shape lets, 64 for the session that asks and 96 for
// the one asked for.
#[tokio::test]
async fn the_refusal_of_entries_asked_as_a_session_holds_ids_as_long_as_they_come() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    let machine = "kestrel-heron-kite-gull-wren-00001";
    node.machine = machine.to_owned();
    let asker = "0191e8a2-7c1d-7b3e-9f40-5a6b7c8d9e0f";
    let session = "0191e8a2-7c1d-7b3e-9f40-0f9e8d7c6b5a";
    let mut said = asked_as(&node, asker, json!({"session": session})).await;
    let refused = next(&mut said).await;
    assert_eq!(
        refused,
        unjudged(asker, machine, session),
        "wanted the refusal whole of ids a harness makes"
    );
    let long = refused.get("Err").and_then(Value::as_str).map(str::len);
    assert_eq!(
        long,
        Some(206),
        "wanted that refusal 206 characters long: {refused}"
    );
    let (asker, session) = ("a".repeat(64), "b".repeat(96));
    let mut said = asked_as(&node, &asker, json!({"session": session})).await;
    assert_eq!(
        next(&mut said).await,
        unjudged(&asker, machine, &session),
        "wanted the refusal whole of the longest ids"
    );
}

// The session asked for is said back in the refusal, so the entries
// asked are held to an ask's shape before anything is said of them:
// a name that is no id is refused in that shape's words, which say
// nothing of it back.
#[tokio::test]
async fn entries_asked_as_a_session_in_no_asks_shape_are_refused_in_that_shapes_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    reads(&mut node, dir.path(), "true", &entry("e1"));
    let mut said = asked_as(&node, "s-osprey-01", json!({"session": "../s-tern-02"})).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "a session is named by its id, of letters, digits, - and _, 96 at most"}),
        "wanted the shape's own refusal, saying back nothing of the name asked"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}
