//! The tests of the burn: the minutes a daemon keeps, read whole once and
//! then only the hours that moved, and which hours burn and which don't.

use super::*;
use crate::detect::tests::{NOW, config, turn};
use crate::time::HOUR;

// Eight weeks of the same working days, a dollar every ten minutes
// from nine to five, in a session a day.
fn ordinary() -> History {
    let history = History::memory();
    let today = (NOW / DAY).floor() * DAY;
    for back in 0..56 {
        let day = today - f64::from(back) * DAY;
        for minute in (9 * 60..17 * 60).step_by(10) {
            let at = day + f64::from(minute) * 60.0;
            if at < NOW - 3600.0 {
                turn(&history, &format!("s{back}"), at, 1.0);
            }
        }
    }
    history
}

fn burns_at(history: &History, now: f64) -> Vec<Finding> {
    let config = config();
    let picture = Picture::read(history, &config, now).unwrap();
    burn(&picture, history, &config, &mut Minutes::default()).unwrap()
}

fn burns(history: &History) -> Vec<Finding> {
    burns_at(history, NOW)
}

// A running daemon reads the hour under way on every pass, and of the
// hours gone only the one that gains or loses a turn and the one that
// just ended, so what it has is what a fresh read finds, a write rolled
// back included. On 10 December the read of every hour gone at each new
// hour was 2.5 GB of a 3 GB history, in the hour's first minute.
#[test]
fn kept_minutes_are_read_whole_once_and_then_by_the_hour_that_moved() {
    let history = ordinary();
    let from = NOW - 56.0 * DAY;
    let fresh = |now: f64| Minutes::default().read(&history, from, now).unwrap();
    let mut kept = Minutes::default();
    assert_eq!(kept.read(&history, from, NOW).unwrap(), fresh(NOW));
    turn(&history, "hot", NOW - 30.0, 10.0);
    assert_eq!(
        kept.read(&history, from, NOW + 1.0).unwrap(),
        fresh(NOW + 1.0)
    );
    assert_eq!(kept.whole, 1, "a turn in the hour under way");
    turn(&history, "late", NOW - 5.0 * HOUR, 7.0);
    assert_eq!(
        kept.read(&history, from, NOW + 2.0).unwrap(),
        fresh(NOW + 2.0)
    );
    assert_eq!(
        (kept.whole, kept.again),
        (1, 1),
        "a turn arriving late for an hour gone read more than its hour"
    );
    history
        .db
        .execute("DELETE FROM turns WHERE session = 'late'", [])
        .unwrap();
    assert_eq!(
        kept.read(&history, from, NOW + 3.0).unwrap(),
        fresh(NOW + 3.0)
    );
    assert_eq!(
        (kept.whole, kept.again),
        (1, 1),
        "a turn forgotten from an hour gone read more than its hour"
    );
    assert_eq!(
        kept.read(&history, from, NOW + 3.5).unwrap(),
        fresh(NOW + 3.5)
    );
    assert_eq!(
        (kept.whole, kept.again),
        (1, 0),
        "an hour gone was read again though none moved"
    );
    history.db.execute_batch("BEGIN").unwrap();
    turn(&history, "undone", NOW - 5.0 * HOUR, 3.0);
    kept.read(&history, from, NOW + 4.0).unwrap();
    history.db.execute_batch("ROLLBACK").unwrap();
    turn(&history, "redone", NOW - 5.0 * HOUR, 5.0);
    assert_eq!(
        kept.read(&history, from, NOW + 5.0).unwrap(),
        fresh(NOW + 5.0),
        "a move handed out again after a rollback was missed"
    );
    assert_eq!(kept.whole, 2, "a write not committed was kept as read");
    turn(&history, "last", NOW + 6.0, 2.0);
    let next = crate::time::hour_start(crate::time::hour_of(NOW) + 1);
    assert_eq!(
        kept.read(&history, from, next).unwrap(),
        fresh(next),
        "the hour that just ended wasn't read as it ended"
    );
    assert_eq!(
        (kept.whole, kept.again),
        (2, 1),
        "a new hour read more than the hour that just ended"
    );
    // The window moves on with the clock, and what falls out of it goes.
    let later = next + 3.0 * DAY;
    let from_later = later - 56.0 * DAY;
    assert_eq!(
        kept.read(&history, from_later, later).unwrap(),
        Minutes::default()
            .read(&history, from_later, later)
            .unwrap(),
        "a window moved on three days didn't read as a fresh one"
    );
    assert_eq!(kept.whole, 2, "a window moved on was read whole");
    // A window reaching back before what was kept is read whole.
    assert_eq!(
        kept.read(&history, from, later).unwrap(),
        Minutes::default().read(&history, from, later).unwrap(),
        "a window reaching further back didn't read as a fresh one"
    );
    assert_eq!(
        kept.whole, 3,
        "a window reaching further back wasn't read whole"
    );
    // A window moved on past all that was kept, as after two months
    // asleep, reads its own hours and none before them.
    turn(&history, "woken", later + 30.0 * DAY, 4.0);
    let far = later + 60.0 * DAY;
    let from_far = far - 56.0 * DAY;
    assert_eq!(
        kept.read(&history, from_far, far).unwrap(),
        Minutes::default().read(&history, from_far, far).unwrap(),
        "a window moved on past all that was kept didn't read as a fresh one"
    );
    assert_eq!(
        (kept.whole, kept.again),
        (3, 56 * 24),
        "a window moved on past all that was kept read hours before it"
    );
}

