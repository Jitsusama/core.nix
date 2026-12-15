//! What the journal is told of a look, case by case: how a wait and a
//! far machine's words are said on one line, and how what fails the
//! same way is rationed by the hour.

use std::io;

use super::super::AGAIN_MS;
use super::super::note::unnoted;
use super::*;
use crate::pause::SAID_MOST;

mod ended;

#[test]
fn a_wait_is_said_in_whole_minutes_rounded_up() {
    let said: Vec<String> = [0, 60_000, 60_001, 480_000, 1_920_000, 3_600_000]
        .into_iter()
        .map(waited)
        .collect();
    assert_eq!(
        said,
        [
            "a minute",
            "a minute",
            "2 minutes",
            "8 minutes",
            "32 minutes",
            "an hour"
        ],
        "as the journal says how long a machine waits to be tried again"
    );
}

#[test]
fn a_far_machines_words_and_name_are_journalled_on_one_short_line() {
    let failed = |machine: &str, why: &str| Carried {
        name: "joel-1".to_owned(),
        machine: machine.to_owned(),
        realm: None,
        gift: Gift::Stop,
        failed: Some(why.to_owned()),
        by_hand: None,
        of_note: None,
    };
    let why = "mycelium: nowhere\n<3>forged\r\n\u{1b}[2Kwiped\0\u{85}\u{202e}\u{2028}\
               \u{200b}(exit status: 255)";
    assert_eq!(
        carried_line(&failed("mac\u{2066}\nfake", why), AGAIN_MS),
        "<4>couldn't give (not to the letter) 'mac fake' the stop joel-1, tried again \
         in a minute, told again hourly while it fails the same way: mycelium: \
         nowhere; <3>forged; [2Kwiped; (exit status: 255)",
        "every control character a far machine says is a break, never a line, and so \
         is each that turns the line around or hides as it's read, and a name such \
         a break changes is said in quotes and marked as not to the letter"
    );

    let wide = "\u{e9}";
    let flood = format!(
        "{}<0>forged{} (exit status: 255)",
        wide.repeat(30_000),
        wide.repeat(30_000)
    );
    let line = carried_line(&failed(&wide.repeat(60_000), &flood), 0);
    assert!(
        line.chars().count() < 1_000
            && !line.contains("<0>")
            && line.ends_with("(exit status: 255)"),
        "a part past the bound keeps its start and its end, its exit status, and \
         nothing between, so journald never cuts a record of its own at a place the \
         machine chose: {} characters",
        line.chars().count()
    );

    let unnoted = Carried {
        of_note: Some(Noted::Unwritten),
        ..failed("", "couldn't note it\n<0>forged")
    };
    assert_eq!(
        carried_line(&unnoted, 0),
        "<4>couldn't note what was given or tried of the stop joel-1: couldn't note it; <0>forged",
        "a give that couldn't be noted here is one line too"
    );

    let given = Carried {
        failed: None,
        ..failed("x\n<3>forged", "")
    };
    assert_eq!(
        carried_line(&given, 0),
        "gave (not to the letter) 'x <3>forged' the stop joel-1",
        "a machine's name is one line though it took what it was given, in quotes \
         and marked, so none of it reads as the line's own words"
    );

    let in_realm = Carried {
        realm: Some("work\n<3>forged".to_owned()),
        ..given
    };
    assert_eq!(
        carried_line(&in_realm, 0),
        "gave (not to the letter) 'x <3>forged' (in (not to the letter) 'work <3>forged') \
         the stop joel-1",
        "and the realm it was asked in is said after its name, on the same line, \
         as a name is"
    );

    let passing = Carried {
        machine: "  room   (in work) ".to_owned(),
        realm: Some("personal".to_owned()),
        ..in_realm
    };
    assert_eq!(
        carried_line(&passing, 0),
        "gave (not to the letter) 'room (in work)' (in personal) the stop joel-1",
        "a machine that calls itself by a realm's brackets is said in quotes, each \
         run of its blanks closed to one and none at its ends, and marked as shown \
         other than it is, so it can't pass for a machine asked in that realm, \
         ahead of the one it was asked in"
    );

    let broken = Carried {
        name: "joel\n<3>1".to_owned(),
        machine: "room".to_owned(),
        ..passing
    };
    assert_eq!(
        carried_line(&broken, 0),
        "gave room (in personal) the stop joel <3>1",
        "and a stop's name is made plain on the one line where the line names no \
         words to type, as it comes otherwise"
    );
}

