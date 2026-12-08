//! What a daemon minds, from look to look, of an undo whose record
//! couldn't be written: what it undid isn't undone again, what it left
//! is tried again each minute, and so is the writing.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Tending};

use super::super::{FORKS, Machine, asked_with, json, machine, plan, resumed, scratch};
use super::Shut;

/// What a step that couldn't write down an undo says.
const UNWRITTEN: &str = "couldn't write down what was undone";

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
    let (retold, again) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    drop(shut);
    let waiting = minded(&mut tending, &state, 7 + 60_000, &mut here);
    let waited = json(&paused)["undone"].is_null();
    let (last, marking) = minded(&mut tending, &state, 6 + 120_000, &mut here);
    let record = json(&paused);
    assert!(
        first.len() == 1 && first[0].contains(UNWRITTEN) && undoing[..2] == [1, 1],
        "a daemon whose undo couldn't be marked starts the stop's timers and thaws its \
         work once, and says the mark it couldn't write: {first:?} {undoing:?}"
    );
    let quiet = (Vec::new(), [0; 3]);
    assert!(
        inside == quiet
            && again == [0; 3]
            && retold.len() == 1
            && retold[0].contains(UNWRITTEN)
            && waiting == quiet
            && waited,
        "after that it asks nothing more of the machine: inside the minute it says \
         nothing; a minute on it tries the mark alone and says that it is still \
         unwritten; and just after, the folder writing again, that try's minute \
         waits, unsaid: {inside:?} {retold:?} {again:?} {waiting:?}"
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
    let written = [asks(6 + 120_000, &mut here), asks(3 + 180_000, &mut here)];
    let undone = |stop: &str| json(&state.join(format!("paused/{stop}.json")))["undone"].clone();
    assert!(
        written == [[0; 3]; 2] && undone("stop-all-2") == 6 && undone("stop-all-1") == 3 + 60_000,
        "and once the folder writes again each is marked undone when it was, at its \
         own next try, with nothing asked: {written:?} {} {}",
        undone("stop-all-1"),
        undone("stop-all-2")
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
    let due = asks(50 + 60_000, &mut here);
    let after = asks(50 + 120_000, &mut here);
    assert!(
        first[..2] == [1, 1]
            && back == [1, 0, 2]
            && inside == [0; 3]
            && due == [1, 0, 1]
            && after == [0; 3],
        "the work is thawed once and never again, though the record still names it, \
         and agents' starts and the other machine are asked once: only the timers \
         that wouldn't start are tried again, a refused try looking at what runs, at \
         once where the clock has stepped back behind the last try and each minute \
         otherwise, and once they start nothing more is asked: {first:?} {back:?} \
         {inside:?} {due:?} {after:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_written_since_an_undo_went_unmarked_is_taken_as_it_stands() {
    let state = scratch("locked-read-only-since");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let mut tending = Tending::default();
    let (_, first) = minded(&mut tending, &state, 6, &mut here);
    drop(shut);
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
    resumed(&state, 8);
    let (_, undone) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    assert!(
        mistaken[1] == 1 && standing[1] == 0 && undone[1] == 1,
        "a stop undone at a look that couldn't read it stands at the next, which \
         holds again what its record names; so once Joel resumes it its work is \
         thawed, whatever was minded of the undo before: {mistaken:?} {standing:?} \
         {undone:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}
