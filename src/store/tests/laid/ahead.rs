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
//! The judge itself, `marks_out_of_reach`, asked with no store, at
//! a clock of 1,000,000,000:
//!
//! - the edge: a since, and a seen beside a since, exactly a minute
//!   ahead of the clock stand; a millisecond more and each is no
//!   mark; and the minute is 60,000 milliseconds;
//! - with a seen handed: nothing laid is marked from what is handed;
//!   a since that stands with no seen gains the seen, floored at
//!   the since; a seen with no since, a since ahead beside a seen
//!   that stands, and a since and a seen both ahead are made anew;
//!   a seen ahead beside a since that stands gives way to the one
//!   handed;
//! - with no seen handed: nothing laid gains the since alone; a
//!   since that stands with no seen, and one beside a seen ahead,
//!   are left as laid; a seen with no since, and a since ahead
//!   beside a seen, are made anew with the seen taken away;
//! - a mark made anew keeps `unreachableSeenFor` as laid;
//! - a stamp that is no whole number reads as none laid.
//!
//! And each store, holding a seen with no since and then a since
//! two days ahead, asked by `out_of_reach` with the clock as it
//! reads and no seen, as a link running apart from its node asks:
//! each is made anew from the since handed, with no seen.
//!
//! KNOWN WRONG, pinned as it stands: a true mark swept at a start
//! while the clock was a day back, under a machine no linked mark
//! is kept of, is let go a minute after it was truly made, as the
//! clock is put right.
//!
//! No case here runs a link, a rest or an ending that hands its own
//! clock.

use super::*;
use crate::store::{
    MARK_AHEAD, UNRECORDED_KEPT, let_go_unrecorded, marks_out_of_reach, memory, out_of_reach,
    out_of_reach_of_unclaimed,
};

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
    let (laid, ahead) = (now() - HOUR, now() + 2 * DAY);
    (store.mark_unreachable("stray", "skiff", laid, Some(ahead), i64::MAX))
        .expect("marked by hand, an hour ago, with a seen two days ahead");
    assert_eq!(
        body(&store)["unreachableSeen"],
        json!(ahead),
        "which it holds as handed"
    );

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let said = body(&store);
    assert_eq!(
        said["unreachableSince"],
        json!(laid),
        "its since stands, an hour before any sweep"
    );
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

/// The clock each case of the judge alone hands.
const AT: i64 = 1_000_000_000;
/// A since handed, an hour before the clock.
const SINCE: i64 = AT - 3_600_000;
/// A seen handed, the clock itself.
const SEEN: i64 = AT;
/// Further ahead of the clock than a mark may read and be kept.
const AHEAD: i64 = AT + MARK_AHEAD + 1;

/// Whether the judge changed `laid` when handed `seen`, and what
/// stands after.
fn judged(laid: &Value, seen: Option<i64>) -> (bool, Value) {
    let mut fields = laid.as_object().cloned().expect("an object");
    let changed = marks_out_of_reach(&mut fields, SINCE, seen, AT);
    (changed, Value::Object(fields))
}

#[test]
fn a_mark_stands_a_minute_ahead_of_the_clock_and_no_further() {
    assert_eq!(MARK_AHEAD, 60_000, "a minute, in milliseconds");
    let edge = AT + 60_000;

    let at_it = json!({"unreachableSince": edge, "unreachableSeen": edge});
    assert_eq!(judged(&at_it, Some(SEEN)), (false, at_it.clone()));
    assert_eq!(judged(&at_it, None), (false, at_it));

    let since_past = json!({"unreachableSince": edge + 1, "unreachableSeen": edge});
    assert_eq!(
        judged(&since_past, Some(SEEN)),
        (
            true,
            json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})
        ),
        "a since a millisecond past the minute is no mark"
    );
    let seen_past = json!({"unreachableSince": edge, "unreachableSeen": edge + 1});
    assert_eq!(
        judged(&seen_past, Some(SEEN)),
        (
            true,
            json!({"unreachableSince": edge, "unreachableSeen": edge})
        ),
        "a seen a millisecond past it gives way, floored at the since that stands"
    );
}

#[test]
fn with_a_seen_handed_each_arm_of_the_judge_answers_as_said() {
    let cases = [
        (
            "nothing laid",
            json!({}),
            Some(json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})),
        ),
        (
            "a since that stands with no seen",
            json!({"unreachableSince": 5}),
            Some(json!({"unreachableSince": 5, "unreachableSeen": SEEN})),
        ),
        (
            "a since and a seen that stand",
            json!({"unreachableSince": 5, "unreachableSeen": 9}),
            None,
        ),
        (
            "a seen with no since",
            json!({"unreachableSeen": 9}),
            Some(json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})),
        ),
        (
            "a since ahead beside a seen that stands",
            json!({"unreachableSince": AHEAD, "unreachableSeen": 9}),
            Some(json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})),
        ),
        (
            "a since and a seen both ahead",
            json!({"unreachableSince": AHEAD, "unreachableSeen": AHEAD}),
            Some(json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})),
        ),
        (
            "a seen ahead beside a since that stands",
            json!({"unreachableSince": 5, "unreachableSeen": AHEAD}),
            Some(json!({"unreachableSince": 5, "unreachableSeen": SEEN})),
        ),
    ];
    for (what, laid, after) in cases {
        let changed = after.is_some();
        let after = after.unwrap_or_else(|| laid.clone());
        assert_eq!(judged(&laid, Some(SEEN)), (changed, after), "{what}");
    }
    let later = json!({"unreachableSince": AT + 7});
    assert_eq!(
        judged(&later, Some(SEEN)),
        (
            true,
            json!({"unreachableSince": AT + 7, "unreachableSeen": AT + 7})
        ),
        "a seen handed is floored at the since that stands"
    );
}

