//! The tests of what the hour says of an opening whose keys sat behind
//! a stall, kept apart from the hour's own: they change with what the
//! launcher's line says of a stall and of his pick.

use super::tests::{figure_of, journal, usable_of};

#[test]
fn an_opening_whose_keys_sat_behind_a_stall_is_counted_and_its_line_shown() {
    // His pick shut it under a second in, its fill holding the thread
    // from his first key until just before he picked, which the sum the
    // hour once made read 860 ms late. Its line says a time under the
    // bar, so the hour can give it none: it is counted, as an opening
    // that said and as a line not timed, and shown. Beside it one shut
    // three seconds in, counted as its own kind, after it and so not
    // the one shown.
    let read = crate::launcher::from(
        Some(0),
        &journal(&[
            "presented 21 ms from the chord",
            "not usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
             780, closed first; not usable before 25 ms, picked 870 ms in",
            "presented 20 ms from the chord",
            "not usable 3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, \
             closed first; not usable before 25 ms",
            "presented 22 ms from the chord",
        ]),
        "",
    );
    let usable = usable_of(&read);
    assert_eq!(usable.now, None, "a line no time came from was timed");
    assert_eq!(
        usable.behind,
        [
            "0 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "2 more are untimed, their lines not saying they were late: a quick pick's \
             closing or a quick second ask ends one so",
            "1 of those ran a second or more and said no time past 30 ms: a slow opening \
             its line can't time",
            "1 of those said no time past 30 ms behind a stall of 100 ms or more that \
             ended before his pick or the line's end: the opening's work or his keys', \
             which its line can't tell apart",
        ],
        "the usable figure doesn't say an opening's keys sat behind a stall"
    );
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    assert_eq!(untimed.now, Some(2.0));
    assert_eq!(
        untimed.behind,
        [
            "2 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time",
            "1 ran a second or more and said no earliest time past 30 ms",
            "1 said no earliest time past 30 ms behind a stall of 100 ms or more that ended \
             before his pick or the line's end",
            "the first saying no time past the bar: \"main quickshell[1]: launcher: opening \
             not usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
             780, closed first; not usable before 25 ms, picked 870 ms in\"",
        ],
        "the figure of lines not timed doesn't count the one behind a stall, or show \
         the first that said no time past the bar"
    );
}

#[test]
fn a_quick_pick_s_own_stall_is_neither_counted_nor_shown() {
    // A pick's closing a fifth of a second in: the stall is his pick's
    // work, ending as the line is written. Nothing is said of it past
    // its being untimed, and the figure of lines not timed stays none.
    let read = crate::launcher::from(
        Some(0),
        &journal(&[
            "presented 21 ms from the chord",
            "not usable 216 ms from the chord, its longest stall 106 ms, 110 ms in: closing \
             91, closed first; not usable before 25 ms, picked 110 ms in",
        ]),
        "",
    );
    assert_eq!(
        usable_of(&read).behind,
        [
            "0 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "1 more are untimed, their lines not saying they were late: a quick pick's \
             closing or a quick second ask ends one so",
        ],
        "a quick pick's closing was said to be behind a stall"
    );
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    assert_eq!(untimed.now, Some(0.0));
    assert_eq!(
        untimed.behind,
        [
            "0 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time"
        ],
        "a quick pick's closing was counted as a line the hour couldn't time"
    );
}
