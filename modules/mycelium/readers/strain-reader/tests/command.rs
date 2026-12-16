//! The built command run whole against a stand-in mycelium: how it
//! ends, which is all its unit and a person's shell are told of a round.

#[path = "../../../sense-reader/tests/common/mod.rs"]
mod common;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use common::executable;

/// A mycelium whose node lists one idle cell of a machine named
/// kestrel, where `answers` is beside it, and gives no answer otherwise.
const MYCELIUM: &str = r#"#!/bin/sh
[ -f "$(dirname "$0")/answers" ] || {
    echo "mycelium: no node answers at /run/$2.sock: refused" >&2
    exit 1
}
echo '{"Ok": {"Sessions": [{"address": "HARBOR", "machine": "kestrel", "state": "idle"}]}}'
"#;

/// A machine's stand-ins in a folder of the test's own: mycelium, its
/// mesh's messages and the reader's state.
struct Machine {
    folder: tempfile::TempDir,
}

impl Machine {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let machine = Self { folder };
        executable(&machine.at("mycelium"), MYCELIUM);
        fs::write(machine.at("answers"), "").expect("the node answers");
        for made in ["messages", "state"] {
            fs::create_dir(machine.at(made)).expect("a folder of its own");
        }
        machine
    }

    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// The reader, asked as its unit asks it.
    fn reader(&self) -> Command {
        let mut reader = Command::new(env!("CARGO_BIN_EXE_strain-reader"));
        reader
            .arg("--messages")
            .arg(self.at("messages"))
            .arg("--mycelium")
            .arg(self.at("mycelium"))
            .args(["--realm", "home", "--machine", "kestrel"])
            .env("STATE_DIRECTORY", self.at("state"));
        reader
    }
}

/// The code `command` ended with, and what it said to its error output.
fn ended(command: &mut Command) -> (Option<i32>, String) {
    let output = command.output().expect("the reader runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn a_round_that_finds_no_strain_ends_0_and_keeps_that_nothing_stands() {
    let machine = Machine::new();
    let (code, said) = ended(&mut machine.reader());
    assert_eq!(code, Some(0), "{said}");
    assert!(
        said.contains("0 of this machine's 1 cells stand overloaded; 0 newly"),
        "{said}"
    );
    assert_eq!(
        fs::read_to_string(machine.at("state/standing.json")).expect("it is kept"),
        r#"{"strains":{}}"#
    );
}

#[test]
fn a_round_whose_node_lists_nothing_ends_69_once_its_tries_are_spent() {
    let machine = Machine::new();
    fs::remove_file(machine.at("answers")).expect("the node stops answering");
    let (code, said) = ended(&mut machine.reader());
    assert_eq!(code, Some(69), "{said}");
    assert!(said.contains("no node answers at /run/home.sock"), "{said}");
}

#[test]
fn a_round_that_cant_list_the_messages_ends_1() {
    let machine = Machine::new();
    fs::remove_dir(machine.at("messages")).expect("the folder goes");
    let (code, said) = ended(&mut machine.reader());
    assert_eq!(code, Some(1), "{said}");
}

#[test]
fn a_reader_given_nowhere_to_keep_what_it_finds_ends_78() {
    let machine = Machine::new();
    let (code, said) = ended(machine.reader().env_remove("STATE_DIRECTORY"));
    assert_eq!(code, Some(78), "{said}");
    assert!(said.contains("STATE_DIRECTORY"), "{said}");
}

#[test]
fn a_reader_asked_wrongly_ends_64_and_makes_no_round() {
    let machine = Machine::new();
    for wrong in [
        vec!["--door", "door"],
        vec!["--floor", "0"],
        vec!["--machine", "a name of words"],
        vec!["--rounds", "2"],
    ] {
        let (code, said) = ended(machine.reader().args(&wrong));
        assert_eq!(code, Some(64), "{wrong:?} ended otherwise: {said}");
    }
    assert!(
        !machine.at("state/standing.json").exists(),
        "a round was made all the same"
    );
}
