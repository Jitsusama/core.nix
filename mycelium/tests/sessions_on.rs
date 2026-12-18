//! `mycelium sessions --on MACHINE` as its own process: a machine's
//! own sessions, asked of the node this one reaches by one line
//! that names the machine; the node's answer printed as one line of
//! JSON, or its refusal said as it came, printing nothing, and
//! where the socket doesn't know the ask, said by the machine's
//! name with what to do; and a machine asked nothing, since a build
//! on the way to it is from before the ask, told from one that
//! refused by the end code alone. At a terminal that machine is said
//! in parts, as any refusal a command ends on is, and ends the same.

use std::path::Path;

use process::mycelium;
use serde_json::{Value, json};
use stood_in::{PATIENCE, ended, node_answering};

mod process;
mod stood_in;
mod terminal;

/// The one session tern's node says of its own.
fn terns() -> Value {
    json!([{"id": "0e51", "address": "REEF01", "machine": "tern", "state": "idle",
            "window": true,
            "presence": {"addresses": ["REEF01"], "driven": false, "spoken_at": "unread",
                         "wanting": [{"kind": "question", "forPerson": true}]}}])
}

/// What a node answers `asked`: of tern's own sessions, one; of
/// gull's as a node from before the ask answers a line it can't
/// read; of ibis's as a worker socket does; of heron's that a
/// build on the way to it is from before the ask, in the list's
/// place; of wren's a refusal of its own; and any other line as
/// none it reads.
fn node(asked: &str) -> String {
    let asked: Value = serde_json::from_str(asked).unwrap_or_default();
    let unread = "unknown variant `SessionsOn`, expected one of `Present`, `Sessions`";
    let answer = match asked["SessionsOn"]["machine"].as_str() {
        Some("tern") => json!({"Ok": {"SessionsOn": terns()}}),
        Some("gull") => json!({"Err": format!("not a request: {unread}")}),
        Some("ibis") => json!({"Err": format!("not an ask of the worker socket: {unread}")}),
        Some("heron") => json!({"Ok": {"SessionsOn": "older"}}),
        Some("wren") => json!({"Err": "wren is reached by no link here now"}),
        _ => json!({"Err": "not a request: no ask of a machine's own sessions"}),
    };
    answer.to_string()
}

/// What `mycelium sessions` with `words` after it printed, what it
/// said on its error output, and the code it ended with, asked of
/// the node under `home`.
fn sessions(home: &Path, words: &[&str]) -> (String, String, Option<i32>) {
    let said: Vec<&str> = ["sessions"].iter().chain(words).copied().collect();
    ended(mycelium(home, &said), "mycelium sessions")
}

// The program that empties a machine reads that machine's sessions
// from its own node, which alone holds them whole: named with
// `--on`, the machine is asked by the node this one reaches, and
// its answer is printed as it came, a line a program reads.
#[test]
fn a_machines_own_sessions_are_asked_of_this_node_by_one_line_and_printed_as_it_answers() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), node);

    let one = format!("{}\n", json!({"SessionsOn": {"machine": "tern"}}));
    for words in [&["--on", "tern", "-o", "json"][..], &["--on", "tern"]] {
        let (printed, failed, code) = sessions(home.path(), words);
        assert_eq!(code, Some(0), "{words:?}: {failed}");
        assert_eq!(printed.lines().count(), 1, "one line is printed: {printed}");
        let line: Value = serde_json::from_str(&printed).expect("a line of JSON");
        assert_eq!(
            line,
            json!({"Ok": {"SessionsOn": terns()}}),
            "{words:?}: the node's answer, as it answered"
        );
        assert_eq!(
            asked.recv_timeout(PATIENCE).as_deref(),
            Ok(one.as_str()),
            "{words:?}: one line is asked, naming the machine"
        );
    }
    assert!(asked.try_recv().is_err(), "and nothing else is asked");
}

// A program that can't read a machine's sessions moves none of
// them, so it is told why in one line and nothing is printed for it
// to read as an answer. The node's refusal is said as it came. A
// node from before the ask, and a worker socket, which answers of
// its own machine alone, each refuse the line as one they can't
// read: that is said by the machine's name, with what to do.
//
// What empties a machine judges by another list where that
// machine was asked nothing, and by none where it refused, so the
// two end apart: 69 where a build on the way to the machine is
// from before the ask, as the node says in the list's place or as
// the node at this socket shows by not knowing the ask, and 1 for
// every refusal. A caller reads the code and none of the words.
#[test]
fn a_machine_whose_sessions_cant_be_asked_is_said_by_its_name_and_nothing_is_printed() {
    let home = tempfile::tempdir().expect("a home");
    let _asked = node_answering(home.path(), node);
    let said = [
        (
            "heron",
            69,
            "heron's node, or a link that reaches it, is from before it answers of its own \
             sessions, so they can't be asked from here; `mycelium sessions` on heron says \
             each",
        ),
        (
            "gull",
            69,
            "gull can't be asked of its own sessions from here: the node at this socket is \
             from before it asked another machine",
        ),
        (
            "ibis",
            1,
            "ibis can't be asked of its own sessions from here: a worker socket answers of \
             its own machine alone",
        ),
        ("wren", 1, "wren is reached by no link here now"),
    ];
    for (machine, ends, why) in said {
        let (printed, failed, code) = sessions(home.path(), &["--on", machine, "-o", "json"]);
        assert_eq!(
            code,
            Some(ends),
            "asking of {machine} ends {ends}: {failed}"
        );
        assert!(printed.is_empty(), "nothing is printed: {printed}");
        assert!(failed.contains(why), "{machine}: {failed}");
        assert!(
            matches!(machine, "heron" | "wren") || failed.trim_end().ends_with("with --socket"),
            "it ends on what to do: {failed}"
        );
    }
}

// A person asks of a machine at a terminal, where the one line a
// program reads ran the window's width twice over: what was wrong
// and what to type were one sentence after the command's name. There
// it is said as a refusal that ends 1 is, what was wrong under the
// failed mark and what to type under that, and it ends 69 all the
// same.
#[test]
fn at_a_terminal_a_machine_asked_nothing_is_said_in_parts_and_ends_the_same() {
    let home = tempfile::tempdir().expect("a home");
    let _asked = node_answering(home.path(), node);
    let mut asked = mycelium(home.path(), &["sessions", "--on", "heron"]);
    asked.env("NO_COLOR", "1").env_remove("COLUMNS");

    let (code, said) = terminal::ran(asked, Some(500), PATIENCE);

    assert_eq!(code, Some(69), "it ends as it does through a pipe: {said}");
    assert_eq!(
        said,
        "✕ heron's node, or a link that reaches it, is from before it answers of its own \
         sessions, so they can't be asked from here\n  `mycelium sessions` on heron says each\n",
        "what was wrong, and under it what to type"
    );
}
