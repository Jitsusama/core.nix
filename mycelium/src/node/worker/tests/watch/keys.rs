//! What a watch's ask may hold beside what this build reads, and the
//! lines a watch is said, in their order: a key this build doesn't
//! know is passed over, its watch answered and first said what one
//! that names none is; and after `Watching` the next line is the
//! watch's first state, though it holds nothing, and then each
//! message as it comes.

use super::*;

/// How long a line of the node's is waited for before a case fails.
const PATIENCE: Duration = Duration::from_secs(10);

/// Runs `case` off the node's thread, against the worker's socket of
/// a node that runs alone and the store it reads, with the session
/// `01b5` present as 7WRKR5 for as long as the case runs.
async fn with_01b5_present(case: impl FnOnce(&Path, &Memory) + Send + 'static) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (stop, node) = alone_with(
        &store,
        &dir.path().join("mycelium").join("work.sock"),
        worker_beside(dir.path(), own_uid()),
    );
    let ran = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker).patient(PATIENCE);
        let asked = present.ask(&json!({"Presence": {"presence": presence("01b5", "7WRKR5")}}));
        assert_eq!(asked, json!({"Ok": "Present"}), "its presence is held");
        case(&worker, &store);
    });
    ran.await.expect("the case's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// A message to 7WRKR5, said through `store` with an id that ends in
/// `tail`: the id it was kept by.
fn said_to_7wrkr5(store: &Memory, tail: &str) -> String {
    let now = jiff::Timestamp::now();
    let id = format!("{}-P9R1KI-1-{tail}", now.as_millisecond());
    let body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
        "to": ["@7WRKR5"], "text": "a word",
    });
    store.send_here(&id, body);
    id
}

/// A watch for `01b5` opened with `ask`, once the node answered it
/// `Watching`: the client it is kept by, whose next line is the
/// first the watch is said.
fn watching(worker: &Path, ask: &Value) -> Client {
    let mut watch = Client::connect(worker).patient(PATIENCE);
    assert_eq!(
        watch.ask(&json!({"Watch": ask})),
        json!({"Ok": "Watching"}),
        "the watch is answered as begun"
    );
    watch
}

/// The ids of the messages a first state, `line`, holds.
fn first_state(line: &Value) -> Vec<String> {
    let messages = line["MessagesChanged"]["messages"].as_array();
    let id = |message: &Value| message["id"].as_str().map(str::to_owned);
    (messages.expect("a first state of messages").iter())
        .map(|message| id(message).expect("a message bears its id"))
        .collect()
}

/// Says 7WRKR5 a message through `store`, its id ending in `tail`,
/// and waits for the node to say it to a watch of `01b5`, so the
/// node holds it for a watch opened after: the id.
fn held_by_the_node(worker: &Path, store: &Memory, tail: &str) -> String {
    let mut watch = watching(worker, &json!({"session": "01b5"}));
    let first = watch.next();
    let id = said_to_7wrkr5(store, tail);
    let line = watch.next();
    assert_eq!(
        line["Message"]["message"]["id"],
        json!(id),
        "the node says the message its store was told, after {first}: {line}"
    );
    id
}

// A session's harness may be newer than its node, and ask a watch
// with a key that node's build has no reading of. The node passes
// such a key over, whatever it holds: the watch begins and is first
// said what one that named no such key is. So a harness can't tell
// by the answer whether its node read the key, and a build that
// takes to refusing one reddens here.
#[tokio::test]
async fn a_watch_that_names_a_key_this_build_doesnt_know_is_first_said_what_one_naming_none_is() {
    with_01b5_present(|worker, store| {
        let heard = held_by_the_node(worker, store, "a");
        let plain = json!({"session": "01b5", "recent": 1});
        let wanted = first_state(&watching(worker, &plain).next());
        assert_eq!(
            wanted,
            [heard],
            "a watch that names no such key is first said the one message"
        );
        for unknown in [json!(true), json!({"deep": ["er", 1]}), Value::Null] {
            let mut ask = plain.clone();
            ask["a_key_of_no_build"] = unknown.clone();
            assert_eq!(
                first_state(&watching(worker, &ask).next()),
                wanted,
                "a watch that names a key of no build, holding {unknown}, is first said \
                 what one that names none is"
            );
        }
    })
    .await;
}

// A watch is said lines of three kinds, in one order: `Watching`,
// then its first state, and then each message within its reach as it
// comes. The first state is said though the watch asked for none of
// the latest and so it holds nothing: the line after `Watching` is a
// first state always, and a message that comes later is a line of
// its own after it.
#[tokio::test]
async fn a_watch_is_said_its_first_state_though_it_holds_nothing_and_then_each_message() {
    with_01b5_present(|worker, store| {
        held_by_the_node(worker, store, "a");
        let mut watch = watching(worker, &json!({"session": "01b5"}));
        assert_eq!(
            watch.next(),
            json!({"MessagesChanged": {"messages": []}}),
            "a first state of nothing, the line after `Watching`, though a message is held"
        );
        let after = said_to_7wrkr5(store, "b");
        let line = watch.next();
        assert_eq!(
            line["Message"]["message"]["id"],
            json!(after),
            "the message that came since, as a line of its own: {line}"
        );
        let kinds = line.as_object().expect("a line is an object");
        let kinds: Vec<&String> = kinds.keys().collect();
        assert_eq!(kinds, ["Message"], "the line holds its one kind");
    })
    .await;
}