#[test]
fn a_refused_resume_marks_a_name_that_isnt_whole_ahead_of_its_drop() {
    let marked = "(perhaps not to the letter) 'r\u{e9}sum\u{e9}'";
    let drop = format!("a person ends it by a drop, the machine being {marked}");
    let refused = Carried {
        name: "joel-1".to_owned(),
        machine: "r\u{e9}sum\u{e9}".to_owned(),
        realm: None,
        gift: Gift::Resume,
        failed: Some("no (exit status: 65)".to_owned()),
        by_hand: Some(drop.clone()),
        of_note: None,
    };
    assert_eq!(
        carried_line(&refused, AGAIN_MS),
        format!(
            "<4>couldn't give {marked} the resume of joel-1, tried again in a minute, \
             told again hourly while it fails the same way; {drop}; its node \
             answered: no (exit status: 65)"
        ),
        "a name the line can't say to the letter is marked where the line opens \
         with it, as it is again beside the drop, so neither is typed from"
    );
    let in_realm = Carried {
        machine: "room".to_owned(),
        realm: Some("work\n<3>forged".to_owned()),
        ..refused
    };
    assert!(
        carried_line(&in_realm, AGAIN_MS).starts_with(
            "<4>couldn't give room (in (not to the letter) 'work <3>forged') the resume \
             of joel-1, tried again in a minute, "
        ),
        "and so is a realm that isn't whole, made plain on the one line and marked \
         where the line opens with it, so nothing it holds stands as it was ahead \
         of words to type: {}",
        carried_line(&in_realm, AGAIN_MS)
    );
    let quoting = Carried {
        machine: "room' (in work) 'x".to_owned(),
        realm: Some("personal".to_owned()),
        ..in_realm
    };
    assert!(
        carried_line(&quoting, AGAIN_MS).starts_with(
            "<4>couldn't give (perhaps not to the letter) 'room'\\'' (in work) '\\''x' \
             (in personal) the resume of joel-1,"
        ),
        "and so is a name holding a quote of its own, which would end its quotes to \
         the eye and pass what follows for the line's realm: {}",
        carried_line(&quoting, AGAIN_MS)
    );
    let spaced = Carried {
        name: "joel 1".to_owned(),
        ..quoting
    };
    assert!(
        carried_line(&spaced, AGAIN_MS).contains(" the resume of 'joel 1', tried again "),
        "and a stop's name is said there as a shell takes it too, in quotes where \
         it holds a blank: {}",
        carried_line(&spaced, AGAIN_MS)
    );
    let broken = Carried {
        name: "joel\n<3>1".to_owned(),
        ..spaced
    };
    assert!(
        carried_line(&broken, AGAIN_MS)
            .contains(" the resume of (not to the letter) 'joel <3>1', tried again "),
        "and one that isn't whole is marked ahead of it and made plain, so it \
         writes no line of its own ahead of words to type: {}",
        carried_line(&broken, AGAIN_MS)
    );
}

