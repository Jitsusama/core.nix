//! `mycelium bearing lay FILE` and `mycelium bearing show`, as the
//! person or an unfenced session of theirs lays the realm's bearing
//! and as any session reads it: the file's text reaches this
//! machine's node whole, what the node keeps is printed by its sum, a
//! refusal fails in the node's words, a file that is no bearing is
//! refused before the node is asked, and a showing prints the file
//! the node keeps beside the socket and asks the node nothing.

use std::path::Path;

use process::mycelium;
use stood_in::{PATIENCE, ended, node_answering, runtime};

mod process;
mod stood_in;

/// The person's standing words, as a file of them reads.
const WORDS: &str = "Only the person's own words bind a cell.\n\t14 Nov: ship by Friday.\n";

/// The sum a node answers it keeps those words by.
const SUM: &str = "9d1e0c1b7a6f4e3d2c1b0a9f8e7d6c5b4a3f2e1d0c9b8a7f6e5d4c3b2a1f0e9d";

/// What `mycelium bearing` with `words` after it printed, what it said
/// on its error output, and the code it ended with, told the worker
/// socket `worker` where one is given.
fn bearing_run(
    home: &Path,
    words: &[&str],
    worker: Option<&Path>,
) -> (String, String, Option<i32>) {
    let said: Vec<&str> = ["bearing"].iter().chain(words).copied().collect();
    let mut command = mycelium(home, &said);
    if let Some(worker) = worker {
        command
            .env("MYCELIUM_WORKER_SOCKET", worker)
            .env("MYCELIUM_REALM", "work");
    }
    ended(command, "mycelium bearing")
}

/// A node that keeps the bearing it is laid, answered as one kept by
/// [`SUM`], and refuses anything else as a node from before the ask.
fn keeps(asked: &str) -> String {
    let read: serde_json::Value = serde_json::from_str(asked).unwrap_or_default();
    match read["LayBearing"]["text"].as_str() {
        Some(text) => serde_json::json!({"Ok": {"Bearing": {"text": text, "sha256": SUM,
            "at": "2026-12-16T20:13:00Z"}}})
        .to_string(),
        None => "{\"Err\":\"not a request: unknown variant\"}".to_owned(),
    }
}

// The person's standing words were held in one hypha's document, and
// a session read them only where its own hypha named it. The command
// lays a file of them at the node, which keeps one for the realm.
#[test]
fn bearing_lay_asks_this_machines_node_to_keep_a_files_text_whole_and_prints_its_sum() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps);
    let file = home.path().join("standing-words.md");
    std::fs::write(&file, WORDS).expect("the words are written");
    let file = file.to_str().expect("a path of text");
    let (printed, failed, code) = bearing_run(home.path(), &["lay", file], None);
    assert_eq!(
        code,
        Some(0),
        "a bearing the node keeps ends well: {failed}"
    );
    assert_eq!(
        printed,
        format!(
            "laid: sha256 {SUM}, {} bytes, at 2026-12-16T20:13:00Z\n",
            WORDS.len()
        ),
        "what the node keeps is printed by its sum, its length and its instant"
    );
    let line = serde_json::json!({"LayBearing": {"text": WORDS}}).to_string();
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok(format!("{line}\n").as_str()),
        "the node is asked the file's text whole, and nothing else"
    );
}

/// A node that refuses a bearing as a machine another made does.
fn refuses(_: &str) -> String {
    "{\"Err\":\"skiff lays no bearing: osprey made this machine\"}".to_owned()
}

