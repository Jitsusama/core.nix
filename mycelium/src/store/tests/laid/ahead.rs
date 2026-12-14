//! What a marking makes of a mark out of reach that no store wrote,
//! or that reads ahead of the clock, in a presence laid by hand in
//! a folder of the account's alone, named for its session, under a
//! machine no record is kept of and no link claims.
//!
//! At a start's sweep:
//!
//! - a seen with no since is marked anew, from the sweep;
//! - a since and a seen twelve hours ahead, as a true mark reads
//!   under a clock set twelve hours back, stand byte for byte;
//! - a since and a seen three days ahead, of a machine no last
//!   link is kept of, are dated a day ahead of the sweep, once: the
//!   sweep after leaves the file byte for byte;
//! - a seen two days ahead beside a since an hour old is held to a
//!   day ahead, its since and what earlier runs saw kept; and the
//!   fake, marked so by hand, holds it the same;
//! - a true mark a minute under a day ahead is kept to the end of
//!   its true day, to the millisecond, and let go past it;
//! - with the machine's last link kept a minute under a day ahead,
//!   as a true one reads under a clock set back, an unmarked
//!   presence is marked from that link, as it was;
//! - a since and a seen three days ahead, with the machine's last
//!   link kept as far ahead, keep their date, as they did;
//! - with the machine's last link let in half a minute ahead, as
//!   one let in past a drop marked ahead of the clock is, an
//!   unmarked presence is marked from the sweep's own clock;
//! - a since two hours old with a seen an hour old, as a killed run
//!   leaves one, and a since and seen half a minute ahead, each
//!   stand byte for byte.
//!
//! And a since and seen ten minutes old stand at the sweep of a stop
//! whose run began an hour ago, which puts the ten minutes away. At
//! such a stop too, an unmarked presence whose machine's last link
//! was let in half a minute ahead is marked from the sweep's clock.
//!
//! The judge itself, `marks_out_of_reach`, asked with no store, at
//! a clock of 1,000,000,000 and a seen handed a second before it:
//!
//! - the edge: a since and a seen exactly a day ahead stand; a
//!   since a millisecond past it, or at the greatest number, is
//!   held to the day, and so is a seen a millisecond past it where
//!   a seen is handed, while with none handed that seen is left as
//!   laid; the day is 86,400,000 milliseconds; and at a clock of
//!   the greatest number nothing is ahead;
//! - a table with a seen handed and one with none: what stands,
//!   what is held to or dated from the day, what gains the seen
//!   handed and what is made anew, the seen taken away where none
//!   is handed;
//! - a since past the day is dated from the since handed where
//!   that is later than a day ahead, as it was;
//! - a seen handed earlier than the since it is written beside is
//!   written as that since;
//! - a seen with no since, and what earlier runs saw with no mark,
//!   are made anew with that word taken away; a mark held to the
//!   day, and one that stands, keep it;
//! - a stamp that is no whole number reads as none laid.
//!
//! And each store, holding a seen with no since and then a since
//! two days ahead beside a seen, asked by `out_of_reach` with a
//! since an hour before the clock and no seen, as a link running
//! apart from its node asks: the first is made anew from the since
//! handed with no seen, the second dated a day ahead of the clock,
//! its seen with it.
//!
//! KNOWN WRONG, pinned as it stands: a true mark of a machine no
//! last link is kept of, swept at a start while the clock was three
//! days back, is dated a day ahead of that clock, and is let go as
//! the clock is put right.
//!
//! No case here runs a link, a rest or an ending that hands its own
//! clock. `handed.rs` holds the cases this file has no room for.

use super::*;
use crate::store::{
    MARK_AHEAD, UNRECORDED_KEPT, let_go_unrecorded, marks_out_of_reach, memory, out_of_reach,
    out_of_reach_of_unclaimed, stop_seeing_out_of_reach,
};

