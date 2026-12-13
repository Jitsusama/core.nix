//! What the journal is told of a stop whose own record a look couldn't
//! read, beyond what it leaves unsaid of everything else: its end,
//! its stop's resume, and its name.

use super::held::{failing, fails, told_of};
use super::*;

#[test]
fn a_record_told_unread_has_no_end_said_at_a_look_that_only_didnt_come_to_it() {
    let mut tending = Tending::default();
    tending.lines(&failing(&["stop's record"]), 0);
    // As where the stop's pause went unread in its turn, or was taken
    // away: the look comes to no stop whose record it couldn't read,
    // and its read of the stops left one unread all the same.
    let passed_by = Tended {
        left_unread: true,
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&passed_by, MINUTE),
        Vec::<String>::new(),
        "a look that held nothing back for an unread record, and read no more of the \
         stops than the one before, doesn't say the record reads"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 2 * MINUTE),
        vec!["no stop's own record is left unread".to_owned()],
        "the look whose read of the stops leaves none unread does"
    );
}

#[test]
fn a_look_that_left_a_record_unread_still_says_what_else_is_held_again() {
    let mut tending = Tending::default();
    tending.lines(&failing(&["timers", "stop's record"]), 0);
    // The stop it holds for reads; another's record, or the folder's
    // listing, was left unread, and nothing of this look rests on it.
    let held = Tended {
        left_unread: true,
        ..failing(&[])
    };
    assert_eq!(
        tending.lines(&held, MINUTE),
        vec!["none of agents' timers is left running".to_owned()],
        "a look that left a record unread and held what it came to says that \
         much is held again, and keeps only the unread record's own end back"
    );
    assert_eq!(
        tending.lines(&failing(&[]), 2 * MINUTE),
        vec!["no stop's own record is left unread".to_owned()],
        "which the look that leaves none unread says"
    );
}

#[test]
fn a_stop_whose_record_went_unread_isnt_taken_for_standing_in_what_is_told_of_its_resume() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&stuck("nowhere"), 0).len(),
        1,
        "a resume that couldn't finish is told"
    );
    let unread = Tended {
        unread: vec!["stop-all-1".to_owned()],
        left_unread: true,
        unheld: vec![fails("stop's record")],
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&unread, MINUTE),
        vec![told_of("stop's record", 1)],
        "its stop's record unread at the next look is told"
    );
    assert_eq!(
        tending.lines(&stuck("nowhere"), 2 * MINUTE),
        vec!["no stop's own record is left unread".to_owned()],
        "and the look that reads it, the resume failing as before, says only that: \
         a stop found standing has its resume told again, and one unread wasn't found \
         standing, so the same failure isn't told at every other look"
    );
}

#[test]
fn a_stops_record_unread_with_nothing_kept_says_what_ends_the_wait_either_way() {
    use crate::resume::Missed;
    let why = std::io::Error::other("no");
    let told = crate::pause::standing::unread_unkept;
    let unkept = |missed| told("stop\nall-1", "un\nnamed", missed, true);
    let stands = "; whether it stands is not known, and the look that last read it read \
                  nothing kept of what it pauses here, so no look holds anything for it, \
                  or keeps that afresh, until a look ";
    let by_hand = " its press froze, stopped or refused here stays so until each is let \
                   go by hand";
    let stays = format!(
        "{by_hand}; once it is taken away, a machine named for this stop in the daemon's \
         note of what it gave, kept under carried/ in pineapple's state folder, or in \
         mind where the journal said that took no write, is given its end from here, \
         and what the stop holds on any other machine holds on until its record there \
         is resumed, or dropped where the machine's own node keeps its stops, and any \
         starts the stop itself refused there are let go; nothing read here names \
         those other machines"
    );
    let away = format!(", which undoes nothing here: whatever{stays}");
    let but = |once: &str| {
        format!(
            " undoes nothing here but what a record left unread proves to keep for this \
             stop, which a look undoes {once} unless another stop with something read \
             as kept of what it pauses here stands or is unread: whatever else"
        )
    };
    let own = format!(", which{}{stays}", but("once it reads"));
    let on = "; what the stop holds on a machine the daemon's note of what it gave doesn't \
              name holds on until its record there is resumed, or dropped where the \
              machine's own node keeps its stops, and any starts the stop itself refused \
              there are let go, and nothing read here names such a machine";
    let either = "; what stops paused here wasn't read whole at this look either, and a \
                  record left unread may be this stop's own, so nothing is kept afresh for \
                  it until those read too";
    assert_eq!(
        (
            unkept(Missed::Record(&why)).why,
            unkept(Missed::Folder(&why)).why
        ),
        (
            format!(
                "couldn't read the record of the stop stop all-1, stops/un named.json in \
                 pineapple's state folder: no{stands}reads it, or finds it taken away, \
                 as one that will never read has to be{away}"
            ),
            format!(
                "couldn't list the folder the record of the stop stop all-1 is kept in, \
                 as stops/un named.json in pineapple's state folder: no{stands}lists the \
                 folder, which taking the record away meanwhile doesn't bring about, \
                 though a machine named for this stop in the daemon's note of what it \
                 gave is given its end all the same where the daemon can tell the record \
                 is gone; a record taken away meanwhile undoes nothing here: \
                 whatever{by_hand}{on}"
            )
        ),
        "a record unread and a folder unlisted each say, on one line and by the \
         record's own file, what ends the wait, and promise nothing left as it is \
         or undone for a stop with nothing kept; the way out of a record that \
         will never read says what taking it away leaves as it is, and so does \
         the line of a folder unlisted, where one taken away is found gone later, \
         here and on the machines no note names"
    );
    let unlisted = told("", "un\u{ad}named", Missed::Folder(&why), false).why;
    assert!(
        unlisted.ends_with(&format!(
            "is gone; a record taken away meanwhile{}{by_hand}{on}{either}",
            but("once it reads and the folder lists")
        )),
        "a folder unlisted at a look that didn't read whole what stops paused here \
         says what a record taken away undoes after all, as the record's line \
         does, and that it waits on the folder listing as well: {unlisted}"
    );
    let beside = told("", "un\u{ad}named", Missed::Record(&why), false).why;
    assert_eq!(
        beside,
        format!(
            "couldn't read the record of a stop with no id to go by, stops/un named.json \
             in pineapple's state folder: no{stands}reads it, or finds it taken away, \
             as one that will never read has to be{own}{either}"
        ),
        "a look that didn't read whole what stops paused here says a record left \
         unread may be the stop's own, and that taking the stop's record away \
         undoes such a one once it reads; a stop that gives an empty id is said to have \
         none, and a file name with a character never drawn is said apart from the \
         name without it"
    );
}

#[test]
fn a_stops_record_unread_is_told_on_one_line_whatever_its_stop_is_called() {
    let why = std::io::Error::other("no");
    let unread = crate::pause::standing::unread(
        "stop-all-1\n<0>agents may start",
        crate::resume::Missed::Record(&why),
    );
    assert!(
        unread.why.starts_with(
            "couldn't read the record of the stop stop-all-1 <0>agents may start, \
             stops/stop-all-1--0-agents-may-start.json in pineapple's state folder: no;"
        ) && !unread.why.contains('\n'),
        "a stop's name, as its record here gives it, writes no journal line of its \
         own in what is told of it: {unread:?}"
    );
    let long = crate::pause::standing::unread(
        &"stop-all-1".repeat(500),
        crate::resume::Missed::Record(&why),
    );
    assert!(
        long.why.chars().count() < 2_000,
        "and a name however long is cut where it is named and where its file is: {}",
        long.why.chars().count()
    );
}
