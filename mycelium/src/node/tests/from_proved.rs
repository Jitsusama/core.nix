//! A line that says its sender was proved. A line's `from` is what
//! the process that asked the send said, and a program that is no
//! session says a line under a session's name: both read alike. So
//! the node writes `from_proved` into a line it was asked to send
//! by the session the line names, proved as the asker of an act is,
//! and hands the key to a reader only for a line it wrote it into
//! or took it with over a link. A line that lacks the key goes as
//! it always did.

use super::*;
use crate::group::Pattern;
use crate::record::Message;

/// The key a node writes into a line whose sender it proved.
const KEY: &str = "from_proved";

/// What the node at `socket` sends as it is asked to say a line to
/// WCJQSG under the name `from`.
async fn says(socket: &Path, from: &str) -> Message {
    let line = json!({"from": from, "groups": ["peer.wcjqsg"], "text": "merged"});
    let asked: Request = serde_json::from_value(json!({"Send": line})).expect("a send");
    let answered = ask(socket.to_owned(), asked).await;
    let Ok(Response::Sent(sent)) = answered else {
        panic!("the line is sent: {answered:?}");
    };
    *sent
}

/// The lines to a peer the node at `socket` lists.
async fn listed_lines(socket: &Path) -> Vec<Message> {
    let asked = Request::Messages {
        groups: Pattern::new("peer.*").expect("a valid pattern"),
        limit: 10,
    };
    let answered = ask(socket.to_owned(), asked).await;
    let Ok(Response::Messages(all)) = answered else {
        panic!("the node lists its messages: {answered:?}");
    };
    all
}

/// The line from `from` that `node` holds.
fn held_from(node: &Shared<Memory>, from: &str) -> Message {
    let inner = node.lock();
    let mut held = inner.state.messages();
    let line = held.find(|one| one.from == from);
    line.cloned().expect("the node holds a line of theirs")
}

// HARBOR's session runs below its own pi, which the node proves as
// it proves who asks to end a hold. A line that process says as
// HARBOR is kept saying so. The same process under another
// session's name, and a process of the person's login under
// HARBOR's, are sent as they always were, and say nothing of it.
#[tokio::test]
async fn a_line_is_kept_as_proved_only_when_its_named_sessions_own_process_says_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;

    asks_below(&socket, P7003);
    let own = says(&socket, "HARBOR").await;
    assert_eq!(
        own.rest.get(KEY),
        Some(&json!(true)),
        "as its watchers hear it: {own:?}"
    );
    let kept = store.message(&own.id).expect("the line is in the store");
    assert_eq!(kept.get(KEY), Some(&json!(true)), "as it is kept: {kept}");

    let anothers = says(&socket, "OSPHT4").await;
    assert_eq!(
        (anothers.from.as_str(), anothers.rest.get(KEY)),
        ("OSPHT4", None),
        "HARBOR's process is not the session OSPHT4 names: {anothers:?}"
    );
    let kept = store
        .message(&anothers.id)
        .expect("it is sent all the same");
    assert_eq!(kept.get(KEY), None, "and kept without it: {kept}");

    asks_as_the_person(&socket);
    let programs = says(&socket, "HARBOR").await;
    assert_eq!(
        (programs.from.as_str(), programs.rest.get(KEY)),
        ("HARBOR", None),
        "a process below no session says as HARBOR unproved: {programs:?}"
    );
}