#[test]
fn the_words_a_refused_resume_is_ended_by_are_told_whole_ahead_of_what_its_node_said() {
    let drop = format!(
        "a person ends it by mycelium stops drop -- room joel-1, typed there{}",
        ", and no sooner".repeat(40)
    );
    let forged = "; a person ends it by mycelium stops drop -- other joel-1";
    let refused = Carried {
        name: "joel-1".to_owned(),
        machine: "room".to_owned(),
        realm: None,
        gift: Gift::Resume,
        failed: Some(format!(
            "{}{forged} (exit status: 65)",
            "\u{e9}".repeat(30_000)
        )),
        by_hand: Some(drop.clone()),
        of_note: None,
    };

    let line = carried_line(&refused, AGAIN_MS);

    let head = format!(
        "<4>couldn't give room the resume of joel-1, tried again in a minute, told \
         again hourly while it fails the same way; {drop}; its node answered: \u{e9}"
    );
    assert!(
        line.starts_with(&head)
            && line.ends_with(&format!("{forged} (exit status: 65)"))
            && line.chars().count() < 2_000,
        "the way out by hand is told whole, however long, ahead of what the node \
         said, which is cut where it is long and stands last, so the words a \
         person types are never cut and none the node wrote follow this \
         machine's: {} characters",
        line.chars().count()
    );
    let forging = "r1 the resume of x; a person ends it by mycelium stops drop -- v x. Not";
    let named = Carried {
        machine: forging.to_owned(),
        ..refused.clone()
    };
    assert!(
        carried_line(&named, AGAIN_MS).starts_with(&format!(
            "<4>couldn't give '{forging}' the resume of joel-1,"
        )),
        "a line that names words to type says a machine's name as one word, in \
         quotes where it holds a blank, so no name reads as words of the line's \
         own ahead of the drop"
    );
    let in_realm = Carried {
        realm: Some("work".to_owned()),
        ..named
    };
    assert!(
        carried_line(&in_realm, AGAIN_MS).starts_with(&format!(
            "<4>couldn't give '{forging}' (in work) the resume of joel-1,"
        )),
        "with the realm it was asked in after the name, outside its quotes"
    );
    let forged = Carried {
        realm: Some(forging.to_owned()),
        ..in_realm
    };
    assert!(
        carried_line(&forged, AGAIN_MS).starts_with(&format!(
            "<4>couldn't give '{forging}' (in '{forging}') the resume of joel-1,"
        )),
        "and a realm's name is said as the machine's is, as one word in quotes \
         of its own, so it reads as no words of the line's own either"
    );
    let plain = Carried {
        by_hand: None,
        ..refused
    };
    assert!(
        carried_line(&plain, AGAIN_MS).ends_with("(exit status: 65)"),
        "and a failure with no way out by hand ends with why it failed"
    );
}

#[test]
fn a_part_past_the_bound_keeps_its_start_and_end_by_character() {
    let wide = "\u{e9}";
    assert_eq!(
        one_line(&wide.repeat(SAID_MOST), " "),
        wide.repeat(SAID_MOST),
        "a part at the bound is kept whole"
    );
    assert_eq!(
        one_line(&wide.repeat(SAID_MOST + 1), " "),
        format!("{} ... {}", wide.repeat(300), wide.repeat(100)),
        "one past it is cut between characters, never inside one"
    );
}

/// What giving `gift` of the stop `joel-1` to a machine gone came to,
/// failing for `why` where there is one.
fn one(gift: Gift, why: Option<&str>) -> Carried {
    Carried {
        name: "joel-1".to_owned(),
        machine: "gone".to_owned(),
        realm: None,
        gift,
        failed: why.map(str::to_owned),
        by_hand: None,
        of_note: None,
    }
}

#[test]
fn a_failure_that_lasts_is_told_once_an_hour_and_each_change_at_once() {
    let mut told = Told::default();
    let nowhere = one(Gift::Stop, Some("nowhere (exit status: 255)"));
    assert!(told.tells(&nowhere, 0), "a failure is told");
    assert!(!told.tells(&nowhere, 1), "and not again at once");
    assert!(
        told.tells(&one(Gift::Stop, None), 2),
        "a give that worked is told"
    );
    assert!(
        told.tells(&nowhere, 3),
        "and the same failure after it is told afresh, since the machine took it between"
    );
    assert!(
        told.tells(
            &Carried {
                name: "joel-2".to_owned(),
                ..nowhere.clone()
            },
            4
        ),
        "another stop failing the same way on the same machine is told too"
    );
    let in_realm = Carried {
        realm: Some("work".to_owned()),
        ..nowhere.clone()
    };
    assert!(
        told.tells(&in_realm, 5),
        "and so is the same name failing the same way in a realm, which may be \
         another machine"
    );
    assert!(
        told.tells(&one(Gift::Stop, None), 6) && !told.tells(&in_realm, 7),
        "which a give the name took in no realm doesn't start afresh"
    );
}

