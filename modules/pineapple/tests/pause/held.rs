//! A stop given to a machine that went no further than here: one whose
//! note couldn't be written, held in memory until it can be, and one that
//! couldn't start here, held back from that machine alone for the minute.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pineapple::pause;
use pineapple::pause::Plan;
use pineapple::pause::carry::{
    AGAIN_MOST_MS, AGAIN_MS, Carried, Carrier, Gift, Looking, Noted, unreached,
};

use super::again::{C1, C2, asleep_an_hour, resumes_owed};
use super::carry::{carry, gave, heard, keep, runs_on_mac};
use super::{Machine, machine, plan, scratch};

/// What a look answers of the note of the stop kept under `name`
/// once what was kept in mind of it is so no longer, and `how`, at
/// a look that gave, or would have given, `gift`.
fn minded_no_longer(name: &str, gift: Gift, how: Noted) -> Carried {
    Carried {
        of_note: Some(how),
        ..gave(name, "", gift)
    }
}

#[test]
fn a_give_that_cant_be_noted_is_held_in_memory_until_it_can_be() {
    let state = scratch("carry-unnoted");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let blocked = state.join(format!("carried/{C1}.new"));
    fs::create_dir_all(&blocked).expect("a folder in the note's way");
    let mut here = machine();
    let mut carrier = Carrier::default();

    let first = carry(&mut carrier, &state, 0, &mut here);
    assert!(
        first.len() == 3
            && first[0] == gave(C1, "mac", Gift::Stop)
            && first[1].of_note == Some(Noted::Unwritten)
            && first[1].failed.is_some()
            && first[2] == gave(C2, "mac", Gift::Stop),
        "the Mac takes the first stop, what it holds can't be noted, and the next stop \
         still reaches it in the same look: {first:?}"
    );
    let why = first[1].failed.as_deref().unwrap_or_default();
    for part in ["carried/", "kept in mind", "a restart", "ungiven"] {
        assert!(
            why.contains(part),
            "the line says what to free, that the give is held in mind and what a restart \
             loses, but lacks {part:?}: {why}"
        );
    }
    let asked = runs_on_mac(&here);
    for at in [5_000, AGAIN_MS, 2 * AGAIN_MS] {
        let later = carry(&mut carrier, &state, at, &mut here);
        assert!(
            runs_on_mac(&here) == asked
                && later.len() == 1
                && later[0].of_note == Some(Noted::Unwritten)
                && later[0].failed.is_some(),
            "the Mac took both, so neither is given again at {at} ms while the first's note \
             can't be written, which is tried again: {later:?}"
        );
    }

    fs::remove_dir(&blocked).expect("the way cleared");
    let noted = carry(&mut carrier, &state, 2 * AGAIN_MS + 5_000, &mut here);
    assert!(
        noted == [minded_no_longer(C1, Gift::Stop, Noted::Written)] && runs_on_mac(&here) == asked,
        "once it can be written, nothing is given, and the note is said to stand: {noted:?}"
    );
    assert!(
        unreached(&state, C1).is_empty(),
        "and Joel's row doesn't name the Mac as lacking what it took"
    );
    let note = fs::read_to_string(state.join(format!("carried/{C1}.json"))).unwrap_or_default();
    assert!(
        note.contains("\"mac\""),
        "the note names the Mac as holding it: {note}"
    );

    // What memory held is let go once it is written, so what follows is
    // read from the note.
    let at = 2 * AGAIN_MS + 6_000;
    pineapple::resume::resume(&state.join("stops"), "all", at, "joel").expect("resumed");
    let resumed = carry(&mut carrier, &state, at + 4_000, &mut here);
    assert!(
        resumed.len() == 2
            && resumed.contains(&gave(C1, "mac", Gift::Resume))
            && resumed.contains(&gave(C2, "mac", Gift::Resume)),
        "the Mac takes both resumes: {resumed:?}"
    );
    // With the folder in the way again, a memory kept would be written,
    // and say it couldn't be.
    fs::create_dir_all(&blocked).expect("a folder in the note's way again");
    let asked = runs_on_mac(&here);
    let after = carry(&mut carrier, &state, at + 9_000, &mut here);
    assert!(
        after.is_empty() && runs_on_mac(&here) == asked,
        "what memory held was let go once the note was written, so neither is given again \
         and no note is tried: {after:?}"
    );
}