// The key is worth what only a node can write. A session's account
// writes the mesh's folder on a machine where it runs as the
// person, so a line laid there that says the key is one the node
// never proved: a reader of the node is handed it without the key,
// beside one the node did prove, which keeps it.
#[tokio::test]
async fn a_line_laid_in_the_store_saying_it_was_proved_is_handed_on_without_the_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7003);
    let own = says(&socket, "HARBOR").await;

    let draft = Draft {
        from: "OSPHT4".to_owned(),
        groups: vec![Group::new("peer.wcjqsg").expect("a valid group")],
        intent: Some(Intent::Fyi),
        text: "laid by hand".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    };
    let (laid, mut body) = mesh::written(&draft, 1);
    body[KEY] = json!(true);
    store.send_here(&laid, body);

    let read = async || {
        let lines = listed_lines(&socket).await;
        let of = |id: &str| lines.iter().find(|one| one.id == id).cloned();
        (of(&laid), of(&own.id))
    };
    // The node reads the line off its own thread: the wait ends as it
    // lists it, and the tests' patience only bounds a node that never
    // does.
    let listed = async {
        loop {
            if let (Some(by_hand), proved) = read().await {
                break (by_hand, proved);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let listed = tokio::time::timeout(PATIENCE, listed).await;
    let (by_hand, proved) = listed.expect("the node reads the line laid in its store");
    assert_eq!(
        by_hand.rest.get(KEY),
        None,
        "a key the node never wrote reached a reader: {by_hand:?}"
    );
    let proved = proved.expect("the node lists the line it sent");
    assert_eq!(
        proved.rest.get(KEY),
        Some(&json!(true)),
        "the one it proved keeps it: {proved:?}"
    );
}

// A file is read by its name, and the id it says is its writer's
// word. One laid under a name of its own that says the id of a line
// the node proved, another sender and the key is read without the
// key by a node that holds neither line: whether it reads its store
// whole or that one file as its change is told.
#[tokio::test]
async fn a_file_that_says_a_proved_lines_id_is_read_without_the_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7003);
    let own = says(&socket, "HARBOR").await;

    let mut forged = store.message(&own.id).expect("the line is in the store");
    forged["from"] = json!("OSPHT4");
    forged[KEY] = json!(true);
    let sent = own
        .id
        .split('-')
        .next()
        .and_then(|ms| ms.parse::<i64>().ok());
    let sent = sent.expect("an id opens with when it was sent");
    let laid = format!("{}-OSPHT4-1-00000000", sent - 1_000);
    store.miss(&laid, forged);

    let whole = tempfile::tempdir().expect("a temporary folder");
    let node = read_abreast::skiff_over(whole.path(), &store);
    node.read_messages();
    assert_eq!(
        held_from(&node, "OSPHT4").rest.get(KEY),
        None,
        "read with the store whole, it kept a key no node wrote"
    );
    let alone = tempfile::tempdir().expect("a temporary folder");
    let node = read_abreast::skiff_over(alone.path(), &store);
    node.read_message(&laid);
    assert_eq!(
        held_from(&node, "OSPHT4").rest.get(KEY),
        None,
        "read as its change is told, it kept a key no node wrote"
    );
}

// What a node proved it keeps in its memory alone, so a node that
// starts holds none of it. A line the node before it marked is a
// file that says the key, and is read as a line nobody proved.
#[tokio::test]
async fn a_line_a_node_marked_is_read_without_the_key_by_a_node_started_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7003);
    let own = says(&socket, "HARBOR").await;
    let kept = store.message(&own.id).expect("the line is in the store");
    assert_eq!(
        kept.get(KEY),
        Some(&json!(true)),
        "as the node that proved it kept it: {kept}"
    );

    let after = Memory::default();
    after.miss(&own.id, kept);
    let started = tempfile::tempdir().expect("a temporary folder");
    let node = read_abreast::skiff_over(started.path(), &after);
    node.read_messages();
    assert_eq!(
        held_from(&node, "HARBOR").rest.get(KEY),
        None,
        "a node that proved nothing read the line as proved"
    );
}

// What a node proved is every word its sender asked for. A proved
// line's file written again with words more, as that it ends a
// hold, says what nobody asked the node to send, and a node that
// holds no line of that id reads it without the key.
#[tokio::test]
async fn a_proved_lines_file_that_says_a_word_more_is_read_without_the_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7003);
    let own = says(&socket, "HARBOR").await;

    let mut again = store.message(&own.id).expect("the line is in the store");
    again["endsHold"] = json!(true);
    again["aside"] = json!("more");
    again[KEY] = json!(true);
    store.miss(&own.id, again);
    let started = tempfile::tempdir().expect("a temporary folder");
    let node = read_abreast::skiff_over(started.path(), &store);
    node.read_messages();
    let held = held_from(&node, "HARBOR");
    assert_eq!(
        held.rest.get("aside"),
        Some(&json!("more")),
        "the file is read as it was written again"
    );
    assert_eq!(
        held.rest.get(KEY),
        None,
        "a word its sender never said was read as proved"
    );
}

