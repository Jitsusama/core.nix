//! What a sweep makes of a mark out of reach that no store wrote, in
//! a presence laid by hand in a folder of the account's alone, named
//! for its session, under a machine no record is kept of and no link
//! claims.
//!
//! A seen with no since, a since two days ahead of the clock, and a
//! seen two days ahead beside a since an hour old: a start's sweep
//! marks the first two anew, from itself, and gives the third the
//! seen it was handed, its since and what earlier runs saw kept. The
//! fake is given a seen two days ahead by a sweep handed one, and
//! the sweep after it gives that way too.
//!
//! What stands as it is laid, byte for byte, after a start's sweep: a
//! since two hours old with a seen an hour old, as a killed run
//! leaves one; and a since and seen half a minute ahead of the
//! clock, as a burst of drops leaves them a few milliseconds ahead.
//! And a since and seen ten minutes old stand at the sweep of a stop
//! whose run began an hour ago, which puts the ten minutes away.
//!
//! No case here marks with no seen given, as a link running apart
//! from its node does.

use super::*;
use crate::store::{UNRECORDED_KEPT, let_go_unrecorded, memory, out_of_reach_of_unclaimed};

const MINUTE: i64 = 60 * 1000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// A store on a mesh whose presence folder is the account's alone,
/// holding the presence of `stray`, a session of skiff's, laid by
/// hand with `marks` added to what it says; and its file.
fn laid_with(marks: &Value) -> (tempfile::TempDir, Folders, PathBuf) {
    let (dir, mesh, claims) = unopened();
    for own in ["presence", "messages"] {
        fs::set_permissions(mesh.join(own), fs::Permissions::from_mode(0o755)).expect("its own");
    }
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    let mut said = json!({"session": "stray", "machine": "skiff", "addresses": ["LONE01"],
                          "groups": [], "state": "listening"});
    let fields = said.as_object_mut().expect("an object");
    fields.extend(marks.as_object().expect("marks").clone());
    lay_as(&mesh.join("presence"), "stray.json", &said, 0o644);
    (dir, store, mesh.join("presence/stray.json"))
}

/// What the one presence `store` holds says.
fn body(store: &impl Store) -> Value {
    let held = store.presences();
    assert_eq!(held.len(), 1, "the one presence reads: {held:?}");
    Value::clone(&held[0].body)
}

#[test]
fn a_seen_with_no_since_is_no_mark_and_a_starts_sweep_marks_it_anew() {
    let (_dir, store, _file) = laid_with(&json!({"unreachableSeen": 1}));

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let since = (store.presences().first())
        .and_then(|presence| presence.unreachable_since)
        .expect("the sweep marks it out of reach");
    assert!((began..=now()).contains(&since), "from the sweep: {since}");
    assert_eq!(
        body(&store)["unreachableSeen"],
        json!(since),
        "seen from then too, not from the time it was laid with"
    );
    assert_eq!(
        let_go_unrecorded(&store, since + UNRECORDED_KEPT + 1),
        ["skiff"],
        "so a look a millisecond past a day from then lets go of it"
    );
}

#[test]
fn a_since_two_days_ahead_of_the_clock_is_not_kept_by_a_starts_sweep() {
    let (_dir, store, _file) = laid_with(&json!({"unreachableSince": now() + 2 * DAY}));

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let since = (store.presences().first())
        .and_then(|presence| presence.unreachable_since)
        .expect("marked out of reach");
    assert!(
        (began..=now()).contains(&since),
        "from the sweep, not from two days on: {since}"
    );
    assert_eq!(
        let_go_unrecorded(&store, since + UNRECORDED_KEPT + 1),
        ["skiff"],
        "so a look a millisecond past a day from then lets go of it"
    );
}

#[test]
fn a_seen_two_days_ahead_gives_way_at_a_starts_sweep_beside_a_since_that_stands() {
    let since = now() - HOUR;
    let (_dir, store, _file) = laid_with(&json!({
        "unreachableSince": since,
        "unreachableSeen": now() + 2 * DAY,
        "unreachableSeenFor": 5,
    }));

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let said = body(&store);
    assert_eq!(said["unreachableSince"], json!(since), "its since stands");
    assert_eq!(
        said["unreachableSeen"],
        json!(began),
        "its seen is the one the sweep was handed"
    );
    assert_eq!(
        said["unreachableSeenFor"],
        json!(5),
        "and what earlier runs saw is kept"
    );
}

#[test]
fn the_fake_gives_a_seen_two_days_ahead_way_at_the_sweep_after_it() {
    let store = memory::Memory::default();
    let said = json!({"session": "stray", "addresses": ["LONE01"], "groups": [],
                      "state": "listening"});
    store.put_presence("stray", "skiff", &said).expect("kept");
    let ahead = now() + 2 * DAY;
    out_of_reach_of_unclaimed(&store, ahead).expect("a sweep handed a seen two days ahead");
    assert_eq!(
        body(&store)["unreachableSeen"],
        json!(ahead),
        "which it marks as handed"
    );

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let said = body(&store);
    let since = said["unreachableSince"].as_i64().expect("its since");
    assert!(since <= began, "its since stands, from the first sweep");
    assert_eq!(
        said["unreachableSeen"],
        json!(began),
        "its seen is the one this sweep was handed"
    );
}

// The read that was not moved: a past mark with a seen is a killed
// run's as much as a hand's, and its time down counts as seen.
#[test]
fn a_past_mark_with_a_seen_stands_as_laid_at_a_starts_sweep() {
    let (_dir, store, file) = laid_with(&json!({
        "unreachableSince": now() - 2 * HOUR,
        "unreachableSeen": now() - HOUR,
        "unreachableSeenFor": 5,
    }));
    let laid = fs::read(&file).expect("as laid");

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(fs::read(&file).expect("still there"), laid, "byte for byte");
}

// A link stamps each drop a millisecond past the one before, so a
// burst of them stamps ahead of the clock the sweep reads.
#[test]
fn a_mark_half_a_minute_ahead_of_the_clock_stands_as_laid_at_a_starts_sweep() {
    let ahead = now() + MINUTE / 2;
    let (_dir, store, file) = laid_with(&json!({
        "unreachableSince": ahead,
        "unreachableSeen": ahead,
    }));
    let laid = fs::read(&file).expect("as laid");

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(fs::read(&file).expect("still there"), laid, "byte for byte");
}

// A stop's sweep is handed when its run began, which a mark made in
// the run is later than: read against that, it would be made anew.
#[test]
fn a_mark_made_in_the_run_keeps_its_since_at_the_stops_sweep() {
    let left = now() - 10 * MINUTE;
    let (_dir, store, _file) = laid_with(&json!({
        "unreachableSince": left,
        "unreachableSeen": left,
    }));

    let at = now();
    crate::store::stop_seeing_out_of_reach(&store, at - HOUR, at)
        .expect("swept as a node's stop sweeps");

    let said = body(&store);
    assert_eq!(said["unreachableSince"], json!(left), "its since stands");
    assert_eq!(said.get("unreachableSeen"), None, "its seen is put away");
    assert_eq!(
        said["unreachableSeenFor"],
        json!(at - left),
        "as the ten minutes this run saw it gone"
    );
}
