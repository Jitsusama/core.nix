//! What is kept of a session no presence is read of: when it is
//! dropped whole, and what a tick that read no presence at all leaves
//! as it found it.

use super::super::told::{ANSWERS_WITHIN, MISSED_AT_MOST, ONE_STRETCH};
use super::since::hearing;
use super::*;

/// Whether `told` keeps nothing of any session.
fn emptied(told: &Told) -> bool {
    told.spells.is_empty()
        && told.woken.is_empty()
        && told.turns.is_empty()
        && told.heard.is_empty()
        && told.unread.is_empty()
        && told.missed.is_empty()
}

#[test]
fn a_session_gone_is_dropped_whole_however_its_unread_ticks_are_spaced() {
    // One never read again: kept in any one list, it was counted
    // unread and dropped in turn for good.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    ticks(&mut told, &[other()], &[from, from + 300, from + 600]);
    assert!(
        emptied(&told),
        "a session gone at two ticks running is kept still: {told:?}"
    );
    assert!(
        told.notes.iter().any(|note| note
            == "cadence: the wake of each of these is forgotten, its presence unread: s-1. \
                One read again is asked anew."),
        "the journal isn't told whose wake was dropped: {:?}",
        told.notes
    );
    // Ticks too far apart to be two running never find it twice, so
    // it is kept from the first of them for a day, and no longer.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let apart = ONE_STRETCH + 120;
    let sparse: Vec<i64> = (0..MISSED_AT_MOST / apart)
        .map(|tick| from + tick * apart)
        .collect();
    ticks(&mut told, &[other()], &sparse);
    assert_eq!(
        (told.woken.len(), told.missed.get("s-1")),
        (1, Some(&from)),
        "ticks a stretch apart dropped it inside the day, or lost when it was first missed"
    );
    seen(&mut told, &[other()], from + MISSED_AT_MOST);
    assert!(
        emptied(&told),
        "a session unread for a day is kept still: {told:?}"
    );
    assert_eq!(
        told.notes.last().map(String::as_str),
        Some(
            "cadence: what VP50PC heard of session s-1 sitting idle is forgotten: no \
             presence of it was read for a day."
        ),
        "the journal isn't told why what was heard was forgotten"
    );
}

#[test]
fn a_tick_that_reads_no_presence_at_all_counts_nobody_unread() {
    // A presence folder that can't be listed reads as every session
    // gone: two such ticks forgot each wake and hearing, and every idle
    // session was asked anew once it read again.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    ticks(&mut told, &[], &[from, from + 300]);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.unread.len()),
        (1, 1, 0),
        "two ticks that read no presence at all forgot a session, or counted it unread"
    );
    assert_eq!(
        told.notes[said..],
        [
            "cadence: this tick read no presence at all, so none of the 1 kept in idle.json \
             is counted unread by it: the presence folder may be unreadable. Each is kept \
             while no presence is read, and its day unread begins anew once one is."
        ],
        "the journal isn't told once that a tick read no presence at all"
    );
    // Read again with the others, it is as it was; unread among them
    // at two ticks running, it is gone, as ever.
    ticks(&mut told, &[other()], &[from + 600]);
    let once = told.woken.len();
    ticks(&mut told, &[other()], &[from + 900]);
    assert_eq!(
        (once, emptied(&told)),
        (1, true),
        "one tick that read others and not it forgot it, or two running didn't"
    );
}

#[test]
fn a_day_of_ticks_that_read_no_presence_at_all_forgets_nobody() {
    // A presence folder unlistable for a day: the day a session may go
    // unread was counted on through ticks that couldn't look, so the
    // one a day after the first dropped each spell, wake, turn and
    // hearing, and every idle session was asked anew once it read again.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let last = from + MISSED_AT_MOST + 300;
    ticks(&mut told, &[], &[from, from + MISSED_AT_MOST, last]);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.missed.get("s-1")),
        (1, 1, Some(&last)),
        "a day of ticks that read no presence at all forgot a session, or its day unread \
         didn't begin anew at the last of them"
    );
    // The folder reads again, its own presence still being written:
    // one tick unread among the others drops nothing, the day being
    // counted from the last tick that couldn't look.
    seen(&mut told, &[other()], last + 300);
    assert_eq!(
        (told.woken.len(), told.missed.get("s-1")),
        (1, Some(&last)),
        "the first tick to read a presence again dropped one unread at it alone, or \
         counted its day from that tick"
    );
    // Unread for a day of ticks that could look, it is gone, as ever.
    seen(&mut told, &[other()], last + MISSED_AT_MOST);
    assert!(
        emptied(&told),
        "a session unread for a day since a tick last couldn't look is kept still: {told:?}"
    );
}

#[test]
fn one_tick_unread_a_day_after_a_tick_that_couldnt_look_forgets_nobody() {
    // A tick that read no presence at all, then no tick for a day, the
    // machine asleep: the first tick back, reading the others and not
    // it, found its day ended, counted from the tick that couldn't
    // look, and dropped it whole though no tick had missed it before.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    ticks(&mut told, &[], &[from]);
    let back = from + MISSED_AT_MOST + 300;
    seen(&mut told, &[other()], back);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.unread.get("s-1")),
        (1, 1, Some(&back)),
        "one tick unread, a day after a tick that couldn't look, dropped a session, or \
         didn't count it unread"
    );
    // A tick on that one's heels is no second look, the same presence
    // still being written: it took the day's end all the same.
    seen(&mut told, &[other()], back + ANSWERS_WITHIN - 1);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.unread.get("s-1")),
        (1, 1, Some(&back)),
        "a tick on the first tick back's heels dropped a session, or counted itself a look"
    );
    // Unread at the next tick too, it is gone, as ever.
    seen(&mut told, &[other()], back + 300);
    assert!(
        emptied(&told),
        "unread at the tick after as well, it is kept still: {told:?}"
    );
}

#[test]
fn two_looks_a_stretch_apart_a_day_after_a_tick_that_couldnt_look_end_its_day() {
    // Missed by the first tick back and by one too long after it to be
    // the second running: two looks of their own, its day long ended.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    ticks(&mut told, &[], &[from]);
    let back = from + MISSED_AT_MOST + 300;
    seen(&mut told, &[other()], back);
    seen(&mut told, &[other()], back + ONE_STRETCH + 1);
    assert!(
        emptied(&told),
        "unread at two looks a stretch apart, its day ended, it is kept still: {told:?}"
    );
    assert_eq!(
        told.notes.last().map(String::as_str),
        Some(
            "cadence: what VP50PC heard of session s-1 sitting idle is forgotten: no \
             presence of it was read for a day."
        ),
        "the journal isn't told its day unread is why it was forgotten"
    );
}
