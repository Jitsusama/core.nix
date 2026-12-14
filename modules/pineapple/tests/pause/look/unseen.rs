//! What a look says of the notes it can't go by: a note that reads as
//! none, under a stop resumed, ended or standing; the notes' folder
//! where it doesn't list; and a plan that names no mycelium while a
//! machine is noted.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::Plan;
use pineapple::pause::carry::{AGAIN_MOST_MS, Looking};

use super::super::again::C1;
use super::super::carry::{heard, keep};
use super::super::{Machine, machine, plan, scratch};
use super::{look, look_under};

/// The line told of `why`, the `nth` of its path within the hour.
fn unseen(nth: usize, why: &str) -> String {
    format!(
        "<4>couldn't go by what is noted of the stops other machines were given, told again \
         hourly while it stays so, line {nth} of at most 4 in the last hour for its path: {why}"
    )
}

/// Those of `lines` that tell of what couldn't be gone by.
fn of_notes(lines: Vec<String>) -> Vec<String> {
    let told = |line: &String| line.starts_with("<4>couldn't go by what is noted");
    lines.into_iter().filter(told).collect()
}

/// A state folder under which a look at 0 gave the Mac the stop
/// `C1`, with that look's carrier, this machine, and where the note
/// of the give is kept.
fn given(name: &str) -> (PathBuf, Looking, Machine, PathBuf) {
    let state = scratch(name);
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut looking = Looking::default();
    let gave = look(&mut looking, &state, 0, &mut here);
    assert_eq!(
        gave,
        [format!("gave mac the stop {C1}")],
        "the Mac takes the stop"
    );
    let note = state.join(format!("carried/{C1}.json"));
    (state, looking, here, note)
}

/// What a note at `note` that reads as none is said to leave undone.
fn unread(note: &Path, follows: &str) -> String {
    format!("{}: it reads as no note, so {follows}", note.display())
}

/// What a state folder, and the note under it, become before a look.
type Becomes = fn(&Path, &Path);

fn resume(state: &Path) {
    pineapple::resume::resume(&state.join("stops"), "all", 5, "joel").expect("resumed");
}