const MINUTE: i64 = 60 * 1000;
pub(super) const HOUR: i64 = 60 * MINUTE;
pub(super) const DAY: i64 = 24 * HOUR;

/// A store on a mesh whose presence folder is the account's alone,
/// holding the presence of `stray`, a session of skiff's, laid by
/// hand with `marks` added to what it says; and its file.
pub(super) fn laid_with(marks: &Value) -> (tempfile::TempDir, Folders, PathBuf) {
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

// A clock set back by half a day makes a true mark read half a day
// ahead: it is the store's own, and stands.
#[test]
fn a_true_mark_twelve_hours_ahead_stands_as_laid_at_a_starts_sweep() {
    let ahead = now() + 12 * HOUR;
    let (_dir, store, file) =
        laid_with(&json!({"unreachableSince": ahead, "unreachableSeen": ahead}));
    let laid = fs::read(&file).expect("as laid");

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(fs::read(&file).expect("still there"), laid);
}

#[test]
fn a_since_three_days_ahead_is_held_to_a_day_ahead_once_and_stands_at_the_sweep_after() {
    let far = now() + 3 * DAY;
    let (_dir, store, file) = laid_with(&json!({"unreachableSince": far, "unreachableSeen": far}));

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let said = body(&store);
    let since = said["unreachableSince"].as_i64().expect("its since");
    assert!(
        (began + DAY..=now() + DAY).contains(&since),
        "a day ahead of the sweep, not three: {since}"
    );
    assert_eq!(said["unreachableSeen"], json!(since), "its seen with it");
    let held = fs::read(&file).expect("as the sweep left it");

    out_of_reach_of_unclaimed(&store, now()).expect("swept again");

    assert_eq!(
        fs::read(&file).expect("still there"),
        held,
        "inside the day now, it stands"
    );
    assert_eq!(
        let_go_unrecorded(&store, since + UNRECORDED_KEPT + 1),
        ["skiff"],
        "so a look a millisecond past two days from the sweep lets go of it"
    );
}

#[test]
fn a_seen_two_days_ahead_is_held_to_a_day_ahead_at_a_starts_sweep_beside_a_since_that_stands() {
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
    let seen = said["unreachableSeen"].as_i64().expect("its seen");
    assert!(
        (began + DAY..=now() + DAY).contains(&seen),
        "a day ahead of the sweep, not two: {seen}"
    );
    assert_eq!(
        said["unreachableSeenFor"],
        json!(5),
        "and what earlier runs saw is kept"
    );
}

#[test]
fn the_fake_holds_a_seen_two_days_ahead_to_a_day_ahead_at_the_sweep_after_it() {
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
        "which it holds as handed, at a clock nothing is ahead of"
    );

    let began = now();
    out_of_reach_of_unclaimed(&store, began).expect("swept as a node's start sweeps");

    let said = body(&store);
    assert_eq!(
        said["unreachableSince"],
        json!(laid),
        "its since stands, an hour before any sweep"
    );
    let seen = said["unreachableSeen"].as_i64().expect("its seen");
    assert!(
        (began + DAY..=now() + DAY).contains(&seen),
        "a day ahead of the sweep, not two: {seen}"
    );
}