#[test]
fn a_resume_given_while_the_note_cant_be_written_is_given_once() {
    let state = scratch("carry-unnoted-resume");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    fs::create_dir_all(state.join(format!("carried/{C1}.new")))
        .expect("a folder in the note's way");
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    pineapple::resume::resume(&state.join("stops"), "all", 1_000, "joel").expect("resumed");

    let resumed = carry(&mut carrier, &state, 5_000, &mut here);
    assert!(
        resumed.first() == Some(&gave(C1, "mac", Gift::Resume)),
        "the Mac took the stop as memory holds, so it is given the resume: {resumed:?}"
    );
    let asked = runs_on_mac(&here);
    for at in [10_000, AGAIN_MS + 5_000] {
        let later = carry(&mut carrier, &state, at, &mut here);
        assert!(
            runs_on_mac(&here) == asked
                && later.len() == 1
                && later[0].of_note == Some(Noted::Unwritten)
                && later[0].failed.is_some(),
            "memory holds that it took the resume too, so it isn't given again at {at} ms \
             while the note can't be written: {later:?}"
        );
    }
}

/// A state folder of the scratch name `name` whose one stop the Mac
/// took at a first look that couldn't note it, a folder being in the
/// note's way: the folder, the machine, and the carrier, whose memory
/// alone holds that the Mac took the stop.
fn never_noted(name: &str) -> (PathBuf, Machine, Carrier) {
    let state = scratch(name);
    keep(&state, C1, &heard("slack:C1:1.000000"));
    fs::create_dir_all(state.join(format!("carried/{C1}.new")))
        .expect("a folder in the note's way");
    let mut here = machine();
    let mut carrier = Carrier::default();
    let given = carry(&mut carrier, &state, 0, &mut here);
    assert!(
        given.first() == Some(&gave(C1, "mac", Gift::Stop))
            && !state.join(format!("carried/{C1}.json")).exists(),
        "the Mac takes the stop, and no note of it is written, so memory alone holds \
         it: {given:?}"
    );
    (state, here, carrier)
}

#[test]
fn a_stop_whose_note_was_never_written_is_still_taken_away() {
    let (state, mut here, mut carrier) = never_noted("carry-never-noted");
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("forgotten here");

    let ended = carry(&mut carrier, &state, 5_000, &mut here);
    assert_eq!(
        ended,
        vec![
            gave(C1, "mac", Gift::Removal),
            minded_no_longer(C1, Gift::Removal, Noted::Forgotten)
        ],
        "memory holds that the Mac took it, so it is taken away there, and with nothing \
         left to note, what was kept in mind is said to be so no longer"
    );
    let asked = runs_on_mac(&here);
    let after = carry(&mut carrier, &state, 10_000, &mut here);
    assert!(
        after.is_empty() && runs_on_mac(&here) == asked,
        "and nothing is asked once it is: {after:?}"
    );
}

