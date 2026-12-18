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

/// What tern says of a session that runs there whose newest carry
/// from there, to `to`, failed at its start step.
fn failed_to(to: &str) -> Value {
    let carry = json!({"to": to, "failed": "start", "at": "2026-12-15T12:50:27.482Z"});
    json!({"is": "runs", "carry": carry})
}

/// The ask of how sessions stand that skiff hands tern once the
/// program asks, as its ask `id`, HARBOR's carry to wren.
async fn asked_how_it_stands(tern: &mut PlayedTern, id: u64) -> u64 {
    match first_of(tern, id).await {
        Came::Asked(ask, sessions) => {
            assert_eq!(
                sessions,
                ["s-harbour"],
                "tern is asked of the session it answered to carry on"
            );
            ask
        }
        Came::Answered(answered) => {
            panic!("tern is asked how the session stands before the turn refuses: {answered}")
        }
    }
}

// A carry that failed where its session lives again on the machine
// it left, seen there by this node at no moment as gone, held its
// hypha's turn the hour, and its asker was refused for the turn. The
// machine the session left says the carry failed, so asked there as
// the carry is asked again, its word lets the turn go, the carry is
// asked anew, and the log says whose word did.
#[tokio::test]
async fn a_turn_goes_where_the_machine_its_session_left_says_its_carry_there_failed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    handed_to_wren(&mut tern, 2).await;
    let ask = asked_how_it_stands(&mut tern, 3).await;
    let reply = stands_there(&failed_to("wren"));
    says(&mut tern.writing, &[link::Frame::Started { ask, reply }]).await;
    let frame = tern.asked().await;
    assert!(
        matches!(&frame, link::Frame::Carry { quest, .. } if quest == QUEST),
        "the turn went with tern's word, so the carry is asked of it anew: {frame:?}"
    );
    assert_eq!(
        crate::lines::said_holding("let go of the turn of "),
        [format!(
            "let go of the turn of tern and wren that {QUEST}'s carry held: tern says its \
             carry of s-harbour to wren failed at its start step"
        )],
        "and the log says whose word let it go, once"
    );
}

// Only that machine's word that a carry to the turn's machine failed
// says the turn's carry moved nothing. A session it says runs with
// no carry failed, one whose failed carry went to another machine,
// its refusal and an answer to something else each leave the turn
// held and the asker refused as before.
#[tokio::test]
async fn a_turn_stands_where_that_machine_says_no_carry_there_failed_or_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    handed_to_wren(&mut tern, 2).await;
    let said: [(u64, Reply); 4] = [
        (3, stands_there(&json!({"is": "runs"}))),
        (4, stands_there(&failed_to("osprey"))),
        (5, Err("tern says nothing of its sessions now".to_owned())),
        (6, Ok(handed())),
    ];
    for (id, reply) in said {
        let ask = asked_how_it_stands(&mut tern, id).await;
        let held = tern.answers(ask, reply.clone()).await;
        assert!(
            message(&held).contains(&format!("{QUEST} holds the turn of tern and wren")),
            "tern answering {reply:?} lets no turn go: {held}"
        );
    }
}
