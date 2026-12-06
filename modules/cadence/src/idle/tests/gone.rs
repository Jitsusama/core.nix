//! What is kept of a session no presence is read of: when it is
//! dropped whole, and what a tick that couldn't list the presence
//! folder, or couldn't read one session's presence, leaves as it
//! found it.

use super::super::told::{ANSWERS_WITHIN, MISSED_AT_MOST, ONE_STRETCH};
use super::since::hearing;
use super::*;

/// Why the ticks of `unlisted` couldn't list the presence folder.
const BARRED: &str = "Permission denied (os error 13)";

/// What the ticks at each of `at` keep when none of them can list the
/// presence folder, so each reads no session, having read back what
/// the last kept.
fn unlisted(told: &mut Told, at: &[i64]) {
    for now in at {
        reread(told);
        told.blind.folder = Some(BARRED.to_owned());
        watch(&[], told, *now);
    }
}

/// What a tick at `now` keeps of `sessions` when the presence file of
/// `torn` is there and can't be read.
fn seen_but(told: &mut Told, sessions: &[Quiet], torn: &str, now: i64) {
    seen_but_each(told, sessions, &[torn], now);
}

/// The same, the presence file of each of `torn` there and unreadable.
fn seen_but_each(told: &mut Told, sessions: &[Quiet], torn: &[&str], now: i64) {
    reread(told);
    told.blind
        .sessions
        .extend(torn.iter().copied().map(str::to_owned));
    watch(sessions, told, now);
}

/// A wake, for a session a case keeps beside the one it hears of.
fn woken() -> Woken {
    Woken {
        since: NOW,
        at: NOW,
        next: "x".into(),
        to_quest: None,
    }
}