#[test]
fn a_stop_whose_note_was_never_written_is_left_while_the_stops_cant_be_seen() {
    let (state, mut here, mut carrier) = never_noted("carry-never-noted-unseen");
    // A file where the stops' folder was: the machine can't say what
    // is kept, which isn't that nothing is.
    fs::remove_dir_all(state.join("stops")).expect("the folder goes");
    fs::write(state.join("stops"), "").expect("a file in its place");
    let asked = runs_on_mac(&here);

    let unseen = carry(&mut carrier, &state, 5_000, &mut here);

    assert!(
        unseen.is_empty() && runs_on_mac(&here) == asked,
        "memory holds that the Mac took it, and nothing says its record is gone, so it \
         is left there: {unseen:?}"
    );
    fs::remove_file(state.join("stops")).expect("the file goes");
    fs::create_dir(state.join("stops")).expect("the folder again, with no record in it");
    let seen = carry(&mut carrier, &state, 10_000, &mut here);
    assert_eq!(
        seen,
        vec![
            gave(C1, "mac", Gift::Removal),
            minded_no_longer(C1, Gift::Removal, Noted::Forgotten)
        ],
        "and what is owed is kept through it: once the stops can be seen and hold no \
         record of it, the Mac's copy is taken away, and nothing is kept in mind"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_end_whose_note_cant_be_forgotten_is_given_once() {
    let state = scratch("carry-unforgotten");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("forgotten here");
    let notes = state.join("carried");
    let shut = |mode| fs::set_permissions(&notes, fs::Permissions::from_mode(mode));
    shut(0o555).expect("the folder shut");
    // Root writes through a shut folder, so there the case has nothing to
    // show. It says so, though only a run that shows a passing case's
    // output, as `cargo test -- --show-output`, prints it.
    if fs::write(notes.join("probe"), "").is_ok() {
        shut(0o755).expect("the folder opened");
        eprintln!("a shut folder takes a write here, as for root, so this case shows nothing");
        return;
    }

    let ended = carry(&mut carrier, &state, 5_000, &mut here);
    let asked = runs_on_mac(&here);
    let later = carry(&mut carrier, &state, 10_000, &mut here);
    let later_asked = runs_on_mac(&here);
    shut(0o755).expect("the folder opened");
    let cleared = carry(&mut carrier, &state, 15_000, &mut here);

    assert!(
        ended.len() == 2
            && ended[0] == gave(C1, "mac", Gift::Removal)
            && ended[1].of_note == Some(Noted::Unwritten)
            && ended[1].failed.is_some(),
        "the Mac takes the end, and its note can't be forgotten: {ended:?}"
    );
    assert!(
        later_asked == asked
            && later.len() == 1
            && later[0].of_note == Some(Noted::Unwritten)
            && later[0].failed.is_some(),
        "memory holds that no machine is left, so the Mac isn't given the end again while \
         the note stands, which is tried again: {later:?}"
    );
    assert!(
        cleared == [minded_no_longer(C1, Gift::Removal, Noted::Forgotten)]
            && runs_on_mac(&here) == asked
            && !notes.join(format!("{C1}.json")).exists(),
        "once the folder takes a write the note is forgotten, which is said, and nothing \
         more asked: {cleared:?}"
    );
}

#[test]
fn an_end_that_cant_be_noted_isnt_given_again_while_it_cant_be() {
    let state = scratch("carry-unnoted-end");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let named = Plan {
        machines: vec!["mac".to_owned(), "far".to_owned()],
        ..plan()
    };
    let mut here = machine();
    let mut carrier = Carrier::default();
    carrier.carry(&named, &state, "here", 0, &mut here);
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("forgotten here");
    // One fails, so the note still names it and has to be written.
    here.unreached = Some("machine=far");
    let blocked = state.join(format!("carried/{C1}.new"));
    fs::create_dir_all(&blocked).expect("a folder in the note's way");

    let (ended, _) = carrier.carry(&named, &state, "here", 10, &mut here);
    assert!(
        ended.contains(&gave(C1, "mac", Gift::Removal))
            && ended
                .iter()
                .any(|one| one.of_note == Some(Noted::Unwritten) && one.failed.is_some()),
        "the Mac takes the end, and what is left can't be noted: {ended:?}"
    );
    let asked = runs_on_mac(&here);
    for at in [10 + 5_000, 10 + AGAIN_MS] {
        carrier.carry(&named, &state, "here", at, &mut here);
        assert_eq!(
            runs_on_mac(&here),
            asked,
            "the Mac isn't given the end again at {at} ms while the note can't be written"
        );
    }

    fs::remove_dir(&blocked).expect("the way cleared");
    let (written, _) = carrier.carry(&named, &state, "here", 10 + AGAIN_MS + 5_000, &mut here);
    let note = fs::read_to_string(state.join(format!("carried/{C1}.json"))).unwrap_or_default();
    assert!(
        note.contains("\"far\"")
            && !note.contains("\"mac\"")
            && written.contains(&minded_no_longer(C1, Gift::Removal, Noted::Written)),
        "once it can be, the note names only the machine still holding it, and is \
         said as written, though at an end, since a machine is left to name: {note} \
         {written:?}"
    );
    assert_eq!(
        runs_on_mac(&here),
        asked,
        "and the Mac is still asked nothing"
    );
}

/// What a run says when it can't start here, its record too long to pass.
const TOO_LONG: &str = "mycelium can't run: Argument list too long (os error 7)";

/// What only the run that writes the first stop names, where the act
/// asked ahead of it, whose copy is short, starts and is answered: the
/// stop's name ahead of the place its script writes it under.
const C1_WRITTEN: &str = "name='slack-C1-1.000000'\nplace=";

#[test]
fn a_stop_that_cant_start_here_holds_no_other_stop_back() {
    assert!(
        TOO_LONG.starts_with(&pause::unstarted(Path::new("mycelium"))),
        "it reads as the system's own refusal does"
    );
    let state = scratch("carry-unsent");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    keep(&state, C2, &heard("slack:C2:2.000000"));
    // The give answers two seconds into the look, which the hold counts
    // from.
    let mut here = Machine {
        refusing: Some(C1_WRITTEN),
        refusal: Some(TOO_LONG),
        clock: Some(2_000),
        ..machine()
    };
    let mut carrier = Carrier::default();

    let tried = carry(&mut carrier, &state, 0, &mut here);
    here.clock = None;

    assert_eq!(
        tried,
        vec![
            Carried {
                failed: Some(TOO_LONG.to_owned()),
                ..gave(C1, "mac", Gift::Stop)
            },
            gave(C2, "mac", Gift::Stop),
        ],
        "nothing of the first was sent, so the machine isn't held, and the next stop \
         reaches it in the same look"
    );
    assert_eq!(
        carrier.again_in(("mac", None), Gift::Stop, C1),
        Some(AGAIN_MS),
        "the journal says it's tried again in a minute"
    );
    let asked = runs_on_mac(&here);
    for at in [5_000, 2_000 + AGAIN_MS - 1] {
        let next = carry(&mut carrier, &state, at, &mut here);
        assert_eq!(
            runs_on_mac(&here),
            asked,
            "the first isn't tried again at {at} ms, within the minute after it answered: \
             {next:?}"
        );
    }
    let again = carry(&mut carrier, &state, 2_000 + AGAIN_MS, &mut here);
    assert_eq!(
        (runs_on_mac(&here), again),
        (
            asked + 1,
            vec![Carried {
                failed: Some(TOO_LONG.to_owned()),
                ..gave(C1, "mac", Gift::Stop)
            }]
        ),
        "but is once the minute is out, as any other failure is"
    );
}

#[test]
fn a_stop_that_couldnt_start_while_the_clock_ran_ahead_is_held_a_minute_from_now() {
    let state = scratch("carry-unsent-ahead");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    // The clock reads ten minutes ahead as the give answers, then is
    // stepped back.
    let mut here = Machine {
        refusing: Some(C1_WRITTEN),
        refusal: Some(TOO_LONG),
        clock: Some(10 * AGAIN_MS),
        ..machine()
    };
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    here.clock = None;

    let asked = runs_on_mac(&here);
    for at in [5_000, 5_000 + AGAIN_MS - 1] {
        carry(&mut carrier, &state, at, &mut here);
        assert_eq!(
            runs_on_mac(&here),
            asked,
            "a hold stamped later than the clock is read as stamped at the look after, \
             so the stop isn't tried at {at} ms"
        );
    }
    carry(&mut carrier, &state, 5_000 + AGAIN_MS, &mut here);
    assert_eq!(
        runs_on_mac(&here),
        asked + 1,
        "but is a minute on, as the clock now reads, not ten minutes on"
    );
}

#[test]
fn a_stop_that_cant_start_here_leaves_the_wait_a_machine_out_of_reach_had_grown() {
    let state = scratch("carry-unsent-grown");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1], &mut carrier, &mut here);
    let failed_at = asleep_an_hour(&state, &mut carrier, &mut here);
    keep(&state, C2, &heard("slack:C2:2.000000"));
    here.unreached = None;
    here.refusing = Some("name='slack-C2-2.000000'\nplace=");
    here.refusal = Some(TOO_LONG);

    let tried = carry(&mut carrier, &state, failed_at + AGAIN_MS, &mut here);

    assert_eq!(
        tried,
        vec![Carried {
            failed: Some(TOO_LONG.to_owned()),
            ..gave(C2, "mac", Gift::Stop)
        }],
        "a minute on, a stop heard since can't start here, the resume still waiting"
    );
    assert_eq!(
        carrier.again_at(("mac", None), Gift::Resume, C1),
        Some(failed_at + AGAIN_MOST_MS),
        "nothing was sent, so nothing is learnt of the machine: its resume waits out \
         the hour as it did"
    );
}

