//! What the journal is told of sessions kept whose presence is there
//! and can't be read: the stretch of such ticks as it begins, once a
//! day it lasts, and at each tick that finds one no line has named.

use super::super::told::MISSED_AT_MOST;
use super::gone::{seen_but, seen_but_each, unlisted, woken};
use super::since::hearing;
use super::*;

/// What the journal is told as a stretch of ticks that can't read a
/// kept session's presence begins, one session being kept.
const CANT_READ: &str = "cadence: a presence that is there can't be read for 1 kept in \
     idle.json (s-1), so what is kept of each is left as found while its file stays \
     unreadable.";

#[test]
fn each_stretch_a_kept_presence_cant_be_read_is_said_as_it_begins_and_once_a_day() {
    // The folder lists and no presence in it reads: held and never
    // said, such a mesh went quiet, where a tick that read none once
    // told the journal so, and a file unreadable for good was never
    // named.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    let day = from + MISSED_AT_MOST;
    for now in [from, from + 300, day - 1, day, day + 300] {
        seen_but(&mut told, &[], "s-1", now);
    }
    assert_eq!(
        (
            told.woken.len(),
            told.unread.len(),
            told.missed.len(),
            told.unreadable
        ),
        (1, 0, 0, Some((from, day))),
        "a day of ticks that couldn't read its presence dropped a session, counted it \
         unread, or kept no stretch"
    );
    // A look that finds no file of it ends the stretch, the sessions
    // it named with it, and the next is said as it begins.
    seen(&mut told, &[other()], day + 600);
    let ended = told.unreadable;
    let written = serde_json::to_string(&told).expect("what was kept, written");
    assert!(
        told.unreadable_said.is_empty() && !written.contains("unreadable"),
        "a stretch that ended left the sessions it named, or its key, in idle.json: \
         {written}"
    );
    seen_but(&mut told, &[other()], "s-1", day + 900);
    let since: Vec<&str> = told.notes.iter().skip(said).map(String::as_str).collect();
    assert_eq!(
        (ended, since),
        (
            None,
            vec![
                CANT_READ,
                "cadence: a presence still can't be read for 1 kept in idle.json (s-1), 24 h \
                 after the first tick that couldn't read one, so what is kept of each is \
                 still left as found.",
                CANT_READ
            ]
        ),
        "the journal isn't told of each stretch a kept presence can't be read as it \
         begins and once each day it lasts"
    );
}

#[test]
fn a_presence_gone_unreadable_inside_a_stretch_already_said_is_said_then_and_once() {
    // One file unreadable for good kept the stretch open, and every
    // presence that stopped reading inside it was said at its next
    // day, dated to the first file's tick.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    seen_but(&mut told, &[], "s-1", from);
    told.woken.insert("s-2".into(), woken());
    seen_but_each(&mut told, &[], &["s-1", "s-2"], from + 300);
    // The second is kept no longer, a third is, and then the second
    // is kept again: said once in this stretch, it waits for the day.
    let second = told.woken.remove("s-2").expect("the second's wake");
    told.woken.insert("s-3".into(), woken());
    seen_but_each(&mut told, &[], &["s-1", "s-3"], from + 600);
    told.woken.insert("s-2".into(), second);
    seen_but_each(&mut told, &[], &["s-1", "s-2", "s-3"], from + 900);
    let since: Vec<&str> = told.notes.iter().skip(said).map(String::as_str).collect();
    assert_eq!(
        (told.woken.len(), told.unreadable, since),
        (
            3,
            Some((from, from)),
            vec![
                CANT_READ,
                "cadence: a presence still can't be read for 2 kept in idle.json (s-2, s-1; \
                 1 of them not said before, named first), 0 h after the first tick that \
                 couldn't read one, so what is kept of each is still left as found.",
                "cadence: a presence still can't be read for 2 kept in idle.json (s-3, s-1; \
                 1 of them not said before, named first), 0 h after the first tick that \
                 couldn't read one, so what is kept of each is still left as found."
            ]
        ),
        "a presence that went unreadable beside one already said wasn't said at that \
         tick, the new one first, was said twice in one day of the stretch, or put \
         off the stretch's daily line"
    );
    // The stretch's day comes a day after it began, whatever was said
    // between, and its line begins the list of those said anew: the
    // second, not kept at it, is new to the tick that keeps it again.
    let day = from + MISSED_AT_MOST;
    let before = told.notes.len();
    let again = told.woken.remove("s-2").expect("the second's wake");
    seen_but_each(&mut told, &[], &["s-1", "s-3"], day);
    told.woken.insert("s-2".into(), again);
    seen_but_each(&mut told, &[], &["s-1", "s-2", "s-3"], day + 300);
    seen_but_each(&mut told, &[], &["s-1", "s-2", "s-3"], day + 600);
    let later: Vec<&str> = told.notes.iter().skip(before).map(String::as_str).collect();
    assert_eq!(
        (told.unreadable, later),
        (
            Some((from, day)),
            vec![
                "cadence: a presence still can't be read for 2 kept in idle.json (s-1, s-3), \
                 24 h after the first tick that couldn't read one, so what is kept of each \
                 is still left as found.",
                "cadence: a presence still can't be read for 3 kept in idle.json (s-2, s-1, \
                 s-3; 1 of them not said before, named first), 24 h after the first tick \
                 that couldn't read one, so what is kept of each is still left as found."
            ]
        ),
        "the stretch's daily line didn't come a day after it began, or the sessions \
         said before it weren't forgotten at it"
    );
}