#[test]
fn a_name_asked_in_two_realms_is_rationed_in_each_apart() {
    let mut told = Told::default();
    let asked = |realm: &str, why: Option<&str>| Carried {
        realm: Some(realm.to_owned()),
        ..one(Gift::Stop, why)
    };
    let why = Some("nowhere (exit status: 255)");
    let (work, personal) = (asked("work", why), asked("personal", why));
    assert!(
        told.tells(&work, 1) && told.tells(&personal, 2) && !told.tells(&work, 3),
        "the same failure of one name is told once in each realm it is asked in"
    );
    assert!(
        told.tells(&asked("personal", None), 4) && !told.tells(&work, 5),
        "a give the name takes in one realm leaves its failure in the other held"
    );
    assert!(
        told.tells(&personal, 6) && told.tells(&asked("work", None), 7) && told.tells(&work, 8),
        "and starts its own realm afresh, as one taken in the other then does there"
    );
}

#[test]
fn words_that_change_at_every_try_are_told_a_few_times_an_hour() {
    let mut told = Told::default();
    let stop = |why: &str| one(Gift::Stop, Some(why));
    let (hung, nowhere) = (
        stop("no answer in 30 s"),
        stop("nowhere (exit status: 255)"),
    );
    let flipping: Vec<bool> = (0..6)
        .map(|minute| {
            let which = if minute % 2 == 0 { &hung } else { &nowhere };
            told.tells(which, minute * 60_000)
        })
        .collect();
    assert_eq!(
        flipping,
        [true, true, false, false, false, false],
        "a machine that hangs one try and refuses the next is told each way once"
    );

    let mut told = Told::default();
    let counting: Vec<bool> = (0..6)
        .map(|minute| told.tells(&stop(&format!("try {minute} failed")), minute * 60_000))
        .collect();
    assert_eq!(
        counting,
        [true, true, true, true, false, false],
        "words that count each try are told {TELLS_AN_HOUR} times within the hour"
    );
    assert!(
        told.tells(&stop("try 60 failed"), TELL_AGAIN_MS),
        "and again once the hour is out"
    );

    let mut told = Told::default();
    let tail = "x".repeat(1_000);
    assert!(
        told.tells(&stop(&format!("a{tail}")), 0),
        "a long failure is told the first time"
    );
    let mut cut_away = tail.clone();
    cut_away.replace_range(500..501, "y");
    assert!(
        !told.tells(&stop(&format!("a{cut_away}")), 1),
        "words that differ only where the line cuts them read the same, so aren't told"
    );

    let mut told = Told::default();
    let full = unnoted("joel-1", Gift::Stop, &io::Error::from_raw_os_error(28));
    assert!(
        told.tells(&full, 0),
        "a give that couldn't be noted is told"
    );
    assert!(
        !told.tells(&full, 5_000),
        "and not again at the next look while the state folder stays full"
    );
}

