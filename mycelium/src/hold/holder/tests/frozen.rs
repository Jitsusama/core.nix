//! A parked program frozen where it stands, and thawed at its wake.
//!
//! A program that has said it parks asks its node to be frozen in
//! place of quitting, and the node sends its holder a frame. These
//! hold a holder to what follows: it says in its record that it
//! freezes only where it can; it freezes only a program that said it
//! parks, and stands parked as after a quit, its record naming what
//! is frozen in a key of its own; a wake lets that same program run
//! again, where what the wake would start is what was to start as it
//! froze, and ends it and starts anew otherwise; a frozen program
//! that ends leaves a plain parked hold, said once; a claim answered
//! ends it first; and none outlives its hold.
//!
//! No test runs in a scope its service manager delegated, so each
//! holder here is given a freezer that stops, continues and kills
//! the program's own group by signal, in place of the control group
//! a holder on a machine freezes in.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use rustix::process::{Pid, Signal, kill_process_group, test_kill_process};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::super::named::{again, next};
use super::super::super::said::Said;
use super::super::super::{parked, wake, watch};
use super::{
    Joined, PATIENCE, WINDOW, holding_sh, journal_under, journalled, listed_parked, socket,
};

use super::super::delegated;
use super::super::frozen::{self, Freezer};

/// The freeze's code as main holds it: none. The calls the cases
/// below are held to, each answering as code that knows of no freeze
/// does, so the cases are built and run on the code the freeze is
/// added to, and fail there for what it adds. The commit that points
/// the cases at the holder's own calls takes this away.
mod before {
    use std::io;
    use std::path::Path;
    use std::sync::Arc;

    /// Where a holder stops its program and lets it run again.
    #[expect(dead_code, reason = "code that knows of no freeze asks none of them")]
    pub(super) trait Freezer: Send + Sync {
        fn freeze(&self, program: u32) -> io::Result<()>;
        fn thaw(&self) -> io::Result<()>;
        fn kill(&self) -> io::Result<()>;
    }

    pub(super) mod stand_in {
        use super::{Arc, Freezer, Path};

        /// No holder takes a freezer.
        pub(in super::super) fn give(_record: &Path, _stood: Arc<dyn Freezer>) {}
    }

    /// No holder says it freezes.
    pub(super) fn honoured(_dir: &Path, _id: &str) -> bool {
        false
    }

    /// No record names a frozen program.
    pub(super) fn frozen_pid(_dir: &Path, _id: &str) -> Option<u32> {
        None
    }

    /// Nothing frozen is there to end.
    pub(super) fn end(_dir: &Path, _id: &str) -> bool {
        false
    }

    /// Nothing frozen keeps any memory.
    pub(super) fn keeps(_dir: &Path, _id: &str) -> Option<u64> {
        None
    }

    /// No holder is asked to freeze.
    #[expect(clippy::unused_async, reason = "shaped as the holder's own call is")]
    pub(super) async fn ask(_dir: &Path, _id: &str) -> Result<(), String> {
        Err("no holder freezes its program".to_owned())
    }
}

/// The id every hold of these cases is held as.
const ID: &str = "trial1";

/// A freezer that stops, continues and kills the program's group by
/// signal.
#[derive(Default)]
struct Stood {
    /// The program it stopped.
    program: AtomicU32,
    /// Whether it freezes nothing, saying why.
    refuses: bool,
    /// Whether it can't thaw what it froze.
    stuck: bool,
    /// Whether anything stands stopped by it.
    stopped: AtomicBool,
}

impl Stood {
    fn tells(&self, signal: Signal) -> std::io::Result<()> {
        let program = self.program.load(Ordering::SeqCst);
        let group = i32::try_from(program).ok().and_then(Pid::from_raw);
        let group = group.ok_or_else(|| std::io::Error::other("nothing was frozen"))?;
        match kill_process_group(group, signal) {
            Err(rustix::io::Errno::SRCH) => Ok(()),
            told => Ok(told?),
        }
    }
}

impl Freezer for Stood {
    fn freeze(&self, program: u32) -> std::io::Result<()> {
        if self.refuses {
            return Err(std::io::Error::other("this trial freezes nothing"));
        }
        self.program.store(program, Ordering::SeqCst);
        self.stopped.store(true, Ordering::SeqCst);
        self.tells(Signal::STOP)
    }

