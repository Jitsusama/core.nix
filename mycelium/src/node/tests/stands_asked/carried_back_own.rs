//! A session carried from a machine whose sessions run as its
//! node's own account, and brought back there. No hold is kept as
//! a session's on such a machine, so nothing says when the one it
//! came back into began. What the node has is its own looks: one
//! found the session away, kept as having left, and a later one
//! found it standing here again. What said it left by the earlier
//! of the two is of the leaving it came back from: its end here is
//! answered as an end, and a carry from here is answered by what
//! was said since.

use super::carried_back::{marked_started, ordered_away};
use super::*;

/// Skiff's node over `dir`, its sessions its own account's, yet to
/// look, reading its carries and the handover its sessions of
/// [`QUEST`] write, which is made.
fn carrying(dir: &Path, store: &Memory) -> (Shared<Memory>, PathBuf) {
    let mut skiff = yet_to_look(dir, store);
    skiff.carries = dir.join("carries.jsonl");
    let scratch = scratch_in(dir);
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir_all(&handover).expect("the handover");
    (skiff, handover)
}

/// Has skiff take one look `minutes` ago.
fn looked(skiff: &Shared<Memory>, minutes: i64) {
    looked_through(skiff, minutes, minutes);
}

/// A session skiff saw running twelve minutes ago, carried to
/// kestrel ten minutes ago, seen away eight minutes ago and seen
/// running here again a minute after: its id.
fn carried_and_back(store: &Memory, (skiff, handover): (&Shared<Memory>, &Path)) -> &'static str {
    let id = "0e91";
    let quest = json!({"quest": QUEST});
    runs_here(store, id, &quest);
    looked(skiff, 12);
    ordered_away(skiff, handover, (id, "kestrel"), 10);
    marked_started(handover, id, "kestrel", 9);
    session(store, id, false, 9, &quest);
    looked(skiff, 8);
    let away = stands(skiff, &[id]);
    assert_eq!(
        away[id],
        json!({"is": "carried", "to": "kestrel"}),
        "while it is away it is carried to the machine that started it: {away}"
    );
    runs_here(store, id, &quest);
    looked(skiff, 7);
    let here = stands(skiff, &[id]);
    assert_eq!(
        here[id],
        json!({"is": "runs"}),
        "back, it runs here: {here}"
    );
    id
}

// The finder's reading of a worker machine, on a machine whose
// sessions are its node's own: a session carried out, back two
// minutes after and ended inside its carry's hour was kept as
// having left for the machine it had come back from, since nothing
// it said here was later than one leaving by that carry could say.
#[tokio::test]
async fn a_session_of_the_nodes_own_carried_back_and_ended_here_is_answered_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let store = Memory::default();
    let (skiff, handover) = carrying(dir.path(), &store);
    let id = carried_and_back(&store, (&skiff, &handover));

    session(&store, id, false, 0, &json!({"quest": QUEST}));
    looks(&skiff);
    let over = stands(&skiff, &[id]);
    assert_eq!(
        over[id]["is"], "ended",
        "what said it left is older than the look that last found it away: {over}"
    );
    assert_eq!(ended(&skiff), [id], "and the record of every end tells it");

    // Its hypha's handover is cleared away, as a hypha put down
    // clears it.
    fs::remove_dir_all(dir.path().join("scratch")).expect("the scratch goes");
    looks(&skiff);
    let cleared = stands(&skiff, &[id]);
    assert_eq!(
        cleared[id]["is"], "ended",
        "nor does its carry's order alone say it left, inside its hour: {cleared}"
    );
}

// The other side: what is said after the look that last found it
// away says it left, as it says of any. One carried on from here
// is no end, and until its start elsewhere is marked anew the mark
// of the carry it came back from names no machine for it.
#[tokio::test]
async fn a_session_of_the_nodes_own_carried_back_and_carried_on_is_answered_by_what_was_said_since()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let store = Memory::default();
    let (skiff, handover) = carrying(dir.path(), &store);
    let id = carried_and_back(&store, (&skiff, &handover));

    // It is carried on five minutes ago, to tern, and is gone.
    ordered_away(&skiff, &handover, (id, "tern"), 5);
    session(&store, id, false, 4, &json!({"quest": QUEST}));
    looks(&skiff);
    let leaving = stands(&skiff, &[id]);
    assert_eq!(
        leaving[id],
        json!({"is": "unknown"}),
        "it left again, and nothing said since names the machine that started it: {leaving}"
    );
    assert!(ended(&skiff).is_empty(), "and it is no end");

    marked_started(&handover, id, "tern", 3);
    looks(&skiff);
    let on = stands(&skiff, &[id]);
    assert_eq!(
        on[id],
        json!({"is": "carried", "to": "tern"}),
        "once its start there is marked, it is carried to that machine: {on}"
    );
}