#[test]
fn a_resume_that_cant_start_after_its_hour_is_told_and_tried_again_in_a_minute() {
    let state = scratch("carry-unsent-late");
    let mut here = machine();
    let mut carrier = Carrier::default();
    resumes_owed(&state, &[C1], &mut carrier, &mut here);
    let due = asleep_an_hour(&state, &mut carrier, &mut here) + AGAIN_MOST_MS;
    here.unreached = None;
    here.refusing = Some(C1_WRITTEN);
    here.refusal = Some(TOO_LONG);

    let tried = carry(&mut carrier, &state, due, &mut here);
    assert_eq!(
        tried,
        vec![Carried {
            failed: Some(TOO_LONG.to_owned()),
            ..gave(C1, "mac", Gift::Resume)
        }],
        "its hour out, the resume can't start here"
    );
    assert_eq!(
        (
            carrier.again_at(("mac", None), Gift::Resume, C1),
            carrier.again_in(("mac", None), Gift::Resume, C1)
        ),
        (Some(due + AGAIN_MS), Some(AGAIN_MS)),
        "it's tried again a minute on, and the journal says so, not the hour it waited"
    );
    let asked = runs_on_mac(&here);
    carry(&mut carrier, &state, due + AGAIN_MS - 1, &mut here);
    assert_eq!(runs_on_mac(&here), asked, "not within the minute");
    carry(&mut carrier, &state, due + AGAIN_MS, &mut here);
    assert_eq!(runs_on_mac(&here), asked + 1, "but once it's out");
}