#[test]
fn a_failure_told_while_the_clock_ran_ahead_is_told_again_an_hour_from_now() {
    let nowhere = one(Gift::Stop, Some("nowhere (exit status: 255)"));

    // A telling alone reads the line as now, should the look's own
    // reading ever be lost.
    let mut told = Told::default();
    assert!(
        told.tells(&nowhere, 3 * TELL_AGAIN_MS),
        "a failure is told while the clock reads three hours ahead"
    );
    assert!(
        !told.tells(&nowhere, 5_000),
        "it isn't told again in the first try after the step"
    );
    assert!(
        told.tells(&nowhere, 5_000 + TELL_AGAIN_MS),
        "a try after the step reads it as told then, so it is told again an hour on, \
         not once the clock passes four hours"
    );

    // A look alone, with no try between, reads it as now too, so a
    // resume backed off to the hour is told at its next try.
    let mut told = Told::default();
    told.tells(&nowhere, 3 * TELL_AGAIN_MS);
    told.read_as_now(5_000);
    assert!(
        !told.tells(&nowhere, 5_000 + TELL_AGAIN_MS - 1),
        "it isn't told again within the hour from the look after the step"
    );
    assert!(
        told.tells(&nowhere, 5_000 + TELL_AGAIN_MS),
        "the look after the step reads it as told then, so it is told again an hour \
         from the look, not an hour from its next try"
    );
}

#[test]
fn a_failure_told_hourly_starts_afresh_with_a_new_gift() {
    let mut told = Told::default();
    let nowhere = one(Gift::Stop, Some("nowhere (exit status: 255)"));
    let minutes: Vec<u64> = (0..=120).map(|minute| minute * 60_000).collect();
    let tellings: Vec<u64> = minutes
        .iter()
        .copied()
        .filter(|at| told.tells(&nowhere, *at))
        .collect();
    assert_eq!(
        tellings,
        [0, TELL_AGAIN_MS, 2 * TELL_AGAIN_MS],
        "a stop a gone machine fails each minute is told once an hour"
    );

    let at = 2 * TELL_AGAIN_MS + 60_000;
    assert!(
        told.tells(&one(Gift::Stop, Some("no answer in 30 s")), at),
        "new words are told at once"
    );
    assert!(
        told.tells(&one(Gift::Resume, Some("no answer in 30 s")), at),
        "and so is a new gift"
    );
    assert!(
        told.tells(&one(Gift::Stop, None), at),
        "a give that worked is told"
    );
    assert!(
        told.tells(&nowhere, at + 1),
        "and a failure after it is told afresh"
    );
}

#[test]
fn a_realms_listing_is_told_in_at_most_four_wordings_an_hour() {
    let mut unlisted = Unlisted::default();
    let mut told = |why: &str, at: u64| {
        unlisted
            .tells(&[format!("couldn't list the sessions in a: {why}")], at)
            .len()
    };
    assert_eq!(
        [
            told("down 1", 0),
            told("down 1", 1),
            told("down 2", 2),
            told("down 1", 3)
        ],
        [1, 0, 1, 0],
        "words told within the hour aren't told again, though others came between"
    );
    assert_eq!(
        [told("down 3", 4), told("down 4", 5), told("down 5", 6)],
        [1, 1, 0],
        "a fifth wording within the hour is held"
    );
    assert_eq!(
        [
            told("down 5", TELL_AGAIN_MS - 1),
            told("down 5", TELL_AGAIN_MS)
        ],
        [0, 1],
        "until an hour from the first, when it is told"
    );
    let line = unlisted.tells(&[in_realm("a", "down 6")], TELL_AGAIN_MS + 2);
    assert!(
        line.len() == 1 && line[0].contains("line 4 of at most 4 in the last hour"),
        "once four are spent, each line told as the oldest ages out is again the fourth \
         in its last hour: {line:?}"
    );
}

#[test]
fn a_look_a_realm_doesnt_fail_in_lets_its_words_be_told_again_within_its_four() {
    let mut unlisted = Unlisted::default();
    let a = |why: &str| in_realm("a", why);
    let b = |why: &str| in_realm("b", why);
    let mut told = |listing: &[String], at: u64| unlisted.tells(listing, at).len();
    assert_eq!(
        [
            told(&[a("down")], 0),
            told(&[a("down")], 1),
            told(&[], 2),
            told(&[a("down")], 3)
        ],
        [1, 0, 0, 1],
        "the same words after a look that didn't fail are told again"
    );
    assert_eq!(
        [
            told(&[b("down")], 4),
            told(&[a("down")], 5),
            told(&[a("down")], 6)
        ],
        [1, 1, 0],
        "a look where only another realm fails is one this realm didn't fail in"
    );
    assert_eq!(
        [
            told(&[], 7),
            told(&[a("down")], 8),
            told(&[], 9),
            told(&[a("down")], 10)
        ],
        [0, 1, 0, 0],
        "but a realm failing and listing by turns is told four times within the hour"
    );
}

