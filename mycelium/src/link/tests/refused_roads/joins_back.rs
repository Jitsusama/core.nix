//! A window joined back, asked of an end that dialled its link: which
//! dials prove the far end enough that the ask goes to the node.
//!
//! The stream a node starts for the ask types into a session as the
//! person does, which is more than a fenced agent's run. So the dial
//! must have held the far end to its name by more than that name: a
//! line of the SSH file does, a word of the node's start pins no
//! key, and a provider's program proves no name at all.

use super::proved_runs::{Linked, kestrel_asks};
use super::*;
use crate::link::asks::joins_back::JoinBack;

/// What skiff, which dialled kestrel as `linked` says, answers
/// kestrel's ask to have a window joined back to the session held
/// as `ab12` on skiff, which is why none is, and each ask skiff's
/// node was handed, which that node refuses.
async fn a_window_kestrel_asks_joined_back(linked: Linked) -> (String, Vec<crate::wire::Request>) {
    let asked = Frame::JoinBack(JoinBack {
        ask: 1,
        machine: "skiff".to_owned(),
        held: "ab12".to_owned(),
        token: ["01234567", "89abcdef"].concat(),
    });
    let asked = serde_json::to_string(&asked).expect("a frame") + "\n";
    let answered = |frame: &Frame| matches!(frame, Frame::Started { ask: 1, .. });
    let (heard, handed) = kestrel_asks(linked, &asked, answered).await;
    let why = heard.into_iter().rev().find_map(|frame| match frame {
        Frame::Started { reply, .. } => reply.err(),
        _ => None,
    });
    (why.expect("no node here joins a window"), handed)
}

// A word of the node's start proves the far end that says that very
// name for all else, and pins no key: a run over it is a fenced
// agent's at the least, and no secret's value is taken. A window
// joined back types as the person does, so the word alone hands the
// node nothing either, and a line of the SSH file hands the ask on
// with the machine it reached as the window's.
#[tokio::test]
async fn a_window_is_joined_back_over_no_link_the_name_dialled_alone_proved() {
    let (why, handed) = a_window_kestrel_asks_joined_back(Linked::ByItsName).await;
    assert_eq!(
        why,
        "skiff joins a window back only over a link a line of its SSH file proved the other \
         end of, and the name it dialled is all that proved this one; join it by the words \
         `mycelium sessions` gives",
        "the name dialled alone is refused, and told what joins it"
    );
    assert!(
        handed.is_empty(),
        "and skiff's node is handed nothing: {handed:?}"
    );
    for by_a_line in [Linked::ByAHandsLine, Linked::ByALineNamed] {
        let (why, handed) = a_window_kestrel_asks_joined_back(by_a_line).await;
        let [crate::wire::Request::JoinBack(join)] = handed.as_slice() else {
            panic!("{by_a_line:?}: the ask goes to skiff's node alone: {handed:?}, {why}");
        };
        assert_eq!(
            join.from.as_deref(),
            Some("kestrel"),
            "{by_a_line:?}: the window's machine is the one the line reached"
        );
    }
}

// A provider's program reaches a machine by a way of its own and
// proves no name, and a line of the file written from the ways a
// node holds is the word of whichever machine said the way. Each
// is a link this end dialled by a way that keeps a name, so it is
// told what it lacks, which is proof, and the node is handed
// nothing.
#[tokio::test]
async fn a_window_is_joined_back_over_no_link_a_program_or_a_ways_line_dialled() {
    let unproved = "skiff joins a window back only over a link whose far end is proved, and \
                    this one's isn't";
    for linked in [Linked::ByAProgram, Linked::ByAPlace, Linked::ByAWaysLine] {
        let (why, handed) = a_window_kestrel_asks_joined_back(linked).await;
        assert!(
            why.starts_with(unproved),
            "{linked:?}: refused as one nothing proved: {why}"
        );
        assert_eq!(
            why == unproved,
            linked != Linked::ByAWaysLine,
            "{linked:?}: only a ways line is told what would prove it: {why}"
        );
        assert!(
            handed.is_empty(),
            "{linked:?}: and skiff's node is handed nothing: {handed:?}"
        );
    }
}