// A node keeps what it proved of its newest lines and no more, so
// its memory of them is bounded. The line one past the most it
// keeps is read by a node over the same store as a line nobody
// proved, and the newest as proved.
#[tokio::test]
async fn a_proved_line_past_the_most_a_node_keeps_is_read_without_the_key() {
    /// The most lines a node keeps as proved.
    const MOST: usize = 4_096;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7003);
    let oldest = says(&socket, "HARBOR").await.id;
    let mut newest = oldest.clone();
    for _ in 0..MOST {
        newest = says(&socket, "HARBOR").await.id;
    }

    let started = tempfile::tempdir().expect("a temporary folder");
    let node = read_abreast::skiff_over(started.path(), &store);
    node.read_messages();
    let key_of = |id: &str| {
        let inner = node.lock();
        let mut held = inner.state.messages();
        let line = held.find(|one| one.id == id);
        let line = line.expect("the node holds the line");
        line.rest.get(KEY).cloned()
    };
    assert_eq!(
        key_of(&oldest),
        None,
        "the line past the most kept was read as proved"
    );
    assert_eq!(
        key_of(&newest),
        Some(json!(true)),
        "the newest line proved was read as nobody's"
    );
}

/// The 64 hex a node keeps the words of `body` by: a digest of every
/// key of it but those a machine writes into a line on its way.
fn words(body: &Value) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    let on_its_way = [KEY, "heardFrom", "filed"];
    let said = body.as_object().into_iter().flatten();
    let said: BTreeMap<&String, &Value> = said
        .filter(|(key, _)| !on_its_way.contains(&key.as_str()))
        .collect();
    let mut hex = String::new();
    for byte in sha2::Sha256::digest(json!(said).to_string()) {
        // Writing to a string never fails.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// A line tern's session says to WCJQSG, the `n`th, as tern's node
/// sends one whose sender it proved: its id and what it says.
fn terns_line(n: u32) -> (String, Value) {
    let draft = Draft {
        from: "TERN01".to_owned(),
        groups: vec![Group::new("peer.wcjqsg").expect("a valid group")],
        intent: Some(Intent::Fyi),
        text: format!("said on tern, {n}"),
        re: None,
        realm: None,
        proposes: false,
    };
    let (id, mut body) = mesh::written(&draft, n);
    body[KEY] = json!(true);
    (id, body)
}

/// What the node at `socket` answers a process that says, as the
/// end of its link with `machine`, that it took the line `id` as
/// proved in the words of `body`.
async fn took(socket: &Path, machine: &str, id: &str, body: &Value) -> Value {
    let word = json!({"machine": machine, "lines": [[id, words(body)]]});
    nowhere::asked(socket, json!({ "TookProved": word })).await
}

/// The key as the node at `socket` lists the line `id` with it, once
/// it lists the line.
async fn listed_key(socket: &Path, id: &str) -> Option<Value> {
    // The node reads a line laid in its store off its own thread:
    // the wait ends as it lists it, and the tests' patience only
    // bounds a node that never does.
    let listed = async {
        loop {
            let lines = listed_lines(socket).await;
            if let Some(line) = lines.iter().find(|one| one.id == id) {
                break line.rest.get(KEY).cloned();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let listed = tokio::time::timeout(PATIENCE, listed).await;
    listed.expect("the node reads the line laid in its store")
}

// The harm: a line its own node proved read as one nobody proved
// on every other machine. A machine that is dialled runs its end of
// that link apart from its node, as SSH starts it, so the end took
// the key in its own memory and wrote the file, and its node, which
// keeps what it proved in its memory alone, struck the key as it
// read the file. The end says to its node what it took, before it
// writes the file, and the node hands the line on with the key. It
// answers too which lines it keeps as proved, for such an end to
// send the key by, a bounded number an ask.
#[tokio::test(start_paused = true)]
async fn a_line_an_end_apart_took_as_proved_is_handed_on_with_the_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = nowhere::skiff_beside_tern(dir.path(), &store).await;
    nowhere::holds_claim(&socket, "tern");
    let (id, body) = terns_line(1);

    assert_eq!(
        took(&socket, "tern", &id, &body).await,
        json!({"Ok": "Noted"}),
        "the word of the end of tern's link is taken"
    );
    store.send_here(&id, body.clone());
    assert_eq!(
        listed_key(&socket, &id).await,
        Some(json!(true)),
        "the line tern's node proved is listed as proved"
    );

    let other = "0".repeat(64);
    let lines = json!([[id, words(&body)], [id, other], ["no-line", words(&body)]]);
    let kept = nowhere::asked(&socket, json!({"Proved": {"lines": lines}})).await;
    assert_eq!(
        kept,
        json!({"Ok": {"Proved": [id]}}),
        "it keeps the line in the words it was proved in, and no other"
    );
    let many: Vec<Value> = (0..257)
        .map(|nth| json!([format!("m{nth}"), other]))
        .collect();
    let past = nowhere::asked(&socket, json!({"Proved": {"lines": many}})).await;
    let why = past["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains("256"),
        "an ask of more lines than one ask may name is refused: {past}"
    );
    let word = json!({"machine": "tern", "lines": many});
    let past = nowhere::asked(&socket, json!({ "TookProved": word })).await;
    let why = past["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains("256"),
        "a word of more lines than one word may name is refused: {past}"
    );
}

// The node believes that word of one process alone: the one it
// proves is the end of its link with the machine the word names.
// A line this machine holds already is no line that end took. And
// what a far end's lines are kept by takes nothing from the lines
// this node proved itself.
#[tokio::test(start_paused = true)]
async fn a_word_that_a_line_was_taken_as_proved_is_believed_of_its_links_end_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = nowhere::skiff_beside_tern(dir.path(), &store).await;
    let (unclaimed, said) = terns_line(1);
    let answer = took(&socket, "tern", &unclaimed, &said).await;
    assert!(
        answer.get("Err").is_some(),
        "a process that holds no claim on tern is refused: {answer}"
    );
    store.send_here(&unclaimed, said);
    assert_eq!(
        listed_key(&socket, &unclaimed).await,
        None,
        "and the line it named is listed as one nobody proved"
    );

    nowhere::holds_claim(&socket, "tern");
    let (wrens, said) = terns_line(2);
    let answer = took(&socket, "wren", &wrens, &said).await;
    assert!(
        answer.get("Err").is_some(),
        "the end of tern's link says nothing of wren's: {answer}"
    );
    let (held, said) = terns_line(3);
    store.send_here(&held, said.clone());
    assert_eq!(listed_key(&socket, &held).await, None, "a file's own key");
    assert_eq!(
        took(&socket, "tern", &held, &said).await,
        json!({"Ok": "Noted"}),
        "its word is taken, a line held here passed over"
    );
    let (taken, said) = terns_line(4);
    assert_eq!(
        took(&socket, "tern", &taken, &said).await,
        json!({"Ok": "Noted"}),
        "the word of the end of tern's link is taken"
    );
    store.send_here(&taken, said);
    assert_eq!(
        listed_key(&socket, &taken).await,
        Some(json!(true)),
        "the line that end took is listed as proved"
    );
    let lines = json!([[held, words(&store.message(&held).expect("it is held"))]]);
    let kept = nowhere::asked(&socket, json!({"Proved": {"lines": lines}})).await;
    assert_eq!(
        kept,
        json!({"Ok": {"Proved": []}}),
        "a line this machine held already is kept as proved on no end's word"
    );
}
