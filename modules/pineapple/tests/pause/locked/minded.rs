//! What a daemon minds, from look to look, of an undo whose record
//! couldn't be written: what it undid isn't undone again, what it left
//! is tried again each minute, and so is the writing. What waits longer,
//! machines out of reach alone being left, is in src/pause/undoing.rs.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Tending};

use super::super::{FORKS, Machine, asked_with, json, machine, plan, resumed, scratch};
use super::Shut;

/// What a step that couldn't write down an undo says.
const UNWRITTEN: &str = "couldn't write down what was undone";

/// What a whole undo asks: agents' timers started once, their work
/// thawed once, and five things in all, agents' starts let go among
/// them and the other machine asked twice: its node to keep the stop
/// as resumed and, that node taking no word of this machine's, the run.
const WHOLE: [usize; 3] = [1, 1, 5];

/// Whether `line` says a resume of this machine alone, its mark
/// unwritten, and goes on to name no other: the line of a try of the
/// mark alone, which asks nothing of any machine, and of a whole undo
/// of a stop that reached no other.
fn names_here_alone(line: &str) -> bool {
    line.starts_with("<4>resuming every session on here; here couldn't write down what was undone")
        && !line.contains("; mac ")
}

/// A look at `at` by a daemon that minds `tending` from look to look:
/// the lines it journals, and how often it asked for agents' timers
/// started, for work thawed, and for anything at all.
fn minded(
    tending: &mut Tending,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> (Vec<String>, [usize; 3]) {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    here.asked.clear();
    let lines = tending.tend(&plan(), state, "here", at, here);
    let asks = [
        asked_with(here, "--user start -- cadence").len(),
        asked_with(here, "--user thaw").len(),
        here.asked.len(),
    ];
    (lines, asks)
}

/// A stop on everything, resumed, and undone at a look that couldn't
/// mark it, its folder open to write again since: where it is kept,
/// the machine, what the daemon minds of it and what that look asked.
/// None where the folder couldn't be shut, as for root.
fn unmarked(name: &str) -> Option<(PathBuf, Machine, Tending, [usize; 3])> {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    let shut = Shut::at(&state)?;
    let mut tending = Tending::default();
    let (_, first) = minded(&mut tending, &state, 6, &mut here);
    drop(shut);
    Some((state, here, tending, first))
}

#[test]
fn a_daemon_undoes_once_what_it_cant_mark_undone_and_marks_it_once_it_can() {
    let state = scratch("locked-read-only-minded");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let paused = state.join("paused/stop-all-1.json");
    let mut tending = Tending::default();
    let (first, undoing) = minded(&mut tending, &state, 6, &mut here);
    let inside = minded(&mut tending, &state, 7, &mut here);
    let late = minded(&mut tending, &state, 5 + 60_000, &mut here);
    let (retold, again) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    let held_back = minded(&mut tending, &state, 6 + 120_000, &mut here);
    drop(shut);
    let waiting = minded(&mut tending, &state, 7 + 120_000, &mut here);
    let waited = json(&paused)["undone"].is_null();
    let (last, marking) = minded(&mut tending, &state, 6 + 180_000, &mut here);
    let record = json(&paused);
    assert!(
        first.len() == 1 && first[0].contains(UNWRITTEN) && undoing[..2] == [1, 1],
        "a daemon whose undo couldn't be marked starts the stop's timers and thaws its \
         work once, and says the mark it couldn't write: {first:?} {undoing:?}"
    );
    let quiet = (Vec::new(), [0; 3]);
    assert!(
        inside == quiet
            && late == quiet
            && again == [0; 3]
            && retold.len() == 1
            && names_here_alone(&retold[0])
            && held_back == quiet
            && waiting == quiet
            && waited,
        "after that it asks nothing more of the machine. Until its minute is up, a \
         millisecond short of it too, it says nothing; then it tries the mark alone \
         and says so of this machine, the only one its line then names; a \
         minute on, the same words are held back for their hour; and just after, \
         the folder writing again, that try's minute waits, unsaid: {inside:?} \
         {late:?} {retold:?} {again:?} {held_back:?} {waiting:?}"
    );
    assert!(
        marking == [0; 3]
            && record["undone"] == 6
            && record["retry_at"].is_null()
            && last == ["resuming every session on here"],
        "a minute after that it writes that all was undone when it was, asking \
         nothing, and says the resume is done: {marking:?} {last:?} {record}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_daemon_minding_two_stops_undoes_each_once_and_marks_each_once_it_can() {
    let state = scratch("locked-read-only-minded-two");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    // Its timers refused, the first is thawed and left to be tried
    // again a minute on, which its record says; so of systemd's units
    // the first has only timers left to start and the second only
    // work to thaw.
    here.refusing = Some("start -- cadence");
    pause::settle(&plan(), &state, "here", 3, &mut here).expect("settles");
    here.refusing = None;
    pause::stop(&plan(), &state, "stop-all-2", "here", 4, &mut here).expect("stops again");
    resumed(&state, 5);
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let mut tending = Tending::default();
    let mut asks = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here).1;
    let second = asks(6, &mut here);
    let first = asks(3 + 60_000, &mut here);
    let marks = [asks(6 + 60_000, &mut here), asks(3 + 120_000, &mut here)];
    assert!(
        second[..2] == [0, 1] && first[..2] == [1, 0] && marks == [[0; 3]; 2],
        "the second is thawed at the first look and the first's timers started once \
         their retry is due, neither mark written; each is minded apart, so neither \
         is undone again as the other's turn comes, and a minute on from each only \
         its mark is tried: {second:?} {first:?} {marks:?}"
    );
    drop(shut);
    let undone = |stop: &str| json(&state.join(format!("paused/{stop}.json")))["undone"].clone();
    let second = asks(6 + 120_000, &mut here);
    let between = (undone("stop-all-2"), undone("stop-all-1"));
    let first = asks(3 + 180_000, &mut here);
    assert!(
        [second, first] == [[0; 3]; 2]
            && between.0 == 6
            && between.1.is_null()
            && undone("stop-all-1") == 3 + 60_000,
        "and once the folder writes again each is marked undone when it was, at its \
         own next try and no sooner, with nothing asked: {second:?} {first:?} \
         {between:?} {}",
        undone("stop-all-1")
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_an_undo_left_unwritten_is_all_a_daemon_tries_again_each_minute() {
    let state = scratch("locked-read-only-left");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    here.refusing = Some("start -- cadence");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let mut tending = Tending::default();
    let mut asks = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here).1;
    let first = asks(100_000, &mut here);
    // The clock steps back, so what is minded is ahead of it.
    let back = asks(50, &mut here);
    let inside = asks(51, &mut here);
    here.refusing = None;
    let late = asks(49 + 60_000, &mut here);
    let due = asks(50 + 60_000, &mut here);
    let after = asks(50 + 120_000, &mut here);
    assert!(
        first[..2] == [1, 1]
            && back == [1, 0, 2]
            && [inside, late] == [[0; 3]; 2]
            && due == [1, 0, 1]
            && after == [0; 3],
        "the work is thawed once and never again, though the record still names it, \
         and agents' starts and the other machine are asked once: only the timers \
         that wouldn't start are tried again, a refused try looking at what runs, at \
         once where the clock has stepped back behind the last try and each minute \
         otherwise, a millisecond short of it not yet, and once they start nothing \
         more is asked: {first:?} {back:?} {inside:?} {late:?} {due:?} {after:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_clock_stepped_back_still_waits_for_the_retry_a_record_names() {
    let state = scratch("locked-read-only-stepped");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    // Its timers refused, the record says they are tried again a
    // minute on from a hundred seconds.
    here.refusing = Some("start -- cadence");
    pause::settle(&plan(), &state, "here", 100_000, &mut here).expect("settles");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let mut tending = Tending::default();
    let mut asks = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here).1;
    let retried = asks(160_000, &mut here);
    here.refusing = None;
    // The clock steps back behind both the try minded and the retry
    // the record names.
    let back = asks(50, &mut here);
    let waits = asks(160_000, &mut here);
    let due = asks(220_000, &mut here);
    assert!(
        retried == [1, 0, 2] && [back, waits] == [[0; 3]; 2] && due == [1, 0, 1],
        "the timers are tried again when the record says, their record unwritten; a \
         clock stepped back since skips the minute minded and no more, so the retry \
         the record on disk still names is waited for; once the clock is there again \
         the minute minded waits as it did, and the timers are tried when it is up: \
         {retried:?} {back:?} {waits:?} {due:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_written_since_an_undo_went_unmarked_is_taken_as_it_stands() {
    let Some((state, mut here, mut tending, first)) = unmarked("locked-read-only-since") else {
        return;
    };
    // A resume typed undoes it again from the record, which it can
    // write now, and the timers, stopped since, won't start.
    here.timers.clear();
    here.refusing = Some("start -- cadence");
    pause::settle(&plan(), &state, "here", 7, &mut here).expect("settles");
    here.refusing = None;
    let (_, due) = minded(&mut tending, &state, 7 + 60_000, &mut here);
    let record = json(&state.join("paused/stop-all-1.json"));
    assert!(
        first[..2] == [1, 1] && due == [1, 0, 1] && record["undone"] == 7 + 60_000,
        "the daemon held that all was undone at its own look, but the record a \
         resume typed has written since says timers are left, so it starts them, \
         asking nothing else, and marks the stop undone then, not when it first \
         was: {first:?} {due:?} {record}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_is_minded_of_a_stop_is_forgotten_once_a_look_finds_it_standing() {
    let state = scratch("locked-read-only-stood");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    // The stop's own record isn't there to read at one look, which so
    // takes the stop for resumed and undoes it, its mark unwritten.
    let (kept, aside) = (
        state.join("stops/stop-all-1.json"),
        state.join("stop-all-1.aside"),
    );
    fs::rename(&kept, &aside).expect("the stop's record set aside");
    let mut tending = Tending::default();
    let (_, mistaken) = minded(&mut tending, &state, 6, &mut here);
    fs::rename(&aside, &kept).expect("and put back");
    let (_, standing) = minded(&mut tending, &state, 7, &mut here);
    let froze = asked_with(&here, "--user freeze").len();
    resumed(&state, 8);
    let (_, undone) = minded(&mut tending, &state, 9, &mut here);
    assert!(
        mistaken[..2] == [1, 1] && standing[..2] == [0, 0] && froze == 1 && undone == WHOLE,
        "a stop undone at a look that couldn't read it stands at the next, which \
         freezes again what its record names; so once Joel resumes it, it is undone \
         whole at the next look, its work thawed and the other machine asked, \
         whatever was minded of the undo before and however little of its minute is \
         up: {mistaken:?} {standing:?} {froze} {undone:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_found_standing_forgets_only_what_was_minded_of_itself() {
    let Some((state, mut here, mut tending, first)) = unmarked("locked-read-only-stood-beside")
    else {
        return;
    };
    pause::stop(&plan(), &state, "stop-all-2", "here", 7, &mut here).expect("stops again");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let (_, standing) = minded(&mut tending, &state, 8, &mut here);
    resumed(&state, 9);
    let (_, second) = minded(&mut tending, &state, 10, &mut here);
    let (marked, marks) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    assert!(
        first == WHOLE
            && standing[..2] == [0, 0]
            && second == WHOLE
            && marks == [0; 3]
            && marked.len() == 1
            && names_here_alone(&marked[0]),
        "a newer stop found standing forgets nothing minded of the older one beside \
         it, undone and unmarked: once the newer is resumed it alone is undone, and a \
         minute on from the older's undo only its mark is tried, which its line \
         says: {first:?} {standing:?} {second:?} {marks:?} {marked:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

/// A stop on everything said at 1 under a fresh `name` that reached
/// no other machine, so the line of its undo names this one alone,
/// with where its record is kept and where a case sets it aside.
fn alone(name: &str) -> (PathBuf, Machine, [PathBuf; 2]) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let paused = state.join("paused/stop-all-1.json");
    let mut record = json(&paused);
    record["machines"] = serde_json::json!([]);
    fs::write(&paused, record.to_string()).expect("the record of what it paused");
    let kept = [
        state.join("stops/stop-all-1.json"),
        state.join("stop-all-1.aside"),
    ];
    (state, here, kept)
}

/// What opens the line of an undo no resume asked, and ends that
/// opening.
const UNASKED: &str = "<4>no resume of the stop stop-all-1 was read: ";
const SAID_AGAIN: &str = " has to be said again: ";

#[test]
fn an_undo_no_resume_asked_says_so_until_its_mark_is_written() {
    let (state, mut here, [kept, aside]) = alone("locked-read-only-unasked");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    fs::rename(&kept, &aside).expect("the stop's record set aside");
    let mut tending = Tending::default();
    let (first, _) = minded(&mut tending, &state, 6, &mut here);
    let again = minded(&mut tending, &state, 6 + 60_000, &mut here);
    drop(shut);
    let (last, marking) = minded(&mut tending, &state, 6 + 120_000, &mut here);
    let unasked = first.first().and_then(|line| line.split_once(SAID_AGAIN));
    let (why, undo) = unasked.unwrap_or_default();
    assert!(
        first.len() == 1
            && why.starts_with(UNASKED)
            && names_here_alone(&format!("<4>{undo}"))
            && again == (Vec::new(), [0; 3]),
        "an undo no resume asked that couldn't be marked says both in one warning; \
         a minute on, the try of the mark alone is that undo still and says the \
         same words, which are held back for their hour, where words of a resume \
         would be told: {first:?} {again:?}"
    );
    assert_eq!(
        (last, marking),
        (
            vec![format!("{why}{SAID_AGAIN}resuming every session on here")],
            [0; 3]
        ),
        "and the try that writes the mark, asking nothing, says the undo done as \
         a warning that no resume was read, so the last word of it isn't a \
         resume's"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_undo_a_typed_resume_began_is_a_resumes_still_once_its_stops_record_goes() {
    let (state, mut here, [kept, aside]) = alone("typed-then-lost");
    resumed(&state, 5);
    // Agents' timers refuse their start, a step left here.
    here.refusing = Some("--user start -- cadence");
    let typed = pause::settle(&plan(), &state, "here", 7, &mut here).expect("settles");
    fs::rename(&kept, &aside).expect("the stop's record set aside");
    // Each look is a daemon's that minds nothing, as one started
    // since the look before.
    let (left, _) = minded(&mut Tending::default(), &state, 7 + 60_000, &mut here);
    here.refusing = None;
    let (done, _) = minded(&mut Tending::default(), &state, 7 + 120_000, &mut here);
    assert!(
        typed[0].failed.len() == 1
            && left.len() == 1
            && left[0].starts_with("<4>resuming every session on here; here couldn't start ")
            && done == ["resuming every session on here"],
        "a resume typed whose undo left a step here is a resume's undo still at \
         each look after its stop's record went, whichever daemon looks: none \
         says no resume was read, of a stop Joel resumed: {typed:?} {left:?} {done:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_held_back_leaves_what_is_minded_of_an_undo_unmarked_as_it_is() {
    let Some((state, mut here, mut tending, first)) = unmarked("held-back-minded") else {
        return;
    };
    // The folder writes again, so the held look could write a note.
    pause::stop(&plan(), &state, "stop-all-2", "here", 7, &mut here).expect("stops again");
    let (_, standing) = minded(&mut tending, &state, 8, &mut here);
    let record = json(&state.join("paused/stop-all-1.json"));
    resumed(&state, 9);
    let (_, second) = minded(&mut tending, &state, 10, &mut here);
    let (marked, marks) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    assert!(
        first == WHOLE
            && standing[..2] == [0, 0]
            && record["resume_read"].is_null()
            && second == WHOLE
            && marks == [0; 3]
            && marked == ["resuming every session on here"],
        "a look held back by a newer stop writes nothing over the record of a \
         stop undone and unmarked, which it minds: once the newer is resumed it \
         alone is undone, and a minute on from the older's undo only its mark is \
         written: {first:?} {standing:?} {record} {second:?} {marks:?} {marked:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// A stop on everything, under a fresh `name`, that stands again
/// with its pause noting a resume read and a try an hour off, looked
/// at once, at 6, by a daemon that couldn't write the strike of
/// them: the state, the machine, where the stop's record is kept and
/// where a case sets it aside, and what that daemon minds.
fn struck(name: &str) -> (PathBuf, Machine, [PathBuf; 2], Tending) {
    let (state, mut here, kept) = alone(name);
    // The pause notes a resume read and a try an hour off, as an
    // undo that left a machine out of reach does, and its stop
    // stands again, as after a power loss took the resume back.
    let paused = state.join("paused/stop-all-1.json");
    let mut record = json(&paused);
    record["resume_read"] = serde_json::json!(true);
    record["retry_at"] = serde_json::json!(3_600_000);
    record["retry_wait"] = serde_json::json!(1_800_000);
    fs::write(&paused, record.to_string()).expect("the record, noting a resume read");
    // A folder where the record's new copy is put refuses each write
    // whoever asks, root too, whom no shut folder refuses.
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let mut tending = Tending::default();
    let _ = minded(&mut tending, &state, 6, &mut here);
    (state, here, kept, tending)
}

#[test]
fn a_strike_that_cant_be_written_is_minded_for_the_resume_to_come() {
    let (state, mut here, _, mut tending) = struck("locked-read-only-struck-resumed");
    resumed(&state, 7);
    let fresh = minded(&mut Tending::default(), &state, 8, &mut here);
    let (lines, undone) = minded(&mut tending, &state, 8, &mut here);
    assert!(
        fresh == (Vec::new(), [0; 3])
            && undone[..2] == [1, 1]
            && lines.len() == 1
            && names_here_alone(&lines[0]),
        "a stop found standing has the resume and the try its pause notes struck, \
         and the daemon minds the strike it couldn't write: resumed after, the \
         stop is undone at the next look, the hour not waited out, and its undo \
         is said as that resume's, its mark unwritten; a daemon started since \
         minds nothing and waits for the try the record names: {fresh:?} \
         {undone:?} {lines:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_strike_that_cant_be_written_outlasts_its_stops_record_going() {
    let (state, mut here, [kept, aside], mut tending) = struck("locked-read-only-struck");
    fs::rename(&kept, &aside).expect("the stop's record set aside");
    let fresh = minded(&mut Tending::default(), &state, 7, &mut here);
    // The timers won't start at the try, whose record goes unwritten too.
    here.refusing = Some("start -- cadence");
    let (lines, undone) = minded(&mut tending, &state, 7, &mut here);
    here.refusing = None;
    let (_, again) = minded(&mut tending, &state, 7 + 60_000, &mut here);
    assert!(
        fresh == (Vec::new(), [0; 3])
            && undone[..2] == [1, 1]
            && lines.len() == 1
            && lines[0].starts_with(UNASKED)
            && lines[0].contains(", tried again each minute")
            && !lines[0].contains("until the try its record notes")
            && again[..2] == [1, 0],
        "a stop found standing has the resume and the try its pause notes struck, \
         and the daemon minds the strike it couldn't write: its record gone at \
         the next look, the undo is tried then, the hour not waited out, and \
         says no resume was read; the timers that try left are tried a minute \
         on, as its line says, the hour struck waited out by no try after; a \
         daemon started since minds nothing and waits for the try the record \
         names: {fresh:?} {undone:?} {lines:?} {again:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_read_while_another_stop_held_its_undo_back_is_a_resumes_once_its_record_goes() {
    let (state, mut here, [kept, _]) = alone("held-back-then-lost");
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
    // The first alone is resumed, as where a copy of it another
    // machine resumed is brought here.
    let mut record = json(&kept);
    record["resumed"] = serde_json::json!({"at": 3, "by": "joel"});
    fs::write(&kept, record.to_string()).expect("the first, resumed");
    let mut tending = Tending::default();
    let (_, held) = minded(&mut tending, &state, 4, &mut here);
    let noted = json(&state.join("paused/stop-all-1.json"))["resume_read"].clone();
    fs::remove_file(&kept).expect("the first's record is lost");
    resumed(&state, 5);
    let (undone, _) = minded(&mut tending, &state, 6, &mut here);
    assert!(
        held[..2] == [0, 0]
            && noted == true
            && undone.len() == 2
            && undone.contains(&"resuming every session on here".to_owned())
            && !undone.iter().any(|line| line.starts_with(UNASKED)),
        "a stop resumed while another stands is undone by no look yet, so the look \
         notes the resume it read; its record lost before the other is resumed, \
         its undo is that resume's, said as one, and no line says no resume was \
         read of a stop Joel resumed: {held:?} {noted} {undone:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_read_by_a_look_that_waits_a_try_is_a_resumes_once_its_record_goes() {
    let (state, mut here, [kept, aside]) = alone("waited-then-lost");
    // No record of the stop at the first try, which the timers
    // refuse, so it notes a try a minute on.
    fs::rename(&kept, &aside).expect("the stop's record set aside");
    let mut tending = Tending::default();
    here.refusing = Some("start -- cadence");
    let (first, _) = minded(&mut tending, &state, 6, &mut here);
    here.refusing = None;
    // Back before that try, resumed, and gone again by it.
    let mut record = json(&aside);
    record["resumed"] = serde_json::json!({"at": 7, "by": "joel"});
    fs::write(&kept, record.to_string()).expect("the stop's record back, resumed");
    let waited = minded(&mut tending, &state, 8, &mut here);
    let noted = json(&state.join("paused/stop-all-1.json"))["resume_read"].clone();
    fs::remove_file(&kept).expect("the stop's record is lost");
    let (undone, asks) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    assert!(
        first.len() == 1
            && first[0].starts_with(UNASKED)
            && waited == (Vec::new(), [0; 3])
            && noted == true
            && undone == ["resuming every session on here"]
            && asks[..2] == [1, 0],
        "a try that found no record of its stop says no resume was read; a look \
         that waits the try it left reads the stop resumed, asks and says \
         nothing, and notes the resume, so the try that comes is that resume's \
         though the record is lost again before it: it starts the timers the \
         first left, thaws nothing again, and says the undo whole as a resume's \
         is said: {first:?} {waited:?} {noted} {undone:?} {asks:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_found_standing_has_its_resume_told_when_it_comes() {
    let (state, mut here, [kept, aside]) = alone("locked-read-only-stood-told");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    fs::rename(&kept, &aside).expect("the stop's record set aside");
    let mut tending = Tending::default();
    let (mistaken, _) = minded(&mut tending, &state, 6, &mut here);
    fs::rename(&aside, &kept).expect("and put back");
    let (standing, _) = minded(&mut tending, &state, 7, &mut here);
    fs::rename(&kept, &aside).expect("set aside again");
    let (again, _) = minded(&mut tending, &state, 8, &mut here);
    fs::rename(&aside, &kept).expect("and put back again");
    let (stood, _) = minded(&mut tending, &state, 9, &mut here);
    resumed(&state, 10);
    let (told, _) = minded(&mut tending, &state, 11, &mut here);
    let nth = |nth: usize| format!("line {nth} of at most 4 in the last hour");
    // The look that found no record says so ahead of its undo's line.
    let unasked = mistaken.first().and_then(|line| {
        let (why, undo) = line.split_once(SAID_AGAIN)?;
        Some((why.to_owned(), format!("<4>{undo}")))
    });
    let (why, undo) = unasked.unwrap_or_default();
    assert!(
        mistaken.len() == 1
            && why.starts_with(UNASKED)
            && names_here_alone(&undo)
            && undo.ends_with(&nth(1))
            && again == [mistaken[0].replace(&nth(1), &nth(2))]
            && told == [undo.replace(&nth(1), &nth(3))],
        "a look that found no record of a stop undid what it paused, saying that no \
         resume was read, and told the mark unwritten; found standing since, the \
         stop is undone afresh by a look that finds no record again, which says \
         the same words as the second of the hour's lines, not held back as told \
         within the hour; found standing once more, its resume is told at the \
         first look after it comes, in the words of an undo a resume asked, as \
         the third: {mistaken:?} {standing:?} {again:?} {stood:?} {told:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_daemon_that_minded_none_of_a_typed_undo_left_unmarked_takes_the_whole_of_it_again() {
    let state = scratch("locked-mark-in-the-way");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    // A folder where the record's new copy is put refuses the write
    // whoever asks, root too, whom no shut folder refuses (ahead.rs).
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 7, &mut here).expect("settles");
    let line = pause::typed::line(&pause::typed::Typed {
        resumed: &[],
        undone: &took,
        left: &[],
        unplanned: None,
        refused: &[],
        stands: None,
        beside: &pause::typed::Beside::default(),
        unkept: None,
    });
    let paused = state.join("paused/stop-all-1.json");
    assert!(
        super::unwritten(&took) == 1
            && took[0].machine == "here"
            && took[0].failed.len() == 1
            && took[1..].iter().all(|one| one.failed.is_empty())
            && asked_with(&here, "--user thaw").len() == 1
            && asked_with(&here, "machine=mac").len() == 1
            && line.ends_with("; agents carry on within a minute\n")
            && json(&paused)["undone"].is_null(),
        "a resume typed thaws what the stop froze and asks the Mac, the mark it \
         couldn't write the one step not taken, this machine's, which holds nothing, \
         so its line says agents carry on: {took:?} {line:?} {:?}",
        here.asked
    );
    fs::remove_dir(&way).expect("the way cleared");
    let (told, asks) = minded(&mut Tending::default(), &state, 7 + 60_000, &mut here);
    assert!(
        told == ["resuming every session on here and mac"]
            && asks == WHOLE
            && asked_with(&here, "machine=mac").len() == 1
            && json(&paused)["undone"] == 7 + 60_000,
        "and a daemon's look, which minded nothing of an undo it didn't take, takes \
         the whole of it again once the record can be written, as the record still \
         says all of it is owed: it starts the timers, thaws and asks the Mac anew, \
         each of which changes nothing done already, marks the pause undone and says \
         the resume in one line: {told:?} {asks:?} {} {:?}",
        json(&paused),
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}
