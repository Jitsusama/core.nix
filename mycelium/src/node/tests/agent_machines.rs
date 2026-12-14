//! The machines made for agents to share, as a node is asked of them
//! by either of the request's two words: the word it answers in, and
//! that it judges an ask alike whichever word brought it.

use serde_json::{Value, json};

use super::*;

/// A node whose list of the machines made for agents to share names
/// tern and wren, each put there by hand, in a folder that stands as
/// long as the first of the two returned does.
fn naming_two() -> (tempfile::TempDir, Shared<Memory>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    fs::write(dir.path().join("agent-rooms"), "tern\nwren\n").expect("the list is written");
    (dir, shared)
}

/// What the node of `shared` answers the line `asked`, as it writes it
/// to whatever asked.
pub(super) async fn answers(shared: &Shared<Memory>, asked: Value) -> Value {
    let request = serde_json::from_value::<Request>(asked).map_err(|error| error.to_string());
    let line = as_line(&answered(shared, request).await).expect("an answer is a line");
    serde_json::from_slice(&line).expect("the line is JSON")
}

// The word every command out says: what a node answers it is read by
// programs that know no other, so it stays as it is, key for key.
#[tokio::test]
async fn a_node_asked_by_the_earlier_word_answers_in_it() {
    let (_dir, shared) = naming_two();

    let answered = answers(&shared, json!({"Rooms": {"act": "list"}})).await;

    assert_eq!(
        answered,
        json!({"Ok": {"Rooms": {"rooms": ["tern", "wren"]}}}),
        "the earlier word is answered in the earlier word, its key with it"
    );
}

// The word the request is to have. A node from before it reads the
// word as none it knows, so a command says it only once every node
// answers it: this node does, in the same word, its key saying what
// it lists.
#[tokio::test]
async fn a_node_asked_by_the_later_word_answers_in_it() {
    let (_dir, shared) = naming_two();

    let answered = answers(&shared, json!({"AgentMachines": {"act": "list"}})).await;

    assert_eq!(
        answered,
        json!({"Ok": {"AgentMachines": {"machines": ["tern", "wren"]}}}),
        "the later word is answered in the later word, its key with it"
    );
}

#[tokio::test]
async fn a_machine_is_taken_out_by_the_later_word_as_by_the_earlier() {
    let (dir, shared) = naming_two();

    let taken_out = json!({"AgentMachines": {"act": "remove", "machine": "tern"}});
    let answered = answers(&shared, taken_out).await;

    assert_eq!(
        answered,
        json!({"Ok": {"AgentMachines": {"machines": ["wren"]}}}),
        "what is left is answered, in the word asked"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("agent-rooms")).expect("the list is read"),
        "wren\n",
        "and the list the node keeps says so"
    );
}

// Who may name a machine is judged by who asks and what the book
// holds, never by the word the ask came in: nothing here proves who
// asks, so the ask is refused, in the one refusal's words.
#[tokio::test]
async fn a_machine_is_named_by_the_later_word_only_as_by_the_earlier() {
    let (dir, shared) = naming_two();
    let named = |word: &str| json!({word: {"act": "add", "machine": "skiff"}});

    let by_the_earlier = answers(&shared, named("Rooms")).await;
    let by_the_later = answers(&shared, named("AgentMachines")).await;

    assert!(
        by_the_earlier.get("Err").is_some_and(Value::is_string),
        "an asker nothing proves names no machine: {by_the_earlier}"
    );
    assert_eq!(
        by_the_later, by_the_earlier,
        "and the later word is refused as the earlier is, word for word"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("agent-rooms")).expect("the list is read"),
        "tern\nwren\n",
        "so the list stands as it was"
    );
}

// What a command sends is the request written out, so the later word
// is written as it is read, a machine named only where one is.
#[test]
fn a_request_by_the_later_word_is_written_as_it_is_read() {
    for asked in [
        json!({"AgentMachines": {"act": "list"}}),
        json!({"AgentMachines": {"act": "add", "machine": "tern"}}),
        json!({"AgentMachines": {"act": "remove", "machine": "tern"}}),
    ] {
        let read = serde_json::from_value::<Request>(asked.clone());
        let written = read.as_ref().map(|read| json!(read)).ok();
        assert_eq!(
            written.as_ref(),
            Some(&asked),
            "{asked} is read as a request and written back the same: {read:?}"
        );
    }
}
