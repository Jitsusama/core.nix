//! The cases of the hours kept: that what they say is what a whole read
//! says as the history moves, and how much of the history a read takes,
//! by counts of hours and edges and never by the clock.

use super::*;
use crate::logs::{Cause, Cost, Event, Kind, Tokens, Turn};
use crate::stats::count;
use crate::time::HOUR;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// A turn of `session`'s at `at` costing `cost`, two fifths of it spent
/// rebuilding where it has a cause; `nth` picks its kind, cause, quest
/// and model, so every key an hour's rows are kept under varies.
pub(crate) fn turn(history: &History, session: &str, at: f64, cost: f64, nth: usize) {
    const CAUSES: [Option<Cause>; 5] = [
        None,
        Some(Cause::Gap),
        Some(Cause::Compaction),
        Some(Cause::Fresh),
        Some(Cause::Model),
    ];
    let cause = CAUSES[nth % 5].clone();
    let turn = Turn {
        session: session.into(),
        at,
        model: ["a-model", "another"][nth % 2].into(),
        provider: "anthropic".into(),
        kind: if nth % 9 == 4 {
            Kind::Side("title".into())
        } else {
            Kind::Agent
        },
        tokens: Tokens {
            input: 3.0,
            cache_read: count(nth % 11),
            ..Tokens::default()
        },
        cost: Cost {
            total: cost,
            cache_write: cost / 4.0,
            ..Cost::default()
        },
        quest: (!nth.is_multiple_of(3)).then(|| format!("q{}", nth % 3)),
        budget: None,
        gap: None,
        rebuilt: 0.0,
        rebuilt_cost: if cause.is_some() { cost * 0.4 } else { 0.0 },
        cause,
    };
    history
        .add_event(&Event::Turn(turn))
        .expect("a turn is kept");
}

/// Forty days of turns up to a minute before `NOW`, each in an hour of
/// its own, of seven sessions, at costs no sum of which is exact: the
/// order they are summed in shows in a sum's last bits.
pub(crate) fn history() -> History {
    let history = History::memory();
    for nth in 0..400 {
        let at = NOW - 60.0 - count(nth) * 8_651.0;
        let cost = 0.1 + 0.013 * count(nth % 17);
        turn(&history, &format!("s{}", nth % 7), at, cost, nth);
    }
    history
}

fn zone(name: &str) -> Zone {
    Zone::named(name).expect("the zone is known")
}

/// How many of the hours kept hold their sessions.
fn detailed(kept: &Wasted) -> usize {
    let hours = kept.hours.values();
    hours.filter(|hour| !hour.sessions.is_empty()).count()
}

// A turn into the hour under way, turns late for hours gone, a session
// forgotten, an hour ending, and two days on with the old turns let go:
// after each, what the hours kept say is what a whole read says at that
// instant, every sum to the bit. The zone is half an hour off the hours,
// so a day starts and ends inside one.
#[test]
fn the_hours_kept_say_what_a_whole_read_says_as_the_history_moves() {
    let (history, zone) = (history(), zone("Asia/Kolkata"));
    let mut kept = Wasted::default();
    let mut both = |now: f64, moved: &str| {
        let whole = Wasted::default().said(&history, &zone, now);
        let said = kept.said(&history, &zone, now).expect("a kept read");
        assert_eq!(
            said,
            whole.expect("a whole read"),
            "the hours kept said another thing than a whole read after {moved}"
        );
        said
    };
    let first = both(NOW, "nothing");
    assert!(
        first.waste.worst.is_some() && first.work.len() == 7 && first.before.len() == 5,
        "the history holds too little for the figures to differ by: {first:?}"
    );
    turn(&history, "s1", NOW + 10.0, 0.37, 1);
    both(NOW + 60.0, "a turn into the hour under way");
    turn(&history, "s2", NOW - 3.0 * HOUR, 0.41, 2);
    turn(&history, "late", NOW - 50.0 * HOUR, 0.43, 1);
    turn(&history, "later", NOW - 20.0 * DAY, 0.39, 1);
    both(NOW + 120.0, "turns late for hours gone");
    history
        .forget_copied("s3", NOW - HOUR)
        .expect("a session is forgotten");
    both(NOW + 180.0, "a session forgotten");
    turn(&history, "s4", NOW + HOUR + 5.0, 0.47, 4);
    both(NOW + HOUR + 60.0, "an hour ending");
    crate::aged::let_go(&history, NOW + 2.0 * DAY).expect("old turns go");
    turn(&history, "s5", NOW + 2.0 * DAY, 0.53, 6);
    both(NOW + 2.0 * DAY + 60.0, "two days and the old turns let go");
    let (whole, _, _) = kept.counts();
    assert_eq!(whole, 1, "every hour was read whole after the first read");
}

// The first read takes every hour, and each one after it the hours that
// moved and no other: none where nothing moved, the hour under way and
// an hour gone where a turn came for each, and every hour a session
// forgotten held turns in.
#[test]
fn a_read_takes_again_only_the_hours_that_moved() {
    let (history, zone) = (history(), zone("UTC"));
    let mut kept = Wasted::default();
    let mut read = |now: f64| {
        kept.said(&history, &zone, now).expect("a read");
        let (whole, reread, _) = kept.counts();
        (whole, reread)
    };
    assert_eq!(read(NOW), (1, 400), "the first read");
    assert_eq!(read(NOW + 60.0), (1, 0), "a read with nothing moved");
    turn(&history, "s1", NOW + 70.0, 0.37, 1);
    turn(&history, "s2", NOW - 5.0 * HOUR, 0.41, 2);
    assert_eq!(read(NOW + 120.0), (1, 2), "a read after two hours moved");
    let held: usize = history
        .db
        .query_row(
            "SELECT COUNT(DISTINCT hour) FROM turns WHERE session = 's3'",
            [],
            |row| row.get(0),
        )
        .expect("the hours a session's turns are in");
    history
        .forget_copied("s3", NOW + HOUR)
        .expect("a session is forgotten");
    assert!(held > 5, "the session held too few hours to tell: {held}");
    assert_eq!(read(NOW + 180.0), (1, held), "a session forgotten");
}

