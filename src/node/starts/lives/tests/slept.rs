//! A node that judged nothing for a day, as a machine asleep does:
//! it settles again, and what that hour lets go leaves the file.

use super::*;

// A machine asleep a day wakes with every naming stale. The one
// judgement after it may come up short, so nothing goes for an
// hour again, as on a node started; a hold nobody names by then
// gets no new day.
#[test]
fn a_node_that_judged_nothing_for_a_day_settles_again() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[LIVE, GONE], LATER);
    lives(&starts, &[LIVE, GONE], LATER + HOUR);
    // A day to the millisecond, by when both namings are stale.
    let woke = LATER + HOUR + DAY;
    lives(&starts, &[], woke);
    for (machine, held) in [LIVE, GONE] {
        assert_eq!(
            said_of(&starts, machine, held),
            ospreys_words(),
            "kept through the judgement that missed it"
        );
    }
    lives(&starts, &[LIVE], woke + 60_000);
    lives(&starts, &[], woke + HOUR - 1);
    assert_eq!(
        said_of(&starts, GONE.0, GONE.1),
        ospreys_words(),
        "and through the hour, whatever is named meanwhile"
    );
    lives(&starts, &[], woke + HOUR);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "no new day");
}

// A clock set back over an hour leaves every naming dated far ahead,
// and each goes as one so dated does. The one judgement after it may
// come up short, so nothing goes for an hour again, as after a sleep,
// on a node however long up; a hold nobody names by then gets no new
// day.
#[test]
fn a_clock_set_back_over_an_hour_settles_the_node_again() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW - 2 * DAY), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW - 2 * DAY), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[LIVE, GONE], LATER);
    lives(&starts, &[LIVE, GONE], LATER + 10 * HOUR);
    // Two hours back, on a node that first judged ten hours before.
    let back = LATER + 8 * HOUR;
    lives(&starts, &[], back);
    for (machine, held) in [LIVE, GONE] {
        assert_eq!(
            said_of(&starts, machine, held),
            ospreys_words(),
            "kept through the judgement that missed it"
        );
    }
    lives(&starts, &[LIVE], back + 60_000);
    lives(&starts, &[], back + HOUR - 1);
    assert_eq!(
        said_of(&starts, GONE.0, GONE.1),
        ospreys_words(),
        "and through the hour, whatever is named meanwhile"
    );
    lives(&starts, &[], back + HOUR);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "no new day");
}

// A file written whole in the hour a node settles in after a sleep
// holds the starts of holds that died while it slept, as one written
// in a node's first hour does. Once that hour has let those go it is
// written again at the next start kept, and not only once it has
// doubled.
#[test]
fn a_file_written_while_a_node_that_slept_settles_is_written_again_after() {
    let (dir, starts) = book();
    let file = dir.path().join("starts.jsonl");
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[LIVE, GONE], LATER);
    lives(&starts, &[LIVE, GONE], LATER + HOUR);
    let woke = LATER + HOUR + DAY;
    lives(&starts, &[LIVE], woke);
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, woke), "kestrel", "h-more");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(written.contains(GONE.1), "written back while it settles");
    // As a file over its most stands, far from having doubled.
    {
        let mut book = starts.lock();
        book.written = WRITTEN_MOST + 1;
        book.whole = WRITTEN_MOST;
    }
    lives(&starts, &[LIVE], woke + HOUR);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "let go");
    let last = asked(By::Person, woke + HOUR);
    started(&starts, last, "kestrel", "h-last");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(written.contains(LIVE.1), "the living hold's is written");
    assert!(!written.contains(GONE.1), "and the dead hold's no more");
}

// Our council 000125 (F3, F7) and a mutant of ours: since a clock
// set back over an hour settles the node again, the test of a clock
// set back reached the earliest judgement's hour no more, and that
// rule taken out passed every test. A clock set back by less runs
// the hour from the earliest judgement there was, so the hour is no
// longer for it.
#[test]
fn a_clock_set_back_under_an_hour_makes_the_settling_hour_no_longer() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW - 2 * DAY), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], LATER + HOUR / 2);
    lives(&starts, &[], LATER);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), ospreys_words());
    lives(&starts, &[], LATER + HOUR);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "an hour on");
}
