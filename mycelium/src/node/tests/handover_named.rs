//! Which folder of a quest's handover a node reads as its own
//! sessions': the one named for the machine as its node goes by in
//! the realm. A session's harness files its handover under that
//! name, and the node of the machine a carry goes to reads it
//! there, so a node that read under what its system calls the
//! machine would wait on a session that had carried, wherever the
//! two names differ.

use super::told_lost::started;
use super::*;

/// The quest the case's session works on.
const QUEST: &str = "QEST-20261115-HARBOR";

// Skiff is the name the node goes by, whatever the system that runs
// the case calls itself. Its session was told a carry and wrote its
// done file as its harness does, under skiff.
#[tokio::test]
async fn a_node_reads_a_carried_sessions_done_file_under_the_name_it_goes_by_in_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let ordered = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10);
    let carry = json!({"at": ordered.to_string(), "by": "person", "session": "0e7c",
                       "address": "0E98", "quest": QUEST, "from": "skiff", "to": "kestrel"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let handover = scratch.join(QUEST).join("handover").join("skiff");
    fs::create_dir_all(&handover).expect("the handover");
    let done = json!({"session": "0e7c", "at": jiff::Timestamp::now().to_string()});
    fs::write(handover.join("0e7c.done.json"), done.to_string()).expect("its done file");

    let kept = kept::read(&skiff.carries, jiff::Timestamp::UNIX_EPOCH).expect("its carries");
    let seen = skiff.handed(kept.first().expect("the carry it keeps"));
    assert!(
        seen.left,
        "its session left by the done file it wrote under skiff, the node's name in the realm"
    );
}
