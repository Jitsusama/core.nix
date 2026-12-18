//! What `mycelium run --stranger` says where its node lists no
//! machine that says the words a stranger's run goes through, run
//! as its own process against a stand-in node.
//!
//! A node from before the word reads past it on a run and on every
//! machine's fence, so it would run a stranger's code as the
//! person's own and lists no machine that runs one. The command
//! reads that list before it asks, and asks no run where the list
//! says none.

use mycelium::run::stranger::says_none;
use serde_json::{Value, json};

mod stand_in;

/// What the stand-in says of `ask`: that it keeps no machine, and
/// of any run that it ran on tern and ended well.
fn answers(ask: &Value) -> Vec<String> {
    if ask == &json!("Machines") {
        vec![r#"{"Ok":{"Machines":[]}}"#.to_owned()]
    } else {
        stand_in::ran()
    }
}

#[test]
fn a_strangers_run_is_asked_of_no_node_that_lists_no_machine_running_one() {
    let (dir, asked) = stand_in::harbour(answers);
    let words = ["run", "--stranger", "--need", "machine=tern", "--", "true"];
    let ran = stand_in::asking(&words, dir.path()).output();
    let ran = ran.expect("mycelium runs");
    let why = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(
        (ran.status.code(), why.as_str()),
        (
            Some(255),
            format!("mycelium: {}\n", says_none("tern")).as_str()
        ),
        "it never ran, and says which machine says no words for one"
    );
    assert!(ran.stdout.is_empty(), "and prints nothing: {ran:?}");
    let asks = asked.lock().expect("the asks kept").clone();
    assert_eq!(
        asks,
        [json!("Machines")],
        "its node is asked what its machines say, and no run"
    );
}
