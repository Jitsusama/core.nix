//! How often a look that does nothing keeps its line: as its
//! reason changes, and for the same reason once ten minutes have
//! passed since a line last said it.
//!
//! Skiff looks alone at its one session, within its limits or past
//! its memory limit as the case says, so no look finds a machine
//! to carry to. Each look is handed its time, so no case waits.

use super::super::{a_made, ago, cell, look_at, short_realm};
use crate::carry::easing::Easing;

/// Why skiff does nothing within its limits.
const WITHIN: &str = "skiff's latest reading doesn't say it is over, so it waits for one that does";

/// Why skiff does nothing from 19 minutes ago, past its memory
/// limit since then.
const OVER: &str = "skiff has been over only since 2026-11-16T07:41:00Z, not 10 minutes";

/// Each line `easing` keeps at skiff, alone, looking at each of
/// `looks`, a number of minutes ago and whether it is past its
/// memory limit then: the minutes ago and the line's `why`.
fn kept(easing: &mut Easing, looks: &[(i64, bool)]) -> Vec<(i64, String)> {
    let within = [a_made("skiff", 4.6)];
    let mut over = short_realm();
    over.truncate(1);
    looks
        .iter()
        .filter_map(|&(mins, past)| {
            let alone = if past { &over[..] } else { &within[..] };
            let line = look_at(alone, easing, &[cell("s1")], &Ok(0), ago(mins))?;
            let why = line["why"].as_str().expect("a look alone says why");
            Some((mins, why.to_owned()))
        })
        .collect()
}

/// Each of `mins` minutes ago, oldest first, skiff past its memory
/// limit or not throughout as `past` says.
fn each(mins: impl IntoIterator<Item = i64>, past: bool) -> Vec<(i64, bool)> {
    mins.into_iter().map(|mins| (mins, past)).collect()
}

// A look that does nothing for the reason of the last line keeps
// none until ten minutes after that line, and then keeps its own.
#[test]
fn a_look_doing_nothing_for_one_reason_keeps_its_line_again_ten_minutes_on() {
    let looks = each((0..=25).rev(), false);

    let lines = kept(&mut Easing::default(), &looks);

    assert_eq!(
        lines,
        [25, 15, 5].map(|mins| (mins, WITHIN.to_owned())),
        "the first, and each ten minutes after the last kept"
    );
}

// A reason that changes is kept at once, and the ten minutes are
// counted anew from its line.
#[test]
fn a_reason_that_changes_is_kept_at_once_and_the_ten_minutes_begin_again() {
    let mut looks = each((20..=25).rev(), false);
    looks.extend(each((11..20).rev(), true));
    looks.extend(each((0..11).rev(), false));

    let lines = kept(&mut Easing::default(), &looks);

    assert_eq!(
        lines,
        [
            (25, WITHIN.to_owned()),
            (19, OVER.to_owned()),
            (10, WITHIN.to_owned()),
            (0, WITHIN.to_owned()),
        ],
        "each change at its own look, and none at 15 or 5 minutes ago"
    );
}

// A clock set back ten minutes or more keeps no node silent: the
// look keeps its line, as far from the last kept as one ten
// minutes on; a look less than ten minutes before it keeps none.
#[test]
fn a_look_ten_minutes_before_the_last_kept_keeps_its_line() {
    let looks = [5, 6, 14, 15, 16].map(|mins| (mins, false));

    let lines = kept(&mut Easing::default(), &looks);

    assert_eq!(
        lines,
        [5, 15].map(|mins| (mins, WITHIN.to_owned())),
        "one a minute and one nine minutes before the last kept say nothing"
    );
}