#[test]
fn a_note_the_folder_doesnt_name_isnt_said_to_read_as_none_though_none_can_be_opened() {
    let state = scratch("carry-unsearched");
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut looking = Looking::default();
    let mut unseen = |at: u64| {
        let mut lines = Vec::new();
        looking.look(&plan(), &state, "here", at, &mut here, &mut |line| {
            lines.push(line);
        });
        lines.retain(|line| line.starts_with("<4>couldn't go by what is noted"));
        lines
    };
    assert_eq!(unseen(0), [""; 0], "the stop is given and its note reads");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let notes = state.join("carried");
    let note = notes.join(format!("{C1}.json"));
    let shut = |mode| fs::set_permissions(&notes, fs::Permissions::from_mode(mode));
    shut(0o444).expect("the folder shut");
    // Root opens a file through a folder it can't search, so there the
    // case has nothing to show, and says so as the one above does.
    if fs::read_to_string(&note).is_ok() {
        shut(0o755).expect("the folder opened");
        eprintln!("a shut folder is read through here, as for root, so this case shows nothing");
        return;
    }

    let told = unseen(10);
    shut(0o755).expect("the folder opened");
    let named = format!("{}: it reads as no note", note.display());
    assert!(
        told.len() == 1 && told[0].contains(&named),
        "where the notes list and none can be opened, the one the folder names is said \
         to read as none, and nothing is said of a note of the stop first kept since, \
         which the folder doesn't name: {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