    fn thaw(&self) -> std::io::Result<()> {
        if self.stuck {
            return Err(std::io::Error::other("this trial thaws nothing"));
        }
        self.stopped.store(false, Ordering::SeqCst);
        self.tells(Signal::CONT)
    }

    fn kill(&self) -> std::io::Result<()> {
        self.stopped.store(false, Ordering::SeqCst);
        self.tells(Signal::KILL)
    }
}

/// Gives the holder that is to hold under `root` the freezer `stood`.
fn gives(root: &Path, stood: Stood) -> Arc<Stood> {
    let stood = Arc::new(stood);
    let record = root.join("held").join(format!("{ID}.json"));
    frozen::stand_in::give(&record, stood.clone());
    stood
}

/// What the record of the hold in `dir` says now; nothing where it
/// can't be read.
fn record(dir: &Path) -> Value {
    fs::read(dir.join(format!("{ID}.json")))
        .ok()
        .and_then(|said| serde_json::from_slice(&said).ok())
        .unwrap_or_default()
}

/// Has the shell `window` types into say it parks, as a program does
/// just before it quits to park, and waits until it has.
async fn says_it_parks(window: &mut Joined, dir: &Path) {
    window
        .types(": > \"$MYCELIUM_PARKED\"; echo marked $((6 * 7))\r")
        .await;
    window.sees("marked 42").await;
    assert!(
        parked(dir, ID).exists(),
        "wanted: the shell's mark that it parks"
    );
}

/// Sets `x` in the shell `window` types into, says it parks and has
/// its node ask the freeze, answering the process that was frozen.
async fn freezes(window: &mut Joined, dir: &Path) -> u64 {
    window.types("x=7; echo set $((6 * 7))\r").await;
    window.sees("set 42").await;
    let program = record(dir)["pid"].as_u64().expect("its program runs");
    says_it_parks(window, dir).await;
    let asked = frozen::ask(dir, ID).await;
    assert_eq!(asked, Ok(()), "wanted: the freeze its node asks, made");
    program
}

/// Whether the process `pid` has ended: it is no more, or, where the
/// system says so, it runs nothing and waits only to be reaped, as
/// one whose holder went before it does.
fn ended(pid: u64) -> bool {
    let process = i32::try_from(pid).ok().and_then(Pid::from_raw);
    if process.is_none_or(|process| test_kill_process(process).is_err()) {
        return true;
    }
    let said = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    said.rsplit(')').next().is_some_and(|rest| rest.trim_start().starts_with('Z'))
}

/// Waits until the process `pid` has ended.
async fn gone(pid: u64) {
    let mut look = tokio::time::interval(std::time::Duration::from_millis(10));
    let went = tokio::time::timeout(PATIENCE, async {
        while !ended(pid) {
            look.tick().await;
        }
    })
    .await;
    assert!(went.is_ok(), "wanted: the process {pid} ended");
}

/// Waits until the record of the hold in `dir` meets `wanted`,
/// answering it.
async fn says(
    dir: &Path,
    changes: &mut mpsc::UnboundedReceiver<()>,
    wanted: impl Fn(&Value) -> bool,
    what: &str,
) -> Value {
    let found = tokio::time::timeout(PATIENCE, async {
        loop {
            let said = record(dir);
            if wanted(&said) {
                return said;
            }
            changes.recv().await;
        }
    })
    .await;
    found.unwrap_or_else(|_| panic!("wanted: a record that {what}; it says {}", record(dir)))
}

#[test]
fn a_freeze_is_a_frame_of_its_own_that_carries_nothing() {
    // Its tag, and a length of none.
    let sent = [4_u8, 0, 0];

    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime");
    let read = runtime.block_on(async { Said::read(&mut sent.as_slice()).await });
    let read = read.expect("wanted: the frame read as one its holder knows");
    let read = read.expect("a frame");
    assert_eq!(format!("{read:?}"), "Freeze");
    assert_eq!(read.encode(), sent, "wanted: it sent as it is read");
}