#[test]
fn nine_presences_gone_unreadable_beside_one_said_are_counted_as_nine_and_named_first() {
    // "The first 9 not said before" stood beside eight names: the
    // count is of those not said, the names of those that fit.
    let mut told = Told::default();
    told.woken.insert("a-0".into(), woken());
    let from = NOW + 3600;
    seen_but(&mut told, &[], "a-0", from);
    let mut torn: Vec<String> = (0..9).map(|n| format!("g-{n}")).collect();
    for session in &torn {
        told.woken.insert(session.clone(), woken());
    }
    torn.push("a-0".to_owned());
    let each: Vec<&str> = torn.iter().map(String::as_str).collect();
    let said = told.notes.len();
    seen_but_each(&mut told, &[], &each, from + 300);
    seen_but_each(&mut told, &[], &each, from + 600);
    let since: Vec<&str> = told.notes.iter().skip(said).map(String::as_str).collect();
    assert_eq!(
        since,
        [
            "cadence: a presence still can't be read for 10 kept in idle.json (g-0, g-1, \
             g-2, g-3, g-4, g-5, g-6, g-7 and 2 more; 9 of them not said before, named \
             first), 0 h after the first tick that couldn't read one, so what is kept of \
             each is still left as found."
        ],
        "nine presences gone unreadable beside one said weren't counted as nine, named \
         ahead of it, or were said again at the next tick"
    );
}

#[test]
fn a_stretch_kept_with_no_session_said_is_said_plainly_once_and_calls_none_new() {
    // A list of another shape is read as none (see `names`), and the
    // stretch beside it stands: its first tick called every session
    // held "not said before", the one its last line named among them.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    seen_but(&mut told, &[], "s-1", from);
    told.woken.insert("s-2".into(), woken());
    let kept = serde_json::to_string(&told)
        .expect("what was kept, written")
        .replace(
            r#""unreadable_said":["s-1"]"#,
            r#""unreadable_said":{"s-1":1}"#,
        );
    told = Told::kept(kept.as_bytes());
    let read = (told.lost, told.notes.len(), told.unreadable_said.len());
    seen_but_each(&mut told, &[], &["s-1", "s-2"], from + 300);
    seen_but_each(&mut told, &[], &["s-1", "s-2"], from + 600);
    assert_eq!(
        (read, told.unreadable, told.notes),
        (
            (false, 0, 0),
            Some((from, from)),
            vec![
                "cadence: a presence still can't be read for 2 kept in idle.json (s-1, s-2), \
                 0 h after the first tick that couldn't read one, so what is kept of each \
                 is still left as found."
                    .to_owned()
            ]
        ),
        "a stretch kept with its sessions in another shape wasn't read with none said, \
         called a session new, or was said at two ticks"
    );
}

#[test]
fn a_tick_that_cant_list_the_folder_leaves_an_unreadable_stretch_as_found() {
    // Ended by a tick that couldn't look, the stretch was said as
    // begun again at each tick after one, as often as a folder came
    // and went.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    seen_but(&mut told, &[other()], "s-1", from);
    unlisted(&mut told, &[from + 300]);
    let through = told.unreadable;
    seen_but(&mut told, &[other()], "s-1", from + 600);
    let read = told
        .notes
        .iter()
        .skip(said)
        .filter(|note| note.contains("can't be read"))
        .count();
    assert_eq!(
        (through, told.unreadable, read),
        (Some((from, from)), Some((from, from)), 1),
        "a tick that couldn't list the folder ended the stretch of a presence that \
         can't be read, or the tick after said it anew"
    );
}

#[test]
fn an_unreadable_note_names_eight_plainly_and_counts_the_rest() {
    // The names are another's words: a session id a presence gave,
    // matched by a file's name.
    let mut told = Told::default();
    let mut torn: Vec<String> = (0..9).map(|n| format!("g-{n}")).collect();
    torn.push("g\n9".to_owned());
    for session in &torn {
        told.woken.insert(session.clone(), woken());
    }
    let each: Vec<&str> = torn.iter().map(String::as_str).collect();
    seen_but_each(&mut told, &[], &each, NOW + 300);
    assert_eq!(
        told.notes,
        [
            "cadence: a presence that is there can't be read for 10 kept in idle.json (one \
             named oddly, g-0, g-1, g-2, g-3, g-4, g-5, g-6 and 2 more), so what is kept \
             of each is left as found while its file stays unreadable."
        ],
        "a note of ten unreadable presences didn't count ten, name eight plainly and \
         count two more"
    );
}
