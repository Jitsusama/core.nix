//! An orchestrator's ordered carry under the person's stop of
//! agents' starts.
//!
//! Where an orchestrator orders the carry of a quest's only session
//! here, the node carries it on itself, and the start that does is
//! its own, asked as the agent that ordered it. The person's stop
//! refuses every agent's start. A session's own carry is refused
//! while that stop stands; an ordered one was judged with no read
//! of it, so its session was told to leave, ended, and its start
//! was refused: it ran nowhere. The command that orders looks ahead
//! at the starts it means to ask, which sees a stop made before it
//! looked and none made after. This holds the node's own judging to
//! the stop, over its socket as a command asks it.

use super::told_ordered::{claimed, refuses, told_at};
use super::*;

/// What skiff's node answers the steward's order of HARBOR's carry
/// to tern, asked as the steward's process.
async fn steward_orders(socket: &Path) -> Reply {
    asks_below(socket, P7001);
    let steer = json!({"act": "ordered-carry", "to": "tern",
                       "why": "skiff is short of memory"});
    let address = "harbor".to_owned();
    let proven = false;
    ask(
        socket.to_path_buf(),
        Request::Steer {
            address,
            steer,
            proven,
        },
    )
    .await
}

/// The person, at their own login, says `act` of agents' starts to
/// skiff's node.
async fn the_person_says(socket: &Path, act: crate::wire::StartsAct) {
    asks_as_the_person(socket);
    let said = ask(socket.to_path_buf(), Request::Starts { act }).await;
    assert!(
        matches!(said, Ok(Response::Starts { .. })),
        "the person's word of agents' starts is taken: {said:?}"
    );
}

/// How many steers HARBOR's session was handed.
fn told_harbour(socket: &Path) -> usize {
    fs::read_dir(inboxes(socket).join("HARBOR")).map_or(0, Iterator::count)
}

/// Whether skiff's node keeps any carry.
fn keeps_a_carry(socket: &Path) -> bool {
    socket.with_file_name("carries.jsonl").exists()
}

// An orchestrator that orders the carry of its quest's only session
// here while the person holds agents' starts is refused, and the
// session is told nothing and kept in no carry, so it runs on where
// it is. Once the person resumes them the same order is carried on.
#[tokio::test]
async fn an_ordered_carry_is_refused_while_the_person_holds_agents_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = claimed(dir.path(), &store).await;
    the_person_says(&socket, crate::wire::StartsAct::Stop).await;
    let said = steward_orders(&socket).await;
    let (told, kept) = (told_harbour(&socket), keeps_a_carry(&socket));
    if said.is_ok() {
        // Carried on where it should have been refused: its session
        // refuses, so that carry ends and this test with it, rather
        // than waiting out the hours a carry may take.
        refuses(&places);
        told_at(&store, &places, 1).await;
    }
    let why = said.expect_err("refused for the stop");
    assert!(
        why.contains("the person stopped agents starting sessions")
            && why.contains("HARBOR")
            && why.ends_with("isn't carried and still runs here"),
        "in the words of the person's stop, naming its session: {why}"
    );
    assert_eq!(told, 0, "its session is told nothing");
    assert!(!kept, "and is kept in no carry");
    the_person_says(&socket, crate::wire::StartsAct::Resume).await;
    let again = steward_orders(&socket).await;
    assert!(
        matches!(
            again,
            Ok(Response::Steered {
                carries_on: true,
                ..
            })
        ),
        "resumed, the same order is carried on: {again:?}"
    );
    assert_eq!(told_harbour(&socket), 1, "its session told once");
    assert!(keeps_a_carry(&socket), "and its carry kept");
    refuses(&places);
    assert_eq!(
        told_at(&store, &places, 1).await,
        ["peer.wcjqsg"],
        "and how it ended is told its orderer"
    );
}
