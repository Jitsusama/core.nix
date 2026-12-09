//! `mycelium rests`: which of the machines this machine's node links
//! itself it would let its link with rest, asked of the node by a word
//! of its own and printed as the node answers, or failed where the
//! node refuses the word, weighs what this build can't read or
//! weighs less than this build does.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};

/// Runs `mycelium rests` against a node the test plays at a socket
/// under `home`, which answers its one ask with `answer`; with what
/// the command printed and said, and reads what the node was asked.
fn asked_of_a_node_answering(
    home: &Path,
    answer: &'static str,
) -> (Output, impl FnOnce() -> String) {
    let socket = home.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let node = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("mycelium connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        (&stream)
            .write_all(format!("{answer}\n").as_bytes())
            .expect("the answer is written");
        asked
    });
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .arg("rests")
        .env("HOME", home)
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs");
    // Joined only where asked: a word mycelium refuses asks nothing,
    // and its node would wait for an ask that never comes.
    (ran, move || node.join().expect("the node answered"))
}

// A later node may weigh what this build reads none of. Printed
// through this build's words, a machine kept by that alone would read
// as one whose link would rest, the one thing this answer is read
// for. So too an answer that names nothing it weighed.
#[test]
fn rests_at_a_node_that_weighs_what_it_cant_read_prints_no_machine() {
    let home = tempfile::tempdir().expect("a home");
    for (place, weighs, why) in [
        (
            "more",
            "\"weighs\":[\"sessions\",\"quests\"],",
            "it reads none of quests",
        ),
        ("none", "", "names nothing it weighed"),
        ("empty", "\"weighs\":[],", "names nothing it weighed"),
    ] {
        let answer: &'static str = format!(
            "{{\"Ok\":{{\"Rests\":{{\"says\":\"one\",{weighs}\
             \"machines\":[{{\"machine\":\"tern\"}}]}}}}}}"
        )
        .leak();
        let home = home.path().join(place);
        std::fs::create_dir(&home).expect("a home of its own");

        let (ran, asked) = asked_of_a_node_answering(&home, answer);

        let (printed, said) = (
            String::from_utf8_lossy(&ran.stdout),
            String::from_utf8_lossy(&ran.stderr),
        );
        assert_ne!(ran.status.code(), Some(0), "it fails ({place}): {said}");
        assert_eq!(printed, "", "printing no machine ({place})");
        assert!(said.contains(why), "and saying why ({place}): {said}");
        assert_eq!(asked().trim_end(), "\"Rests\"", "having asked the node");
    }
}

// The command is run first right after a build is taken, at a node
// started before it took the word, which refuses it as no request.
// Printed as an answer and ended well, a pipe would read it as one.
#[test]
fn rests_at_a_node_from_before_the_word_fails_saying_to_restart_it() {
    let home = tempfile::tempdir().expect("a home");
    let answer = "{\"Err\":\"not a request: unknown variant `Rests`, expected `Machines`\"}";

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert_ne!(ran.status.code(), Some(0), "it fails: {said}");
    assert!(
        said.contains("restart it on this build"),
        "it says what to do: {said}"
    );
    assert_eq!(printed, "", "and prints no line a pipe reads as an answer");
    assert_eq!(asked().trim_end(), "\"Rests\"", "having asked the node");
}

/// What a node answers that weighs each thing `weighs` names, of the
/// machines `machines` says.
fn answer_weighing(weighs: &[&str], machines: &str) -> &'static str {
    let weighs: Vec<String> = weighs.iter().map(|one| format!("\"{one}\"")).collect();
    format!(
        "{{\"Ok\":{{\"Rests\":{{\"says\":\"two\",\"weighs\":[{}],\"machines\":[{machines}]}}}}}}",
        weighs.join(",")
    )
    .leak()
}

// The answer of a node that weighs all this build does is read back
// as the node's words are, and printed whole: a machine something
// keeps, and one whose link would rest, with the word that says so.
// A row that lost that word on its way through would read as kept.
#[test]
fn rests_prints_a_machine_whose_link_would_rest_with_the_word_that_says_so() {
    let home = tempfile::tempdir().expect("a home");
    let answer = answer_weighing(
        &mycelium::wire::Rest::WEIGHS,
        "{\"machine\":\"tern\",\"keeps\":[\"sessions\"]},\
         {\"machine\":\"wren\",\"rests\":true,\"named_by\":2}",
    );

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "\"Rests\"",
        "it asks for this alone, by its own word"
    );
    assert_eq!(
        printed.trim_end(),
        answer,
        "and prints the node's answer as one line"
    );
}

// A node started on the build before this one takes the word and
// weighs less: it says a machine whose link would rest as a row with
// nothing that keeps it, where this build says so in a word. Printed
// through this build's words, no machine of it would read as one to
// rest while its line counts some: so it prints none and says to
// restart the node (council 000012).
#[test]
fn rests_at_a_node_that_weighs_less_than_this_build_prints_no_machine() {
    let home = tempfile::tempdir().expect("a home");
    let answer = answer_weighing(
        &[
            "lasting", "sessions", "parked", "unheard", "holds", "unnamed", "ground",
        ],
        "{\"machine\":\"tern\",\"keeps\":[\"sessions\"]},\
         {\"machine\":\"wren\",\"named_by\":2}",
    );

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert_ne!(ran.status.code(), Some(0), "it fails: {said}");
    assert!(
        said.contains("weighs none of runs, leaving, tells") && said.contains("restart it"),
        "saying what the node weighs none of, and what to do: {said}"
    );
    assert_eq!(printed, "", "and prints no machine");
    assert_eq!(asked().trim_end(), "\"Rests\"", "having asked the node");
}

// A node started on a build before this one takes the word and
// weighs less: it says a rest of a machine this build would keep, for
// a start on its way or a carry in hand. Printed through this build's
// words its rows would read as weighed in full: so it prints none,
// names each thing the node weighs none of, and says to restart it
// (council 000012).
#[test]
fn rests_at_a_node_that_weighs_less_than_this_build_names_what_it_weighs_none_of() {
    let home = tempfile::tempdir().expect("a home");
    let answer = answer_weighing(
        &[
            "lasting", "sessions", "parked", "unheard", "holds", "runs", "leaving", "tells",
            "unnamed", "ground",
        ],
        "{\"machine\":\"tern\",\"keeps\":[\"sessions\"]},\
         {\"machine\":\"wren\",\"rests\":true,\"named_by\":2}",
    );

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert_ne!(ran.status.code(), Some(0), "it fails: {said}");
    assert!(
        said.contains("weighs none of untold, starting, handed, carries")
            && said.contains("restart it"),
        "saying what the node weighs none of, and what to do: {said}"
    );
    assert_eq!(printed, "", "and prints no machine");
    assert_eq!(asked().trim_end(), "\"Rests\"", "having asked the node");
}
