//! What a held pause folder leaves a resume and a new stop-all to do, as
//! the journal's line for looks passed over says of each.

use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use pineapple::pause;

use super::{json, machine, plan, resumed, scratch, tend};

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
fn a_new_stop_all_where_none_stands_waits_on_a_held_pause_folder() {
    let state = scratch("locked-stop");
    let lock = held(&state);
    let (about, heard) = mpsc::channel();
    let stopping = thread::spawn({
        let state = state.clone();
        move || {
            let mut here = machine();
            about.send(()).expect("the case waits to hear");
            pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).map(|_| ())
        }
    });
    heard.recv().expect("the stop is about to be asked");
    // Long enough for a stop that didn't wait to finish; one that waits
    // is found waiting however slow the machine.
    thread::sleep(Duration::from_millis(300));
    assert!(
        !stopping.is_finished() && pause::stands(&state).is_none() && !state.join("stops").exists(),
        "a stop-all asked while the pause folder is held waits on it, and writes no \
         record while it does"
    );
    lock.unlock().expect("let go");
    let stopped = stopping.join().expect("the stop's thread");
    assert!(
        stopped.is_ok() && pause::stands(&state).as_deref() == Some("stop-all-1"),
        "and it stops once the lock is let go: {stopped:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
