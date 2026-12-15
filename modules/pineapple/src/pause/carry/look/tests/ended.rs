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
fn a_note_said_as_over_under_another_gift_has_no_line_left_to_count() {
    let mut told = Told::default();
    let resumes = |why: Option<&str>, how: Noted| Carried {
        gift: Gift::Resume,
        ..of_note(why, how)
    };
    let failing: Vec<bool> = (0..4)
        .map(|nth| {
            let why = format!("down {nth}");
            told.tells(&of_note(Some(&why), Noted::Unwritten), nth)
        })
        .collect();
    let over = resumes(None, Noted::Written);
    let closed = (told.tells(&over, 4), told.spent(&over));
    let after = [
        told.tells(&of_note(Some("down 0"), Noted::Unwritten), 5),
        told.tells(&resumes(Some("down 0"), Noted::Unwritten), 6),
    ];
    assert_eq!(
        (failing, closed, after),
        (vec![true; 4], (true, false), [true, true]),
        "four lines told of the note failing as the stop's, and its write as the \
         resume's: the line says nothing of lines spent, since the note failing next \
         as the stop's again, which only a count let go tells, or as the resume's, is \
         told"
    );
}

#[test]
fn the_line_that_says_a_notes_lines_are_spent_names_the_gift_they_are_counted_as() {
    let gifts = [
        (
            Gift::Stop,
            "the stop's",
            "the resume's or the end's",
            Gift::Resume,
        ),
        (
            Gift::Resume,
            "the resume's",
            "the stop's or the end's",
            Gift::Removal,
        ),
        (
            Gift::Removal,
            "the end's",
            "the stop's or the resume's",
            Gift::Stop,
        ),
    ];
    for (gift, whose, others, other) in gifts {
        let mut told = Told::default();
        let of = |gift: Gift, why: Option<&str>, how: Noted| Carried {
            gift,
            ..of_note(why, how)
        };
        let over = of(gift, None, Noted::Written);
        let turns = [0, 2, 4, 6].map(|at| {
            let failed = told.tells(&of(gift, Some("took no write"), Noted::Unwritten), at);
            (failed, told.tells(&over, at + 1))
        });
        let line = told.ending(&over, "noted".to_owned());
        let fifth = told.tells(&of(gift, Some("took no write"), Noted::Unwritten), 8);
        let as_another = told.tells(&of(other, Some("took no write"), Noted::Unwritten), 9);
        let again = told.tells(&of(gift, Some("took no write"), Noted::Unwritten), 10);
        assert_eq!(
            (turns, line, fifth, as_another, again),
            (
                [(true, true); 4],
                format!(
                    "<4>noted, though the hour's 4 lines of the note taking no write as \
                     {whose} are spent, so more of it goes untold until the oldest of \
                     them is an hour old or the note takes no write as {others}"
                ),
                false,
                true,
                true
            ),
            "{whose}: each of the four failures and writes is journalled, and the line \
             that ends the fourth says, as a warning, whose lines are spent, so that the \
             note failing next under that gift goes untold is what it promises; its \
             failing under another, each named, is told afresh, and the count let go \
             with it has its failing under the first told again, which is what the \
             line says ends them sooner"
        );
    }
}

#[test]
fn a_note_written_untold_under_another_gift_keeps_the_count_of_its_lines() {
    let mut told = Told::default();
    let failing = of_note(Some("took no write"), Noted::Unwritten);
    let turns = [0, 2, 4, 6].map(|at| {
        let failed = told.tells(&failing, at);
        (failed, told.tells(&of_note(None, Noted::Written), at + 1))
    });
    let fifth = told.tells(&failing, 8);
    let resumes = |how: Noted| Carried {
        gift: Gift::Resume,
        ..of_note(None, how)
    };
    let as_resumed = told.tells(&resumes(Noted::Written), 9);
    let spent = told.spent(&resumes(Noted::Written));
    let after = [
        told.tells(&failing, 10),
        told.tells(&of_note(Some("another reason"), Noted::Unwritten), 11),
    ];
    assert_eq!(
        (turns, fifth, (as_resumed, spent), after),
        ([(true, true); 4], false, (false, false), [false, false]),
        "the hour's four lines of a note failing as the stop's spent, each told \
         with its write, its fifth failure goes untold, and so does its write as \
         the resume's, nothing having been told since it last was: no line of the \
         note as another's lets the count go, and none of the stop's lines is the \
         resume's to say spent, so its failing as the stop's stays untold whatever \
         its words, as the line that said them spent has it"
    );
}

