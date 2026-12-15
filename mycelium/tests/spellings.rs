//! The `mycelium` command's old spellings, each run beside the tree that
//! took it in: what one prints, to either output, and how it exits, the
//! other does byte for byte.

use std::process::{Command, Output};

/// Runs `mycelium --realm work` and `words` as a machine whose runtime
/// and state folders are in `dir`, with no node running.
fn run(dir: &std::path::Path, words: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work"])
        .args(words.split(' '))
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        // No worker socket of the session running the tests, as one on a
        // worker is told: with no node here, a cell asked for would be
        // read from the node the tests run under, and a machine too
        // where that session's realm is the one asked. Nor the agents'
        // runtime folder a session at home is told, which is read ahead
        // of the one set here.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

#[test]
fn an_old_spelling_says_what_its_tree_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for (old, new) in [
        ("held", "holds"),
        ("attach h0", "holds h0 attach"),
        ("attach h0", "hold h0 attach"),
        ("again h0 -- pi", "holds h0 again -- pi"),
        ("machine tern", "machines tern"),
        ("network grow", "networks grow"),
        ("network --json", "networks -o json"),
        ("cell QQ1UAK", "cells QQ1UAK"),
        ("swarm --json", "swarm -o json"),
    ] {
        let (old_said, new_said) = (run(dir.path(), old), run(dir.path(), new));
        assert_eq!(
            (&old_said.status, &old_said.stdout, &old_said.stderr),
            (&new_said.status, &new_said.stdout, &new_said.stderr),
            "{old} and {new}: {:?}",
            String::from_utf8_lossy(&old_said.stderr)
        );
    }
    assert_eq!(
        String::from_utf8_lossy(&run(dir.path(), "holds h0").stderr),
        "mycelium: nothing is held as h0; `mycelium holds` lists what is\n",
        "one held session, asked by an id nothing holds"
    );
}

// A sheet written for one read is run on another. On 8 December 2026 a
// carry proof's words asked `sessions -o json` of a room and were
// refused, "unexpected argument '-o' found": `sessions` prints JSON
// lines whatever is said, so it took no word of how to print, while
// `cells` and `machines` beside it take `-o json`. A refusal there gives
// nobody anything: each read that prints only JSON lines takes the
// words that ask for them and says what it says without.
#[test]
fn a_read_that_prints_only_json_lines_takes_the_words_that_ask_for_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for read in [
        "sessions",
        "holds",
        "said",
        "messages",
        "flows",
        "offers",
        "health",
        "place",
        "stood tern",
        "starts",
        "rooms",
        "watch",
    ] {
        let bare = run(dir.path(), read);
        for asking in ["-o json", "--output json", "--json"] {
            let asked = run(dir.path(), &format!("{read} {asking}"));
            assert_eq!(
                (&asked.status, &asked.stdout, &asked.stderr),
                (&bare.status, &bare.stdout, &bare.stderr),
                "{read} {asking} and {read}: {:?}",
                String::from_utf8_lossy(&asked.stderr)
            );
        }
    }
}

// The mesh writes a peer's own group `@4UHC5Q` and a quest's
// `#quest/4uhc5q`, and those are the spellings a session is shown and
// types back. `send`, `messages` and `watch` refused each, "is not a
// group's name: a token holds only a-z, 0-9, `-` and `_`", and an
// address in the case the mesh shows it, `peer.4UHC5Q`, with them, though
// the node reads all three as one group wherever the mesh hands it one.
// Each is taken and asks what the node's own spelling asks.
#[test]
fn a_group_is_named_as_the_mesh_writes_it_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let send = "send --from HARBOR --text merged";
    for (mesh, node) in [
        (format!("{send} @KELP01"), format!("{send} peer.kelp01")),
        (format!("{send} peer.KELP01"), format!("{send} peer.kelp01")),
        (
            format!("{send} #quest/4UHC5Q"),
            format!("{send} quest.4uhc5q"),
        ),
        (
            "messages @KELP01".to_owned(),
            "messages peer.kelp01".to_owned(),
        ),
        (
            "messages #quest/4uhc5q".to_owned(),
            "messages quest.4uhc5q".to_owned(),
        ),
        (
            "messages #quest/*".to_owned(),
            "messages quest.*".to_owned(),
        ),
        ("watch @KELP01".to_owned(), "watch peer.kelp01".to_owned()),
        (
            "watch peer.KELP01".to_owned(),
            "watch peer.kelp01".to_owned(),
        ),
        (
            "watch #quest/4uhc5q".to_owned(),
            "watch quest.4uhc5q".to_owned(),
        ),
    ] {
        let (mesh_said, node_said) = (run(dir.path(), &mesh), run(dir.path(), &node));
        assert_eq!(
            (&mesh_said.status, &mesh_said.stdout, &mesh_said.stderr),
            (&node_said.status, &node_said.stdout, &node_said.stderr),
            "{mesh} and {node}: {:?}",
            String::from_utf8_lossy(&mesh_said.stderr)
        );
    }
}