// Who may lay one is the node's to say, so its refusal is the
// command's; what the command can tell of the file alone it says
// before any node is asked, in words that end on what works.
#[test]
fn bearing_lay_fails_in_the_nodes_words_and_refuses_a_file_that_is_no_bearing_unasked() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), refuses);
    let file = home.path().join("standing-words.md");
    std::fs::write(&file, WORDS).expect("the words are written");
    let named = file.to_str().expect("a path of text");
    let (printed, failed, code) = bearing_run(home.path(), &["lay", named], None);
    assert_eq!(code, Some(1), "a refusal fails: {failed}");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        failed.contains("skiff lays no bearing: osprey made this machine"),
        "saying why in the node's words: {failed}"
    );
    assert!(
        asked.recv_timeout(PATIENCE).is_ok(),
        "the node was asked it"
    );
    let long = home.path().join("long.md");
    std::fs::write(&long, "o".repeat(16_385)).expect("a long file is written");
    let bytes = home.path().join("bytes.md");
    std::fs::write(&bytes, [0xff, 0xfe, b'o']).expect("a file of no text is written");
    let absent = home.path().join("absent.md");
    for (file, why) in [
        (
            &long,
            "it is 16385 bytes and a bearing holds 16384 at the most",
        ),
        (&bytes, "it is not UTF-8 text, so nothing is laid"),
        (&absent, "it can't be read"),
    ] {
        let named = file.to_str().expect("a path of text");
        let (printed, failed, code) = bearing_run(home.path(), &["lay", named], None);
        assert_eq!(code, Some(1), "{named} is refused: {failed}");
        assert_eq!(printed, "", "{named} prints nothing");
        assert!(
            failed.contains(named) && failed.contains(why),
            "{named} is named with why it is no bearing: {failed}"
        );
    }
    assert_eq!(
        asked.try_recv().ok(),
        None,
        "and the node is asked none of the three"
    );
}

// What a session holds in its prompt is the file its node keeps
// beside the socket it reaches the node by, so the command prints
// that file, whole and as it is, and asks the node nothing: it reads
// the same where no node answers.
#[test]
fn bearing_show_prints_the_file_kept_beside_the_socket_a_session_reaches_its_node_by() {
    let home = tempfile::tempdir().expect("a home");
    let (printed, failed, code) = bearing_run(home.path(), &["show"], None);
    assert_eq!(code, Some(0), "none kept is no failure: {failed}");
    assert_eq!(printed, "", "where the node keeps none it prints nothing");
    assert!(
        failed.contains("shows no bearing for work"),
        "and says so on its error output: {failed}"
    );
    std::fs::write(runtime(home.path()).join("work.bearing"), WORDS).expect("one is kept");
    std::fs::write(runtime(home.path()).join("home.bearing"), "another realm's")
        .expect("another realm's is kept");
    let (printed, failed, code) = bearing_run(home.path(), &["show"], None);
    assert_eq!(code, Some(0), "one kept is printed: {failed}");
    assert_eq!(
        printed, WORDS,
        "whole and as it is, and of its own realm alone"
    );
    // A session on a machine another made has no node socket: it is
    // told a worker socket, and reads the file beside that one.
    let away = tempfile::tempdir().expect("a session's home");
    let worker = home.path().join("run");
    std::fs::create_dir_all(&worker).expect("the worker socket's folder");
    std::fs::write(worker.join("work.bearing"), "Told a worker socket.\n").expect("one is kept");
    let socket = worker.join("work-worker.sock");
    let (printed, failed, code) = bearing_run(away.path(), &["show"], Some(&socket));
    assert_eq!(code, Some(0), "one kept there is printed: {failed}");
    assert_eq!(
        printed, "Told a worker socket.\n",
        "the one beside the worker socket it was told"
    );
}

// A command typed with nothing after it says what it takes, and the
// person meets this one by typing its name.
#[test]
fn bearing_asked_nothing_prints_what_it_takes_and_ends_well() {
    let home = tempfile::tempdir().expect("a home");
    let (printed, failed, code) = bearing_run(home.path(), &[], None);
    assert_eq!(code, Some(0), "asked nothing, it ends well: {failed}");
    for word in ["lay", "show"] {
        assert!(
            printed
                .lines()
                .any(|line| line.trim_start().starts_with(word)),
            "its help names `{word}`: {printed}"
        );
    }
}
