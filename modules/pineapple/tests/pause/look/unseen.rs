//! What a look says of the notes it can't go by: a note that reads as
//! none, under a stop resumed, ended or standing; the notes' folder
//! where it doesn't list; and a plan that names no mycelium while a
//! machine is noted.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::carry::{AGAIN_MOST_MS, Looking, WAITS};
use pineapple::pause::{Plan, one_line};

use super::super::again::C1;
use super::super::carry::{heard, keep};
use super::super::{Machine, machine, plan, scratch};
use super::C2;
use super::{look, look_under, room_failed, two_realms};

/// The line told of `why`, the `nth` of its path within the hour, as
/// the journal keeps it: under a scratch folder with a long enough
/// path a line loses its middle, as any does past the most a line
/// keeps of one path's words, and two cases here turn on how long
/// that path is. Under such a folder a case compares what is left
/// of a line, but each of the two tells one path's line again in
/// other words, and wants where the two differ within what a line
/// keeps of its start: the one of a note whose stop's end goes
/// nowhere, as it is under a scratch folder of fewer than some
/// 185 characters, and the one of a note amiss another way, under
/// one of fewer than some 240. That each is said whole at a state
/// folder of ordinary length for a stop pressed or heard from
/// Slack, and cut with its way out kept under a longer folder or
/// the longer name of a stop heard from GitHub, and its words
/// whole wherever the cases run, is held beside the lines
/// (src/pause/carry/unseen/tests.rs).
fn unseen(nth: usize, why: &str) -> String {
    format!(
        "<4>couldn't go by what is noted of the stops other machines were given, told again \
         hourly while it stays so, line {nth} of at most 4 in the last hour for its path: {}",
        one_line(why, "; ")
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

/// What a note at `note` that reads as none for `why` is said to
/// leave undone.
fn unread(note: &Path, why: &str, follows: &str) -> String {
    format!(
        "{}: it reads as no note ({why}), so {follows}",
        note.display()
    )
}

/// Why a note torn off at its first brace reads as none.
const TORN: &str = "no JSON";

/// Why a note that is JSON and lists no machines reads as none.
const NO_LIST: &str = "no list of machines";

/// What a note that reads as none leaves undone of `what`, the resume
/// of its stop or its end, and both ways out of it.
fn unowed(what: &str) -> String {
    format!(
        "no machine noted in it is given {what} of its stop: taking the note away ends \
         this line and gives none, and a note there gives it, naming each as \
         {{\"machines\": [{{\"machine\": \"NAME\", \"realm\": \"REALM\" or null}}]}}"
    )
}

/// What a note that reads as none leaves of `C1` where it stands.
fn afresh() -> String {
    afresh_of(C1)
}

/// What a note that reads as none leaves of the stop kept under
/// `name` where it stands.
fn afresh_of(name: &str) -> String {
    let pressed = if name == ALL {
        ", as none its press holds is"
    } else {
        ""
    };
    format!(
        "its stop is owed afresh to each machine it goes to now, and one it goes to \
         no longer is given no more of it; this line ends once a machine is noted for \
         it{pressed}, or the note is taken away"
    )
}

/// What the notes' folder under `state` is said to leave undone under
/// a plan that names no mycelium, ahead of how it ends.
fn unreached(state: &Path) -> String {
    format!(
        "{}: the plan this daemon read as it started names no mycelium that is there, so \
         no machine noted there is given what it is owed of a stop until a daemon starts \
         under a plan that names one",
        state.join("carried").display()
    )
}

/// A note that names the Mac as one that may hold its stop or not.
const MAY_HOLD: &str = r#"{"machines": [{"machine": "mac", "holds": null}], "sent": 1}"#;

/// The way out of that line where the folder lists, and its cost.
const TAKEN_AWAY: &str = "; taking the notes away ends this line, and a machine in them \
                          gets nothing until given the stop afresh";

/// What a look may write under `state`: the note at `note` and the
/// waits, each as it reads.
fn written(state: &Path, note: &Path) -> [Option<String>; 2] {
    [note.to_path_buf(), state.join(WAITS)].map(|path| fs::read_to_string(path).ok())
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
    let why = unread(&note, TORN, &unowed("the resume"));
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
    let why = unread(&note, NO_LIST, &unowed("the end"));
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
fn a_note_that_reads_as_none_another_way_is_told_at_once_as_the_next_of_its_paths_lines() {
    let (state, mut looking, mut here, note) = given("look-unseen-another-way");
    resume(&state);
    let told = [(10, "{"), (11, "[]"), (12, "[]")].map(|(at, kept)| {
        fs::write(&note, kept).expect("a note that reads as none");
        look(&mut looking, &state, at, &mut here)
    });
    let why = |why| unread(&note, why, &unowed("the resume"));
    assert_eq!(
        told,
        [
            vec![unseen(1, &why(TORN))],
            vec![unseen(2, &why(NO_LIST))],
            vec![]
        ],
        "the reason is part of the words a path's lines are rationed by: a note \
         amiss another way is told at the next look, as the second of its path's \
         four, and then held back as the same words within the hour"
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
    let torn = "{\"machines\": 1}";
    fs::write(&note, torn).expect("a note of no machines' list");
    let mut told = Vec::new();
    looking.look(&plan(), &state, "here", 10, &mut here, &mut |line| {
        let kept = fs::read_to_string(&note).expect("a note is there");
        told.push((line, kept == torn));
    });
    let why = unread(&note, NO_LIST, &afresh());
    assert_eq!(
        told,
        [
            (unseen(1, &why), true),
            (format!("gave mac the stop {C1}"), false)
        ],
        "what the note named is lost, which is said while the note still reads as none: \
         ahead of the give that writes it afresh, so a restart during that give finds it \
         told"
    );
    let after = look(&mut looking, &state, 11, &mut here);
    assert!(
        after.is_empty(),
        "and the note written anew at that give reads, so nothing more is said: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The id Joel's stop on everything goes by here.
const ALL: &str = "stop-all-1";

/// What a look asks of who runs sessions.
const LISTING: &str = "mycelium sessions";

/// What mycelium answers of who runs sessions where only this
/// machine does.
const ONLY_HERE: &str = r#"{"Ok":{"Sessions":[{"id":"a","machine":"here","state":"busy"}]}}"#;

#[test]
fn a_standing_stops_unread_note_is_told_hourly_until_a_machine_is_noted_for_the_stop() {
    let (state, mut looking, mut here, note) = given("look-unseen-alone");
    fs::write(&note, "{").expect("the note torn");
    here.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
    let lone = Plan {
        machines: vec![],
        ..plan()
    };
    let why = unread(&note, TORN, &afresh());
    let hour = AGAIN_MOST_MS;
    let alone = [10, 10 + hour].map(|at| look_under(&lone, &mut looking, &state, at, &mut here));
    let left = fs::read_to_string(&note).expect("the note is there");
    here.says.remove("sessions");
    let listed = [11 + hour, 11 + 2 * hour].map(|at| look(&mut looking, &state, at, &mut here));
    assert_eq!(
        (alone, left.as_str(), listed),
        (
            [vec![unseen(1, &why)], vec![unseen(1, &why)]],
            "{",
            [vec![format!("gave mac the stop {C1}")], vec![]]
        ),
        "a stop this daemon has no machine to give a copy of leaves its note as it \
         reads, so its line comes back an hour on; once a machine is listed to give \
         one its note is written anew, and an hour past the line last told nothing \
         more is said of it"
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
fn a_notes_folder_that_doesnt_list_is_told_and_no_note_under_it_is() {
    let state = scratch("look-unseen-folder");
    let folder = state.join("carried");
    fs::write(&folder, "").expect("a file where the notes are kept");
    let mut here = machine();
    let mut looking = Looking::default();
    let unlisted = format!(
        "{}: it doesn't list whole, so a stop kept here no longer may be ended on no machine \
         given it, and a note there that reads as none is told of no further: Not a \
         directory (os error 20)",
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
    let first = look(&mut looking, &state, 2, &mut here);
    assert!(
        of_notes(first.clone()).is_empty() && first.contains(&format!("gave mac the stop {C1}")),
        "a stop first kept then is given, and no note of it is said to read as none, \
         none being there that the folder names: {first:?}"
    );
    let later = of_notes(look(&mut looking, &state, 2 + AGAIN_MOST_MS, &mut here));
    assert_eq!(
        later,
        [unseen(1, &unlisted)],
        "and an hour on the folder alone is told of again"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_held_in_mind_is_told_of_no_more_whatever_stands_in_its_files_place() {
    let (state, mut looking, mut here, note) = given("look-unseen-minded");
    fs::remove_file(&note).expect("the note goes");
    fs::create_dir(&note).expect("a folder where the note is kept");
    let told =
        [10, 10 + AGAIN_MOST_MS].map(|at| of_notes(look(&mut looking, &state, at, &mut here)));
    let why = unread(&note, "not read: Is a directory (os error 21)", &afresh());
    assert_eq!(
        told,
        [vec![unseen(1, &why)], vec![]],
        "what is there in the note's place reads as none, which is said with the \
         machine's own word of it as the stop is given afresh; its note then takes no \
         write and is held in mind, so an hour on nothing is said of it: the look goes \
         by what is in mind"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_that_names_what_reads_as_no_machine_is_gone_by_for_none_of_its_machines() {
    let (state, mut looking, mut here, note) = given("look-unseen-amiss");
    fs::write(
        &note,
        "{\"machines\": [{\"machine\": \"mac\"}, {\"name\": \"mini\"}]}",
    )
    .expect("a note written amiss by hand");
    resume(&state);
    let asked = here.asked.len();
    let told = look(&mut looking, &state, 10, &mut here);
    let why = unread(&note, "entry 2 names no machine", &unowed("the resume"));
    assert_eq!(
        (told, here.asked.len()),
        (vec![unseen(1, &why)], asked),
        "one entry that names no machine has the whole note read as none, which is \
         said, with which entry it is: the Mac it names beside is asked nothing, and \
         no machine is dropped unsaid"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_plan_that_names_no_mycelium_is_told_of_while_a_noted_machine_is_owed_something() {
    let unreaching = Plan {
        mycelium: None,
        ..plan()
    };
    let rows: [(&str, Becomes, bool); 6] = [
        ("held", |_, _| {}, false),
        (
            "unsure",
            |_, note| fs::write(note, MAY_HOLD).expect("noted as holding the stop or not"),
            true,
        ),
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
        let (state, _, mut here, note) = given(&format!("look-unseen-plan-{name}"));
        becomes(&state, &note);
        // A daemon started since, taking up a wait kept before it.
        room_failed(&state, 5);
        let (mut looking, amiss) = Looking::kept(&state, 5);
        assert_eq!(amiss, None, "{name}: the wait kept is read");
        let (asked, before) = (here.asked.len(), written(&state, &note));
        let told = look_under(&unreaching, &mut looking, &state, 10, &mut here);
        let why = format!("{}{TAKEN_AWAY}", unreached(&state));
        let said = if owed { vec![unseen(1, &why)] } else { vec![] };
        assert_eq!(
            (told, here.asked.len(), written(&state, &note)),
            (said, asked, before),
            "{name}: a look that can reach no machine says so of the notes' folder, once \
             and not of each note, where a noted machine is owed the stop, a resume, an \
             end, or what a note that reads as none may name; and says nothing where \
             each holds the stop as it is kept, or nothing is noted. It asks no machine \
             and leaves the note, and a wait kept, as they read"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_torn_note_told_of_under_no_mycelium_goes_ungiven_under_a_plan_that_names_one_too() {
    let unreaching = Plan {
        mycelium: None,
        ..plan()
    };
    let (state, mut looking, mut here, note) = given("look-unseen-plan-torn-on");
    fs::write(&note, "{").expect("the note torn");
    resume(&state);
    let asked = here.asked.len();
    let of_folder = format!("{}{TAKEN_AWAY}", unreached(&state));
    let unreached = look_under(&unreaching, &mut looking, &state, 10, &mut here);
    // A daemon started since, under a plan that names a mycelium.
    let (mut started, _) = Looking::kept(&state, 11);
    let reached = look(&mut started, &state, 11, &mut here);
    assert_eq!(
        (unreached, reached, here.asked.len()),
        (
            vec![unseen(1, &of_folder)],
            vec![unseen(1, &unread(&note, TORN, &unowed("the resume")))],
            asked
        ),
        "a note that reads as none notes no machine, so a look under a plan that names \
         a mycelium gives none its resume either: the folder's line gives way to the \
         note's own, which says what would give it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_standing_stops_unread_note_is_written_anew_for_a_machine_that_only_waits() {
    let (state, _, mut here, note) = given("look-unseen-waits");
    fs::write(&note, "{").expect("the note torn");
    // A daemon started since, the Mac a wait kept before it leaves untried.
    let mac = r#"{"failed_at": 5, "backed_from": 5, "wait": 60000, "tried": []}"#;
    let waits = format!(r#"{{"machines": {{"mac": {mac}}}}}"#);
    fs::write(state.join(WAITS), waits).expect("the waits are kept");
    let (mut looking, amiss) = Looking::kept(&state, 5);
    assert_eq!(amiss, None, "the wait kept is read");
    let asked = here.asked.len();
    let told = look(&mut looking, &state, 10, &mut here);
    let noted = fs::read_to_string(&note).expect("the note is there");
    let asks = here.asked[asked..].to_vec();
    let after = look(&mut looking, &state, 10 + AGAIN_MOST_MS, &mut here);
    assert_eq!(
        (told, noted.contains(r#""machine": "mac""#), asks, after),
        (
            vec![unseen(1, &unread(&note, TORN, &afresh()))],
            true,
            vec![LISTING.to_owned()],
            vec![format!("gave mac the stop {C1}")]
        ),
        "a machine the stop goes to that waits to be tried is noted for it before it \
         is asked, which writes the note anew: the line is told the once, as its \
         words have it, and the Mac is given the stop when its wait is out: {noted}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn notes_taken_away_give_a_machine_in_them_nothing_until_it_is_given_the_stop_afresh() {
    let unreaching = Plan {
        mycelium: None,
        ..plan()
    };
    let afresh = [
        vec![format!("gave mac the stop {C1}")],
        vec![format!("gave mac the resume of {C1}")],
    ];
    let rows: [(&str, Becomes, [Vec<String>; 2]); 3] = [
        (
            "standing",
            |_, note| fs::write(note, MAY_HOLD).expect("noted as holding the stop or not"),
            afresh,
        ),
        ("resumed", |state, _| resume(state), [vec![], vec![]]),
        (
            "ended",
            |state, _| fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("gone"),
            [vec![], vec![]],
        ),
    ];
    let hour = AGAIN_MOST_MS;
    for (name, becomes, after) in rows {
        let (state, _, mut here, note) = given(&format!("look-unseen-plan-away-{name}"));
        becomes(&state, &note);
        let why = format!("{}{TAKEN_AWAY}", unreached(&state));
        let mut lone = Looking::default();
        let told = look_under(&unreaching, &mut lone, &state, 10, &mut here);
        fs::remove_file(&note).expect("the note taken away");
        let quiet = look_under(&unreaching, &mut lone, &state, 10 + hour, &mut here);
        // A daemon started since, under a plan that names a mycelium.
        let mut started = Looking::default();
        let given_afresh = look(&mut started, &state, 11 + hour, &mut here);
        if name == "standing" {
            resume(&state);
        }
        let then = look(&mut started, &state, 12 + hour, &mut here);
        assert_eq!(
            (told, quiet, [given_afresh, then]),
            (vec![unseen(1, &why)], vec![], after),
            "{name}: the folder's line is told while the Mac, noted there, is owed \
             something, and the notes taken away end it, the daemon that told it \
             saying nothing an hour on; the Mac is given a resume after only where \
             the stop still stood for a daemon under a plan that names a mycelium to \
             give it afresh: one resumed or ended by then is given to no machine"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_stop_on_everything_its_press_holds_each_machine_of_keeps_its_unread_notes_line() {
    let state = scratch("look-unseen-pressed");
    let mut here = machine();
    pineapple::pause::stop(&plan(), &state, ALL, "here", 1, &mut here).expect("stops");
    fs::create_dir_all(state.join("carried")).expect("the notes' folder");
    let note = state.join(format!("carried/{ALL}.json"));
    fs::write(&note, "{").expect("a torn note");
    let asked = here.asked.len();
    let mut looking = Looking::default();
    let hour = AGAIN_MOST_MS;
    let told = [10, 10 + hour].map(|at| of_notes(look(&mut looking, &state, at, &mut here)));
    let why = unread(&note, TORN, &afresh_of(ALL));
    assert_eq!(
        (
            told,
            fs::read_to_string(&note).ok().as_deref(),
            &here.asked[asked..]
        ),
        (
            [vec![unseen(1, &why)], vec![unseen(1, &why)]],
            Some("{"),
            &[LISTING.to_owned(), LISTING.to_owned()][..]
        ),
        "the Mac holds the stop by its press, so this daemon has no machine to give \
         a copy of it, each look asking only who runs sessions, and the note is left as it \
         reads: its line comes back an hour on, though the stop stands on the Mac, \
         as the line's own words have it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_plan_that_names_no_mycelium_is_told_of_once_for_all_its_notes_and_again_hourly() {
    let unreaching = Plan {
        mycelium: None,
        ..plan()
    };
    let (state, mut looking, mut here, _) = given("look-unseen-plan-two");
    keep(&state, C2, &heard("slack:C2:2.000000"));
    let second = look(&mut looking, &state, 1, &mut here);
    assert_eq!(
        second,
        [format!("gave mac the stop {C2}")],
        "a second stop is given and noted"
    );
    resume(&state);
    let why = format!("{}{TAKEN_AWAY}", unreached(&state));
    let hour = AGAIN_MOST_MS;
    let told =
        [10, 11, 10 + hour].map(|at| look_under(&unreaching, &mut looking, &state, at, &mut here));
    assert_eq!(
        told,
        [vec![unseen(1, &why)], vec![], vec![unseen(1, &why)]],
        "two notes that each owe a resume are told of in one line, of their folder, \
         and again an hour on"
    );
    let bare = scratch("look-unseen-plan-unlisted");
    fs::write(bare.join("carried"), "").expect("a file where the notes are kept");
    let unlisted = look_under(
        &unreaching,
        &mut Looking::default(),
        &bare,
        0,
        &mut machine(),
    );
    let why = format!(
        "{}; nor does the folder list whole, so what is owed isn't known: Not a directory \
         (os error 20)",
        unreached(&bare)
    );
    assert_eq!(
        unlisted,
        [unseen(1, &why)],
        "and where the notes don't list, with no stop kept, the line says that what is \
         owed isn't known"
    );
    for state in [state, bare] {
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_noted_machine_that_says_nothing_of_what_it_holds_is_one_that_may_hold_the_stop() {
    let rows: [(&str, Becomes, &str); 2] = [
        ("resume", |state, _| resume(state), "the resume of"),
        (
            "end",
            |state, _| fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("gone"),
            "the end of",
        ),
    ];
    // With no realm and a stamp, and as the journal's line shows a
    // machine in no realm, with no stamp.
    let notes = [
        (
            "unrealmed",
            r#"{"machines": [{"machine": "mac"}], "sent": 1}"#,
        ),
        (
            "shaped",
            r#"{"machines": [{"machine": "mac", "realm": null}]}"#,
        ),
    ];
    for (name, becomes, given_it) in rows {
        for (how, kept) in notes {
            let scratch = format!("look-unseen-holds-{name}-{how}");
            let (state, mut looking, mut here, note) = given(&scratch);
            fs::write(&note, kept).expect("a note written by hand");
            becomes(&state, &note);
            let told = look(&mut looking, &state, 10, &mut here);
            assert_eq!(
                told,
                [format!("gave mac {given_it} {C1}")],
                "{name}, {how}: a machine a note names is given what it is owed though \
                 the note says nothing of what it holds"
            );
            let _ = fs::remove_dir_all(&state);
        }
    }
    // As the journal's line shows a machine in a realm, its name
    // and its realm in quotes, with no stamp: the note of the two
    // given the stop written over by hand, naming the one.
    let realms = two_realms();
    for (name, becomes, given_it) in rows {
        let state = scratch(&format!("look-unseen-holds-{name}-realmed"));
        keep(&state, C1, &heard("slack:C1:1.000000"));
        let (mut looking, mut here) = (Looking::default(), machine());
        let given = look_under(&realms, &mut looking, &state, 0, &mut here);
        assert_eq!(
            given,
            [
                format!("gave mac (in work) the stop {C1}"),
                format!("gave builder (in personal) the stop {C1}")
            ],
            "{name}, in a realm: each of the two is given the stop where it is asked, \
             so the note written over by hand names one of two that hold it"
        );
        let note = state.join(format!("carried/{C1}.json"));
        let kept = r#"{"machines": [{"machine": "builder", "realm": "personal"}]}"#;
        fs::write(&note, kept).expect("a note written by hand");
        becomes(&state, &note);
        let told = look_under(&realms, &mut looking, &state, 10, &mut here);
        assert_eq!(
            told,
            [format!("gave builder (in personal) {given_it} {C1}")],
            "{name}, in a realm: a machine a note names in a realm is given what it \
             is owed there though the note says nothing of what it holds"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
