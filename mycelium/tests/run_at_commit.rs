//! What `mycelium run --commit` says where a run at a commit isn't
//! asked, or is refused by its node, each run as its own process
//! against a stand-in node, and the call that refusal names run
//! after it against the same stand-in, to read that it answers.
//!
//! A refusal ends with the call that works from where its asker
//! stands. One is the command's own, said with nothing asked; the
//! other is the node's, said to an asker at the realm's own socket.
//! The call each names is run letter for letter with what the
//! refused ask was given.

use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

mod called;
mod stand_in;

/// A commit's id, whole.
const ID: &str = "0123456789abcdef0123456789abcdef01234567";

/// What the node on tern answers a run at a commit of a repository
/// it doesn't declare, where it declares `nest` alone.
const UNDECLARED: &str = "tern declares no repository named core; it declares: nest; ask at \
     a commit of one of those by its name, as `mycelium run --need machine=tern \
     --commit NAME@ID -- COMMAND`";

/// What the stand-in says of `ask`: each run at a commit of `core`
/// refused as [`UNDECLARED`], and any other run said to run on tern
/// and end well.
fn answers(ask: &Value) -> Vec<String> {
    if ask["Run"]["commit"]["repository"] == json!("core") {
        vec![json!({ "Err": UNDECLARED }).to_string()]
    } else {
        stand_in::ran()
    }
}

/// `mycelium run --need machine=tern --commit AT -- true`, asked in
/// `dir` as a session where a node serves it asks.
fn at_commit(at: &str, dir: &Path) -> Command {
    let words = [
        "run",
        "--need",
        "machine=tern",
        "--commit",
        at,
        "--",
        "true",
    ];
    stand_in::asking(&words, dir)
}

/// What the run `asked` of the stand-in says of its machine, its
/// commit and the command it names of its own.
fn said(asked: &Value) -> (&Value, &Value, &Value) {
    let run = &asked["Run"];
    (&run["work"]["needs"], &run["commit"], &run["command"])
}

// A commit named by its repository alone names no commit, and the
// command says so with nothing asked, ending on the call that asks a
// run at one. That call, run as it is written, is asked of the node
// as a run at a commit and answered as run.
#[test]
fn a_run_naming_no_commit_says_the_call_that_names_one_and_it_is_asked() {
    let (dir, asked) = stand_in::harbour(answers);
    let mut refused = at_commit("nest", dir.path());
    let ran = refused.output().expect("mycelium runs");
    let why = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(ran.status.code(), Some(255), "it never ran: {ran:?}");
    assert!(
        why.starts_with("mycelium: --commit names a repository and a commit of it"),
        "and says why in the command's own words: {why}"
    );
    assert!(
        asked.lock().expect("the asks kept").is_empty(),
        "with nothing asked of its node"
    );

    let ran = called::called(&why, &refused);
    assert!(
        ran.status.success(),
        "the call it names is answered as run: {ran:?}"
    );
    let asks = asked.lock().expect("the asks kept").clone();
    let [only] = asks.as_slice() else {
        panic!("the node is asked once, by the call named: {asks:?}");
    };
    assert_eq!(
        said(only),
        (
            &json!([{"machine": "MACHINE"}]),
            &json!({"repository": "REPOSITORY", "id": "ID", "command": ["COMMAND"]}),
            &json!([]),
        ),
        "a run at the commit it names, on the machine it names, its command beside the commit"
    );
}

// A machine refuses a run at a commit of a repository it doesn't
// declare, naming those it does and the call that asks one of them
// of that machine. The command says the node's words whole, and that
// call, run as they write it, is answered as run.
#[test]
fn a_run_at_a_commit_of_no_repository_declared_says_the_call_that_names_one_and_it_runs() {
    let (dir, asked) = stand_in::harbour(answers);
    let mut refused = at_commit(&format!("core@{ID}"), dir.path());
    let ran = refused.output().expect("mycelium runs");
    let why = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(
        (ran.status.code(), why.as_str()),
        (Some(255), format!("mycelium: {UNDECLARED}\n").as_str()),
        "it never ran, and says the node's words whole"
    );
    assert!(ran.stdout.is_empty(), "and prints nothing: {ran:?}");

    let ran = called::called(&why, &refused);
    assert!(
        ran.status.success(),
        "the call it names is answered as run: {ran:?}"
    );
    let asks = asked.lock().expect("the asks kept").clone();
    let [first, second] = asks.as_slice() else {
        panic!("the node is asked twice, once by each call: {asks:?}");
    };
    assert_eq!(
        said(first),
        (
            &json!([{"machine": "tern"}]),
            &json!({"repository": "core", "id": ID, "command": ["true"]}),
            &json!([]),
        ),
        "the run refused named a repository tern doesn't declare"
    );
    assert_eq!(
        said(second),
        (
            &json!([{"machine": "tern"}]),
            &json!({"repository": "NAME", "id": "ID", "command": ["COMMAND"]}),
            &json!([]),
        ),
        "and the call named asks tern a run at a commit of the repository it names"
    );
}
