//! What a held pause folder leaves a resume and a new stop-all to do, as
//! the journal's line for looks passed over says of each.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use pineapple::pause::{self, Runs};

use super::{Machine, json, machine, plan, resumed, scratch, tend};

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
