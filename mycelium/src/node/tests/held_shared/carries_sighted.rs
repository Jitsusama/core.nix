//! What the carries' records see of the sessions the node holds.
//! They are built at every word a session says, and a carry is
//! judged by where its own session and its quest's sessions are
//! seen: these hold the node to laying down where a session runs
//! only for the sessions and the quests its carries name.

use super::*;
use crate::node::tests::carry_failed::carried_on_listed;

/// How many sightings this thread laid down for judging carries
/// while `read` ran.
fn laid(read: impl FnOnce()) -> usize {
    let before = seen_on::LAID.get();
    read();
    seen_on::LAID.get() - before
}

// A node of 349 sessions that shows one carry, as a profile reads
// it: each second it builds the carries' records it lays down
// where every session it holds runs, and reads every session let go
// in the week, to judge that one carry. A node that shows no carry
// does as much to judge none.
#[tokio::test]
async fn the_carries_records_see_no_session_where_no_carry_is_shown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = judged(dir.path());
    let mut records = BTreeMap::new();
    let seen = laid(|| records = skiff.carry_records());
    assert_eq!(
        (records.len(), seen),
        (0, 0),
        "it shows no carry, so where its three sessions run is laid down for none"
    );
}

#[test]
fn the_carries_records_see_only_the_sessions_and_quests_their_carries_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, _began) = carried_on_listed(dir.path(), "OSPREY");
    let held = || skiff.lock().state.sessions().len();
    let mut alone = BTreeMap::new();
    let (before, held_before) = (laid(|| alone = skiff.carry_records()), held());
    // Three sessions of the reef's quest, which the carry doesn't name.
    for (at, address) in ["OAR001", "OAR002", "OAR003"].into_iter().enumerate() {
        let id = format!("s-{}", at + 1);
        let pid = 7001 + u32::try_from(at).expect("a small count");
        skiff.store.start_here(&id, says(&id, address, pid), true);
    }
    skiff.read_sessions();
    let mut beside = BTreeMap::new();
    let after = laid(|| beside = skiff.carry_records());
    assert_eq!(held(), held_before + 3, "the node holds the three");
    assert_eq!(
        after, before,
        "where they run is laid down for no carry, as none names them or their quest"
    );
    assert_eq!(alone.len(), 1, "the one carry is shown");
    assert_eq!(beside, alone, "and stands as it stood before they came");
}