// Every span that runs to now ends on the hour under way, whose turns
// are read once for all eleven of them. A zone half an hour off the
// hours has seven edges more among the days still held as turns: where
// today, yesterday, the week and the last seven days begin, and where
// yesterday, last week and the week before the last seven days end.
#[test]
fn an_edge_is_read_once_however_many_spans_end_on_it() {
    let history = history();
    let edges = |name: &str| {
        let mut kept = Wasted::default();
        kept.said(&history, &zone(name), NOW).expect("a read");
        kept.counts().2
    };
    assert_eq!(edges("UTC"), 1);
    assert_eq!(edges("Asia/Kolkata"), 8);
}

// A read inside a write not yet committed isn't kept as read: were the
// write undone, the hours kept would hold a turn the history never did.
#[test]
fn hours_read_inside_an_open_write_are_read_whole_again() {
    let (history, zone) = (history(), zone("UTC"));
    let mut kept = Wasted::default();
    let before = kept.said(&history, &zone, NOW).expect("a read");
    let write = history.db.unchecked_transaction().expect("a write begins");
    turn(&history, "s1", NOW - 2.0 * HOUR, 5.0, 1);
    let inside = kept.said(&history, &zone, NOW).expect("a read inside it");
    assert_ne!(inside, before, "the read inside the write missed its turn");
    write.rollback().expect("the write is undone");
    // The next move takes the number the write undone had taken, so the
    // last move reads as it did inside the write.
    turn(&history, "s2", NOW - 5.0 * HOUR, 3.0, 2);
    let after = kept.said(&history, &zone, NOW).expect("a read after it");
    let whole = Wasted::default().said(&history, &zone, NOW);
    assert_ne!(after, inside, "a turn that was never kept is still counted");
    assert_eq!(
        after,
        whole.expect("a whole read"),
        "the turn since was missed"
    );
    assert_eq!(kept.counts().0, 2, "the hours weren't read whole again");
}

// An hour's rows are summed in the order of the key they are kept
// under, whichever order they were written in and whichever road reads
// them: three sessions written last first sum as the first, the second
// and the third do, and so they still do read again once a fourth came.
#[test]
fn an_hour_s_rows_are_summed_in_the_order_of_their_key() {
    let (history, zone) = (History::memory(), zone("UTC"));
    let at = NOW - 2.0 * HOUR;
    for (session, cost) in [("c", 0.3), ("b", 0.2), ("a", 0.1)] {
        turn(&history, session, at, cost, 0);
    }
    let mut kept = Wasted::default();
    let spent = |kept: &mut Wasted| {
        let said = kept.said(&history, &zone, NOW).expect("a read");
        said.waste.spent.to_bits()
    };
    let keyed: f64 = 0.1 + 0.2 + 0.3;
    assert_ne!(keyed.to_bits(), (0.3_f64 + 0.2 + 0.1).to_bits());
    assert_eq!(spent(&mut kept), keyed.to_bits());
    turn(&history, "d", at, 0.4, 0);
    assert_eq!(spent(&mut kept), (keyed + 0.4).to_bits());
    assert_eq!(spent(&mut Wasted::default()), (keyed + 0.4).to_bits());
    assert_eq!(kept.counts().0, 1);
}

// An hour the thirty days have left keeps its sums and lets its
// sessions go, so what's kept at rest doesn't grow with the days a
// daemon runs: five days on, the hours that hold sessions are the ones
// a whole read then holds them for.
#[test]
fn an_hour_the_month_has_left_lets_its_sessions_go() {
    let (history, zone) = (history(), zone("UTC"));
    let mut kept = Wasted::default();
    kept.said(&history, &zone, NOW).expect("a read");
    let first = detailed(&kept);
    kept.said(&history, &zone, NOW + 5.0 * DAY).expect("a read");
    let mut whole = Wasted::default();
    whole
        .said(&history, &zone, NOW + 5.0 * DAY)
        .expect("a read");
    assert_eq!(detailed(&kept), detailed(&whole));
    assert!(detailed(&kept) < first, "no hour left the thirty days");
    assert_eq!(kept.counts().0, 1);
}

// A picture read for its spend alone asks for today's rebuilding and
// nothing else, and keeps today's hours and no others.
#[test]
fn a_read_for_spend_alone_keeps_today_s_hours_and_no_others() {
    let (history, zone) = (history(), zone("UTC"));
    let mut alone = Wasted::spend_alone();
    let said = alone.said(&history, &zone, NOW).expect("a read");
    let whole = Wasted::default().said(&history, &zone, NOW);
    assert_eq!(said.rebuilt_today, whole.expect("a read").rebuilt_today);
    assert!(!said.rebuilt_today.is_empty(), "nothing was rebuilt today");
    assert_eq!((said.work.len(), said.before.len()), (0, 0));
    // Today's turns are 2 hours and 24 minutes apart up to 14:29.
    assert_eq!(alone.hours.len(), 7);
}
