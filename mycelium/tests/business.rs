//! `mycelium business`: what this machine's node has on each machine
//! it links itself, asked of the node by a word of its own and printed
//! as the node answers, or failed where the node refuses the word.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};

/// Runs `mycelium business` against a node the test plays at a socket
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
        .arg("business")
        .env("HOME", home)
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs");
    // Joined only where asked: a word mycelium refuses asks nothing,
    // and its node would wait for an ask that never comes.
    (ran, move || node.join().expect("the node answered"))
}

// The answer is read back as the node's words are, and printed whole:
// a machine said with none of what was weighed, and one with each.
#[test]
fn business_asks_the_node_by_a_word_of_its_own_and_prints_what_it_answers() {
    let home = tempfile::tempdir().expect("a home");
    let answer = "{\"Ok\":{\"Business\":{\"says\":\"two\",\"weighs\":[\"sessions\"],\
                  \"linked\":[{\"machine\":\"tern\",\"sessions\":2,\"parked\":1,\
                  \"lasting\":true},{\"machine\":\"wren\"}]}}}";

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "\"Business\"",
        "it asks for this alone, by its own word"
    );
    assert_eq!(
        printed.trim_end(),
        answer,
        "and prints the node's answer as one line"
    );
}

// Council 000003 (F24, F28, F34, F39): the command reads the answer
// into its own build's words and prints those, so a row's word from a
// later node would be dropped beside a `weighs` that still names it,
// and a machine with something on it read as weighed and empty.
#[test]
fn business_at_a_node_that_weighs_more_than_it_reads_prints_nothing_short() {
    let home = tempfile::tempdir().expect("a home");
    let answer = "{\"Ok\":{\"Business\":{\"says\":\"one\",\"weighs\":[\"sessions\",\"quests\"],\
                  \"linked\":[{\"machine\":\"tern\",\"quests\":1}]}}}";

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(
        said.contains("weighs sessions, quests, more than this build of mycelium reads"),
        "it says what the node weighs that it can't print: {said}"
    );
    assert_eq!(asked().trim_end(), "\"Business\"", "having asked the node");
    assert_ne!(ran.status.code(), Some(0), "it fails");
    assert_eq!(printed, "", "and prints no row that lost a word");
}

// Council 000004 (F46, F58, F59): an answer that names nothing it
// weighed passed the check of what this build reads, as one from a
// node that says its rows under other words would, and its rows were
// printed through this build's words: each lost what it couldn't
// read, and read as a machine weighed and empty.
#[test]
fn business_at_a_node_that_names_nothing_it_weighed_prints_no_row() {
    let home = tempfile::tempdir().expect("a home");
    for weighs in ["", "\"weighs\":[],"] {
        let answer: &'static str = format!(
            "{{\"Ok\":{{\"Business\":{{\"says\":\"one\",{weighs}\
             \"linked\":[{{\"machine\":\"tern\",\"quests\":1}}]}}}}}}"
        )
        .leak();
        let home = home
            .path()
            .join(if weighs.is_empty() { "none" } else { "empty" });
        std::fs::create_dir(&home).expect("a home of its own");

        let (ran, asked) = asked_of_a_node_answering(&home, answer);

        let (printed, said) = (
            String::from_utf8_lossy(&ran.stdout),
            String::from_utf8_lossy(&ran.stderr),
        );
        assert_eq!(asked().trim_end(), "\"Business\"", "having asked the node");
        assert_eq!(
            printed, "",
            "it prints no row it can't tell is whole: {said}"
        );
        assert!(
            said.contains("names nothing it weighed"),
            "saying why: {said}"
        );
        assert_ne!(ran.status.code(), Some(0), "and fails");
    }
}

// Council 000004 (F47, F63): the failure listed every word the node
// weighed, those this build reads among them, so its reader had to
// know this build's own words to find the one that mattered.
#[test]
fn business_at_a_node_that_weighs_more_names_the_words_it_reads_none_of() {
    let home = tempfile::tempdir().expect("a home");
    let answer = "{\"Ok\":{\"Business\":{\"says\":\"one\",\
                  \"weighs\":[\"sessions\",\"quests\",\"lends\"],\
                  \"linked\":[{\"machine\":\"tern\",\"quests\":1}]}}}";

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(asked().trim_end(), "\"Business\"", "having asked the node");
    assert!(
        said.contains("it reads none of quests, lends"),
        "it names what it can't read, and not what it can: {said}"
    );
    assert_ne!(ran.status.code(), Some(0), "and fails");
}

// Council 000002 (F4, F18): the command is run first right after a
// build is taken, at a node started before it took the word, which
// refuses it as no request. Printed as an answer and ended well, a
// pipe read it as one.
#[test]
fn business_at_a_node_from_before_the_word_fails_saying_to_restart_it() {
    let home = tempfile::tempdir().expect("a home");
    let answer = "{\"Err\":\"not a request: unknown variant `Business`, expected `Machines`\"}";

    let (ran, asked) = asked_of_a_node_answering(home.path(), answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(
        said.contains("restart it on this build"),
        "it says what to do: {said}"
    );
    assert_eq!(asked().trim_end(), "\"Business\"", "having asked the node");
    assert_ne!(ran.status.code(), Some(0), "it fails");
    assert_eq!(printed, "", "and prints no line a pipe reads as an answer");
}