// A true mark is laid while the clock reads right; the clock is then
// set a minute under a day back, so the mark reads that far ahead; a
// start's sweep falls under that clock and leaves the mark as it is.
// Put right again, the clock finds it as old as it truly is.
#[test]
fn a_true_mark_swept_under_a_clock_most_of_a_day_back_is_kept_its_day_as_the_clock_is_put_right() {
    let truly = now() + DAY - MINUTE;
    let (_dir, store, _file) =
        laid_with(&json!({"unreachableSince": truly, "unreachableSeen": truly}));

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert!(
        let_go_unrecorded(&store, truly + HOUR).is_empty(),
        "kept an hour after it was truly marked"
    );
    assert!(
        let_go_unrecorded(&store, truly + UNRECORDED_KEPT).is_empty(),
        "and to the end of its day"
    );
    assert_eq!(
        let_go_unrecorded(&store, truly + UNRECORDED_KEPT + 1),
        ["skiff"],
        "and let go a day after"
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
    stop_seeing_out_of_reach(&store, at - HOUR, at).expect("swept as a node's stop sweeps");

    let said = body(&store);
    assert_eq!(said["unreachableSince"], json!(left), "its since stands");
    assert_eq!(said.get("unreachableSeen"), None, "its seen is put away");
    assert_eq!(
        said["unreachableSeenFor"],
        json!(at - left),
        "as the ten minutes this run saw it gone"
    );
}

/// The clock each case of the judge alone hands, but where it says.
pub(super) const AT: i64 = 1_000_000_000;
/// A since handed, an hour before the clock.
pub(super) const SINCE: i64 = AT - HOUR;
/// A seen handed, a second before the clock.
pub(super) const SEEN: i64 = AT - 1_000;
/// As far ahead of the clock as a mark may read and stand.
pub(super) const MOST: i64 = AT + MARK_AHEAD;

/// Whether the judge changed `laid` when handed `since` and `seen`
/// at the clock `at`, and what stands after.
pub(super) fn judged_at(laid: &Value, since: i64, seen: Option<i64>, at: i64) -> (bool, Value) {
    let mut fields = laid.as_object().cloned().expect("an object");
    let changed = marks_out_of_reach(&mut fields, since, seen, at);
    (changed, Value::Object(fields))
}

/// [`judged_at`] the clock [`AT`], handed [`SINCE`].
pub(super) fn judged(laid: &Value, seen: Option<i64>) -> (bool, Value) {
    judged_at(laid, SINCE, seen, AT)
}

#[test]
fn a_mark_stands_a_day_ahead_of_the_clock_and_is_held_to_the_day_past_that() {
    assert_eq!(MARK_AHEAD, 86_400_000, "a day, in milliseconds");
    let edge = AT + 86_400_000;
    let at_it = json!({"unreachableSince": edge, "unreachableSeen": edge});
    assert_eq!(judged(&at_it, Some(SEEN)), (false, at_it.clone()));
    assert_eq!(judged(&at_it, None), (false, at_it.clone()));

    let seen_past = json!({"unreachableSince": edge, "unreachableSeen": edge + 1});
    assert_eq!(judged(&seen_past, Some(SEEN)), (true, at_it.clone()));
    assert_eq!(
        judged(&seen_past, None),
        (false, seen_past.clone()),
        "with none handed a seen past the day is left as laid"
    );

    for (since, seen) in [(edge + 1, edge), (i64::MAX, i64::MAX)] {
        let past = json!({"unreachableSince": since, "unreachableSeen": seen});
        for handed in [Some(SEEN), None] {
            assert_eq!(
                judged(&past, handed),
                (true, at_it.clone()),
                "a since of {since} and a seen of {seen}, handed {handed:?}"
            );
        }
    }

    let greatest = json!({"unreachableSince": i64::MAX, "unreachableSeen": i64::MAX});
    assert_eq!(
        judged_at(&greatest, SINCE, Some(SEEN), i64::MAX),
        (false, greatest.clone()),
        "at a clock of the greatest number nothing is ahead"
    );
}

/// Runs each row of `cases` (what it is, what is laid, and what
/// stands after where the judge changes it) with `seen` handed.
fn each_row(seen: Option<i64>, cases: &[(&str, Value, Option<Value>)]) {
    for (what, laid, after) in cases {
        let changed = after.is_some();
        let after = after.clone().unwrap_or_else(|| laid.clone());
        assert_eq!(judged(laid, seen), (changed, after), "{what}");
    }
}

#[test]
fn with_a_seen_handed_the_judge_keeps_holds_or_makes_anew_as_said() {
    let past = MOST + 1;
    each_row(
        Some(SEEN),
        &[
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
                "a since past the day beside a seen that stands",
                json!({"unreachableSince": past, "unreachableSeen": 9}),
                Some(json!({"unreachableSince": MOST, "unreachableSeen": MOST})),
            ),
            (
                "a since and a seen both past the day",
                json!({"unreachableSince": past, "unreachableSeen": past}),
                Some(json!({"unreachableSince": MOST, "unreachableSeen": MOST})),
            ),
            (
                "a seen past the day beside a since that stands",
                json!({"unreachableSince": 5, "unreachableSeen": past}),
                Some(json!({"unreachableSince": 5, "unreachableSeen": MOST})),
            ),
            (
                "a since past the day with no seen",
                json!({"unreachableSince": past}),
                Some(json!({"unreachableSince": MOST, "unreachableSeen": MOST})),
            ),
        ],
    );
}

