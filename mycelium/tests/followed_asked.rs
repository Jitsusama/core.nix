//! `mycelium follow --asked` run as the command a machine's pass runs
//! once a session there has asked its node's update, against a socket
//! that answers as a node's does: only the command reads the word off
//! its own line, so only this shows that a run told it was asked takes
//! a build of mycelium inside the hour a node is otherwise left on the
//! last it took, that the word goes past nothing else a run holds a
//! build by, that such a run ends in a way of its own where its node
//! may be on trial on the build, so whoever ran it keeps the ask, and
//! that a run not told so holds the build as ever.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

mod as_a_node;

use as_a_node::{machine, node};

/// The build the record names.
const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";

/// The build kestrel's node took last.
const BEFORE: &str = "/nix/store/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee-mycelium-0.1.0";

/// Writes the record of mycelium under `home` as naming [`MYCELIUM`].
fn names(home: &Path) {
    let records = home.join("records");
    std::fs::create_dir_all(&records).expect("a folder of records");
    let record = json!({"v": 1, "kind": "mycelium", "sha": "0123abcd", "path": MYCELIUM});
    std::fs::write(records.join("mycelium.json"), record.to_string()).expect("a record");
}

/// The time `seconds` before now, as a fact says one.
fn ago(seconds: i64) -> String {
    let now = jiff::Timestamp::now().as_second();
    let then = jiff::Timestamp::from_second(now - seconds).expect("a time that reads");
    then.to_string()
}

/// What kestrel's node says it is, having taken [`BEFORE`] ten
/// minutes ago.
fn took_lately() -> Value {
    machine(&json!({"kind": "mycelium", "path": BEFORE, "ended": "took", "at": ago(600)}))
}

/// Runs `mycelium follow` over `home`'s records with `more` after it.
fn follows(home: &Path, more: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(home.join("node.sock"))
        .args(["follow", "--records"])
        .arg(home.join("records"))
        .args(more)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .output()
        .expect("mycelium runs")
}

/// The line `ran` printed of mycelium, its first, as JSON: a run
/// that goes on past mycelium prints the harness's after it.
fn line(ran: &Output) -> Value {
    let said = String::from_utf8_lossy(&ran.stdout);
    let line = said.lines().next().unwrap_or_else(|| {
        panic!(
            "the run printed no line: {}",
            String::from_utf8_lossy(&ran.stderr)
        )
    });
    let line: Value = serde_json::from_str(line).expect("a line of JSON");
    assert_eq!(line["kind"], "mycelium", "mycelium's comes first: {said}");
    line
}

#[test]
fn a_run_told_it_was_asked_takes_a_build_inside_the_hour() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home);
    // A node that goes before it answers a take restarts on it.
    let node = node(&home.join("node.sock"), vec![took_lately(), Value::Null]);
    let ran = follows(home, &["--asked"]);
    let said = line(&ran);
    assert_eq!(
        (ran.status.code(), &said["did"], &said["ended"]),
        (Some(0), &json!("asked"), &json!("restarting")),
        "its node is asked the build ten minutes after the last it took: {said}"
    );
    assert_eq!(
        node.join().expect("the node ends"),
        [
            json!("Machine"),
            json!({"Take": {"machine": "kestrel", "kind": "mycelium", "path": MYCELIUM}}),
        ],
        "asked as any run asks it"
    );
}

/// Keeps under `home`, as the follower does, that the last ask of
/// [`MYCELIUM`] `ended` so ten seconds ago.
fn kept(home: &Path, ended: &str) {
    let kept = home.join("state/mycelium/followed");
    std::fs::create_dir_all(&kept).expect("the follower's own folder");
    let last = json!({"kind": "mycelium", "sha": "0123abcd", "path": MYCELIUM, "asks": 1,
        "ended": ended, "at": ago(10)});
    std::fs::write(kept.join("mycelium.json"), last.to_string()).expect("what it kept");
}

#[test]
fn a_run_told_it_was_asked_ends_apart_where_its_node_may_be_on_trial() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home);
    kept(home, "restarting");
    let node = node(&home.join("node.sock"), vec![machine(&Value::Null)]);
    let ran = follows(home, &["--asked"]);
    let said = line(&ran);
    assert_eq!(
        (ran.status.code(), &said["did"], &said["why"]),
        (
            Some(75),
            &json!("nothing"),
            &json!("its node hasn't said how its start on it ended")
        ),
        "nothing is asked of a build its node restarts on, and the run says so apart: {said}"
    );
    assert_eq!(
        node.join().expect("the node ends"),
        [json!("Machine")],
        "its node is asked for no take"
    );
}

#[test]
fn a_run_not_told_it_was_asked_holds_the_build_inside_the_hour() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home);
    let node = node(&home.join("node.sock"), vec![took_lately()]);
    let ran = follows(home, &[]);
    let said = line(&ran);
    let why = said["why"].as_str().unwrap_or_default();
    assert!(
        ran.status.code() == Some(0)
            && said["did"] == "nothing"
            && why.ends_with("takes the next no sooner than 60 after"),
        "a timer's run leaves its node on the build it took ten minutes ago: {said}"
    );
    assert_eq!(
        node.join().expect("the node ends"),
        [json!("Machine")],
        "its node is asked for no take"
    );
}

#[test]
fn a_run_told_it_was_asked_still_waits_out_the_gap_after_a_refusal() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home);
    kept(home, "refused");
    let node = node(&home.join("node.sock"), vec![took_lately()]);
    let ran = follows(home, &["--asked"]);
    let said = line(&ran);
    assert_eq!(
        (ran.status.code(), &said["did"], &said["why"]),
        (
            Some(0),
            &json!("nothing"),
            &json!("it is asked again 1 minutes after its last ask")
        ),
        "a build its node refused ten seconds ago is asked of it no sooner: {said}"
    );
    assert_eq!(
        node.join().expect("the node ends"),
        [json!("Machine")],
        "its node is asked for no take"
    );
}