#[tokio::test]
async fn a_holder_says_it_freezes_only_where_it_can() {
    let root = tempfile::tempdir().expect("a temporary folder");
    gives(root.path(), Stood::default());
    let (dir, _held, _holder) = holding_sh(root.path()).await;
    assert_eq!(
        record(&dir)["honours"],
        json!(["claimed", "freeze"]),
        "wanted: a holder that can freeze to say so from its first record"
    );
    assert!(frozen::honoured(&dir, ID), "wanted: its node to read it so");

    let other = tempfile::tempdir().expect("a temporary folder");
    let (dir, _held, _holder) = holding_sh(other.path()).await;
    assert_eq!(
        record(&dir)["honours"],
        json!(["claimed"]),
        "wanted: a holder in no scope of its own to say no freeze"
    );
    assert!(!frozen::honoured(&dir, ID), "wanted: its node to read none");
    let refused = frozen::ask(&dir, ID).await.expect_err("it can't freeze");
    assert!(
        refused.ends_with("so park instead"),
        "wanted: a refusal that ends on what to do in its place: {refused}"
    );
}

#[test]
fn a_holds_own_scope_is_what_its_manager_is_asked_of() {
    let asked = delegated::asks("76e07a39");
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    // The unit's name as D-Bus names it: `-` is `_2d` and `.` is `_2e`.
    let object = "/org/freedesktop/systemd1/unit/mycelium_2dpi_2d76e07a39_2escope";
    assert_eq!(
        asked.get(3..),
        Some(
            [
                "get-property",
                "org.freedesktop.systemd1",
                object,
                "org.freedesktop.systemd1.Scope",
                "Delegate",
            ]
            .as_slice()
        ),
        "wanted: the scope of the hold's own asked whether it is delegated"
    );
    assert!(
        asked.contains(&"--user"),
        "wanted: the account's own manager asked, which makes the scope: {asked:?}"
    );
    assert!(
        asked.contains(&"--timeout=2"),
        "wanted: a manager that doesn't answer waited for no longer than two seconds: {asked:?}"
    );
}

#[test]
fn a_scope_is_delegated_only_where_its_manager_says_so() {
    assert!(
        delegated::says(br#"{"type":"b","data":true}"#),
        "wanted: the manager's yes read as one"
    );
    for no in [
        br#"{"type":"b","data":false}"#.as_slice(),
        br#"{"type":"s","data":"true"}"#,
        b"Failed to get property Delegate: Unknown object",
        b"",
    ] {
        assert!(
            !delegated::says(no),
            "wanted: anything but the manager's yes read as a no: {}",
            String::from_utf8_lossy(no)
        );
    }
}

#[tokio::test]
async fn a_program_that_said_it_parks_is_frozen_and_its_hold_stands_parked() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let stood = gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);

    let program = freezes(&mut window, &dir).await;

    // Answered only once it stands so: nothing here waits for it.
    let said = record(&dir);
    assert!(
        said["parked"] == true && said["pid"] == 0 && said["frozen_pid"] == program,
        "wanted: a parked record that names the frozen program apart: {said}"
    );
    assert_eq!(frozen::frozen_pid(&dir, ID), u32::try_from(program).ok());
    assert!(
        stood.stopped.load(Ordering::SeqCst),
        "wanted: its program stopped"
    );
    assert!(
        !parked(&dir, ID).exists(),
        "wanted: its mark taken as a quit's is, so none is left to a later run"
    );
    let listed = listed_parked(&dir, &mut changes, true).await;
    assert_eq!(listed.pid, 0, "wanted: it listed as any parked hold");
}

#[tokio::test]
async fn a_program_that_has_not_said_it_parks_is_never_frozen() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let stood = gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.types("echo up $((6 * 7))\r").await;
    window.sees("up 42").await;

    let refused = frozen::ask(&dir, ID).await.expect_err("it never said it parks");

    assert!(
        refused.ends_with("park first"),
        "wanted: a refusal that ends on what to do first: {refused}"
    );
    assert!(
        !stood.stopped.load(Ordering::SeqCst) && record(&dir).get("parked").is_none(),
        "wanted: nothing stopped and no park said: {}",
        record(&dir)
    );
    window.types("echo on $((6 * 7))\r").await;
    window.sees("on 42").await;
}

#[tokio::test]
async fn a_freeze_that_fails_leaves_the_program_running_to_park_by_quitting() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let refusing = Stood {
        refuses: true,
        ..Stood::default()
    };
    gives(root.path(), refusing);
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    says_it_parks(&mut window, &dir).await;

    let refused = frozen::ask(&dir, ID).await.expect_err("nothing froze");

    assert!(
        refused.contains("this trial freezes nothing") && refused.ends_with("so park instead"),
        "wanted: why, ending on what to do in its place: {refused}"
    );
    assert!(
        record(&dir).get("frozen_pid").is_none() && record(&dir).get("parked").is_none(),
        "wanted: no park and nothing frozen said: {}",
        record(&dir)
    );
    // Its mark still stands, so its quit parks it as today.
    window.types("exit 0\r").await;
    let listed = listed_parked(&dir, &mut changes, true).await;
    assert_eq!(listed.pid, 0, "wanted: its quit under the mark a park");
}