#[test]
fn with_no_seen_handed_the_judge_keeps_holds_or_makes_anew_as_said() {
    let past = MOST + 1;
    each_row(
        None,
        &[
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
                "a seen with no since",
                json!({"unreachableSeen": 9}),
                Some(json!({"unreachableSince": SINCE})),
            ),
            (
                "a since past the day beside a seen that stands",
                json!({"unreachableSince": past, "unreachableSeen": 9}),
                Some(json!({"unreachableSince": MOST, "unreachableSeen": MOST})),
            ),
            (
                "a since and a seen both past the day",
                json!({"unreachableSince": past, "unreachableSeen": past}),
                Some(json!({"unreachableSince": MOST, "unreachableSeen": MOST})),
            ),
            (
                "a seen past the day beside a since that stands",
                json!({"unreachableSince": 5, "unreachableSeen": past}),
                None,
            ),
            (
                "a since past the day with no seen",
                json!({"unreachableSince": past}),
                Some(json!({"unreachableSince": MOST})),
            ),
        ],
    );
}

#[test]
fn a_mark_made_anew_loses_what_earlier_runs_saw_and_one_held_to_the_day_keeps_it() {
    for (laid, handed, after) in [
        (
            json!({"unreachableSeen": 9, "unreachableSeenFor": 77}),
            Some(SEEN),
            json!({"unreachableSince": SINCE, "unreachableSeen": SEEN}),
        ),
        (
            json!({"unreachableSeen": 9, "unreachableSeenFor": 77}),
            None,
            json!({"unreachableSince": SINCE}),
        ),
        (
            json!({"unreachableSeenFor": 77}),
            Some(SEEN),
            json!({"unreachableSince": SINCE, "unreachableSeen": SEEN}),
        ),
        (
            json!({"unreachableSince": MOST + 1, "unreachableSeen": 9, "unreachableSeenFor": 77}),
            Some(SEEN),
            json!({"unreachableSince": MOST, "unreachableSeen": MOST, "unreachableSeenFor": 77}),
        ),
    ] {
        assert_eq!(
            judged(&laid, handed),
            (true, after),
            "{laid}, handed {handed:?}"
        );
    }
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
        let laid = json!({"unreachableSince": odd, "unreachableSeenFor": 77});
        assert_eq!(
            judged(&laid, Some(SEEN)),
            (
                true,
                json!({"unreachableSince": SINCE, "unreachableSeen": SEEN})
            ),
            "a since of {odd} beside what earlier runs saw"
        );
        let laid = json!({"unreachableSince": 5, "unreachableSeen": odd});
        assert_eq!(
            judged(&laid, Some(SEEN)),
            (
                true,
                json!({"unreachableSince": 5, "unreachableSeen": SEEN})
            ),
            "a seen of {odd}, a seen handed"
        );
        assert_eq!(
            judged(&laid, None),
            (false, laid.clone()),
            "a seen of {odd}, none handed"
        );
    }
}

