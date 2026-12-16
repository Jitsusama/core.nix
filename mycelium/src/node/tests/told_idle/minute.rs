//! The minute's work is what tells of idle lanes. Outside tests
//! nothing else in a node asks for that telling, so a minute's work
//! that left it out would have a node tell no cell of a lane however
//! long it sat, every case that asks for the telling itself passing.

use super::*;

#[tokio::test]
async fn the_minutes_work_tells_a_cell_of_its_lane_that_sat_idle() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = a_lane_to_tell_of(dir.path());
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    skiff.read_sessions();
    assert_eq!(told_idle(&store), 0, "nothing is told before the minute");

    skiff.each_minute();
    // The telling runs apart from the node's thread and the minute's
    // work keeps no handle of it, so the test looks again every few
    // milliseconds until none runs. No telling begun ends the wait at
    // its first look, and one that never ends fails the case.
    tokio::time::timeout(PATIENCE, async {
        while skiff.idling.asked().running {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the telling ends");
    assert_eq!(told_idle(&store), 1, "its starter is told of it");
}

// The node's loop is what runs the minute's work, on the clock
// `idle_bounds` names for the page. A loop that ticked on another, or
// began its minute over at each thing the node hears, would pass the
// case above and the page's own, the constant standing as written.
#[tokio::test(start_paused = true)]
async fn a_running_node_tells_of_an_idle_lane_at_its_next_minute_and_not_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A node's socket stands in a folder of its account's alone, its
    // book beside it.
    let home = dir.path().join("skiff");
    private_folder(&home).expect("a folder of this account's alone");
    let store = a_lane_to_tell_of(&home);
    let _running = alone(&store, "skiff", &home.join("work.sock"));
    // The loop's clock ticks at once. No link reaches tern, so the
    // node marked its lane out of reach as it started, and that first
    // minute's work tells of no lane so marked. The judging and the
    // telling run as blocking tasks, and on this runtime of one thread
    // tokio moves a paused clock on only while none is out.
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        told_idle(&store),
        0,
        "its start tells of no lane out of reach"
    );

    // Tern's word of the lane comes, as a link writes it: in reach,
    // and idle past the mark.
    lane_idle(&store, 31);
    let half = crate::idle_bounds::LOOKS_FOR_IDLE_EVERY / 2;
    // To half a minute after the loop's first tick.
    tokio::time::sleep(half).await;
    // Its word comes again: a loop whose minute began over at each
    // thing the node hears would tell of the lane half a minute late.
    lane_idle(&store, 31);
    // To short of a minute after the loop's first tick.
    tokio::time::sleep(half.saturating_sub(Duration::from_secs(3))).await;
    assert_eq!(told_idle(&store), 0, "not before the minute comes round");
    // Past it: the loop's clock has ticked again.
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert_eq!(told_idle(&store), 1, "and at the minute it is");
}