/// What the journal is told as a stretch of ticks that can't list the
/// presence folder begins, one session being kept.
const CANT_LIST: &str = "cadence: the presence folder can't be listed (Permission denied (os \
     error 13)), so this tick counts none of the 1 kept in idle.json unread. Each is kept \
     while it can't be listed, and its day unread begins anew once it can.";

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
fn a_tick_that_cant_list_the_presence_folder_counts_nobody_unread() {
    // A presence folder that can't be listed reads as every session
    // gone: two such ticks forgot each wake and hearing, and every idle
    // session was asked anew once it read again.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    unlisted(&mut told, &[from, from + 300]);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.unread.len()),
        (1, 1, 0),
        "two ticks that couldn't list the presence folder forgot a session, or counted \
         it unread"
    );
    assert_eq!(
        told.notes[said..],
        [CANT_LIST],
        "the journal isn't told once, with why, that a tick couldn't list the folder"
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
fn a_day_of_ticks_that_cant_list_the_presence_folder_forgets_nobody() {
    // A presence folder unlistable for a day: the day a session may go
    // unread was counted on through ticks that couldn't look, so the
    // one a day after the first dropped each spell, wake, turn and
    // hearing, and every idle session was asked anew once it read again.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let last = from + MISSED_AT_MOST + 300;
    unlisted(&mut told, &[from, from + MISSED_AT_MOST, last]);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.missed.get("s-1")),
        (1, 1, Some(&last)),
        "a day of ticks that couldn't list the folder forgot a session, or its day unread \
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
    // A tick that couldn't list the presence folder, then no tick for
    // a day, the machine asleep: the first tick back, reading the
    // others and not it, found its day ended, counted from the tick
    // that couldn't look, and dropped it whole though no tick had
    // missed it before.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    unlisted(&mut told, &[from]);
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
    unlisted(&mut told, &[from]);
    let back = from + MISSED_AT_MOST + 300;
    seen(&mut told, &[other()], back);
    assert_eq!(
        (
            told.woken.len(),
            told.unread.get("s-1"),
            told.missed.get("s-1")
        ),
        (1, Some(&back), Some(&from)),
        "the first look back dropped it, or lost when its day began"
    );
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

#[test]
fn a_presence_folder_that_lists_and_holds_none_is_a_look_like_any_other() {
    // Any tick that read no session was taken for one that couldn't
    // look: while none read, nothing kept was ever dropped, and each
    // told the journal the folder might be unreadable.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    seen(&mut told, &[], from);
    assert_eq!(
        (
            told.woken.len(),
            told.unread.get("s-1"),
            told.missed.get("s-1"),
            told.notes.len()
        ),
        (1, Some(&from), Some(&from), said),
        "one tick that listed a folder holding no presence dropped a session, didn't \
         count it unread, or told the journal of it"
    );
    seen(&mut told, &[], from + 300);
    assert!(
        emptied(&told),
        "unread at two ticks running that listed the folder, it is kept still: {told:?}"
    );
}

#[test]
fn a_tick_that_reads_no_session_begins_no_day_anew() {
    // A machine of one session whose presence isn't read for a tick,
    // once a day: each such tick began the day anew for every session
    // kept, so one long gone was kept for good.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let apart = ONE_STRETCH + 120;
    for tick in 0..MISSED_AT_MOST / apart {
        let now = from + tick * apart;
        match tick {
            40 => seen(&mut told, &[], now),
            60 => seen_but(&mut told, &[], "s-0", now),
            _ => seen(&mut told, &[other()], now),
        }
    }
    assert_eq!(
        (told.woken.len(), told.missed.get("s-1")),
        (1, Some(&from)),
        "a tick that read no session dropped one inside its day, or began its day anew"
    );
    seen(&mut told, &[other()], from + MISSED_AT_MOST);
    assert!(
        emptied(&told),
        "a session unread for a day, one tick of it reading no session, is kept still: \
         {told:?}"
    );
}

#[test]
fn a_session_whose_own_presence_cant_be_read_is_left_as_it_was_found() {
    // Its file there and unreadable, it was counted unread with the
    // gone, and two such ticks forgot its wake and what was heard.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    seen_but(&mut told, &[other()], "s-1", from);
    seen_but(&mut told, &[other()], "s-1", from + 300);
    assert_eq!(
        (
            told.woken.len(),
            told.heard.len(),
            told.unread.len(),
            told.missed.len(),
            told.notes.len()
        ),
        (1, 1, 0, 0, said + 1),
        "two ticks that couldn't read its own presence forgot a session, counted it \
         unread, or told the journal at neither tick or at both"
    );
    // Missed by a look, then unreadable: what the look counted stands,
    // neither added to nor begun anew.
    seen(&mut told, &[other()], from + 600);
    seen_but(&mut told, &[other()], "s-1", from + 900);
    assert_eq!(
        (
            told.woken.len(),
            told.unread.get("s-1"),
            told.missed.get("s-1")
        ),
        (1, Some(&(from + 600)), Some(&(from + 600))),
        "a tick that couldn't read its presence dropped it, or moved what a look counted"
    );
    // Another's unreadable file spares nobody else.
    seen_but(&mut told, &[other()], "s-2", from + 1200);
    assert!(
        emptied(&told),
        "a second look missed it while another's presence couldn't be read, and it is \
         kept still: {told:?}"
    );
}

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
    // A look that finds no file of it ends the stretch, and the next
    // is said as it begins.
    seen(&mut told, &[other()], day + 600);
    let ended = told.unreadable;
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
            Some((from, from + 600)),
            vec![
                CANT_READ,
                "cadence: a presence still can't be read for 2 kept in idle.json (s-2, s-1; \
                 the first 1 not said before), 0 h after the first tick that couldn't read \
                 one, so what is kept of each is still left as found.",
                "cadence: a presence still can't be read for 2 kept in idle.json (s-3, s-1; \
                 the first 1 not said before), 0 h after the first tick that couldn't read \
                 one, so what is kept of each is still left as found."
            ]
        ),
        "a presence that went unreadable beside one already said wasn't said at that \
         tick, the new one first, or was said twice in one day of the stretch"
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

#[test]
fn a_listing_cut_short_beside_sessions_it_read_counts_nobody_unread() {
    // The listing failed part-way, having read another session: judged
    // blind only where it read none, such a tick counted the rest
    // unread, and two running forgot them.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    for now in [from, from + 300] {
        reread(&mut told);
        told.blind.folder = Some(BARRED.to_owned());
        watch(&[other()], &mut told, now);
    }
    assert_eq!(
        (
            told.woken.len(),
            told.unread.len(),
            told.missed.get("s-1"),
            told.notes.len() - said
        ),
        (1, 0, Some(&(from + 300)), 1),
        "two listings cut short beside a session they read forgot one they didn't \
         reach, counted it unread, or said the stretch at neither or at both"
    );
}