#[tokio::test]
async fn a_key_thaws_the_frozen_program_in_place_of_starting_one() {
    let root = tempfile::tempdir().expect("a temporary folder");
    gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;

    window.types("k").await;

    let runs = listed_parked(&dir, &mut changes, false).await;
    assert_eq!(
        u64::from(runs.pid),
        program,
        "wanted: the program that was frozen, run again as itself"
    );
    assert!(
        record(&dir).get("frozen_pid").is_none(),
        "wanted: nothing said frozen once it runs: {}",
        record(&dir)
    );
    // What it held is still its own, and the key was the wake's.
    window.types("echo thawed-$x\r").await;
    window.sees("thawed-7").await;
}

#[tokio::test]
async fn a_wake_file_thaws_the_frozen_program_and_is_spent() {
    let root = tempfile::tempdir().expect("a temporary folder");
    gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;

    let waking = wake(&dir, ID);
    fs::write(&waking, b"{}").expect("the wake is written");

    let runs = listed_parked(&dir, &mut changes, false).await;
    assert_eq!(u64::from(runs.pid), program, "wanted: the same program");
    assert!(!waking.exists(), "wanted: the wake spent by the thaw");
    window.types("echo thawed-$x\r").await;
    window.sees("thawed-7").await;
}

// A program that parks through its node has the node name what its
// wake starts before it says it parks: that naming is the frozen
// program's own, so its wake thaws it and runs nothing named.
#[tokio::test]
async fn a_command_named_before_the_freeze_is_the_frozen_programs_own() {
    let root = tempfile::tempdir().expect("a temporary folder");
    gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let named = r#"["sh","-c","echo anew $((6 * 7)); exec sh"]"#;
    fs::write(again(&dir, ID), named).expect("its wake's command is named");
    let program = freezes(&mut window, &dir).await;

    fs::write(wake(&dir, ID), b"{}").expect("the wake is written");

    let runs = listed_parked(&dir, &mut changes, false).await;
    assert_eq!(u64::from(runs.pid), program, "wanted: the same program");
    assert_eq!(
        runs.command.first().map(String::as_str),
        Some("sh"),
        "wanted: its record to keep the command named, as after any wake"
    );
    assert_eq!(runs.command.len(), 3, "wanted: the command named: {runs:?}");
    window.types("echo thawed-$x\r").await;
    window.sees("thawed-7").await;
    assert!(
        !window.seen.contains("anew 42"),
        "wanted: nothing started, the frozen program being what was named"
    );
}

#[tokio::test]
async fn another_command_named_for_the_wake_ends_the_frozen_program_and_starts_that() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let stood = gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;

    let named = r#"["sh","-c","echo named $((6 * 7)); exec sh"]"#;
    fs::write(next(&dir, ID), named).expect("another command is named");
    fs::write(wake(&dir, ID), b"{}").expect("the wake is written");

    window.sees("named 42").await;
    let runs = listed_parked(&dir, &mut changes, false).await;
    assert_ne!(u64::from(runs.pid), program, "wanted: a program started");
    gone(program).await;
    assert!(
        !stood.stopped.load(Ordering::SeqCst),
        "wanted: nothing left stopped"
    );
    window.types("echo anew-[$x]\r").await;
    window.sees("anew-[]").await;
}

#[tokio::test]
async fn a_frozen_program_that_cannot_be_thawed_is_ended_and_its_wake_starts_anew() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let stuck = Stood {
        stuck: true,
        ..Stood::default()
    };
    gives(root.path(), stuck);
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;

    fs::write(wake(&dir, ID), b"{}").expect("the wake is written");

    let runs = says(
        &dir,
        &mut changes,
        |said| said.get("parked").is_none() && said["pid"] != 0,
        "runs a program",
    )
    .await;
    assert_ne!(runs["pid"], program, "wanted: a program started anew");
    gone(program).await;
    window.types("echo anew-[$x]\r").await;
    window.sees("anew-[]").await;
}