/// What the presence of `stray` in `store` says of its marks.
pub(super) fn marks_of(store: &impl Store) -> (Option<i64>, Option<i64>) {
    let held = store.presences();
    assert_eq!(held.len(), 1, "the one presence reads: {held:?}");
    let said = |word: &str| held[0].body[word].as_i64();
    (said("unreachableSince"), said("unreachableSeen"))
}

#[test]
fn each_store_holds_a_since_ahead_to_the_day_and_makes_a_seen_alone_anew_with_no_seen_handed() {
    let ahead = json!({"unreachableSince": now() + 2 * DAY, "unreachableSeen": 1});
    let (_dir, folders, _file) = laid_with(&json!({"unreachableSeen": 1}));
    let left = now();
    out_of_reach(&folders, "skiff", left - HOUR, None, left);
    assert_eq!(marks_of(&folders), (Some(left - HOUR), None), "the folders");
    let (_dir, folders, _file) = laid_with(&ahead);
    let left = now();
    out_of_reach(&folders, "skiff", left - HOUR, None, left);
    assert_eq!(
        marks_of(&folders),
        (Some(left + DAY), Some(left + DAY)),
        "the folders"
    );

    for (marks, after) in [
        (json!({"unreachableSeen": 1}), (-HOUR, None)),
        (ahead, (DAY, Some(DAY))),
    ] {
        let mut said = json!({"session": "stray", "addresses": ["LONE01"], "groups": [],
                              "state": "listening"});
        let fields = said.as_object_mut().expect("an object");
        fields.extend(marks.as_object().expect("marks").clone());
        let fake = memory::Memory::default();
        fake.start_elsewhere("stray", "skiff", said);
        let left = now();
        out_of_reach(&fake, "skiff", left - HOUR, None, left);
        let seen = after.1.map(|after| left + after);
        assert_eq!(
            marks_of(&fake),
            (Some(left + after.0), seen),
            "the fake: {marks}"
        );
    }
}

// A mark that stands is the store's own, and keeps what earlier runs
// saw of it, as it did.
#[test]
fn a_mark_that_stands_keeps_what_earlier_runs_saw() {
    let whole = json!({"unreachableSince": 5, "unreachableSeen": 9, "unreachableSeenFor": 77});
    assert_eq!(judged(&whole, Some(SEEN)), (false, whole.clone()));
    assert_eq!(judged(&whole, None), (false, whole));
    assert_eq!(
        judged(
            &json!({"unreachableSince": 5, "unreachableSeenFor": 77}),
            Some(SEEN)
        ),
        (
            true,
            json!({"unreachableSince": 5, "unreachableSeen": SEEN, "unreachableSeenFor": 77})
        ),
        "gaining the seen handed"
    );
}

// A seen handed is never written earlier than the since it is
// written beside, as it was not.
#[test]
fn a_seen_handed_earlier_than_the_since_beside_it_is_written_as_that_since() {
    assert_eq!(
        judged(&json!({}), Some(SINCE - 5)),
        (
            true,
            json!({"unreachableSince": SINCE, "unreachableSeen": SINCE})
        ),
        "beside the since handed"
    );
    let later = json!({"unreachableSince": AT + 7});
    assert_eq!(
        judged(&later, Some(SEEN)),
        (
            true,
            json!({"unreachableSince": AT + 7, "unreachableSeen": AT + 7})
        ),
        "beside a since that stands"
    );
}

// KNOWN WRONG, pinned as it stands. A true mark is laid while the
// clock reads right, of a machine no last link is kept of; the clock
// is then set three days back, so the mark reads three days ahead,
// as one laid by hand far ahead does; a start's sweep falls under
// that clock, hands its own clock, and dates the mark a day ahead of
// it. Put right again, the clock is two days past that: the
// machine's sessions are let go at once, where the mark as laid kept
// them a day. The node does not read the clock's step itself.
#[test]
fn known_wrong_a_true_mark_swept_under_a_clock_three_days_back_is_let_go_as_the_clock_is_put_right()
{
    let truly = now() + 3 * DAY;
    let (_dir, store, _file) =
        laid_with(&json!({"unreachableSince": truly, "unreachableSeen": truly}));

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(
        let_go_unrecorded(&store, truly + HOUR),
        ["skiff"],
        "let go an hour after it was truly marked, not a day"
    );
}

