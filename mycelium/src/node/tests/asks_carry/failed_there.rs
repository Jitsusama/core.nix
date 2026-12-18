//! A hypha's turn of a pair of machines, let go on the word of the
//! machine its session left. Where a program's carry would be
//! refused for the hypha's own turn, and the machine asked that
//! carry answered that its node carries it on, this node first asks
//! that machine how the session stands: a carry to the turn's
//! machine that it says failed lets the turn go, and the carry is
//! asked anew. Anything else it says, and nothing said, leaves the
//! refusal as it was.

use super::*;

/// What came first once a program asked a carry.
pub(super) enum Came {
    /// Skiff's answer to the program.
    Answered(Value),
    /// An ask of how sessions stand that skiff handed tern: which
    /// ask, and the sessions it names.
    Asked(u64, Vec<String>),
}

/// What comes first once the program asks, as its ask `id`, HARBOR's
/// carry to wren: skiff's answer to it, or an ask of tern how
/// sessions stand there.
pub(super) async fn first_of(tern: &mut PlayedTern, id: u64) -> Came {
    tern.client.ask(carry(id, "wren", WHY)).await;
    let came = async {
        loop {
            tokio::select! {
                answered = tern.client.next() => break Came::Answered(answered),
                line = tern.lines.next_line() => {
                    let line = line.expect("skiff is read");
                    let line = line.expect("skiff's link stands");
                    let frame = serde_json::from_str(&line).expect("a frame");
                    if let link::Frame::Stands { ask, sessions } = frame {
                        break Came::Asked(ask, sessions);
                    }
                }
            }
        }
    };
    tokio::time::timeout(PATIENCE, came)
        .await
        .expect("skiff answers its client or asks tern in time")
}

/// Tern's answer that HARBOR's session stands there as `stands`.
pub(super) fn stands_there(stands: &Value) -> Reply {
    let answer = json!({"Ok": {"Stands": {"s-harbour": stands}}});
    serde_json::from_value(answer).expect("an answer a node says")
}

// While the machine asked a carry has answered nothing, whether its
// node keeps an order of it isn't known, so what that machine says
// of the session's newest carry could be of an earlier one: the turn
// stands, and the machine is asked nothing of how its session
// stands.
#[tokio::test]
async fn a_turn_whose_carry_is_yet_unanswered_stands_and_its_machine_is_asked_nothing_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    tern.client.ask(carry(2, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "skiff asks tern to carry it, and tern answers nothing yet: {frame:?}"
    );
    match first_of(&mut tern, 3).await {
        Came::Answered(held) => assert!(
            message(&held).contains(&format!("{QUEST} holds the turn of tern and wren")),
            "the second ask is refused for the turn at once: {held}"
        ),
        Came::Asked(_, sessions) => {
            panic!("tern is asked nothing of how {sessions:?} stand while its answer is out")
        }
    }
}
