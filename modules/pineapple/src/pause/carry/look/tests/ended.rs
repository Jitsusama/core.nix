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
    assert_eq!(
        (first, again),
        (
            vec![true; 7],
            vec![true, false, false, false, false, false, false]
        ),
        "a machine let go in a realm has what was told of that stop failing there \
         forgotten, so the same words are told again; what was told of it in no realm \
         or in another, of another stop, of another machine, of a machine of no name \
         and of the note's own failure is held back still"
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
                 no machine is left to note of it, so nothing was written"
            )
        ],
        "a note that took its write is said as noted, and one forgotten with no machine \
         left to name says that nothing was written"
    );
}

#[test]
fn a_note_that_fails_and_is_noted_by_turns_is_told_four_times_an_hour_of_each() {
    let mut told = Told::default();
    let failed = of_note(Some("took no write"), Noted::Unwritten);
    let noted = of_note(None, Noted::Written);
    let unprompted = told.tells(&noted, 0);
    let turns: Vec<(bool, bool)> = (0..6)
        .map(|nth| {
            (
                told.tells(&failed, 2 * nth),
                told.tells(&noted, 2 * nth + 1),
            )
        })
        .collect();
    let an_hour_on = (
        told.tells(&failed, TELL_AGAIN_MS + 6),
        told.tells(&noted, TELL_AGAIN_MS + 7),
    );
    let mut each = vec![(true, true); 4];
    each.extend([(false, false); 2]);
    assert_eq!(
        (unprompted, turns, an_hour_on),
        (false, each, (true, true)),
        "a note noted with no failure of it told says nothing; one that fails in the \
         same words after each write is told each time, with its write, four times in \
         the hour, and neither past that until the hour of the first is out"
    );
}