// A history holding only what a case adds, and a window that begins at
// half past an hour, with a turn before it in that hour and one after,
// so what a read gives is told against the turns themselves.
fn sparse() -> (History, f64) {
    let history = History::memory();
    let from = crate::time::hour_start(crate::time::hour_of(NOW - 56.0 * DAY)) + 1800.0;
    turn(&history, "before", from - 600.0, 1.0);
    turn(&history, "after", from + 600.0, 2.0);
    (history, from)
}

fn spent(at: f64, dollars: f64, session: &str) -> ByMinute {
    ByMinute::from([(crate::time::minute_of(at), (dollars, session.to_string()))])
}

// The window's first hour is kept whole, so its minutes before the
// window are held and never given.
#[test]
fn kept_minutes_give_none_from_before_the_window() {
    let (history, from) = sparse();
    let mut kept = Minutes::default();
    let after = spent(from + 600.0, 2.0, "after");
    assert_eq!(
        kept.read(&history, from, NOW).unwrap(),
        after,
        "a first read didn't give the window's one turn alone"
    );
    assert_eq!(
        kept.read(&history, from, NOW + 1.0).unwrap(),
        after,
        "a kept read didn't give the window's one turn alone"
    );
    assert_eq!(kept.whole, 1, "the second read wasn't a kept one");
}

// A window that moves on an hour in the pass where a kept hour moves
// reads that hour and the one that ended, drops the hour it left, and
// reads nothing for a turn arriving late in the hour it left.
#[test]
fn kept_minutes_follow_a_window_that_moves_as_an_hour_moves() {
    let (history, from) = sparse();
    let mut kept = Minutes::default();
    kept.read(&history, from, NOW).unwrap();
    turn(&history, "moved", from + 2.0 * HOUR, 3.0);
    turn(&history, "left", from + 700.0, 4.0);
    let read = kept.read(&history, from + HOUR, NOW + HOUR).unwrap();
    let held = kept.gone.as_ref().expect("the hours read weren't kept");
    assert_eq!(
        held.by_minute.keys().next(),
        Some(&crate::time::minute_of(from + 2.0 * HOUR)),
        "minutes of the hour the window left were kept"
    );
    assert_eq!(
        read,
        spent(from + 2.0 * HOUR, 3.0, "moved"),
        "a window that moved as an hour moved didn't give that hour's turn alone"
    );
    assert_eq!(
        (kept.whole, kept.again),
        (1, 2),
        "more was read than the hour that moved and the hour that ended"
    );
}

