//! The order a node knows two goings of a lane in, which no clock
//! says: counted by its looks, kept through a look that read short
//! or told nothing, and never reading a true carry as a word from
//! before.

use super::told_lost::{booked, lane_saying, looks_in, runs_here, started, told_lost};
use super::*;

/// Stands the lane `0c01` in `store` on `machine`, held there as
/// `held`, its word saying it was written `minutes` after `from`.
fn stands(store: &Memory, (machine, held): (&str, &str), from: jiff::Timestamp, minutes: i64) {
    let at = from + jiff::SignedDuration::from_mins(minutes);
    let at = json!({"at": at.to_string()});
    lane_saying(store, ("0c01", "LANE01"), (machine, held), 0, &at);
}

/// Skiff's node over `dir`, its book saying OAR001, who runs here,
/// started the lane on tern as `t1`, with the store it reads and
/// the time the lane's first word says, standing on `first`.
fn carried(dir: &Path, first: (&str, &str)) -> (Shared<Memory>, Memory, jiff::Timestamp) {
    booked(dir, "tern", "t1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let from = jiff::Timestamp::now();
    stands(&store, first, from, 0);
    (started(dir, &store), store, from)
}

// Our council 000146, 8 December 2026: the look a going was known at
// was this machine's clock as it looked. Set back between two looks,
// it put a later going before an earlier one, so a lane truly
// carried on, which stood under a minute where it landed, read as a
// word from before, and its starter was told it was lost where it
// left. Looks are counted.
#[tokio::test]
async fn a_true_carry_is_no_loss_where_it_left_though_this_clock_is_set_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    // Carried to heron: tern lets its word go, which a look knows.
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 5);
    // It stands on heron and ends there before the next look, which
    // comes under a clock set back three minutes.
    stands(&store, ("heron", "h1"), from, 1);
    store.remove_presence("0c01", "heron").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 16);
    looks_in(&skiff, 17);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

// The same council: a going one look's list lacked was forgotten and
// known anew at the next, as after a look whose store could not
// read one machine's file of them. That put it after the going of
// the machine its lane was carried on to, with the same false loss.
#[tokio::test]
async fn a_going_one_looks_list_lacked_keeps_the_look_it_was_known_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 1);
    stands(&store, ("heron", "h1"), from, 1);
    store.remove_presence("0c01", "heron").expect("let go");
    looks_in(&skiff, 2);
    // A look whose list lacks what went from tern.
    let sessions = skiff.lock().state.sessions();
    let short: Vec<Session> = (store.gone().iter())
        .filter_map(|one| mesh::session(one, "skiff"))
        .filter(|one| one.machine != "tern")
        .collect();
    assert_eq!(short.len(), 1, "heron's alone: {short:?}");
    let at = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(3);
    let _ = skiff.lost.gone_since(short, &sessions, "skiff", at);
    looks_in(&skiff, 4);
    looks_in(&skiff, 15);
    looks_in(&skiff, 16);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

// The same council: no going was taken in at a look that could not
// read the carries, so a lane carried from a machine whose clock
// runs ahead and lost where it landed, both in such a stretch, was
// known gone from both at one look and its starter never told.
#[tokio::test]
async fn the_order_of_goings_holds_through_a_look_that_cannot_read_the_carries() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "t1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let from = jiff::Timestamp::now();
    let ahead = from + jiff::SignedDuration::from_mins(2);
    let parked = json!({"at": ahead.to_string(), "state": "parked"});
    lane_saying(&store, ("0c01", "LANE01"), ("heron", "h0"), 0, &parked);
    let mut skiff = started(dir.path(), &store);
    // Carried to tern, as the carries can't be read: a folder stands
    // where their file is.
    store.remove_presence("0c01", "heron").expect("let go");
    stands(&store, ("tern", "t1"), from, 0);
    let unread = dir.path().join("no-file");
    fs::create_dir_all(&unread).expect("a folder");
    let carries = std::mem::replace(&mut skiff.carries, unread);
    looks_in(&skiff, 1);
    // They read again, and the lane is killed on tern.
    skiff.carries = carries;
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its loss on tern is told once: {told:?}");
    assert!(told[0].contains("on tern, held t1,"), "of tern: {told:?}");
}