#[test]
fn with_no_seen_handed_each_arm_of_the_judge_answers_as_said() {
    let cases = [
        (
            "nothing laid",
            json!({}),
            Some(json!({"unreachableSince": SINCE})),
        ),
        (
            "a since that stands with no seen",
            json!({"unreachableSince": 5}),
            None,
        ),
        (
            "a since and a seen that stand",
            json!({"unreachableSince": 5, "unreachableSeen": 9}),
            None,
        ),
        (
            "a seen ahead beside a since that stands",
            json!({"unreachableSince": 5, "unreachableSeen": AHEAD}),
            None,
        ),
        (
            "a seen with no since",
            json!({"unreachableSeen": 9}),
            Some(json!({"unreachableSince": SINCE})),
        ),
        (
            "a since ahead beside a seen that stands",
            json!({"unreachableSince": AHEAD, "unreachableSeen": 9}),
            Some(json!({"unreachableSince": SINCE})),
        ),
        (
            "a since and a seen both ahead",
            json!({"unreachableSince": AHEAD, "unreachableSeen": AHEAD}),
            Some(json!({"unreachableSince": SINCE})),
        ),
    ];
    for (what, laid, after) in cases {
        let changed = after.is_some();
        let after = after.unwrap_or_else(|| laid.clone());
        assert_eq!(judged(&laid, None), (changed, after), "{what}");
    }
}

#[test]
fn a_mark_made_anew_keeps_what_earlier_runs_saw_as_laid() {
    let laid = json!({"unreachableSince": AHEAD, "unreachableSeen": 9, "unreachableSeenFor": 77});
    assert_eq!(
        judged(&laid, Some(SEEN)),
        (
            true,
            json!({"unreachableSince": SINCE, "unreachableSeen": SEEN, "unreachableSeenFor": 77})
        ),
        "the judge reads and writes the since and the seen alone"
    );
}

#[test]
fn a_stamp_that_is_no_whole_number_reads_as_none_laid() {
    for odd in [json!("5"), json!(5.5), json!(null), json!([5])] {
        let laid = json!({"unreachableSince": odd, "unreachableSeen": 9});
        assert_eq!(
            judged(&laid, Some(SEEN)),
            (
                true,
                json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})
            ),
            "a since of {odd}"
        );
    }
}

/// What the presence of `stray` in `store` says of its marks.
fn marks_of(store: &impl Store) -> (Option<i64>, Option<i64>) {
    let held = store.presences();
    assert_eq!(held.len(), 1, "the one presence reads: {held:?}");
    let said = |word: &str| held[0].body[word].as_i64();
    (said("unreachableSince"), said("unreachableSeen"))
}

#[test]
fn each_store_makes_a_mark_no_store_wrote_anew_with_no_seen_handed() {
    for marks in [
        json!({"unreachableSeen": 1}),
        json!({"unreachableSince": now() + 2 * DAY, "unreachableSeen": 1}),
    ] {
        let (_dir, folders, _file) = laid_with(&marks);
        let left = now();
        out_of_reach(&folders, "skiff", left, None, left);
        assert_eq!(
            marks_of(&folders),
            (Some(left), None),
            "the folders: {marks}"
        );

        let mut said = json!({"session": "stray", "addresses": ["LONE01"], "groups": [],
                              "state": "listening"});
        let fields = said.as_object_mut().expect("an object");
        fields.extend(marks.as_object().expect("marks").clone());
        let fake = memory::Memory::default();
        fake.start_elsewhere("stray", "skiff", said);
        let left = now();
        out_of_reach(&fake, "skiff", left, None, left);
        assert_eq!(marks_of(&fake), (Some(left), None), "the fake: {marks}");
    }
}

// KNOWN WRONG, pinned as it stands until the head that cures it. A
// true mark is laid while the clock reads right; the clock is then
// set a day back, so the mark reads a day ahead; a start's sweep
// falls under that clock and, with no linked mark kept of the
// machine, makes the mark anew from the set-back clock itself. Put
// right again, the clock is a minute past the true mark and a day
// past the one made anew: the machine's sessions are let go at
// once, where the mark as laid kept them a day.
#[test]
fn known_wrong_a_true_mark_swept_under_a_clock_a_day_back_is_let_go_as_the_clock_is_put_right() {
    let truly = now() + DAY;
    let (_dir, store, _file) =
        laid_with(&json!({"unreachableSince": truly, "unreachableSeen": truly}));

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(
        let_go_unrecorded(&store, truly + MINUTE),
        ["skiff"],
        "let go a minute after it was truly marked, not a day"
    );
}
