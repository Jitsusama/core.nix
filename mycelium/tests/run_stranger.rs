//! What `mycelium run --stranger` says where its node lists no
//! machine that says the words a stranger's run goes through, run
//! as its own process against a stand-in node.
//!
//! A node from before the word reads past it on a run and on every
//! machine's fence, so it would run a stranger's code as the
//! person's own and lists no machine that runs one. The command
//! reads that list before it asks, and asks no run where the list
//! says none. And what it asks where the run is laid too: its
//! laying under the key a stranger's rides under.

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

/// A node's answer that it keeps tern, which says words for a
/// stranger's run.
fn keeps_tern_saying_them() -> String {
    let runs = json!({
        "builders": [], "forges": [], "secrets": [],
        "runs": ["/nix/store/0-run", "--"],
        "runs_stranger": ["/nix/store/0-run", "--"],
    });
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "fence": {"strict": runs},
    });
    let tern = json!({
        "name": "tern", "measured_at": "2026-11-12T09:00:00Z", "state": "ready",
        "arch": "x86_64", "cpu": {}, "declared": declared,
    });
    json!({"Ok": {"Machines": [tern]}}).to_string()
}

/// What a node that lays a stranger's run says of each ask.
fn lays(ask: &Value) -> Vec<String> {
    if ask == &json!("Machines") {
        vec![keeps_tern_saying_them()]
    } else {
        stand_in::ran()
    }
}

/// What a node from before a stranger's run could be laid says of
/// each ask: it reads past the laying's key, and is left a run that
/// names no command.
fn lays_none(ask: &Value) -> Vec<String> {
    if ask == &json!("Machines") {
        vec![keeps_tern_saying_them()]
    } else {
        vec![r#"{"Err":"nothing to run: name a command"}"#.to_owned()]
    }
}

// A stranger's run was tied to its asker's connection, since the
// command refused to lay one. It lays one where a machine says the
// words a stranger's run goes through, under a key of its own: a
// node from before the key would lay a run said a stranger's beside
// `laid` in a scratch it takes away under it.
#[test]
fn a_strangers_run_is_laid_under_a_key_of_its_own() {
    let (dir, asked) = stand_in::harbour(lays);
    let need = ["--need", "machine=tern"];
    let words = ["run", "--lay", "--stranger", need[0], need[1], "--", "true"];
    let ran = stand_in::asking(&words, dir.path()).output();
    let ran = ran.expect("mycelium runs");
    let why = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(ran.status.code(), Some(0), "it is laid: {why}");
    let asks = asked.lock().expect("the asks kept").clone();
    let [machines, lay] = asks.as_slice() else {
        panic!("its node is asked what its machines say, then one run: {asks:?}");
    };
    let run = &lay["Run"];
    assert_eq!(
        (machines, &run["laid_stranger"], &run["stranger"]),
        (
            &json!("Machines"),
            &json!({"command": ["true"]}),
            &json!(true)
        ),
        "its laying under its own key, said a stranger's: {lay}"
    );
    assert_eq!(
        (run.get("laid"), &run["command"]),
        (None, &json!([])),
        "and under no key a node from before this lays by: {lay}"
    );
}

// A node from before the key refuses the run as naming no command,
// and the command says that as what it is.
#[test]
fn a_node_from_before_a_strangers_laying_lays_nothing_and_is_said_as_that() {
    let (dir, _asked) = stand_in::harbour(lays_none);
    let words = ["run", "--lay", "--stranger", "--", "true"];
    let ran = stand_in::asking(&words, dir.path()).output();
    let ran = ran.expect("mycelium runs");
    let why = String::from_utf8_lossy(&ran.stderr).into_owned();
    let before = "mycelium: this machine's node is from before a stranger's run could be laid, \
                  so it read a run that names no command and nothing was laid: ask it without \
                  `--lay`, or of a machine whose node is newer\n";
    assert_eq!(
        (ran.status.code(), why.as_str()),
        (Some(255), before),
        "nothing was laid, in words that end on a way that works"
    );
    assert!(before.len() < 240, "and that a glance reads");
}

// A laying asks a stranger's run as any is asked: of no node that
// lists no machine saying the words one goes through.
#[test]
fn a_strangers_laying_is_asked_of_no_node_that_lists_no_machine_running_one() {
    let (dir, asked) = stand_in::harbour(answers);
    let need = ["--need", "machine=tern"];
    let words = ["run", "--lay", "--stranger", need[0], need[1], "--", "true"];
    let ran = stand_in::asking(&words, dir.path()).output();
    let ran = ran.expect("mycelium runs");
    let why = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(
        (ran.status.code(), why.as_str()),
        (
            Some(255),
            format!("mycelium: {}\n", says_none("tern")).as_str()
        ),
        "nothing was laid, and it says which machine says no words for one"
    );
    assert!(ran.stdout.is_empty(), "and prints nothing: {ran:?}");
    let asks = asked.lock().expect("the asks kept").clone();
    assert_eq!(
        asks,
        [json!("Machines")],
        "its node is asked what its machines say, and no run"
    );
}
