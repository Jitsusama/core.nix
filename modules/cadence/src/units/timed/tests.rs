//! A failed unit a timer starts, look by look, as merge-asks.service
//! was read on 13 December: failed once and mended at its timer's next
//! start, which is never told, beside one that fails again and one no
//! start mends.

use super::super::{Failed, Read, Tell, Told, due};
use super::MENDS;

fn clock(at: i64) -> String {
    format!("t{at}")
}

/// A look at `now` that finds merge-asks.service failed since `since`,
/// started by its timer, and what the watch tells of it.
fn look(told: &mut Told, now: i64, since: Option<i64>) -> Vec<Tell> {
    let read = Read {
        failed: vec![Failed {
            unit: "merge-asks.service".into(),
            since,
            run: false,
            timer: Some("merge-asks.timer".into()),
        }],
        ..Read::default()
    };
    due(&read, told, now, |_| None, clock)
}

/// A look at `now` that finds nothing failed.
fn clean(told: &mut Told, now: i64) -> Vec<Tell> {
    due(&Read::default(), told, now, |_| None, clock)
}

#[test]
fn a_timed_unit_that_failed_once_and_was_mended_is_never_told() {
    let mut told = Told::default();
    // Failed at 11:23:07, read at 11:27, as on 13 December; its timer
    // ran it clean at 11:33.
    let first = look(&mut told, 240, Some(7));
    assert!(
        first.is_empty(),
        "one failed run of a unit its timer starts again was told: {first:?}"
    );
    assert!(
        look(&mut told, 540, Some(7)).is_empty(),
        "it was told before its timer's next start"
    );
    assert!(clean(&mut told, 840).is_empty(), "a unit mended was told");
    assert!(
        told.spells.is_empty(),
        "a spell stayed for a unit its timer mended: {:?}",
        told.spells
    );
}

#[test]
fn a_timed_unit_that_failed_again_is_told_once_with_both_times() {
    let mut told = Told::default();
    assert!(
        look(&mut told, 240, Some(7)).is_empty(),
        "the first failure"
    );
    let tells = look(&mut told, 840, Some(607));
    assert_eq!(
        tells.len(),
        1,
        "a unit that failed again wasn't told: {tells:?}"
    );
    assert_eq!(
        tells[0].text,
        "merge-asks.service keeps failing as merge-asks.timer starts it, the last time at \
         t607, since t7. Its journal holds no error line. Told once by cadence's unit \
         watch; a new spell is told again.",
        "the unit, its timer, its last failure and its first"
    );
    assert_eq!(
        (tells[0].key.as_str(), tells[0].unit.as_str()),
        ("failed:merge-asks.service", "merge-asks.service"),
        "its spell's key and unit, which its owner's line is found by"
    );
    assert!(
        look(&mut told, 1440, Some(1207)).is_empty(),
        "a third failure of the same spell was told again"
    );
}

#[test]
fn a_timed_unit_no_start_mended_is_told_once_the_wait_is_over() {
    let mut told = Told::default();
    assert!(
        look(&mut told, 240, Some(7)).is_empty(),
        "the first failure"
    );
    assert!(
        look(&mut told, 7 + MENDS - 1, Some(7)).is_empty(),
        "it was told a second before the wait was over"
    );
    let tells = look(&mut told, 7 + MENDS, Some(7));
    assert_eq!(
        tells.len(),
        1,
        "a unit failed the whole wait wasn't told: {tells:?}"
    );
    assert_eq!(
        tells[0].text,
        "merge-asks.service has failed and no start of merge-asks.timer's has mended it in \
         15 minutes, since t7. Its journal holds no error line. Told once by cadence's \
         unit watch; a new spell is told again.",
        "the unit, its timer, how long and since when"
    );
    assert!(
        look(&mut told, 7 + 2 * MENDS, Some(7)).is_empty(),
        "once a spell"
    );
}

#[test]
fn a_timed_unit_mended_between_two_failures_starts_a_new_spell_untold() {
    let mut told = Told::default();
    assert!(
        look(&mut told, 240, Some(7)).is_empty(),
        "the first failure"
    );
    assert!(clean(&mut told, 840).is_empty(), "mended");
    let again = look(&mut told, 1440, Some(1207));
    assert!(
        again.is_empty(),
        "a failure after a clean look was told as failing again: {again:?}"
    );
    assert_eq!(
        told.spells
            .get("failed:merge-asks.service")
            .map(|s| s.since),
        Some(1207),
        "the new spell didn't begin at the new failure"
    );
}

#[test]
fn a_timed_unit_systemd_says_no_time_of_waits_from_the_first_look() {
    let mut told = Told::default();
    assert!(look(&mut told, 240, None).is_empty(), "the first look");
    let second = look(&mut told, 540, None);
    assert!(
        second.is_empty(),
        "a unit with no time said was read as failed again at each look: {second:?}"
    );
    let tells = look(&mut told, 240 + MENDS, None);
    assert_eq!(
        tells.len(),
        1,
        "a unit failed the whole wait from its first look wasn't told: {tells:?}"
    );
    assert!(
        tells[0].text.contains("in 15 minutes, since t240."),
        "it wasn't told as unmended since the first look: {}",
        tells[0].text
    );
}
