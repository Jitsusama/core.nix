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

/// Every line `node` holds, oldest first, each whole as a reader of
/// its words is handed it.
fn held_whole(node: &Shared<Memory>) -> Vec<Message> {
    let found = node.lock().state.recent(&Pattern::everything(), usize::MAX);
    node.whole(found)
}

/// The line from `from` that `node` holds.
fn held_from(node: &Shared<Memory>, from: &str) -> Message {
    let line = held_whole(node).into_iter().find(|one| one.from == from);
    line.expect("the node holds a line of theirs")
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
    let held = held_whole(&node);
    let key_of = |id: &str| {
        let line = held.iter().find(|one| one.id == id);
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
