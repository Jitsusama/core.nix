//! A lane that is no loss where a node might take it for one: an end
//! noted of the hold that was asked, whatever its machine answers,
//! and a lane that went on to stand on another machine, this one
//! among them.

use super::told_lost::{booked, lane_on, looks_in, runs_here, started, told_lost};
use super::*;

/// Has `skiff` take this process, which asks it, for a shell in the
/// person's terminal, by a stand-in for /proc in `dir`.
fn asked_by_the_person(dir: &Path, skiff: &mut Shared<Memory>) {
    let procs = dir.join("proc");
    let client = procs.join(std::process::id().to_string());
    fs::create_dir_all(&client).expect("its folder");
    fs::write(client.join("status"), "Name:\tsh\nPPid:\t1\n").expect("its status");
    let group = "0::/user.slice/user-1000.slice/user@1000.service/session.slice/kitty.scope\n";
    fs::write(client.join("cgroup"), group).expect("its group");
    skiff.processes = Arc::new(Processes::Folder(procs));
    skiff.client = i32::try_from(std::process::id()).ok();
}

// Our council 000128, 7 December 2026: the end a node noted as
// relayed was the machine and hold its far end answered, not the one
// it asked. A machine answering with another's hold had this node
// keep that one as ended on purpose, so its loss went untold, and the
// lane truly asked was told as lost ten minutes on.
#[tokio::test]
async fn the_end_noted_is_of_the_hold_asked_whatever_its_machine_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "a1", &json!({}));
    booked(dir.path(), "osprey", "b1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0a01", "LANE01"), ("tern", "a1"), 0);
    lane_on(&store, ("0b01", "LANE02"), ("osprey", "b1"), 0);
    let mut skiff = started(dir.path(), &store);
    asked_by_the_person(dir.path(), &mut skiff);
    let ends = skiff.asks.ending_another_as("tern", "a1", ("osprey", "b1"));

    let ended = skiff.end("a1", None).await;
    assert!(
        matches!(ended, Ok(Response::Ended { .. })),
        "tern takes the end the person asks: {ended:?}"
    );
    let asked = ends.lock().expect("the ends asked").len();
    assert_eq!(asked, 1, "one end is asked of tern");

    // Both go: the one asked as asked, the other with no end asked.
    store.remove_presence("0a01", "tern").expect("let go");
    store.remove_presence("0b01", "osprey").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 12);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        told[0].contains("held b1,") && !told[0].contains("held a1,"),
        "the hold asked is no loss, and the one tern named still is: {told:?}"
    );
}

// The same council: a lane that left its room and stood on this
// node's own machine, carried here or brought back here by its
// notice's own words, was held back only while it stood. No store
// says a session of this machine went, so once it ended here, asked
// or not, its starter was told it was lost on the room it had left,
// with words to bring it back, for the week that room's last word of
// it is kept.
#[tokio::test]
async fn a_lane_that_went_on_to_this_machine_and_ended_here_is_no_loss_where_it_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0m01", "LANE01"), ("tern", "m1"), 30);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    // A carry lands it here, written by this process so it can go.
    let here = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "owner": {"pid": std::process::id()},
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here("0m01", here, true);
    looks_in(&skiff, 1);
    assert_eq!(told_lost(&store).len(), 0, "it stands here");

    store.remove_own_presence("0m01").expect("it ends here");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "where it left is no loss: {told:?}");

    // Nor to a node started again, which reads that it went on.
    let again = started(dir.path(), &store);
    looks_in(&again, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "nor once the node starts again: {told:?}");

    // Back on tern and lost there, it is judged afresh: what is kept
    // is of the going it saw, not of every going from tern.
    lane_on(&store, ("0m01", "LANE01"), ("tern", "m1"), 0);
    looks_in(&again, 20);
    store.remove_presence("0m01", "tern").expect("let go");
    looks_in(&again, 21);
    looks_in(&again, 33);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "a later loss on tern is told: {told:?}");
}