#[test]
fn a_note_forgotten_under_another_gift_is_said_only_where_its_failure_was_told() {
    let failing = of_note(Some("took no write"), Noted::Unwritten);
    let forgotten = Carried {
        gift: Gift::Removal,
        ..of_note(None, Noted::Forgotten)
    };
    let mut spent = Told::default();
    for at in [0, 2, 4, 6] {
        spent.tells(&failing, at);
        spent.tells(&of_note(None, Noted::Written), at + 1);
    }
    let untold = [
        spent.tells(&failing, 8),
        spent.tells(&forgotten, 9),
        spent.tells(&failing, 10),
    ];
    let mut once = Told::default();
    let told = [
        once.tells(&failing, 0),
        once.tells(&forgotten, 1),
        once.tells(&forgotten, 2),
        once.tells(&failing, 3),
    ];
    assert_eq!(
        (untold, told, once.last.len()),
        ([false; 3], [true, true, false, true], 1),
        "a note forgotten as its stop ends, the likeliest end under another gift, is \
         the note kept in mind no longer as one written is: with the hour's four \
         lines spent and its fifth failure untold it is said by no line and the \
         count stands, so the stop's next failure goes untold; with its failure \
         told it is said once, and the count let go has the same words told again"
    );
}

#[test]
fn a_note_said_as_unwritten_with_no_reason_is_rationed_as_its_failure() {
    let mut told = Told::default();
    let unreasoned = of_note(None, Noted::Unwritten);
    let rationed = [0, 1].map(|at| told.tells(&unreasoned, at));
    let others = [2, 3, 4].map(|at| {
        let why = format!("down {at}");
        told.tells(&of_note(Some(&why), Noted::Unwritten), at)
    });
    let unspent = !told.spent(&unreasoned);
    let closed = told.tells(&of_note(None, Noted::Written), 5);
    let contrary = of_note(Some("took no write"), Noted::Written);
    let mut apart = Told::default();
    let as_failure = [0, 1].map(|at| apart.tells(&contrary, at));
    let named = &contrary.name;
    assert_eq!(
        (rationed, others, unspent, closed, as_failure),
        ([true, false], [true; 3], true, true, [true, false]),
        "a note said as unwritten is told as its failure and held back as the same \
         words, reason or none, is no end that finds the hour's four lines spent, and \
         its write after is told; one said as written beside a reason is its failure \
         too"
    );
    assert_eq!(
        carried_line(&contrary, 0),
        format!("<4>couldn't note what was given or tried of the stop {named}: took no write"),
        "and its line reads as its failure"
    );
}

#[test]
fn what_is_held_of_a_note_ended_inside_its_hour_goes_as_that_hour_is_out() {
    let mut told = Told::default();
    let hour = TELL_AGAIN_MS;
    told.tells(&of_note(Some("took no write"), Noted::Unwritten), 0);
    told.tells(&of_note(None, Noted::Written), 1);
    let ended = told.last.len();
    told.read_as_now(hour - 1);
    let within = told.last.len();
    told.read_as_now(hour);
    let out = told.last.len();
    assert_eq!(
        (ended, within, out),
        (1, 1, 0),
        "a note that failed and took its write within the hour keeps the count of its \
         line while the hour lasts, and goes at the look that finds it out, whether \
         or not anything fails then"
    );
}

#[test]
fn what_is_held_of_a_telling_goes_with_its_hour_or_at_its_notes_end() {
    let mut told = Told::default();
    let hour = TELL_AGAIN_MS;
    let far = |name: &str| Carried {
        name: name.to_owned(),
        ..one(Gift::Stop, Some("nowhere"))
    };
    told.tells(&far("first"), 0);
    told.tells(&of_note(Some("took no write"), Noted::Unwritten), 0);
    let both = told.last.len();
    told.read_as_now(hour - 1);
    let within = told.last.len();
    told.read_as_now(hour);
    let an_hour_on = told.last.len();
    told.tells(&of_note(None, Noted::Written), hour + 1);
    let ended = told.last.len();
    assert_eq!(
        (both, within, an_hour_on, ended),
        (2, 2, 1, 0),
        "a machine's telling goes at the look that finds its hour out, whether or \
         not anything fails then, where the note's is held for the line that ends \
         it, and goes once that is told with no line of the hour left to count"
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
        "a look an hour on, at which a machine's failure is told, forgets each line \
         an hour old, yet the note's failure the journal was told of is still said \
         as over, once"
    );
}