#[tokio::test]
async fn a_frozen_program_that_ends_leaves_a_plain_parked_hold_said_once() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let journal = journal_under(root.path());
    gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;
    assert!(
        journalled(&journal).is_empty(),
        "wanted: no end said of a run that is frozen, not ended"
    );

    // As whatever needs the memory it keeps ends it.
    let group = i32::try_from(program).ok().and_then(Pid::from_raw);
    kill_process_group(group.expect("its group"), Signal::KILL).expect("it is killed");

    let plain = says(
        &dir,
        &mut changes,
        |said| said["parked"] == true && said.get("frozen_pid").is_none(),
        "stands parked with nothing frozen",
    )
    .await;
    assert_eq!(plain["pid"], 0, "wanted: a plain parked hold: {plain}");
    gone(program).await;
    let said = journalled(&journal);
    let [ended] = &said[..] else {
        panic!("wanted: its end said once: {said:?}");
    };
    assert!(
        ended.contains(&format!("(pid {program}) was killed by signal 9")),
        "wanted: how the frozen program ended: {ended:?}"
    );

    // Its wake starts it anew, as any parked hold's.
    fs::write(wake(&dir, ID), b"{}").expect("the wake is written");
    let runs = listed_parked(&dir, &mut changes, false).await;
    assert_ne!(u64::from(runs.pid), program, "wanted: a program started");
    window.types("echo anew-[$x]\r").await;
    window.sees("anew-[]").await;
    assert!(
        journalled(&journal).is_empty(),
        "wanted: nothing more said of the run that ended frozen"
    );
}

// A node packs a session once its hold's record answers the claim,
// so the frozen program is ended before the record says so.
#[tokio::test]
async fn a_claim_answered_ends_the_frozen_program_first() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let stood = gives(root.path(), Stood::default());
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;

    let pid = std::process::id();
    let started = crate::receptor::started_at(pid).expect("this system says when it started");
    let mark = json!({"carry": "c-1", "run": "run-1", "pid": pid, "pid_started": started});
    let staged = dir.join(format!(".{ID}.claimed.tmp"));
    fs::write(&staged, mark.to_string()).expect("the mark is staged");
    fs::rename(&staged, dir.join(format!("{ID}.claimed"))).expect("the mark is laid");

    let answered = says(
        &dir,
        &mut changes,
        |said| said["claimed"] == "run-1",
        "answers the claim",
    )
    .await;
    assert!(
        answered.get("frozen_pid").is_none() && answered["parked"] == true,
        "wanted: nothing frozen said by the record that answers: {answered}"
    );
    assert!(
        !stood.stopped.load(Ordering::SeqCst),
        "wanted: the frozen program ended by the time the claim is answered"
    );
    gone(program).await;
}

#[tokio::test]
async fn no_program_outlives_its_hold_frozen() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let stood = gives(root.path(), Stood::default());
    let (dir, held, holder) = holding_sh(root.path()).await;
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let program = freezes(&mut window, &dir).await;

    // However its holder goes, its record goes with it, and the
    // record ends what it names frozen.
    holder.abort();
    let _ = holder.await;
    drop(window);

    gone(program).await;
    assert!(
        !stood.stopped.load(Ordering::SeqCst),
        "wanted: the frozen program ended as its hold went"
    );
    assert!(
        !dir.join(format!("{ID}.json")).exists(),
        "wanted: its record gone with it"
    );
}

#[tokio::test]
async fn what_is_frozen_is_read_only_of_a_parked_hold() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let dir = root.path();
    let said = |parked: bool| {
        json!({
            "id": ID, "realm": "harbour", "folder": "/", "command": ["sh"], "pid": 0,
            "holder": 1, "since": "2026-12-18T00:00:00Z", "parked": parked,
            "honours": ["claimed", "freeze"], "frozen_pid": 42,
        })
    };
    let path = dir.join(format!("{ID}.json"));

    fs::write(&path, said(true).to_string()).expect("a record");
    assert_eq!(frozen::frozen_pid(dir, ID), Some(42));

    fs::write(&path, said(false).to_string()).expect("a record");
    assert_eq!(
        frozen::frozen_pid(dir, ID),
        None,
        "wanted: nothing read frozen of a hold whose program runs"
    );
    assert!(
        !frozen::end(dir, ID) && frozen::keeps(dir, ID).is_none(),
        "wanted: nothing ended or counted there"
    );
}