// The since a sweep hands is the machine's last link, which the node
// keeps in a folder of its own, or the sweep's clock where that link
// reads under a keep ahead of it. A node killed with its links up
// leaves no mark; started under a clock that link reads a keep or
// more ahead of, its sweep marks from that link as it reads.
#[test]
fn a_true_last_link_most_of_a_day_ahead_dates_the_mark_a_starts_sweep_makes() {
    let linked = now() + DAY - MINUTE;
    let (_dir, store, _file) = laid_with(&json!({}));
    (store.mark_linked("skiff", linked)).expect("its last link kept");

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(
        marks_of(&store),
        (Some(linked), Some(linked)),
        "from its last link"
    );
    assert!(
        let_go_unrecorded(&store, linked + UNRECORDED_KEPT).is_empty(),
        "kept its day from then"
    );
}

// Under a clock three days back a true mark reads three days ahead,
// and so does the machine's last link, which the sweep hands: the
// mark is dated from it, later than a day ahead, and keeps its date.
#[test]
fn a_true_mark_three_days_ahead_keeps_its_date_where_its_machines_last_link_is_kept() {
    let truly = now() + 3 * DAY;
    let (_dir, store, file) =
        laid_with(&json!({"unreachableSince": truly, "unreachableSeen": truly}));
    (store.mark_linked("skiff", truly)).expect("its last link kept");
    let laid = fs::read(&file).expect("as laid");

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(marks_of(&store), (Some(truly), Some(truly)));
    assert_eq!(fs::read(&file).expect("still there"), laid, "byte for byte");
    assert!(
        let_go_unrecorded(&store, truly + UNRECORDED_KEPT).is_empty(),
        "kept its day from then"
    );
}

#[test]
fn a_since_past_the_day_is_dated_from_the_since_handed_where_that_is_later() {
    let later = MOST + HOUR;
    for laid in [
        json!({"unreachableSince": MOST + 1, "unreachableSeen": MOST + 1}),
        json!({"unreachableSince": MOST + 1}),
    ] {
        assert_eq!(
            judged_at(&laid, later, Some(SEEN), AT),
            (
                true,
                json!({"unreachableSince": later, "unreachableSeen": later})
            ),
            "{laid}"
        );
    }
}

// A link is let in a millisecond past its machine's last drop where
// that is under a keep ahead of the clock, and when it was let in
// reads as when its machine was last linked. A node killed with
// that link up, or stopped, sweeps inside the lead: dated from the
// letting in, the mark reads ahead of the clock, and one more than
// a look ahead holds no stub of the machine's sessions.
#[test]
fn a_last_link_let_in_half_a_minute_ahead_dates_the_mark_a_sweep_makes_by_its_own_clock() {
    for stops in [false, true] {
        let (_dir, store, _file) = laid_with(&json!({}));
        (store.mark_admitted("skiff", now() + MINUTE / 2)).expect("its link let in ahead");

        let began = now();
        if stops {
            stop_seeing_out_of_reach(&store, began - HOUR, began).expect("as a stop sweeps");
        } else {
            out_of_reach_of_unclaimed(&store, began).expect("swept as a start sweeps");
        }

        let since = marks_of(&store).0.expect("the sweep marks it out of reach");
        assert!(
            (began..=now()).contains(&since),
            "a sweep begun at {began}, at a stop: {stops}, dated the mark {since}: not by \
             its own clock, with the last link let in half a minute ahead of it"
        );
    }
}
