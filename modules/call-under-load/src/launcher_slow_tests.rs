//! The tests of the lines the hour counts and can't time, kept apart from
//! the journal reader's own: they change with what the launcher's line
//! says of a stall and of his pick, not with how a line is found.

use super::Ended;
use super::tests::untold;

/// A line said past `not usable`, and how the hour counts it: as a
/// second long, or as behind a stall that was no pick's.
type Row = (&'static str, usize, usize);

/// Lines with no earliest time, as one whose watch counted no tick
/// before he shut it or asked again, or with one on or under the bar,
/// as one whose first key came early. A second or more in, that is no
/// quick pick's closing, and the hour counts it, though it can give it
/// no time.
const A_SECOND_LONG: [Row; 11] = [
    // Shut three seconds in, no time said.
    (
        "3000 ms from the chord, its longest stall 0 ms, closed first",
        1,
        0,
    ),
    // Asked again a second in, to the ms, and a ms short of it.
    (
        "1000 ms from the chord, its longest stall 0 ms; asked again",
        1,
        0,
    ),
    (
        "999 ms from the chord, its longest stall 0 ms; asked again",
        0,
        0,
    ),
    // When he picked is no time the opening could be used by.
    (
        "5000 ms from the chord, its longest stall 0 ms, closed first; picked 4000 ms in",
        1,
        0,
    ),
    // A line of before the words, a second long.
    ("1000 ms from the ask, its longest stall 0 ms", 1, 0),
    // A line that says a time past the bar is timed by it, however
    // long it ran and stalled past it.
    (
        "3000 ms from the chord, its longest stall 2900 ms, 40 ms in: x, closed first; not \
         usable before 40 ms",
        0,
        0,
    ),
    // One whose time is on or under the bar gives the hour nothing to
    // hold: shut seconds in, or given up on with the launcher still
    // up, it is counted as the one that says none. To the ms of the
    // second, and of the bar. A second long, it is counted once, as
    // that, though its stall would count it too.
    (
        "3000 ms from the chord, its longest stall 2900 ms, 40 ms in: x, closed first; not \
         usable before 25 ms",
        1,
        0,
    ),
    (
        "15010 ms from the chord, its longest stall 168 ms, 72 ms in: filling 150; not \
         usable before 0 ms",
        1,
        0,
    ),
    (
        "1000 ms from the chord, its longest stall 60 ms, 500 ms in: x, closed first; not \
         usable before 30 ms",
        1,
        0,
    ),
    (
        "1000 ms from the chord, its longest stall 60 ms, 500 ms in: x, closed first; not \
         usable before 31 ms",
        0,
        0,
    ),
    (
        "999 ms from the chord, its longest stall 60 ms, 500 ms in: x, closed first; not \
         usable before 30 ms",
        0,
        0,
    ),
];

/// Lines under a second whose time is on or under the bar. The hour
/// counts one where its longest stall ran a tenth of a second or more
/// and ended before his pick, or before the line was written where it
/// says none: his keys sat behind work that was no pick's or close's
/// own.
const BEHIND_A_STALL: [Row; 14] = [
    // A pick's closing, a fifth of a second in, and a pick's work
    // begun in the tick before it: each stall ends as the line is
    // written, past his pick, so it is his pick's own.
    (
        "216 ms from the chord, its longest stall 106 ms, 110 ms in: closing 91, closed \
         first; not usable before 25 ms, picked 110 ms in",
        0,
        0,
    ),
    (
        "240 ms from the ask, its longest stall 168 ms, 72 ms in: the drawer 160, closed \
         first; not usable before 25 ms, picked 80 ms in",
        0,
        0,
    ),
    // His first key early, the opening's fill after it, and his pick
    // once it ended: the sum the hour once made read 860 ms.
    (
        "900 ms from the chord, its longest stall 800 ms, 60 ms in: filling 780, closed \
         first; not usable before 25 ms, picked 870 ms in",
        0,
        1,
    ),
    // A pick heard as the stall ended, to the 2 ms the line's rounded
    // times may part by, and one heard a ms sooner.
    (
        "900 ms from the chord, its longest stall 800 ms, 60 ms in: x, closed first; not \
         usable before 25 ms, picked 858 ms in",
        0,
        1,
    ),
    (
        "900 ms from the chord, its longest stall 800 ms, 60 ms in: x, closed first; not \
         usable before 25 ms, picked 857 ms in",
        0,
        0,
    ),
    // Shut, and asked again, with no pick said: a stall that ended
    // before the line was written is no close's own. To the ms of the
    // tenth of a second, and of the bar.
    (
        "900 ms from the chord, its longest stall 100 ms, 60 ms in: x, closed first; not \
         usable before 30 ms",
        0,
        1,
    ),
    (
        "900 ms from the chord, its longest stall 99 ms, 60 ms in: x, closed first; not \
         usable before 30 ms",
        0,
        0,
    ),
    (
        "900 ms from the chord, its longest stall 800 ms, 60 ms in: x, closed first; not \
         usable before 31 ms",
        0,
        0,
    ),
    (
        "900 ms from the chord, its longest stall 800 ms, 60 ms in: x; not usable before \
         25 ms, asked again",
        0,
        1,
    ),
    // One that ended 2 ms before the line was written, and one a ms
    // later, which a close's own work may be.
    (
        "900 ms from the chord, its longest stall 800 ms, 98 ms in: x, closed first; not \
         usable before 25 ms",
        0,
        1,
    ),
    (
        "900 ms from the chord, its longest stall 800 ms, 99 ms in: x, closed first; not \
         usable before 25 ms",
        0,
        0,
    ),
    // A stall kept apart from the line's longest, his pick's own: it
    // is held to the same test by its numbers, ended by his pick or
    // not. The launcher's watch puts its time past such a stall, so no
    // line of its own says both a time under the bar and one; a line
    // that does is counted by what it says all the same.
    (
        "900 ms from the chord, its longest stall 160 ms, 700 ms in: x, closed first; not \
         usable before 25 ms, after a stall of 140 ms begun 60 ms in, picked 690 ms in",
        0,
        1,
    ),
    (
        "900 ms from the chord, its longest stall 160 ms, 700 ms in: x, closed first; not \
         usable before 25 ms, after a stall of 140 ms begun 60 ms in, picked 197 ms in",
        0,
        0,
    ),
    // Under a second by its wait, whatever its stall rounds to, and
    // its stall running to the line's end: a close over a hang or a
    // close's own work, which the line can't tell apart.
    (
        "999 ms from the chord, its longest stall 1000 ms, 0 ms in: x, closed first; not \
         usable before 0 ms",
        0,
        0,
    ),
];

/// Holds each of `rows` to its counts, and to being kept to show where
/// it is counted.
fn counted_as_said(rows: &[Row]) {
    for (said, hung, stalled) in rows {
        let read = untold(said);
        assert_eq!(
            (read.hung, read.stalled, read.untimed(), read.untold.len()),
            (*hung, *stalled, hung + stalled, 1),
            "`{said}` was or wasn't counted as a second long with no time past the bar, \
             or as behind a stall that was no pick's, or was lost as an opening that said"
        );
        assert_eq!(
            read.first_slow.is_some(),
            hung + stalled > 0,
            "`{said}` was counted and not kept to show, or kept and not counted"
        );
    }
}

#[test]
fn a_line_a_second_long_that_says_no_time_is_counted_apart() {
    counted_as_said(&A_SECOND_LONG);
}

#[test]
fn a_line_whose_keys_sat_behind_a_stall_not_his_pick_s_is_counted_apart() {
    counted_as_said(&BEHIND_A_STALL);
}

#[test]
fn a_stall_the_watch_keeps_apart_from_his_pick_s_is_held_to_its_own_numbers() {
    // A fill held the thread from 60 to 200 ms in, Return was heard at
    // 210 and its closing ran 160: the line's head names the closing,
    // the longest, which is his pick's own, and what the watch knows
    // keeps the fill apart (modules/quickshell/launcher/Felt.js). His
    // keys sat behind that one where it ran a tenth of a second and
    // ended by his pick, to the 2 ms the line's rounded times may part
    // by; shorter, or ending past his pick, the line is as one that
    // says none.
    let rows = [
        (
            ", after a stall of 140 ms begun 60 ms in",
            Ended::Stalled(200.0),
        ),
        (
            ", after a stall of 140 ms begun 72 ms in",
            Ended::Stalled(200.0),
        ),
        (
            ", after a stall of 140 ms begun 73 ms in",
            Ended::Before(200.0),
        ),
        (
            ", after a stall of 99 ms begun 60 ms in",
            Ended::Before(200.0),
        ),
        ("", Ended::Before(200.0)),
    ];
    for (behind, read) in rows {
        let past = format!(
            " from the ask, its longest stall 160 ms, 210 ms in: closing 150, closed first; \
             not usable before 200 ms{behind}, picked 210 ms in"
        );
        assert_eq!(
            super::ended(370.0, &past),
            read,
            "`{past}` wasn't read by the numbers of the stall its watch keeps apart"
        );
    }
    // With no pick said, it's held to the line's end, as the head's is:
    // one that ended 2 ms before the line was written, and one a ms
    // later.
    for (began, read) in [(228, Ended::Stalled(200.0)), (229, Ended::Before(200.0))] {
        let past = format!(
            " from the ask, its longest stall 160 ms, 210 ms in: x, closed first; not usable \
             before 200 ms, after a stall of 140 ms begun {began} ms in"
        );
        assert_eq!(
            super::ended(370.0, &past),
            read,
            "`{past}` wasn't held to the line's end by the stall its watch keeps apart"
        );
    }
}

#[test]
fn the_first_line_counted_and_not_timed_is_the_one_kept_to_show() {
    // Two the hour counts, a second long and then one behind a stall:
    // the first is shown, whichever kind it is, and both are counted.
    let lines = "1.0 main quickshell[1]: launcher: opening not usable 900 ms from the chord, \
                 its longest stall 800 ms, 60 ms in: x, closed first; not usable before 25 ms\n\
                 2.0 main quickshell[1]: launcher: opening not usable 3000 ms from the chord, \
                 its longest stall 0 ms, closed first\n";
    let read = super::from(Some(0), lines, "");
    assert_eq!((read.hung, read.stalled), (1, 1));
    assert_eq!(
        read.first_slow.as_deref(),
        Some(
            "main quickshell[1]: launcher: opening not usable 900 ms from the chord, its \
             longest stall 800 ms, 60 ms in: x, closed first; not usable before 25 ms"
        ),
        "the line shown isn't the first the hour counted and couldn't time"
    );
}