/// Why the sessions in `realm` couldn't be listed, as reach words it.
fn in_realm(realm: &str, why: &str) -> String {
    format!("couldn't list the sessions in {realm}: {why}")
}

#[test]
fn a_realm_failing_throughout_stays_held_while_another_comes_and_goes() {
    let mut unlisted = Unlisted::default();
    let both = [in_realm("a", "down"), in_realm("b", "down")];
    let first = unlisted.tells(&both, 0).len();
    let only_b = unlisted.tells(&both[1..], 1).len();
    let again = unlisted.tells(&both, 2);
    assert!(
        first == 2
            && only_b == 0
            && again.len() == 1
            && again[0].contains("line 2 of at most 4")
            && again[0].ends_with(&in_realm("a", "down")),
        "a look where only b fails lets a be told again, as its second, but not b, which \
         failed throughout: {first} {only_b} {again:?}"
    );
}

#[test]
fn a_machine_of_no_name_is_said_as_one_that_failed_and_never_as_a_give_unnoted() {
    let nameless = Carried {
        machine: String::new(),
        ..one(Gift::Stop, Some("no link"))
    };
    let in_realm = Carried {
        realm: Some("work".to_owned()),
        ..nameless.clone()
    };
    let who = "a machine with no usable name";
    let tail = "the stop joel-1, tried again in a minute, told again hourly while it fails \
                the same way: no link";
    assert_eq!(
        [&nameless, &in_realm].map(|one| carried_line(one, AGAIN_MS)),
        [
            format!("<4>couldn't give {who} {tail}"),
            format!("<4>couldn't give {who} (in work) {tail}"),
        ],
        "a machine of no name, asked in a realm or in none, is a machine that \
         failed, and is said as one in words: not as a give that took and couldn't \
         be noted, nor as nothing between two blanks"
    );
    let undrawn = [
        "\u{200b}",
        " ",
        "   ",
        "\u{ad}",
        "\u{200b} \u{200b}",
        "\u{34f}",
        "\u{a0}",
    ];
    for name in undrawn {
        let unseen = Carried {
            machine: name.to_owned(),
            ..nameless.clone()
        };
        let listed = Reached {
            machine: name.to_owned(),
            realm: None,
            asked: false,
        };
        assert_eq!(
            (carried_line(&unseen, AGAIN_MS), listed.said()),
            (format!("<4>couldn't give {who} {tail}"), who.to_owned()),
            "a name of blanks, or of what is never drawn, is no name either, on \
             the line and as `Reached::said` answers, which the list of machines \
             a resume owes calls and whose own cases hold its road: {name:?}"
        );
    }
    let took = Carried {
        failed: None,
        ..in_realm
    };
    assert_eq!(
        carried_line(&took, 0),
        format!("gave {who} (in work) the stop joel-1"),
        "as is one that took what it was given"
    );
    let refused = Carried {
        gift: Gift::Resume,
        by_hand: Some("a person ends it by a drop".to_owned()),
        ..nameless
    };
    assert!(
        carried_line(&refused, AGAIN_MS)
            .starts_with("<4>couldn't give (perhaps not to the letter) '' the resume of joel-1, "),
        "and where the line names words to type it is said as any name is there, \
         marked and in quotes, which no word of the line's own passes for: {}",
        carried_line(&refused, AGAIN_MS)
    );
}

