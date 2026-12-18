//! How long the book keeps a hold's start past its bound: while a
//! session names the hold and a day from when it was last started
//! or named, an hour's settling aside, and by what a naming is kept.

use super::*;

// A cell started in the morning runs all day, and the node takes
// thousands of starts meanwhile: the line that says who asked for
// it, what it is called, who may end it and what it sprouted from
// is held past the bound, beside it, for as long as a session
// names its hold.
#[test]
fn the_start_of_a_hold_a_session_names_outlasts_the_books_bound() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(holds(&starts), KEPT_MOST, "beside the bound, not within");
    // Judged twice a day, as a node that never slept a day through
    // is, so each judgement past the first hour may let a start go.
    for half in 0..14 {
        lives(&starts, &[LIVE], LATER + half * (DAY / 2));
    }
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        ospreys_words(),
        "a week on, while a session names its hold"
    );
    assert_eq!(starts.landed_on(LIVE.1).as_deref(), Some(LIVE.0));
    assert_eq!(past(&starts), [LIVE.1], "and it alone is held so");
}

// A hold no session names is kept a day from its start and no
// longer: a link that is down says nothing of what lives on its
// far side, and an agents' machine gone for good must keep no line for
// ever.
#[test]
fn a_hold_no_session_names_goes_a_day_after_it_was_started() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], LATER);
    lives(&starts, &[], NOW + DAY - 1);
    assert_eq!(
        said_of(&starts, GONE.0, GONE.1),
        ospreys_words(),
        "within the day"
    );
    lives(&starts, &[], NOW + DAY);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "a day on");
    assert!(past(&starts).is_empty(), "nothing is held past the bound");
}

// The day runs from when a session last named the hold, so a cell
// that ran for days is kept a day past its end.
#[test]
fn a_hold_is_kept_a_day_from_when_a_session_last_named_it() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    lives(&starts, &[LIVE], NOW + 3 * DAY);
    lives(&starts, &[], NOW + 4 * DAY - 1);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    lives(&starts, &[], NOW + 4 * DAY);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), NOTHING, "a day on");
}

// A judgement can come up short, as where a presence is read
// while it is written: a hold named a minute ago is kept, though
// its start is days old and went past the bound only since.
#[test]
fn one_judgement_that_misses_a_hold_loses_no_line() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    let then = NOW + 3 * DAY;
    lives(&starts, &[LIVE], then);
    crowded_at(&starts, then + HOUR);
    lives(&starts, &[], then + 2 * HOUR);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        ospreys_words(),
        "missed once, two hours after it was named"
    );
    lives(&starts, &[LIVE], then + 2 * HOUR + 60_000);
    lives(&starts, &[], then + DAY + HOUR);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        ospreys_words(),
        "and the day runs from when it was named again"
    );
}

// A node started again knows of no naming before it, and each
// link needs a while to say what lives on its machine: nothing
// goes in its first hour. A hold nobody names by then gets no new
// day for the restart, or a node started daily would keep every
// line for ever.
#[test]
fn a_node_started_again_lets_nothing_go_for_an_hour_and_gives_no_new_day() {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW), GONE.0, GONE.1);
    crowded(&starts);
    drop(starts);
    let again = Starts::at(dir.path().join("starts.jsonl"));
    let up = NOW + 3 * DAY;
    lives(&again, &[], up);
    lives(&again, &[], up + HOUR - 1);
    for (machine, held) in [LIVE, GONE] {
        assert_eq!(
            said_of(&again, machine, held),
            ospreys_words(),
            "read back past the bound, and kept while the links come up"
        );
    }
    lives(&again, &[LIVE], up + HOUR);
    assert_eq!(said_of(&again, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(said_of(&again, GONE.0, GONE.1), NOTHING, "no new day");
}

// A start dated over an hour ahead counts toward no hour, and
// holds no line either: it is taken as long ago, so only a
// session naming its hold keeps it, and a clock that ran ahead
// for a minute pins nothing for a month.
#[test]
fn a_start_dated_far_ahead_is_kept_only_while_its_hold_is_named() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW + 30 * DAY), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW + 30 * DAY), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[LIVE], LATER);
    lives(&starts, &[LIVE], LATER + HOUR);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "unnamed");
    lives(&starts, &[], LATER + HOUR + DAY - 1);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    lives(&starts, &[], LATER + HOUR + DAY);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), NOTHING, "a day unnamed");
}

// A clock a little ahead is no fault: a start dated within the
// hour ahead is kept as any other, as the hour's count takes it,
// and one dated past it isn't.
#[test]
fn a_start_dated_within_the_hour_ahead_is_kept_unnamed() {
    let (_dir, starts) = book();
    let judged = LATER + HOUR;
    let soon = persons("Nets Dried", judged + HOUR);
    let far = persons("Nets Sold", judged + HOUR + 1);
    started(&starts, soon, LIVE.0, LIVE.1);
    started(&starts, far, GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], LATER);
    lives(&starts, &[], judged);
    let named = starts.named();
    assert!(named.of(LIVE.0, LIVE.1).is_some(), "an hour ahead");
    assert!(named.of(GONE.0, GONE.1).is_none(), "a millisecond more");
}

// A first judgement made while the clock ran ahead must not leave
// an hour that never ends: the hour runs from the earliest
// judgement there was.
#[test]
fn a_clock_set_back_leaves_no_hour_that_never_ends() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW - 2 * DAY), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], NOW + 30 * DAY);
    lives(&starts, &[], LATER);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), ospreys_words());
    lives(&starts, &[], LATER + HOUR);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "an hour on");
}

// A session's word grows nothing the book holds: a naming is kept
// only of a hold the book has a line of.
#[test]
fn a_naming_is_kept_only_of_a_hold_the_book_has_a_line_of() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    lives(&starts, &[LIVE, GONE, ("skiff", LIVE.1)], LATER);
    assert_eq!(namings(&starts), 1, "of the one hold it has a line of");
}

// A naming dated over an hour ahead, as one made before the clock was
// set back, is dropped, as a start dated so is taken as long ago: it
// would else keep its hold's line until the clock caught up.
#[test]
fn a_naming_dated_far_ahead_is_dropped() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    lives(&starts, &[LIVE], LATER);
    assert_eq!(namings(&starts), 1, "named");
    lives(&starts, &[], NOW);
    assert_eq!(namings(&starts), 0, "two hours ahead of the clock now");
}
