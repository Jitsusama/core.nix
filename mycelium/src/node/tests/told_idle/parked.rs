//! What a node tells of a lane that parks: nothing. A parked session
//! holds no process and costs its machine nothing, so a finding of
//! it would start a turn in its starter for a lane with nothing to
//! end. Each case stands a lane that holds its process beside the
//! one that parks, since a node that told of no lane at all would
//! pass a case of the parked one alone.

use super::super::told_lost::{booked, lane_saying, runs_here};
use super::*;

/// The lane that parks: its session, its address and its hold on tern.
const PARKS: (&str, &str, &str) = ("0e51", "LANE01", "5e551011");

/// The lane beside it that holds its process.
const HOLDS: (&str, &str, &str) = ("0e52", "LANE02", "5e551012");

/// Skiff's book in `dir` saying OAR001 started both lanes on tern,
/// and a store where OAR001 runs here.
fn both_booked(dir: &Path) -> Memory {
    for (_, _, held) in [PARKS, HOLDS] {
        booked(dir, "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    store
}

/// Stands `lane` on tern in `store`, its presence written now and
/// saying `state`, its last turn ended `minutes` ago.
fn stands(store: &Memory, (id, address, held): (&str, &str, &str), state: &str, minutes: i64) {
    let ended = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let says = json!({"state": state, "busy": false,
                      "usage": {"turns": {"last": {"at": ended.to_string()}}}});
    lane_saying(store, (id, address), ("tern", held), 0, &says);
}

/// Which of the two lanes the findings `told` name, in order.
fn named(told: &[String]) -> Vec<&'static str> {
    ([PARKS.1, HOLDS.1].into_iter())
        .filter(|lane| told.iter().any(|text| text.contains(lane)))
        .collect()
}

// A presence that says `parked` reads as a session that ended, and
// the telling takes only one that stands idle. The case holds that
// reading where the node reads it, from a presence as a parked
// session's harness leaves it: a node that came to read a park as a
// session at rest would tell its starter of it each time it parked.
#[tokio::test]
async fn a_parked_lane_past_the_mark_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = both_booked(dir.path());
    stands(&store, PARKS, "parked", 45);
    stands(&store, HOLDS, "idle", 45);

    let skiff = started(dir.path(), &store);

    let sessions = skiff.lock().state.sessions();
    let parked = sessions.iter().find(|session| session.address == PARKS.1);
    assert_eq!(
        parked.map(|lane| (lane.state, lane.held.as_deref(), lane.started_by.as_deref())),
        Some((record::State::Ended, Some(PARKS.2), Some("OAR001"))),
        "the node lists the parked lane, as ended, held and OAR001's start"
    );
    let told = idle_findings(&store);
    assert_eq!(
        (told.len(), named(&told)),
        (1, vec![HOLDS.1]),
        "one finding, of the lane that holds its process alone: {told:?}"
    );
}

// A harness parks a session at rest at its own look past the half
// hour since its last turn, and that look comes each minute. The
// node's mark is that same half hour and its look comes each minute
// too, so a node that told at the mark told a cell of a lane that
// held its process at the look and parked inside the minute. The
// lane here stands a minute past the mark, as such a lane does at
// the node's look, and parks before the next. The telling reads the
// machine's clock, and four minutes of it or more decide each
// reading here: the lane passed over stands that far short of when
// it would be told.
#[tokio::test]
async fn a_lane_that_parks_at_the_mark_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = both_booked(dir.path());
    stands(&store, PARKS, "idle", 31);

    let skiff = started(dir.path(), &store);
    assert_eq!(
        idle_findings(&store),
        Vec::<String>::new(),
        "a lane at the mark may park yet, so its starter is told nothing"
    );

    // Its harness parks it, and the lane beside it holds its process
    // past the mark and past the time a park takes.
    stands(&store, PARKS, "parked", 32);
    stands(&store, HOLDS, "idle", 36);
    skiff.read_sessions();
    skiff.tell_idle();
    let told = idle_findings(&store);
    assert_eq!(
        (told.len(), named(&told)),
        (1, vec![HOLDS.1]),
        "one finding, of the lane that outlasted a park alone: {told:?}"
    );
}