// A history whose moves begin again under a running daemon, as one taken
// back to an older copy, is read whole: the move kept says nothing of it.
#[test]
fn kept_minutes_are_read_whole_from_a_history_taken_back() {
    let (history, from) = sparse();
    let mut kept = Minutes::default();
    kept.read(&history, from, NOW).unwrap();
    history
        .db
        .execute_batch("DELETE FROM turns WHERE session = 'after'; DELETE FROM hour_moves")
        .unwrap();
    assert_eq!(
        kept.read(&history, from, NOW + 1.0).unwrap(),
        ByMinute::new(),
        "a turn the history no longer holds was given"
    );
    assert_eq!(kept.whole, 2, "a history taken back wasn't read whole");
}

#[test]
fn an_ordinary_hour_is_no_burn() {
    let history = ordinary();
    for minute in (0..60).step_by(10) {
        turn(&history, "s0", NOW - 3600.0 + f64::from(minute) * 60.0, 1.0);
    }
    assert_eq!(burns(&history), [] as [crate::findings::Finding; 0]);
}

// Ten dollars a minute for the last hour is one burn, in the session
// that spent it.
#[test]
fn a_burning_hour_names_its_session() {
    let history = ordinary();
    for minute in 0..60 {
        turn(
            &history,
            "hot",
            NOW - 3600.0 + f64::from(minute) * 60.0,
            10.0,
        );
    }
    let found = burns(&history);
    assert_eq!(found.len(), 1, "{found:?}");
    let day = Zone::iso_day(Zone::utc().day(NOW));
    assert_eq!(found[0].key, format!("burn:{day}"));
    assert_eq!(found[0].session.as_deref(), Some("hot"));
    assert_eq!(found[0].note, "a working hour is $6");
}

// Turns are kept days and the burn is judged on eight weeks, so the
// minutes of the turns let go are read from what was kept of them as
// they went: each minute spent what it did, and the burn is found as it
// was before they went.
#[test]
fn a_burn_is_judged_on_minutes_whose_turns_were_let_go() {
    let history = ordinary();
    for minute in 0..60 {
        turn(
            &history,
            "hot",
            NOW - 3600.0 + f64::from(minute) * 60.0,
            10.0,
        );
    }
    let spent = |history: &History| -> Vec<(i64, f64)> {
        Minutes::default()
            .read(history, NOW - 56.0 * DAY, NOW)
            .unwrap()
            .into_iter()
            .map(|(minute, (spent, _))| (minute, spent))
            .collect()
    };
    let (minutes, found) = (spent(&history), burns(&history));
    assert_eq!(found.len(), 1, "{found:?}");
    let gone = crate::aged::let_go(&history, NOW).unwrap();
    assert!(gone > 2000, "only {gone} of seven weeks' turns were let go");
    assert!(
        spent(&history) == minutes,
        "a minute's spend changed as its turns were let go"
    );
    assert_eq!(
        burns(&history),
        found,
        "a burn was judged otherwise once its weeks' turns were let go"
    );
}

// What was kept of minutes whose turns went is read by the span asked
// for, as the turns are: an hour read again as it moves takes no minute
// from before it or after.
#[test]
fn the_minutes_kept_of_turns_let_go_are_read_within_the_span_asked_for() {
    let history = ordinary();
    let gone = crate::aged::let_go(&history, NOW).unwrap();
    assert!(gone > 2000, "only {gone} of seven weeks' turns were let go");
    let nine = (NOW / DAY).floor() * DAY - 20.0 * DAY + 9.0 * HOUR;
    let read: Vec<i64> = minutes(&history, nine, nine + HOUR)
        .unwrap()
        .into_keys()
        .collect();
    let first = crate::time::minute_of(nine);
    assert_eq!(
        read,
        (0..6).map(|ten| first + ten * 10).collect::<Vec<_>>(),
        "an hour of twenty days back, a dollar every ten minutes, read other minutes \
         than its own six from those kept"
    );
}

