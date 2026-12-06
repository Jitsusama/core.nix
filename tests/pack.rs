//! `mycelium pack` run as the command itself: only the command reads
//! the state folder and the clock, asks a node, keeps its file and
//! chooses how it ends, so only this shows what whatever runs it sees
//! where no reading is kept, where its file can't be kept and where
//! the node it must ask doesn't answer. No node runs here, so a pass
//! that cordons a machine is the library's to show.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

/// `mycelium pack --cordon FILE` over `state`, with no node to ask.
fn asked(state: &Path, file: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "pack", "--cordon"])
        .arg(file)
        .arg("--state")
        .arg(state)
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs")
}

/// The one line `output` printed, as JSON, without when it was decided.
fn line(output: &Output) -> Value {
    let printed = String::from_utf8_lossy(&output.stdout);
    let mut lines = printed.lines();
    let (Some(line), None) = (lines.next(), lines.next()) else {
        panic!("one line is printed: {printed:?}");
    };
    let mut line: Value = serde_json::from_str(line).expect("a JSON line");
    let at = line.as_object_mut().expect("an object").remove("at");
    assert!(at.is_some_and(|at| at.is_string()), "it says when");
    line
}

/// The loop's file as it would stand naming skiff, written now.
fn cordoning_skiff() -> String {
    let at = jiff::Timestamp::now();
    format!("{{\"v\":1,\"at\":\"{at}\",\"cordoned\":[\"skiff\"]}}\n")
}

#[test]
fn with_no_reading_kept_it_cordons_none_and_lifts_what_its_file_names() {
    let state = tempfile::tempdir().expect("a folder");
    let file = state.path().join("cordon.json");
    let output = asked(state.path(), &file);
    assert!(output.status.success(), "it ends well: {output:?}");
    assert_eq!(
        line(&output),
        json!({"cordoned": null, "why": "no_reading"}),
        "it says why it cordons none, asking no node"
    );
    assert!(!file.exists(), "and writes no file where none stood");
    std::fs::write(&file, cordoning_skiff()).expect("a file");
    let output = asked(state.path(), &file);
    assert!(output.status.success(), "it ends well: {output:?}");
    assert_eq!(
        line(&output),
        json!({"cordoned": null, "why": "no_reading"})
    );
    let kept = std::fs::read_to_string(&file).expect("the file");
    let mut kept: Value = serde_json::from_str(&kept).expect("a JSON file");
    assert!(kept["at"].take().is_string(), "it says when it was lifted");
    assert_eq!(
        kept,
        json!({"v": 1, "at": null, "cordoned": [], "lifted": "skiff"}),
        "a follower that stopped lifts the cordon, whatever the node"
    );
}

#[test]
fn a_file_it_cant_keep_is_said_in_its_line_and_ends_it_badly() {
    let state = tempfile::tempdir().expect("a folder");
    std::fs::write(state.path().join("plain"), "no folder").expect("a file");
    let file = state.path().join("plain").join("cordon.json");
    let output = asked(state.path(), &file);
    assert!(!output.status.success(), "it ends badly: {output:?}");
    let mut line = line(&output);
    assert!(
        line["unkept"].take().is_string(),
        "its line says the file wasn't kept"
    );
    assert_eq!(
        line,
        json!({"cordoned": null, "why": "no_reading", "unkept": null}),
        "beside what it decided"
    );
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("couldn't keep") && said.contains("cordon.json"),
        "and it says which file: {said}"
    );
}

#[test]
fn a_node_that_doesnt_answer_decides_nothing_and_leaves_the_file() {
    let state = tempfile::tempdir().expect("a folder");
    let balance = state.path().join("balance");
    std::fs::create_dir(&balance).expect("the balance folder");
    let reading = json!({
        "measures": "balance/2", "at": jiff::Timestamp::now().to_string(),
        "machines": [], "flags": [],
        "pack": {
            "machines": 2, "weighed": ["osprey", "skiff"], "roomy": 2,
            "held": {"verdict": "one_fewer", "machine": "skiff", "readings": 9},
        },
    });
    std::fs::write(balance.join("now.json"), reading.to_string()).expect("a reading");
    let file = state.path().join("cordon.json");
    let stood = cordoning_skiff();
    std::fs::write(&file, &stood).expect("a file");
    let output = asked(state.path(), &file);
    assert!(!output.status.success(), "it ends badly: {output:?}");
    assert!(output.stdout.is_empty(), "it prints no decision");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("couldn't read the node"),
        "it says the node didn't answer: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(&file).expect("the file"),
        stood,
        "and the file stands as it was, to lapse by its age"
    );
}
