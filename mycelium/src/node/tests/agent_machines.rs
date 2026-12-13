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
async fn answers(shared: &Shared<Memory>, asked: Value) -> Value {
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
