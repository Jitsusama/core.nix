//! The cases of the networks a node guards as the command reads them:
//! what a command and a link's dialled end each read of their node's
//! answer, of what answers as another account, and of no answer. A
//! module of the command's cases of its own node, whose helpers they
//! share.

use super::*;

/// The one line an asker puts for the networks its node guards.
const GUARDED_ASKED: &str = "{\"Guarded\":{}}\n";

// A lead's ruling of 11 December 2026: which networks are
// guarded is the word of the node of whoever judges a machine,
// which a process apart from its node asks at its socket. Our
// council on the first cut of that change (000001 of that day,
// F1, F10 and F14): nothing held that an asker reads what its
// node answers.
#[test]
fn a_command_and_a_dialled_end_each_read_the_networks_their_node_answers_in_its_order() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
    let (socket, heard) = answering(dir.path(), answer);

    let (command, end) = guarded_read(&socket, accounts().0);

    let said = ["moorage".to_owned(), "basin".to_owned()];
    assert_eq!(
        command, said,
        "a command reads what its node answers, or the stand-in was four seconds answering"
    );
    assert_eq!(
        end, said,
        "and so does a dialled end run as its node is, or the stand-in was four seconds answering"
    );
    let asked = Some(GUARDED_ASKED.to_owned());
    assert_eq!(
        heard_until_now(&socket, &heard),
        [asked.clone(), asked],
        "each on a connection of its own, asking the one line"
    );
}

#[test]
fn a_dialled_end_asks_nothing_of_what_answers_as_another_account_and_reads_no_network() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
    let (socket, heard) = answering(dir.path(), answer);

    let (command, end) = guarded_read(&socket, accounts().1);

    let none: [String; 0] = [];
    assert_eq!(end, none, "the end reads no network of another account's");
    assert_eq!(
        command.len(),
        2,
        "where a command, which judges none, read two, or the stand-in was four seconds answering"
    );
    assert_eq!(
        heard_until_now(&socket, &heard),
        [Some(GUARDED_ASKED.to_owned()), None],
        "the command asked its line, and the end connected and asked nothing"
    );
}

#[test]
fn an_asker_reads_a_refusal_another_answer_a_hang_up_and_no_node_as_no_network() {
    let none: [String; 0] = [];
    let asked = Some(GUARDED_ASKED.to_owned());
    for (what, answer) in [
        (
            "refused",
            r#"{"Err":"not a request: unknown variant `Guarded`, expected one of"}"#,
        ),
        ("answered something else", r#"{"Ok":"Present"}"#),
        ("answered a line that is no answer", "moorage"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (socket, heard) = answering(dir.path(), answer);
        let (command, end) = guarded_read(&socket, accounts().0);
        assert_eq!((command, end), (none.to_vec(), none.to_vec()), "{what}");
        assert_eq!(
            heard_until_now(&socket, &heard),
            [asked.clone(), asked.clone()],
            "{what}: each asked the one line, once"
        );
    }

    let silent = tempfile::tempdir().expect("a temporary folder");
    let (socket, heard) = hearing(silent.path());
    let (command, end) = guarded_read(&socket, accounts().0);
    assert_eq!((command, end), (none.to_vec(), none.to_vec()), "hung up on");
    assert_eq!(
        heard_until_now(&socket, &heard),
        [asked.clone(), asked],
        "and one that hangs up unanswering was asked it by each, once"
    );

    let nowhere = silent.path().join("no-node.sock");
    let (command, end) = guarded_read(&nowhere, accounts().0);
    assert_eq!(
        (command, end),
        (none.to_vec(), none.to_vec()),
        "where nothing serves at the socket"
    );
}