#[test]
fn a_note_that_reads_as_none_is_told_hourly_while_its_stops_resume_goes_nowhere() {
    let (state, mut looking, mut here, note) = given("look-unseen-resume");
    let whole = fs::read_to_string(&note).expect("the note of the give");
    fs::write(&note, "{").expect("the note torn");
    resume(&state);
    let asked = here.asked.len();
    let why = unread(
        &note,
        &format!("no machine is given the resume of {C1} until it reads as one"),
    );
    let hour = AGAIN_MOST_MS;
    let told = [10, 11, 9 + hour, 10 + hour].map(|at| look(&mut looking, &state, at, &mut here));
    assert_eq!(
        told,
        [vec![unseen(1, &why)], vec![], vec![], vec![unseen(1, &why)]],
        "a look that finds the note torn says which, and what goes ungiven, once and \
         again an hour on"
    );
    assert_eq!(
        here.asked.len(),
        asked,
        "and the Mac is asked nothing meanwhile: {:?}",
        here.asked
    );
    fs::write(&note, whole).expect("the note mended");
    let mended = look(&mut looking, &state, 20 + hour, &mut here);
    assert_eq!(
        mended,
        [format!("gave mac the resume of {C1}")],
        "once the note reads, the Mac is given the resume and nothing more is said of it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_that_reads_as_none_is_told_while_its_stops_end_goes_nowhere() {
    let (state, mut looking, mut here, note) = given("look-unseen-end");
    fs::write(&note, "[]").expect("no note");
    resume(&state);
    let resumed = look(&mut looking, &state, 10, &mut here).len();
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("kept here no longer");
    let asked = here.asked.len();
    let told = look(&mut looking, &state, 11, &mut here);
    let why = unread(
        &note,
        &format!("no machine is given the end of {C1} until it reads as one"),
    );
    assert_eq!(
        (resumed, told, here.asked.len(), note.exists()),
        (1, vec![unseen(2, &why)], asked, true),
        "the end of a stop kept here no longer goes to no machine while its note reads \
         as none, which is said, as the second line of the note within the hour where \
         its resume was the first, and the note is left"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_line_told_ahead_of_the_clock_is_told_again_an_hour_from_the_look_after_the_step() {
    let (state, mut looking, mut here, note) = given("look-unseen-stepped");
    fs::write(&note, "{").expect("the note torn");
    resume(&state);
    let hour = AGAIN_MOST_MS;
    let told = [3 * hour, 20, 19 + hour, 20 + hour]
        .map(|at| look(&mut looking, &state, at, &mut here).len());
    assert_eq!(
        told,
        [1, 0, 0, 1],
        "a clock stepped back holds the line an hour from the look that saw the step, \
         and not until an hour past when it was told"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_that_reads_as_none_under_a_stop_that_stands_is_told_as_the_stop_is_given_afresh() {
    let (state, mut looking, mut here, note) = given("look-unseen-stop");
    fs::write(&note, "{\"machines\": 1}").expect("a note of no machines' list");
    let told = look(&mut looking, &state, 10, &mut here);
    let why = unread(
        &note,
        &format!(
            "the stop {C1} is owed afresh to each machine it goes to now, and one given it \
             before that it goes to no longer is given no more of it"
        ),
    );
    assert_eq!(
        told,
        [unseen(1, &why), format!("gave mac the stop {C1}")],
        "what the note named is lost, which is said before the stop is given afresh"
    );
    let after = look(&mut looking, &state, 11, &mut here);
    assert!(
        after.is_empty(),
        "and the note written anew at that give reads, so nothing more is said: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_that_reads_as_none_under_a_record_that_isnt_live_is_passed_in_silence() {
    let (state, mut looking, mut here, note) = given("look-unseen-unlive");
    fs::write(&note, "{").expect("the note torn");
    fs::write(state.join(format!("stops/{C1}.json")), "{").expect("the record torn");
    let told = look(&mut looking, &state, 10, &mut here);
    assert!(
        told.is_empty(),
        "nothing of a stop is given while its record reads as none, whatever its note \
         says, so the note's reading costs no machine anything: {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_notes_folder_that_doesnt_list_is_told_and_no_note_held_in_mind_is() {
    let state = scratch("look-unseen-folder");
    let folder = state.join("carried");
    fs::write(&folder, "").expect("a file where the notes are kept");
    let mut here = machine();
    let mut looking = Looking::default();
    let unlisted = format!(
        "{}: it doesn't list whole, so a stop kept here no longer may be ended on no machine \
         given it: Not a directory (os error 20)",
        folder.display()
    );
    let told = [0, 1].map(|at| look(&mut looking, &state, at, &mut here));
    assert_eq!(
        told,
        [vec![unseen(1, &unlisted)], vec![]],
        "with no stop kept at all, a look says the notes don't list, and what that \
         leaves undone"
    );
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let note = folder.join(format!("{C1}.json"));
    let afresh = unread(
        &note,
        &format!(
            "the stop {C1} is owed afresh to each machine it goes to now, and one given it \
             before that it goes to no longer is given no more of it"
        ),
    );
    let first = look(&mut looking, &state, 2, &mut here);
    assert!(
        of_notes(first.clone()) == [unseen(1, &afresh)]
            && first.contains(&format!("gave mac the stop {C1}")),
        "a stop's note that can't be read there is told of as the stop is given: {first:?}"
    );
    let hour = AGAIN_MOST_MS;
    let later = of_notes(look(&mut looking, &state, 2 + hour, &mut here));
    assert_eq!(
        later,
        [unseen(1, &unlisted)],
        "an hour on the folder is told of again, and the note, held in mind since its \
         write failed, isn't: the look goes by what is in mind"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_plan_that_names_no_mycelium_is_told_of_while_a_noted_machine_is_owed_something() {
    let unreaching = Plan {
        mycelium: None,
        ..plan()
    };
    let rows: [(&str, Becomes, bool); 5] = [
        ("held", |_, _| {}, false),
        ("resume", |state, _| resume(state), true),
        (
            "end",
            |state, _| fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("gone"),
            true,
        ),
        ("torn", |_, note| fs::write(note, "{").expect("torn"), true),
        (
            "unnoted",
            |_, note| fs::remove_file(note).expect("the note goes"),
            false,
        ),
    ];
    for (name, becomes, owed) in rows {
        let (state, mut looking, mut here, note) = given(&format!("look-unseen-plan-{name}"));
        becomes(&state, &note);
        let asked = here.asked.len();
        let told = look_under(&unreaching, &mut looking, &state, 10, &mut here);
        let why = format!(
            "{}: the plan names no mycelium to reach a machine by, so no machine noted there \
             is given what it is owed of a stop",
            state.join("carried").display()
        );
        let said = if owed { vec![unseen(1, &why)] } else { vec![] };
        assert_eq!(
            (told, here.asked.len()),
            (said, asked),
            "{name}: a look that can reach no machine says so of the notes' folder, once \
             and not of each note, where a noted machine is owed a resume, an end, or \
             what a note that reads as none may name; and says nothing where each holds \
             the stop as it is kept, or nothing is noted"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_noted_machine_that_says_nothing_of_what_it_holds_is_one_that_may_hold_the_stop() {
    let (state, mut looking, mut here, note) = given("look-unseen-holds");
    fs::write(
        &note,
        "{\"machines\": [{\"machine\": \"mac\"}], \"sent\": 1}",
    )
    .expect("a note written by hand");
    resume(&state);
    let told = look(&mut looking, &state, 10, &mut here);
    assert_eq!(
        told,
        [format!("gave mac the resume of {C1}")],
        "a machine a note names is given the resume though the note says nothing of \
         what it holds"
    );
    let _ = fs::remove_dir_all(&state);
}