#[test]
fn a_stretch_met_with_the_clock_set_back_begins_anew_at_that_tick() {
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    unlisted(&mut told, &[from, from - 7200]);
    let since: Vec<&str> = told.notes.iter().skip(said).map(String::as_str).collect();
    assert_eq!(
        (told.unlisted, since),
        (Some((from - 7200, from - 7200)), vec![CANT_LIST, CANT_LIST]),
        "a stretch kept from a moment ahead of the clock was dated ahead, said as \
         still lasting, or withheld"
    );
}

#[test]
fn each_stretch_the_folder_cant_be_listed_is_said_as_it_begins_and_once_a_day() {
    // With nothing kept there is nothing to say.
    let mut told = Told::default();
    unlisted(&mut told, &[NOW]);
    assert_eq!(
        (told.notes.len(), told.unlisted),
        (0, None),
        "a tick that couldn't list the folder, keeping nothing, told the journal"
    );
    // Said only at a tick that found a session it hadn't missed yet, a
    // folder lost just after each one kept went unread once was never
    // said, nor was a second stretch, nor one that lasted.
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    seen(&mut told, &[other()], from);
    let said = told.notes.len();
    let lost = from + 300;
    unlisted(&mut told, &[lost, lost + 300, lost + MISSED_AT_MOST - 1]);
    assert_eq!(
        (told.notes.len() - said, told.unlisted),
        (1, Some((lost, lost))),
        "a stretch that began was said at no tick, or at more than its first"
    );
    unlisted(
        &mut told,
        &[lost + MISSED_AT_MOST, lost + MISSED_AT_MOST + 300],
    );
    let back = lost + MISSED_AT_MOST + 600;
    seen(&mut told, &[other()], back);
    assert_eq!(
        (told.woken.len(), told.unlisted),
        (1, None),
        "the first tick to list the folder again dropped a session, or kept the stretch"
    );
    unlisted(&mut told, &[back + 300]);
    let since: Vec<&str> = told.notes.iter().skip(said).map(String::as_str).collect();
    assert_eq!(
        since,
        [
            CANT_LIST,
            "cadence: the presence folder still can't be listed (Permission denied (os \
             error 13)), 24 h after the first tick that couldn't, so none of the 1 kept in \
             idle.json is counted unread.",
            CANT_LIST
        ],
        "the journal isn't told of each stretch as it begins and once each day it lasts"
    );
}

#[test]
fn a_count_kept_in_another_shape_is_left_out_and_empties_nothing_beside_it() {
    let odd = Told::kept(
        br#"{"woken": {"s-9": {"since": 1, "at": 2, "next": "x"}}, "unlisted": "soon",
            "unreadable": "soon", "unreadable_said": {"s-9": 4},
            "missed": {"s-1": "x", "s-2": 7}, "unread": [3]}"#,
    );
    assert_eq!(
        (
            odd.woken.len(),
            (odd.unlisted, odd.unreadable, odd.unreadable_said.len()),
            odd.missed,
            odd.unread.len(),
            odd.lost,
            odd.notes.len()
        ),
        (
            1,
            (None, None, 0),
            BTreeMap::from([("s-2".to_owned(), 7)]),
            0,
            false,
            0
        ),
        "a stretch or a count of another shape emptied what is kept beside it, took a \
         whole entry with it, or was said lost"
    );
    // A moment at the far end of what a number holds, as a hand may
    // write one: how long since is counted without overflow, by a
    // look and by a tick that can't.
    let far = serde_json::json!({
        "woken": {"s-1": {"since": 1, "at": 2, "next": "x"}},
        "unread": {"s-1": i64::MIN},
        "missed": {"s-1": i64::MIN},
        "unlisted": [i64::MIN, i64::MIN],
    })
    .to_string();
    let mut told = Told::kept(far.as_bytes());
    watch(&[other()], &mut told, NOW);
    assert!(
        emptied(&told),
        "one unread since the far end of a number is kept still: {told:?}"
    );
    let mut told = Told::kept(far.as_bytes());
    told.blind.folder = Some(BARRED.to_owned());
    watch(&[], &mut told, NOW);
    assert_eq!(
        (told.woken.len(), told.unlisted),
        (1, Some((i64::MIN, NOW))),
        "a tick that couldn't list the folder lost a session, or when the stretch began"
    );
}