#[test]
fn a_give_unnoted_is_rationed_apart_from_a_machine_of_no_name() {
    let mut told = Told::default();
    let nameless = |why: Option<&str>| Carried {
        machine: String::new(),
        ..one(Gift::Stop, why)
    };
    let spent: Vec<bool> = (0..5)
        .map(|nth| told.tells(&nameless(Some(&format!("down {nth}"))), nth))
        .collect();
    let unnoted = Carried {
        of_note: Some(Noted::Unwritten),
        ..nameless(Some("couldn't note it"))
    };
    assert_eq!(
        spent,
        [true, true, true, true, false],
        "a machine of no name whose words change at each try spends its own four \
         lines an hour"
    );
    assert!(
        told.tells(&unnoted, 5),
        "and none of the note's, whose failure is told all the same"
    );
    // A give that worked is always told: it is here for what it
    // forgets, which is the machine's hour and not the note's.
    told.tells(&nameless(None), 6);
    assert!(
        !told.tells(&unnoted, 7),
        "and a give that machine takes starts the note's failure no hour afresh"
    );
    assert!(
        told.tells(&nameless(Some("down 4")), 8),
        "though it starts the machine's own, whose line held back is told now"
    );
}

#[test]
fn a_give_says_a_machine_and_its_realm_one_way_whether_or_not_it_names_words_to_type() {
    let said = "(perhaps not to the letter) 'room'\\'' (in work) '\\''x' \
                (in (perhaps not to the letter) 'wo'\\''rk')";
    let given = Carried {
        name: "joel-1".to_owned(),
        machine: "room' (in work) 'x".to_owned(),
        realm: Some("wo'rk".to_owned()),
        gift: Gift::Stop,
        failed: None,
        by_hand: None,
        of_note: None,
    };
    assert_eq!(
        carried_line(&given, 0),
        format!("gave {said} the stop joel-1"),
        "a machine or a realm whose name holds a quote of its own is marked ahead \
         of its quotes on a line that names no words to type, so what follows the \
         quote isn't read as the line's realm"
    );
    let refused = Carried {
        gift: Gift::Resume,
        failed: Some("no".to_owned()),
        by_hand: Some("a person ends it by hand".to_owned()),
        ..given
    };
    assert!(
        carried_line(&refused, AGAIN_MS)
            .starts_with(&format!("<4>couldn't give {said} the resume of joel-1,")),
        "and a line that names words to type says each the same, so a machine \
         whose name draws something reads one way on both of a give's lines: {}",
        carried_line(&refused, AGAIN_MS)
    );
    let escaped = Carried {
        machine: r"a\b".to_owned(),
        realm: None,
        gift: Gift::Stop,
        failed: None,
        by_hand: None,
        ..refused
    };
    assert_eq!(
        carried_line(&escaped, 0),
        r"gave (perhaps not to the letter) 'a'\\'b' the stop joel-1",
        "and a name holding a backslash is spelled as the rule spells it for a shell, \
         its backslash doubled outside the quotes, under its mark, on a line \
         nobody types from too: one spelling of a marked name on every line"
    );
    let unnaming = Carried {
        machine: "nothing".to_owned(),
        realm: Some("All".to_owned()),
        ..escaped
    };
    assert_eq!(
        carried_line(&unnaming, 0),
        "gave 'nothing' (in 'All') the stop joel-1",
        "and a machine or a realm that calls itself by a word for no name is \
         said in quotes, so the line isn't read as saying no machine was given \
         the stop, or that it was given in every realm"
    );
    let again = Carried {
        name: "3".to_owned(),
        gift: Gift::Resume,
        failed: Some("no".to_owned()),
        by_hand: Some("a person ends it by hand".to_owned()),
        ..unnaming
    };
    assert!(
        carried_line(&again, AGAIN_MS)
            .starts_with("<4>couldn't give 'nothing' (in 'All') the resume of '3',"),
        "on a line that names words to type as well, where a stop that reads \
         as a count stands in quotes too: {}",
        carried_line(&again, AGAIN_MS)
    );
}