// A burn is something to look at, never to be told: the caps say when
// spending fast is about to cost access.
#[test]
fn a_burn_is_a_note() {
    let history = ordinary();
    for minute in 0..60 {
        turn(
            &history,
            "hot",
            NOW - 3600.0 + f64::from(minute) * 60.0,
            10.0,
        );
    }
    let found = burns(&history);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Note);
}

// A burn in a session here offers to go to it; one in another
// machine's has no terminal here to go to, so it offers nothing.
#[test]
fn a_burn_elsewhere_offers_no_session_to_go_to() {
    let history = ordinary();
    for minute in 0..60 {
        turn(
            &history,
            "hot",
            NOW - 3600.0 + f64::from(minute) * 60.0,
            10.0,
        );
    }
    let action = |history: &History| burns(history)[0].action.clone().map(|a| a.run);
    assert_eq!(
        action(&history),
        Some(
            ["spend-watch", "sessions", "hot", "go"]
                .map(String::from)
                .to_vec()
        ),
        "a burn here didn't offer its session"
    );
    history
        .db
        .execute(
            "INSERT INTO sessions VALUES ('hot', '/x', '', 0, NULL, NULL, 'teal')",
            [],
        )
        .unwrap();
    assert_eq!(
        action(&history),
        None,
        "a burn on another machine offered to go to it"
    );
}

// Agents left working overnight at a working hour's pace aren't a burn,
// though the night usually spends nothing: on 15 October they were, at
// $151 an hour against a usual $3 for 4 a.m.
#[test]
fn working_through_the_night_is_no_burn() {
    let history = ordinary();
    let night = (NOW / DAY).floor() * DAY + 5.0 * 3600.0;
    for minute in (0..60).step_by(10) {
        turn(
            &history,
            "agent",
            night - 3600.0 + f64::from(minute) * 60.0,
            1.5,
        );
    }
    assert_eq!(
        burns_at(&history, night),
        [] as [crate::findings::Finding; 0]
    );
}

// A burn is the account's spend running hot, so it's one burn however
// many sessions take the lead in it: on 28 July one asked four times
// as its busiest session changed, and marking one expected left the
// next. It still names the session spending most now.
#[test]
fn a_burn_is_one_however_its_sessions_change() {
    let history = ordinary();
    for minute in 0..60 {
        turn(
            &history,
            "first",
            NOW - 7200.0 + f64::from(minute) * 60.0,
            10.0,
        );
        turn(
            &history,
            "second",
            NOW - 3600.0 + f64::from(minute) * 60.0,
            10.0,
        );
    }
    let earlier = burns_at(&history, NOW - 3600.0);
    let now = burns(&history);
    assert_eq!((earlier.len(), now.len()), (1, 1), "{earlier:?} {now:?}");
    assert_eq!(earlier[0].key, now[0].key);
    assert_eq!(now[0].session.as_deref(), Some("second"));
}

// A day of logs at a steady three dollars an hour knows no usual hour
// yet, so it's no burn at any hour of the next day.
#[test]
fn a_day_of_logs_is_no_burn() {
    let history = History::memory();
    let start = NOW - 2.0 * DAY;
    for half in 0..96 {
        turn(&history, "s", start + f64::from(half) * 1800.0, 1.5);
    }
    for hour in 0..24 {
        let now = start + DAY + f64::from(hour) * 3600.0;
        assert!(burns_at(&history, now).is_empty(), "a burn at {hour}");
    }
}

// A burn from six to seven in the evening, when a usual hour allows a
// dollar, still scores high at half past eight; but nothing is burning.
#[test]
fn a_burn_that_stopped_clears() {
    let history = ordinary();
    let evening = (NOW / DAY).floor() * DAY + 20.5 * 3600.0;
    for minute in 0..60 {
        turn(
            &history,
            "hot",
            evening - 9000.0 + f64::from(minute) * 60.0,
            10.0,
        );
    }
    assert_eq!(
        burns_at(&history, evening),
        [] as [crate::findings::Finding; 0]
    );
}
