//! A holder told to end while its node's claim stands on its parked
//! hold, a wake kept under it: the holder is a `mycelium` process of
//! its own, as a scope holds it, told as its scope's stop tells it.
//! A claim holds back each start of a parked program and never its
//! holder's end, and the mark goes with the hold's other files, so a
//! hold taken again as that id finds no claim on it. A holder killed
//! takes nothing away, so the mark it left goes with its record as
//! the hold is ended by its id.

use std::fs;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use mycelium::hold::{Said, socket};
use notify::{RecursiveMode, Watcher};

mod homes;
mod process;
mod timed;

/// The folder of holds under a home here, as the command names it.
const HELD: &str = "r/mycelium/work.held";

/// Where the holder of these cases answers, counted from its home's
/// own name: what a home has to leave room for.
const ANSWERS_AT: &str = "/r/mycelium/work.held/parked1.sock";

/// How long anything here has to happen before the test gives up.
const PATIENCE: Duration = Duration::from_secs(60);

/// What a window is told as a wake is kept under a claim, as this
/// case looks for it.
const KEPT_SAYS: &str = "Being moved to another machine";

/// A process that is stopped when the test is done with it.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended has nothing to stop, and is waited for all
        // the same, so none is left for the test's own process to reap.
        let _ = self.0.kill().and_then(|()| self.0.wait());
    }
}

/// A holder of a program that parks as it starts, held as `parked1`
/// and run as a machine whose runtime folder is under `home`,
/// answering once the socket its windows join is made.
fn holder(home: &Path) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let folder = home.to_str().expect("a home named in words");
    let told = ["holder", "--id", "parked1", "--folder", folder];
    let holder = process::mycelium(home, &[&told[..], &["--", "sh", "-c", "exit 75"]].concat())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let holder = Running(holder);
    let answers = socket(&home.join(HELD), "parked1");
    process::made(&home.join("r"), &answers, PATIENCE);
    holder
}

/// Reads `window` until it has shown `wanted`, failing past the test's
/// patience with what it did show.
fn sees(window: &mut UnixStream, wanted: &str) {
    let (mut seen, mut buffer) = (String::new(), [0u8; 4096]);
    while !seen.contains(wanted) {
        match timed::read(window, &mut buffer, PATIENCE) {
            Ok(read @ 1..) => seen.push_str(&String::from_utf8_lossy(&buffer[..read])),
            read => panic!(
                "the window never showed {wanted:?}; it showed {seen:?}, its last read {read:?}"
            ),
        }
    }
}

/// Waits until the record at `path` says what `wanted` holds of,
/// read as JSON at each change in its folder, failing past the
/// test's patience with what it said last.
fn says(path: &Path, wanted: impl Fn(&serde_json::Value) -> bool) {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    let held = path.parent().expect("its folder");
    watcher
        .watch(held, RecursiveMode::NonRecursive)
        .expect("the folder of holds is watched");
    let until = Instant::now() + PATIENCE;
    loop {
        let said: Option<serde_json::Value> = fs::read(path)
            .ok()
            .and_then(|said| serde_json::from_slice(&said).ok());
        if said.as_ref().is_some_and(&wanted) {
            return;
        }
        let left = until.saturating_duration_since(Instant::now());
        assert!(
            !left.is_zero(),
            "{} never said what was waited for; it said {said:?}",
            path.display()
        );
        // A watch that fails or runs out has the record read again.
        let _ = told.recv_timeout(left);
    }
}

/// Lays a mark on the hold `parked1` in `held` as a node lays it,
/// staged and renamed, its claimer this test's own process, which
/// runs for as long as a case does; answers where it lies.
fn lays(held: &Path) -> std::path::PathBuf {
    let claimer = std::process::id();
    let started = mycelium::receptor::started_at(claimer).expect("when this process started");
    let mark = held.join("parked1.claimed");
    let claim =
        serde_json::json!({"carry": "c-1", "run": "run-1", "pid": claimer, "pid_started": started});
    let staged = held.join(".parked1.claimed.tmp");
    fs::write(&staged, claim.to_string()).expect("the mark is staged");
    fs::rename(&staged, &mark).expect("the mark is laid");
    mark
}

#[test]
fn a_holder_told_to_end_under_a_claim_ends_and_takes_the_mark_with_it() {
    let home = homes::short_home(ANSWERS_AT.len());
    let holder = holder(home.path());
    let held = home.path().join(HELD);
    let record = held.join("parked1.json");
    says(&record, |said| said["parked"] == true);
    let mark = lays(&held);
    says(&record, |said| said["claimed"] == "run-1");
    // A key is kept under the claim, so the end comes with a wake in
    // hand.
    let mut window = UnixStream::connect(socket(&held, "parked1")).expect("a window joins");
    window
        .write_all(&Said::Typed(b"x".to_vec()).encode())
        .expect("the window types");
    sees(&mut window, KEPT_SAYS);

    let pid = i32::try_from(holder.0.id()).expect("a process id fits a pid");
    let told = rustix::process::Pid::from_raw(pid).expect("the holder has a process id");
    rustix::process::kill_process(told, rustix::process::Signal::TERM)
        .expect("the holder is told to end, as its scope's stop tells it");
    let (ending, ends) = mpsc::channel();
    std::thread::spawn(move || {
        let mut holder = holder;
        // The test hears it only while it still waits.
        let _ = ending.send(holder.0.wait());
    });

    let ended = ends.recv_timeout(PATIENCE);
    assert!(
        matches!(ended, Ok(Ok(_))),
        "wanted: the holder to end as told under the claim: {ended:?}"
    );
    assert!(
        !record.exists(),
        "wanted: its record taken away once it has ended"
    );
    assert!(
        !mark.exists(),
        "wanted: the mark to go with the hold's other files as the hold ends"
    );
}

#[test]
fn a_hold_ended_by_its_id_after_its_holder_was_killed_leaves_no_mark() {
    let home = homes::short_home(ANSWERS_AT.len());
    let mut holder = holder(home.path());
    let held = home.path().join(HELD);
    let record = held.join("parked1.json");
    says(&record, |said| said["parked"] == true);
    let mark = lays(&held);
    // Killed, the holder takes nothing away: its record, its socket
    // and the mark all stand where it left them.
    holder.0.kill().expect("the holder is killed");
    holder.0.wait().expect("the holder has gone");
    assert!(
        record.exists() && mark.exists(),
        "a holder killed leaves its record and the mark laid on it"
    );

    // Ended as its node ends it: a holder that answers no more has
    // what it left taken away, and that is said as an error.
    let told = mycelium::hold::end::end(&held, "parked1", Duration::from_secs(1));

    assert!(
        !record.exists(),
        "wanted: the record its holder left taken away; the end said {told:?}"
    );
    assert!(
        !mark.exists(),
        "wanted: the mark taken away with what else the holder left, so a hold taken \
         again as that id finds no claim on it; the end said {told:?}"
    );
}
