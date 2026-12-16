//! The cases of the flag by which `mycelium send` says a line for a
//! program that is no session: beside which flags it is taken, and
//! which labels. A module of the command's cases, whose imports
//! they share.

use clap::error::ErrorKind;

use super::*;

/// Whether `words`, typed after a send of a text to KELP01, are a
/// send's, or how the command refuses them.
fn taken(words: &[&str]) -> Result<(), ErrorKind> {
    let send = [
        "mycelium",
        "send",
        "--text",
        "the backup ran",
        "peer.kelp01",
    ];
    let typed = send.iter().chain(words).copied();
    let line = Command::try_parse_from(typed).map_err(|refused| refused.kind())?;
    match line.action {
        Some(Action::Send(_)) => Ok(()),
        _ => panic!("the words typed are a send's"),
    }
}

// A line has one sayer: a session, by the name it holds, or this
// machine's node for a program. And the node's word crosses no
// realm, so a program's line is for none.
#[test]
fn a_send_is_said_for_a_program_in_place_of_a_session_and_for_no_other_realm() {
    let program = ["--program", "nightly-backup"];
    assert_eq!(taken(&program), Ok(()), "it names no session");
    assert_eq!(
        taken(&[program.as_slice(), &["--from", "HARBOR"]].concat()),
        Err(ErrorKind::ArgumentConflict),
        "a session and a program both"
    );
    assert_eq!(
        taken(&[program.as_slice(), &["--to-realm", "home"]].concat()),
        Err(ErrorKind::ArgumentConflict),
        "a program's line for another realm"
    );
}

// What a node would refuse is refused where it is typed, with no
// node asked: a label is the node's own rule, read by both.
#[test]
fn a_label_no_node_takes_is_refused_as_it_is_typed() {
    let (longest, longer) = ("a".repeat(32), "a".repeat(33));
    for label in ["", "Backup", "back_up", longer.as_str()] {
        assert_eq!(
            taken(&["--program", label]),
            Err(ErrorKind::ValueValidation),
            "the label {label:?}"
        );
    }
    assert_eq!(taken(&["--program", &longest]), Ok(()), "one of 32");
}
