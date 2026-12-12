//! `mycelium sprout --quest`, which names the quest a sprouted
//! session works: said to the node's own socket and to a worker
//! socket alike, and only where it is named; held to a quest's id by
//! the command before either is asked; and of a node from before the
//! word, asked once and no more, the command saying what that node
//! does take.
//!
//! The lead's ruling of 11 December 2026: a harness never writes a
//! socket, it runs this command, so a quest a cell has made for work
//! reaches the lane it starts for it by this option or not at all.

use std::path::Path;

mod sprout;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};

/// What a node answers a sprout that started, in `folder`.
fn started_in(folder: &Path) -> serde_json::Value {
    serde_json::json!({"Ok": {"Started": {
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
    }}})
}

/// What a worker socket answers a sprout whose lane began.
fn sprouted() -> serde_json::Value {
    serde_json::json!({"Ok": {"Sprouted": {"machine": "tern", "held": "7e7e7e7e"}}})
}

/// The one ask in `asked`, read as JSON.
fn the_one_ask(asked: &std::sync::Mutex<Vec<String>>) -> serde_json::Value {
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(asked.len(), 1, "one ask: {asked:?}");
    serde_json::from_str(&asked[0]).expect("an ask is JSON")
}

// A node from before the word refuses any sprout that says the key,
// so one that names no quest never says it: such a sprout starts on
// every node, as it did.
#[test]
fn a_sprout_naming_no_quest_says_no_such_key_to_either_socket() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("now.sock");
    let asked = node_answering(&own, vec![always(started_in(&rows))]);
    let named = ["--socket", own.to_str().expect("a socket said in words")];
    let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);
    assert!(ran, "it started at the node's own socket: {said}");
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"].get("quest"), None, "no such key: {ask}");

    let worker = home.path().join("worker.sock");
    let asked = node_answering(&worker, vec![always(sprouted())]);
    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &[]);
    assert!(ran, "it started below its hold: {said}");
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"].get("quest"), None, "no such key: {ask}");
}