#[test]
fn a_note_names_eight_sessions_and_counts_the_rest_and_cuts_a_long_why() {
    let mut told = Told::default();
    for n in 0..10 {
        told.woken.insert(format!("g-{n}"), woken());
    }
    seen(&mut told, &[other()], NOW + 300);
    seen(&mut told, &[other()], NOW + 600);
    assert_eq!(
        told.notes,
        [
            "cadence: the wake of each of these is forgotten, its presence unread: g-0, g-1, \
          g-2, g-3, g-4, g-5, g-6, g-7 and 2 more. One read again is asked anew."
        ],
        "a note of ten sessions gone didn't name eight and count two more"
    );
    // Why the folder couldn't be listed, and why idle.json couldn't
    // be read, are another's words: two hundred characters of them.
    let mut told = Told::default();
    told.woken.insert("g-0".into(), woken());
    told.blind.folder = Some("x".repeat(300));
    watch(&[], &mut told, NOW);
    let unread = Told::kept(format!("{{\"spells\": \"{}\"}}", "y".repeat(300)).as_bytes());
    let said = |note: Option<&String>, opens: &str, closes: &str| {
        let why = note?.strip_prefix(opens)?.split_once(closes)?.0;
        Some(why.chars().count())
    };
    assert_eq!(
        (
            said(
                told.notes.first(),
                "cadence: the presence folder can't be listed (",
                "), so this tick counts none of the 1 kept"
            ),
            said(
                unread.notes.first(),
                "cadence: idle.json can't be read (",
                "), so each spell told"
            ),
        ),
        (Some(200), Some(200)),
        "a why of three hundred characters wasn't said in its first two hundred"
    );
}

#[test]
fn two_looks_a_day_apart_with_no_tick_between_end_its_day() {
    // The day is a day by the clock: a machine asleep between two
    // looks that both miss a session has missed it for a day.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    seen(&mut told, &[other()], from);
    seen(&mut told, &[other()], from + MISSED_AT_MOST - 1);
    assert_eq!(
        (told.woken.len(), told.missed.get("s-1")),
        (1, Some(&from)),
        "two looks a second short of a day apart dropped it, or lost when it was missed"
    );
    // Read again, it is counted unread and missed no longer.
    let read = [other(), stepped_from(NOW - IDLE_FOR)];
    seen(&mut told, &read, from + MISSED_AT_MOST + 300);
    assert_eq!(
        (told.woken.len(), told.unread.len(), told.missed.len()),
        (1, 0, 0),
        "one read again lost its wake, or is counted unread or missed still"
    );
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    seen(&mut told, &[other()], from);
    seen(&mut told, &[other()], from + MISSED_AT_MOST);
    assert!(
        emptied(&told),
        "missed by two looks a day apart, it is kept still: {told:?}"
    );
}

#[test]
fn a_clock_set_back_counts_a_look_anew_and_drops_nobody() {
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    seen(&mut told, &[other()], from);
    // A look dated before the first to miss it: both counts begin at
    // it, where the day was measured from a moment still ahead.
    let behind = from - 7200;
    seen(&mut told, &[other()], behind);
    assert_eq!(
        (
            told.woken.len(),
            told.unread.get("s-1"),
            told.missed.get("s-1")
        ),
        (1, Some(&behind), Some(&behind)),
        "a look with the clock set back dropped a session, or kept a count dated ahead"
    );
    // A tick that can't list the folder, dated earlier still: what the
    // look counted stands, and the day begins at this tick.
    unlisted(&mut told, &[behind - 600]);
    assert_eq!(
        (
            told.woken.len(),
            told.unread.get("s-1"),
            told.missed.get("s-1")
        ),
        (1, Some(&behind), Some(&(behind - 600))),
        "a tick that couldn't look, its clock set back, dropped a session or moved its \
         count"
    );
}
