//! What a held pause folder leaves a resume and a new stop-all to do, as
//! the journal's line for looks passed over says of each; what a lock
//! that can't be opened for writing leaves a look; and what an undo
//! whose record can't be written leaves the next.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use pineapple::pause::{self, Runs, Tending, Took};

use super::{
    FORKS, FROZEN, Machine, asked_with, json, machine, plan, resumed, running, scratch, tend,
};

/// A machine that counts what it is asked where a case can read it
/// while another thread has the machine.
struct Counted {
    machine: Machine,
    asks: Arc<AtomicUsize>,
}

impl Runs for Counted {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        self.asks.fetch_add(1, Ordering::SeqCst);
        self.machine.run(program, args)
    }

    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        self.asks.fetch_add(runs.len(), Ordering::SeqCst);
        self.machine.run_all(runs)
    }
}

/// A machine that, at each thing it is asked, asks the pause folder's
/// lock as another reader of it would, shared with any holder that
/// shares, and counts the asks let in: none while whoever asks the
/// machine holds the lock against every other.
struct Probing {
    machine: Machine,
    lock: PathBuf,
    asks: usize,
    let_in: usize,
}

impl Probing {
    fn probe(&mut self) {
        self.asks += 1;
        let lock = fs::File::open(&self.lock).expect("the lock opens for reading");
        match lock.try_lock_shared() {
            Err(fs::TryLockError::WouldBlock) => {}
            Ok(()) => self.let_in += 1,
            Err(fs::TryLockError::Error(error)) => panic!("the lock couldn't be asked: {error}"),
        }
    }
}

impl Runs for Probing {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        self.probe();
        self.machine.run(program, args)
    }

    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        self.probe();
        self.machine.run_all(runs)
    }
}

/// The pause folder's lock under `state`, held as by a stop or a resume
/// that hangs.
fn held(state: &Path) -> fs::File {
    fs::create_dir_all(state.join("paused")).expect("the pause folder");
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(state.join("paused/.lock"))
        .expect("the pause folder's lock");
    lock.lock().expect("held");
    lock
}

/// The pause folder shut to writing until this goes, and its lock with
/// it where there is one, as on a disk gone read-only, unless a case
/// leaves the lock one that writes.
struct Shut {
    folder: PathBuf,
    /// How a write is refused here: opening the lock for writing, or
    /// making a file in the folder where the lock is left one that
    /// writes. A disk gone read-only refuses it another way, which no
    /// case can make, so none names the way: the lock is opened for
    /// reading whatever the refusal.
    refused: ErrorKind,
}

impl Shut {
    /// The pause folder under `state` shut, and its lock with it; none
    /// where the lock opens for writing all the same, as for root, so a
    /// case has nothing to show, and says so as the carrier's shut
    /// folder does (held.rs).
    fn at(state: &Path) -> Option<Shut> {
        Shut::with(state, 0o444)
    }

    /// The pause folder under `state` shut, its lock left at the mode
    /// `lock`; none where what that shuts is written all the same.
    fn with(state: &Path, lock: u32) -> Option<Shut> {
        let folder = state.join("paused");
        fs::create_dir_all(&folder).expect("the pause folder");
        let mut shut = Shut {
            folder,
            refused: ErrorKind::Other,
        };
        shut.modes(0o555, lock).expect("the pause folder shut");
        // The lock where it is shut too, and otherwise a file the
        // folder would have to take.
        let shut_to = if lock & 0o200 == 0 { ".lock" } else { ".probe" };
        let probe = shut.folder.join(shut_to);
        if let Err(refused) = fs::File::options().create(true).append(true).open(probe) {
            shut.refused = refused.kind();
            return Some(shut);
        }
        eprintln!("what is shut is written here all the same, as for root: nothing to show");
        drop(shut);
        let _ = fs::remove_dir_all(state);
        None
    }

    /// The lock's mode set where there is one, and then the folder's,
    /// whose failing is the answer: a folder that couldn't be shut
    /// shows nothing, and isn't taken for one root writes through.
    fn modes(&self, folder: u32, lock: u32) -> std::io::Result<()> {
        let _ = fs::set_permissions(self.folder.join(".lock"), fs::Permissions::from_mode(lock));
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(folder))
    }
}

