//! What ends the hour of a failure told though no give worked, case
//! by case: a machine let go unasked, whose own hour is forgotten
//! and no other, and the carrier's note kept in mind no longer,
//! which is said as it went and keeps the count of its lines.

use super::super::{Told, carried_line};
use super::one;
use crate::pause::Reached;
use crate::pause::carry::{Carried, Gift, Noted};
use crate::pause::tending::TELL_AGAIN_MS;

/// The note's own line of the stop [`one`] names: that it failed
/// for `why`, or `how` it is kept in mind no longer.
fn of_note(why: Option<&str>, how: Noted) -> Carried {
    Carried {
        machine: String::new(),
        of_note: Some(how),
        ..one(Gift::Stop, why)
    }
}

#[test]
fn a_machine_let_go_has_its_own_hour_forgotten_and_no_other() {
    let mut told = Told::default();
    let why = Some("nowhere (exit status: 255)");
    let asked = |machine: &str, realm: Option<&str>, name: &str| Carried {
        machine: machine.to_owned(),
        realm: realm.map(str::to_owned),
        name: name.to_owned(),
        ..one(Gift::Stop, why)
    };
    let named = one(Gift::Stop, why).name;
    let all = [
        asked("mac", Some("work"), &named),
        asked("mac", None, &named),
        asked("mac", Some("personal"), &named),
        asked("mac", Some("work"), "another"),
        asked("room", Some("work"), &named),
        asked("", None, &named),
        of_note(why, Noted::Unwritten),
    ];
    let first: Vec<bool> = all.iter().map(|one| told.tells(one, 0)).collect();
    let let_go = Reached {
        machine: "mac".to_owned(),
        realm: Some("work".to_owned()),
        asked: false,
    };
    told.forget(&let_go, &named);
    let again: Vec<bool> = all.iter().map(|one| told.tells(one, 1)).collect();
    let nameless = Reached {
        machine: String::new(),
        realm: None,
        asked: false,
    };
    told.forget(&nameless, &named);
    let third: Vec<bool> = all.iter().map(|one| told.tells(one, 2)).collect();
    assert_eq!(
        (first, again, third),
        (
            vec![true; 7],
            vec![true, false, false, false, false, false, false],
            vec![false, false, false, false, false, true, false]
        ),
        "a machine let go in a realm has what was told of that stop failing there \
         forgotten, so the same words are told again; what was told of it in no realm \
         or in another, of another stop, of another machine, of a machine of no name \
         and of the note's own failure is held back still. A machine of no name let go \
         in no realm is forgotten likewise, and the note's own failure, told under the \
         same three names, is held back still"
    );
}

#[test]
fn a_note_kept_in_mind_no_longer_is_said_as_written_or_as_forgotten() {
    let lines = [Noted::Written, Noted::Forgotten].map(|how| {
        let ended = Carried {
            gift: Gift::Removal,
            ..of_note(None, how)
        };
        carried_line(&ended, 0)
    });
    let named = one(Gift::Stop, None).name;
    assert_eq!(
        lines,
        [
            format!(
                "noted what was given or tried of the end of {named} as it stands, so it \
                 is kept in mind no longer"
            ),
            format!(
                "what was given or tried of the end of {named} is kept in mind no longer: \
                 no machine is left to note of it, so no note of it is kept"
            )
        ],
        "a note that took its write is said as noted, and one forgotten with no machine \
         left to name says that no note of it is kept, as is so whether one stood or not"
    );
    assert_eq!(
        carried_line(&of_note(None, Noted::Unwritten), 0),
        format!(
            "<4>couldn't note what was given or tried of the stop {named}: for a reason \
             left unsaid"
        ),
        "a note said as unwritten with no reason given is said as its failure still, \
         and never as written"
    );
}

/// Whether the note's failure at `at` and its write a millisecond on
/// are each told, and whether the hour's lines of its failing are
/// spent as of that write.
fn turn(told: &mut Told, at: u64) -> (bool, bool, bool) {
    let noted = of_note(None, Noted::Written);
    (
        told.tells(&of_note(Some("took no write"), Noted::Unwritten), at),
        told.tells(&noted, at + 1),
        told.spent(&noted),
    )
}

#[test]
fn a_note_that_fails_and_is_noted_by_turns_is_told_four_times_an_hour_of_each() {
    let mut told = Told::default();
    let failed = of_note(Some("took no write"), Noted::Unwritten);
    let noted = of_note(None, Noted::Written);
    let hour = TELL_AGAIN_MS;
    let unprompted = told.tells(&noted, 0);
    let turns = [0, 2, 4, 6, 8].map(|at| turn(&mut told, at));
    let of_failure = told.spent(&failed);
    let edge = [
        (told.tells(&failed, hour - 1), false, false),
        turn(&mut told, hour),
        (told.tells(&failed, hour + 1), false, false),
        (told.tells(&failed, hour + 2), false, false),
    ];
    let long_after = (told.tells(&noted, 2 * hour + 2), told.spent(&noted));
    assert_eq!(
        (unprompted, of_failure, turns, edge, long_after),
        (
            false,
            false,
            [
                (true, true, false),
                (true, true, false),
                (true, true, false),
                (true, true, true),
                (false, false, true)
            ],
            [
                (false, false, false),
                (true, true, true),
                (false, false, false),
                (true, false, false)
            ],
            (true, false)
        ),
        "a note noted with no failure of it told says nothing; one that fails in the \
         same words after each write is told each time, with its write, four times in \
         the hour, the fourth write's line being the one that finds the hour's lines \
         spent, which no line of its failing is, and neither past that. One more is \
         told as the hour of each of the \
         four is out and not before, and a write long after the last failure told is \
         told, with no line of the hour left to count"
    );
}

#[test]
fn a_note_written_an_hour_after_its_failure_was_told_is_said_whatever_failed_between() {
    let mut told = Told::default();
    let hour = TELL_AGAIN_MS;
    let noted = of_note(None, Noted::Written);
    told.tells(&of_note(Some("took no write"), Noted::Unwritten), 0);
    let between = told.tells(&one(Gift::Stop, Some("nowhere")), hour);
    let after = [hour, hour + 1].map(|at| told.tells(&noted, at));
    assert_eq!(
        (between, after),
        (true, [true, false]),
        "a machine's failure told an hour on forgets each line an hour old, yet the \
         note's failure the journal was told of is still said as over, once"
    );
}
