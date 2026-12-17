//! The tests of a span read where turns are kept days: an edge inside an
//! hour from before them, and a turn stamped ahead of the clock.

use super::tests::{BASE, one, stored};
use super::*;
use crate::history::History;
use crate::time::DAY;
use crate::wasted::whole::{rebuilt_by_session, share, waste, work};

/// What each figure reads of a span: what was spent, the share rebuilt,
/// who rebuilt what, and whose work it saw.
type Read = (f64, Option<f64>, Vec<(String, f64)>, Vec<String>);

fn read(history: &History, from: f64, to: f64) -> Read {
    let mut rebuilt: Vec<(String, f64)> = rebuilt_by_session(history, from, to)
        .expect("the sessions read")
        .into_iter()
        .collect();
    rebuilt.sort_by(|one, other| one.0.cmp(&other.0));
    let mut sessions: Vec<String> = work(history, from, to)
        .expect("the work reads")
        .into_iter()
        .map(|work| work.session)
        .collect();
    sessions.sort();
    (
        waste(history, from, to).expect("the waste reads").spent,
        share(history, from, to).expect("the share reads"),
        rebuilt,
        sessions,
    )
}

// Turns are kept days, so a span that starts or ends inside an hour from
// before them has no turns to read that part hour from. Every figure
// reads it from that hour's start, the same before those turns are let
// go as after.
#[test]
fn a_span_with_an_edge_inside_an_hour_older_than_the_turns_kept_reads_from_its_hour() {
    let old = hour_start(hour_of(BASE));
    let now = old + 30.0 * DAY;
    let history = stored(&[
        one("early", old + 600.0, "fresh", 2.0),
        one("late", old + 2400.0, "gap", 4.0),
        one("now", now, "gap", 8.0),
    ]);
    let starting = || read(&history, old + 1800.0, now + 1.0);
    let ending = || read(&history, old - 3600.0, old + 1800.0);
    let before = (starting(), ending());
    assert_eq!(
        crate::aged::let_go(&history, now),
        Ok(2),
        "the two turns of a month back stayed"
    );
    let whole: Read = (
        14.0,
        Some(6.0 / 14.0),
        vec![("late".into(), 2.0), ("now".into(), 4.0)],
        vec!["early".into(), "late".into(), "now".into()],
    );
    assert_eq!(
        (&before.0, &starting()),
        (&whole, &whole),
        "a span from half past an hour a month back didn't read that hour whole, before \
         its turns were let go and after"
    );
    let none: Read = (0.0, None, Vec::new(), Vec::new());
    assert_eq!(
        (&before.1, &ending()),
        (&none, &none),
        "a span to half past an hour a month back read part of that hour, before its \
         turns were let go or after"
    );
}

// A turn stamped ahead of the clock, as a brought log or a clock read
// wrong can say one, is the newest held. The turns are trusted from a
// week before the clock all the same, so a span to now still reads the
// hour under way.
#[test]
fn a_turn_stamped_ahead_of_the_clock_leaves_the_hour_under_way_read() {
    let now = crate::time::now();
    let history = stored(&[
        one("now", now - 1.0, "gap", 2.0),
        one("ahead", now + 30.0 * DAY, "gap", 4.0),
    ]);
    let spent = waste(&history, now - DAY, now + 1.0)
        .expect("the waste reads")
        .spent;
    assert!(
        (spent - 2.0).abs() < ROUNDING,
        "a span to now spent {spent}, not the 2 of the turn a second back: a turn stamped \
         a month ahead moved its end back to the hour"
    );
}
