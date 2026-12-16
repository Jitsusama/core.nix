//! Which lines a watch passes over without beginning its count
//! again: one it holds nothing of only because it is short of
//! readings of the machines weighed, as when one of them read stale
//! for a look, while the line's own minute says one fewer of the
//! machine held; and which it doesn't.

use super::{Act, Pack, Unbroken, Verdict, Would, at, fewer, said, would};
use crate::balance::VerdictHeld;

/// A line whose own minute says one fewer of `machine`, which holds
/// `sessions`, and whose watch, with `readings` of the last ten
/// saying the same of the machines it weighs, holds nothing.
fn short_of(machine: &str, sessions: usize, readings: usize) -> Pack {
    Pack {
        held: Some(VerdictHeld {
            verdict: None,
            machine: None,
            readings,
            taken: None,
        }),
        ..fewer(machine, sessions)
    }
}

/// What a watch says after a line read at each of `minutes` after
/// noon, each holding one fewer of skiff, which holds no session,
/// but the one read ten minutes after, which is short of readings.
fn short_at_ten(minutes: impl IntoIterator<Item = i64>) -> Vec<Option<Would>> {
    let mut unbroken = Unbroken::default();
    let (held, short) = (fewer("skiff", 0), short_of("skiff", 0, 1));
    (minutes.into_iter())
        .map(|minute| {
            let line = if minute == 10 { &short } else { &held };
            unbroken.take(Some(line), &at(minute))
        })
        .collect()
}

// One machine of those weighed read stale for a look, so the watch
// had one reading of that list and held nothing, while the look
// itself said one fewer of the same machine as before and after.
#[test]
fn a_look_the_watch_is_short_of_readings_at_doesnt_begin_the_count_again() {
    let mut lines = vec![fewer("skiff", 2); 22];
    lines[9] = short_of("skiff", 2, 1);
    lines[21] = short_of("skiff", 2, 1);
    let said = said(&lines);
    assert_eq!(
        said[20],
        Some(would(Act::Empty, Some("skiff"), 0)),
        "one look short of readings in twenty minutes began the count again"
    );
    assert_eq!(
        (&said[9], &said[21]),
        (&None, &None),
        "an act is said on a line the watch holds nothing of"
    );
}

// Seventeen lines as a laptop's follower kept them one evening, each
// as it said its minute's verdict and how many readings its watch
// had, and then as they would read on with no machine stale again: a
// machine stale at the seventh, the nineteen others said to stay as
// they are at the tenth, two stale at the sixteenth and two more at
// the seventeenth, which with the tenth leaves the watch short for
// two lines more.
#[test]
fn the_looks_of_one_evening_are_counted_through_each_machine_stale_for_a_look() {
    let held = || fewer("skiff", 2);
    let stale = |readings| short_of("skiff", 2, readings);
    let stayed = Pack {
        verdict: Some(Verdict::AsIs),
        ..stale(1)
    };
    let mut lines = vec![held(); 6];
    lines.extend([stale(1), held(), held(), stayed]);
    lines.extend(vec![held(); 5]);
    lines.extend([stale(1), stale(1), stale(7), stale(7)]);
    lines.extend(vec![held(); 12]);
    let said = said(&lines);
    assert!(
        said[..30].iter().all(Option::is_none),
        "the count ran on through the look that said they stay as they are"
    );
    assert_eq!(
        said[30],
        Some(would(Act::Empty, Some("skiff"), 10)),
        "four looks short of readings began the count again, twenty minutes after the \
         look that said they stay"
    );
}

// A list of machines that changed for good is held again at its
// eighth line, so seven together are the most one change costs: an
// eighth says the list keeps changing.
#[test]
fn seven_such_looks_together_are_passed_over_and_an_eighth_begins_the_count_again() {
    let around = |short: usize| {
        let mut lines = vec![fewer("skiff", 0); 5];
        lines.extend(vec![short_of("skiff", 0, 7); short]);
        lines.extend(vec![fewer("skiff", 0); 28]);
        said(&lines)
    };
    assert_eq!(
        around(7)[20],
        Some(would(Act::Stop, Some("skiff"), 0)),
        "seven looks short of readings together began the count again"
    );
    let eight = around(8);
    assert!(
        eight[..33].iter().all(Option::is_none),
        "the count ran on over eight looks together that held nothing"
    );
    assert_eq!(
        eight[33],
        Some(would(Act::Stop, Some("skiff"), 13)),
        "twenty minutes after a line held it again, it isn't said from that line"
    );
}

// A look passed over is a line read: one line not read after it is
// one missed and no more, and two are two.
#[test]
fn a_look_passed_over_is_a_line_read_when_the_next_is_missed() {
    let missed_one = short_at_ten((0..=10).chain(12..=20));
    assert_eq!(
        missed_one.last(),
        Some(&Some(would(Act::Stop, Some("skiff"), 0))),
        "a look passed over and the line missed after it began the count again"
    );
    let missed_two = short_at_ten((0..=10).chain(13..=33));
    assert!(
        missed_two[..31].iter().all(Option::is_none),
        "the count ran on over three minutes no line was read in"
    );
    assert_eq!(
        missed_two[31],
        Some(would(Act::Stop, Some("skiff"), 13)),
        "twenty minutes after lines were read again, it isn't said from then"
    );
}

// A look passed over is a line of the count for those that may go at
// once with the machine: one it left out goes abreast no more.
#[test]
fn a_look_passed_over_still_says_who_may_go_abreast() {
    let fronted = |line: Pack, together| Pack {
        emptiest_first: ["skiff", "osprey", "tern"].map(str::to_owned).to_vec(),
        fewer: Some(together),
        ..line
    };
    let mut lines = vec![fronted(fewer("skiff", 1), 3); 21];
    lines[7] = fronted(short_of("skiff", 1, 1), 2);
    assert_eq!(
        said(&lines)[20],
        Some(Would {
            abreast: vec!["osprey".to_owned()],
            ..would(Act::Empty, Some("skiff"), 0)
        }),
        "the count began again at the look passed over, or tern, which that look said \
         couldn't go with the two, is named"
    );
}