impl Drop for Shut {
    /// Opened again however the case ends, so a later run can clear it.
    fn drop(&mut self) {
        let _ = self.modes(0o755, 0o644);
    }
}

/// A look at `at`, however it ends.
fn looked(state: &Path, at: u64, machine: &mut dyn Runs) -> std::io::Result<pause::Tended> {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    pause::tend(&plan(), state, "here", at, machine)
}

#[test]
fn a_look_whose_lock_opens_only_for_reading_still_freezes_the_work_its_record_names() {
    let state = scratch("locked-read-only");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let before = json(&state.join("paused/stop-all-1.json"));
    here.units
        .push(running("1dzylj-probe.service", "jobs.slice"));
    here.asked.clear();
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let tended = looked(&state, 2, &mut here);
    let froze = asked_with(&here, "--user freeze");
    assert!(
        tended.as_ref().is_ok_and(|tended| !tended.skipped
            && tended.stood == ["stop-all-1"]
            && tended
                .unheld
                .iter()
                .any(|one| one.what == "work" && one.why.contains("started since the stop")))
            && froze == [format!("systemctl --user freeze -- {FROZEN}")],
        "a look that can open the lock only for reading goes on: the work its record \
         names is frozen again, and what it couldn't write, so what started since runs \
         on, is told: {tended:?} {froze:?}"
    );
    assert!(
        json(&state.join("paused/stop-all-1.json")) == before,
        "the stand-in holds: nothing was written under the shut folder"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_past_a_lock_held_for_reading_still_refuses_the_starts_its_record_names() {
    let state = scratch("locked-read-only-starts");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let named = json(&state.join("paused/stop-all-1.json"))["starts"].clone();
    // Something lets the starts go, as a switch does.
    here.held.clear();
    here.asked.clear();
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let tended = looked(&state, 60_001, &mut here);
    assert!(
        named == serde_json::json!([""])
            && asked_with(&here, "mycelium starts")
                == ["mycelium starts list", "mycelium starts stop"]
            && here.held.contains("")
            && tended.as_ref().is_ok_and(|tended| !tended.skipped
                && tended.refused == [""]
                && tended
                    .unheld
                    .iter()
                    .any(|one| one.why.starts_with("couldn't note that agents' starts"))),
        "a minute on, a look that can open the lock only for reading asks refused again \
         the starts its record names, listed and found open, and tells the note it couldn't \
         write: {tended:?} {:?}",
        here.asked
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lock_opened_for_reading_is_the_lock_a_stop_or_a_resume_holds() {
    let state = scratch("locked-read-only-held");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let lock = held(&state);
    here.asked.clear();
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let passed = looked(&state, 2, &mut here);
    assert!(
        passed.as_ref().is_ok_and(|passed| passed.skipped) && here.asked.is_empty(),
        "a look that can open the lock only for reading is passed over while another \
         holds it, asking nothing: {passed:?} {:?}",
        here.asked
    );
    lock.unlock().expect("let go");
    // As a disk gone read-only leaves every holder: opened for reading.
    let reading = fs::File::open(state.join("paused/.lock")).expect("the lock opens for reading");
    reading.lock().expect("held by one that reads");
    let passed = looked(&state, 3, &mut here);
    assert!(
        passed.as_ref().is_ok_and(|passed| passed.skipped) && here.asked.is_empty(),
        "and while one that opened it for reading holds it, as each does where none \
         can write: {passed:?} {:?}",
        here.asked
    );
    reading.unlock().expect("let go");
    let tended = looked(&state, 4, &mut here);
    assert!(
        tended.as_ref().is_ok_and(|tended| !tended.skipped) && !here.asked.is_empty(),
        "and goes on once it is let go: {tended:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_a_look_and_a_resume_typed_each_hold_the_lock_against_every_other() {
    let state = scratch("locked-read-only-holds");
    let mut here = Probing {
        machine: machine(),
        lock: state.join("paused/.lock"),
        asks: 0,
        let_in: 0,
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let at_stop = here.asks;
    let written = looked(&state, 2, &mut here);
    let at_look = here.asks;
    resumed(&state, 3);
    let typed = pause::settle(&plan(), &state, "here", 4, &mut here);
    assert!(
        written.is_ok()
            && typed.is_ok()
            && at_stop > 0
            && at_look > at_stop
            && here.asks > at_look
            && here.let_in == 0,
        "a stop, a look and a resume typed, each on a lock opened for writing, hold it \
         against a reader that would share it, at each thing they ask: {at_stop}, \
         {at_look} and {} asks, {} let in, {written:?} {typed:?}",
        here.asks,
        here.let_in
    );
    pause::stop(&plan(), &state, "stop-all-2", "here", 5, &mut here).expect("stops again");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let before = here.asks;
    let read = looked(&state, 6, &mut here);
    let at_look = here.asks;
    resumed(&state, 7);
    let typed = pause::settle(&plan(), &state, "here", 8, &mut here);
    assert!(
        read.is_ok() && at_look > before && here.asks > at_look && here.let_in == 0,
        "and so does a look that could open it only for reading, and a resume typed \
         that undoes past one, at each of the things they ask: {before} {at_look} {} \
         asks, {} let in, {read:?} {typed:?}",
        here.asks,
        here.let_in
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_with_no_lock_and_none_to_be_made_fails_saying_why() {
    let state = scratch("locked-none-made");
    let mut here = machine();
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let tended = looked(&state, 2, &mut here);
    assert!(
        shut.refused != ErrorKind::NotFound
            && tended.as_ref().is_err_and(|why| why.kind() == shut.refused)
            && here.asked.is_empty(),
        "where no lock was made before and none can be, the look fails with why it \
         couldn't be made, not with the lock not being there: {tended:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_asks_a_lock_it_can_write_and_fails_whole_without_one() {
    let state = scratch("locked-read-only-stop");
    let mut here = machine();
    held(&state).unlock().expect("a lock made and let go");
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let stopped = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    assert!(
        stopped
            .as_ref()
            .is_err_and(|why| why.kind() == shut.refused)
            && !state.join("stops").exists()
            && here.asked.is_empty(),
        "a stop that can't write the pause folder's lock fails there, though its own \
         record's folder would take it: no record stands with nothing held, and nothing \
         is asked: {stopped:?} {:?}",
        here.asked
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_under_a_shut_folder_whose_lock_still_writes_stands_with_nothing_held() {
    let state = scratch("locked-folder-shut-stop");
    let mut here = machine();
    held(&state).unlock().expect("a lock made and let go");
    let Some(shut) = Shut::with(&state, 0o644) else {
        return;
    };
    let stopped = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    let told = stopped
        .as_ref()
        .map_or_else(ToString::to_string, |_| String::new());
    assert!(
        told.contains("stands with nothing stopped or frozen")
            && stopped
                .as_ref()
                .is_err_and(|why| why.kind() == shut.refused)
            && state.join("stops/stop-all-1.json").exists()
            && !state.join("paused/stop-all-1.json").exists()
            && here.asked.is_empty(),
        "it is the lock's own writing a stop asks, not its folder's: past a lock that \
         opens for writing the stop keeps its own record and is answered as standing \
         with nothing held, as it was before a look could read the lock: {stopped:?} {:?}",
        here.asked
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

/// How many steps of `took` say that what was undone couldn't be
/// written down.
fn unwritten(took: &[Took]) -> usize {
    took.iter()
        .flat_map(|one| &one.failed)
        .filter(|step| step.starts_with("couldn't write down what was undone: "))
        .count()
}

#[test]
fn a_resumed_stop_past_a_lock_held_for_reading_is_undone_and_its_unwritten_mark_told() {
    let state = scratch("locked-read-only-undo");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    let thaws = |here: &Machine| asked_with(here, "--user thaw").len();
    here.asked.clear();
    let look = looked(&state, 6, &mut here);
    let at_look = thaws(&here);
    here.asked.clear();
    let typed = pause::settle(&plan(), &state, "here", 7, &mut here);
    // The one step not taken is this machine's, and is the mark.
    let told = |took: &[Took]| {
        unwritten(took) == 1 && took[0].machine == "here" && took[0].failed.len() == 1
    };
    assert!(
        at_look == 1
            && thaws(&here) == 1
            && look.as_ref().is_ok_and(|look| look.took.len() == 1
                && look.took[0].0 == "stop-all-1"
                && told(&look.took[0].1))
            && typed.as_ref().is_ok_and(|took| told(took))
            && json(&state.join("paused/stop-all-1.json"))["undone"].is_null(),
        "a look, and a resume typed, each thaw what the stop froze and answer, its \
         mark that couldn't be written the one step this machine couldn't take: \
         {look:?} {typed:?} {:?}",
        here.asked
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn each_of_two_resumed_stops_is_undone_though_neither_mark_can_be_written() {
    let state = scratch("locked-read-only-two");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    // Its timers refused, the first is thawed and left to be tried
    // again a minute on, which its record says.
    here.refusing = Some("start -- cadence");
    pause::settle(&plan(), &state, "here", 3, &mut here).expect("settles");
    here.refusing = None;
    pause::stop(&plan(), &state, "stop-all-2", "here", 4, &mut here).expect("stops again");
    resumed(&state, 5);
    let Some(shut) = Shut::at(&state) else {
        return;
    };
    // Of systemd's units the first has only its timers left to start
    // and the second only work to thaw, so what is asked of systemd
    // says which was undone. The second's undo lets agents' starts go
    // and asks the other machine too, which nothing here counts.
    let mut undone = |look: Option<u64>| {
        here.asked.clear();
        let marks = match look {
            Some(at) => looked(&state, at, &mut here)
                .map(|look| look.took.iter().map(|(_, took)| unwritten(took)).sum()),
            None => {
                pause::settle(&plan(), &state, "here", 7, &mut here).map(|took| unwritten(&took))
            }
        };
        let (starts, thaws) = (
            asked_with(&here, "--user start -- cadence").len(),
            asked_with(&here, "--user thaw").len(),
        );
        (marks.ok(), starts, thaws)
    };
    let (early, typed, late) = (undone(Some(6)), undone(None), undone(Some(3 + 60_000)));
    assert!(
        early == (Some(1), 0, 1) && typed == (Some(2), 1, 1) && late == (Some(2), 1, 1),
        "a look while the first's retry is still to come undoes the second alone; a \
         resume typed, and a look once that retry is due, undo both, the first's \
         unwritten mark a step of its own that holds up nothing of the second: \
         {early:?} {typed:?} {late:?} {:?}",
        here.asked
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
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
    let (_, inside) = minded(&mut tending, &state, 7, &mut here);
    let (_, again) = minded(&mut tending, &state, 6 + 60_000, &mut here);
    drop(shut);
    let (_, waiting) = minded(&mut tending, &state, 7 + 60_000, &mut here);
    let waited = json(&paused)["undone"].is_null();
    let (last, marking) = minded(&mut tending, &state, 6 + 120_000, &mut here);
    let record = json(&paused);
    let unwritten = "couldn't write down what was undone";
    assert!(
        first.iter().any(|line| line.contains(unwritten))
            && undoing[1] == 1
            && [inside, again, waiting, marking] == [[0; 3]; 4]
            && waited
            && record["undone"] == 6
            && record["retry_at"].is_null()
            && !last.is_empty()
            && !last.iter().any(|line| line.contains("couldn't")),
        "a daemon whose undo couldn't be marked says so and asks nothing more of the \
         machine: a minute on it tries the mark alone, and a minute after that, \
         the folder writing again, writes that all was undone when it was, and \
         says the resume is done: {first:?} {undoing:?} {inside:?} {again:?} \
         {waiting:?} {marking:?} {last:?} {record}"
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
            && back[..2] == [1, 0]
            && inside == [0; 3]
            && due[..2] == [1, 0]
            && after == [0; 3],
        "the work is thawed once and never again, though the record still names it: \
         only the timers that wouldn't start are tried again, at once where the \
         clock has stepped back behind the last try and each minute otherwise, and \
         once they start nothing more is asked: {first:?} {back:?} {inside:?} \
         {due:?} {after:?}"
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
        first[..2] == [1, 1] && due[..2] == [1, 0] && record["undone"] == 7 + 60_000,
        "the daemon held that all was undone at its own look, but the record a \
         resume typed has written since says timers are left, so it starts them \
         and marks the stop undone then, not when it first was: {first:?} {due:?} \
         {record}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// What `asked` answers once `lock` is let go, having been found still
/// waiting, and `untouched` still so, some time after it was asked.
fn waited<T: Send + 'static>(
    lock: &fs::File,
    asked: impl FnOnce() -> T + Send + 'static,
    untouched: impl Fn() -> bool,
) -> T {
    let (about, heard) = mpsc::channel();
    let asking = thread::spawn(move || {
        about.send(()).expect("the case waits to hear");
        asked()
    });
    heard.recv().expect("it is about to be asked");
    // Long enough for one that didn't wait to finish; one that waits is
    // found waiting however slow the machine.
    thread::sleep(Duration::from_millis(300));
    assert!(
        !asking.is_finished() && untouched(),
        "what is asked while the pause folder is held waits on it, and changes nothing \
         while it does"
    );
    lock.unlock().expect("let go");
    asking.join().expect("the thread that asked")
}

#[test]
fn a_resume_on_a_held_pause_folder_ends_its_stop_and_undoes_nothing_until_let_go() {
    let state = scratch("locked-resume");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let lock = held(&state);
    resumed(&state, 5);
    here.asked.clear();
    let passed = tend(&state, 6, &mut here);
    let record = json(&state.join("paused/stop-all-1.json"));
    assert!(
        pause::stands(&state).is_none()
            && passed.skipped
            && passed.took.is_empty()
            && here.asked.is_empty()
            && record["undone"].is_null(),
        "a resume while the pause folder is held ends its stop, and the look after is \
         passed over, so what the stop paused is left as it is: {passed:?} {record}"
    );
    lock.unlock().expect("let go");
    let looked = tend(&state, 7, &mut here);
    assert!(
        looked.took.iter().any(|(id, _)| id == "stop-all-1")
            && here.asked.iter().any(|asked| asked.contains(" thaw "))
            && tend(&state, 8, &mut here).took.is_empty(),
        "and the look after the lock is let go undoes it, once: {looked:?} {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_typed_at_a_terminal_waits_on_a_held_pause_folder_to_undo() {
    let state = scratch("locked-settle");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let lock = held(&state);
    resumed(&state, 5);
    here.asked.clear();
    let paused = state.join("paused/stop-all-1.json");
    let asks = Arc::new(AtomicUsize::new(0));
    let mut here = Counted {
        machine: here,
        asks: Arc::clone(&asks),
    };
    let (took, asked) = waited(
        &lock,
        {
            let state = state.clone();
            move || {
                let took = pause::settle(&plan(), &state, "here", 6, &mut here);
                (took.map(|took| took.len()), here.machine.asked)
            }
        },
        || asks.load(Ordering::SeqCst) == 0 && json(&paused)["undone"].is_null(),
    );
    assert!(
        took.as_ref().is_ok_and(|took| *took > 0)
            && asked.iter().any(|asked| asked.contains(" thaw "))
            && !json(&paused)["undone"].is_null(),
        "the undo of a resume typed at a terminal waits on the lock, asking nothing \
         of the machine while it does, and is done once it is let go: {took:?} {asked:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_new_stop_all_where_none_stands_waits_on_a_held_pause_folder() {
    let state = scratch("locked-stop");
    let lock = held(&state);
    let stopped = waited(
        &lock,
        {
            let state = state.clone();
            move || {
                let mut here = machine();
                pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).map(|_| ())
            }
        },
        || pause::stands(&state).is_none() && !state.join("stops").exists(),
    );
    assert!(
        stopped.is_ok() && pause::stands(&state).as_deref() == Some("stop-all-1"),
        "a stop-all asked while the pause folder is held writes no record until it is \
         let go, and stops then: {stopped:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
