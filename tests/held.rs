//! A holder told to end, as its scope's stop tells it at a shutdown, and
//! one whose window closed, which isn't told: the holder is a `mycelium`
//! process of its own, as a scope holds it, with a window joined to it as
//! a terminal's would be.
//!
//! Long because each case starts the real holder by the helpers here
//! and reads what it did from outside it, and a file beside would make
//! them again; a case of what a holder does once joined goes in
//! `windowed.rs`.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use mycelium::hold::{Said, Size, socket};

/// How long anything here has to happen before the test gives up.
const PATIENCE: Duration = Duration::from_secs(20);

/// How long a holder may take to let its window go once its program has
/// said its last: a shutdown gives every scope five seconds in all, its
/// program's save included, and the holder's own share of that is only
/// letting its windows go. It's timed from the program's own last words
/// rather than from the signal, so a loaded machine's scheduling of the
/// program's end isn't counted against the holder.
const ENDS_WITHIN: Duration = Duration::from_millis(400);

/// A process that is stopped when the test is done with it.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A holder of `program` run as a machine whose runtime folder is under
/// `home`, answering once it says it holds.
fn holder(home: &Path, program: &str) -> Running {
    holder_told(home, "ending1", &[], program)
}

/// A holder of `program` as [`holder`] runs one, as the hold `id`,
/// told `told` beside it.
fn holder_told(home: &Path, id: &str, told: &[&str], program: &str) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let mut holder = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        // Nothing of the session the tests run in: its agents' runtime
        // folder is read ahead of the one set here, and its node's
        // worker socket would be asked where no node is here.
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args(["--realm", "harbour", "holder", "--id", id])
        .args(told)
        .arg("--folder")
        .arg(home)
        .args(["--", "sh", "-c", program])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let mut said = String::new();
    BufReader::new(holder.stdout.take().expect("its standard output"))
        .read_line(&mut said)
        .expect("the holder says how it went");
    assert_eq!(said.trim(), "held", "the holder holds its program");
    Running(holder)
}

/// Reads `from` into `buffer` as [`Read::read`] does, and again
/// where a read was interrupted. A read under a timeout ends so,
/// nothing read, when the word of a signal wakes its thread, as the
/// end of another case's child does while the thread that started
/// it starts one more. Taken for the window's end, it failed a case
/// whose window, holder and join all stood, well inside its patience
/// (a gate of 10 December 2026, and 5 of 360 runs of the window
/// cases twelve at once).
fn read_through(from: &mut impl Read, buffer: &mut [u8]) -> std::io::Result<usize> {
    loop {
        match from.read(buffer) {
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            read => return read,
        }
    }
}

/// Reads `window` until it has shown `wanted`, failing past the test's
/// patience with what it did show.
fn sees(window: &mut UnixStream, wanted: &str) {
    window
        .set_read_timeout(Some(PATIENCE))
        .expect("the window's patience is set");
    let mut seen = String::new();
    let mut buffer = [0u8; 4096];
    while !seen.contains(wanted) {
        let read = read_through(window, &mut buffer).unwrap_or(0);
        assert!(
            read > 0,
            "the window never showed {wanted:?}; it showed {seen:?}"
        );
        seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
    }
}

/// What the file at `path` says, read as JSON, once `wanted` holds of
/// it, failing past the test's patience with what it said last.
fn says(path: &Path, wanted: impl Fn(&serde_json::Value) -> bool) -> serde_json::Value {
    let asked = Instant::now();
    loop {
        let said = fs::read(path)
            .ok()
            .and_then(|said| serde_json::from_slice::<serde_json::Value>(&said).ok());
        if let Some(said) = said.as_ref().filter(|said| wanted(said)) {
            return said.clone();
        }
        assert!(
            asked.elapsed() < PATIENCE,
            "{} never said what was waited for; it said {said:?}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A temporary home short enough for the sockets kept under it. A
/// socket's path holds a hundred bytes or so, and the temporary folder
/// of a session a node holds, named for its quest, with a shell's own
/// below it, leaves too few of them, so a home there is made in `/tmp`
/// instead.
fn short_home() -> tempfile::TempDir {
    /// The longest temporary folder a home is still made under. The
    /// sockets here lie some 48 bytes below their home, and a path
    /// holds 104 on a Mac, so one longer leaves them little to spare.
    const ROOMY: usize = 50;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}

#[test]
fn a_holder_told_to_end_with_a_window_joined_ends_as_its_program_does() {
    let home = short_home();
    // It ends the moment it's told, as a program with nothing left to save
    // does, saying so as its last words, once it has shown a key typed in
    // the window, so the window is known to be joined.
    let holder = holder(
        home.path(),
        "trap 'kill $!; echo bye; exit 0' TERM HUP INT; read typed; echo \"got $typed\"; \
         sleep 1000 & wait",
    );
    let held = home.path().join("r/mycelium/harbour.held");
    let mut window = UnixStream::connect(socket(&held, "ending1")).expect("a window joins");
    window
        .write_all(&Said::Typed(b"go\r".to_vec()).encode())
        .expect("the window types");
    sees(&mut window, "got go");

    let pid = rustix::process::Pid::from_raw(
        i32::try_from(holder.0.id()).expect("a process id fits a pid"),
    )
    .expect("the holder has a process id");
    rustix::process::kill_process(pid, rustix::process::Signal::TERM)
        .expect("the holder is told to end, as its scope's stop tells it");
    let (ending, ends) = mpsc::channel();
    std::thread::spawn(move || {
        let mut holder = holder;
        let ended = holder.0.wait();
        // The test hears it only while it still waits.
        let _ = ending.send((ended, Instant::now()));
    });
    sees(&mut window, "bye");
    let said_its_last = Instant::now();
    let mut rest = Vec::new();
    window
        .read_to_end(&mut rest)
        .expect("the window is let go, its connection closed");
    let took = said_its_last.elapsed();
    assert!(
        took < ENDS_WITHIN,
        "the holder lets its window go as its program ends, not later: it took {took:?}"
    );
    let (ended, _) = ends.recv_timeout(PATIENCE).expect("the holder ends");
    let ended = ended.expect("the holder is waited on");
    assert!(ended.success(), "the holder ends as told: {ended:?}");
    assert!(
        !held.join("ending1.json").exists(),
        "its record is taken away once it has ended"
    );
}

/// A process known only by its id, as a shell's child is, killed when the
/// test is done with it, so a failing test leaves nothing running.
struct Killed(rustix::process::Pid);

impl Drop for Killed {
    fn drop(&mut self) {
        // One that ended already has nothing to kill.
        let _ = rustix::process::kill_process(self.0, rustix::process::Signal::KILL);
    }
}

/// Whether a hangup reaches a shell this test starts: not where the test's
/// own process ignores hangups, as one run under `nohup` does, since the
/// shell inherits that. Only Linux says so, in /proc; a Mac has no /proc,
/// and reading the mask there takes `sigaction`, which this crate's
/// `unsafe_code = "deny"` keeps out, so a system that doesn't say is
/// taken not to let it reach, and only the holder's outliving it is
/// proved there.
fn hangups_reach_the_shell() -> bool {
    const HANGUP_BIT: u64 = 1;
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            let ignored = status
                .lines()
                .find_map(|line| line.strip_prefix("SigIgn:"))?;
            u64::from_str_radix(ignored.trim(), 16).ok()
        })
        .is_some_and(|ignored| ignored & HANGUP_BIT == 0)
}

/// Closing a window hangs up on the terminal it ran, as a terminal closing
/// one and an ssh that drops alike do: the hangup goes to the process
/// group in front, the shell and what it started. A holder started from
/// that terminal, as `holds add` starts one, leaves the terminal's group
/// and session as it starts (its `setsid`), so the hangup never reaches
/// it, and its program carries on, held, for another window to join (Joel,
/// 16 November: closing a window never stops its session, it only gives
/// back the room on the screen).
#[test]
fn a_holder_outlives_the_hangup_of_the_terminal_it_was_started_from() {
    let home = short_home();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    // The terminal's shell, in a group of its own as a terminal's job in
    // front is, waiting on the holder it started, so it says the holder's
    // id and ends when the holder does; its program answers each line.
    let mut terminal = Command::new("sh")
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("r"))
        .env("XDG_STATE_HOME", home.path().join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args([
            "-c",
            "\"$0\" --realm harbour holder --id hangup1 --folder \"$1\" -- sh -c \
             'while read typed; do echo \"got $typed\"; done' & echo \"holder $!\"; wait",
            env!("CARGO_BIN_EXE_mycelium"),
        ])
        .arg(home.path())
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the terminal's shell starts");
    let terminal_id = terminal.id();
    let mut lines = BufReader::new(terminal.stdout.take().expect("its standard output"));
    let terminal = Running(terminal);
    // The shell says the holder's id and the holder that it holds, in
    // whichever order they come.
    let (mut holder, mut holds) = (None, false);
    for _ in 0..2 {
        let mut line = String::new();
        lines
            .read_line(&mut line)
            .expect("the shell says how it went");
        match line.trim().strip_prefix("holder ") {
            Some(id) => holder = id.parse::<i32>().ok(),
            None => holds = line.trim() == "held",
        }
    }
    let holder = Killed(
        rustix::process::Pid::from_raw(holder.expect("the shell says the holder's id"))
            .expect("the holder has a process id"),
    );
    assert!(holds, "the holder holds its program");

    // A window joined, as the terminal's own was.
    let held = home.path().join("r/mycelium/harbour.held");
    let mut window = UnixStream::connect(socket(&held, "hangup1")).expect("a window joins");
    window
        .write_all(&Said::Typed(b"first\r".to_vec()).encode())
        .expect("the window types");
    sees(&mut window, "got first");

    let group = rustix::process::Pid::from_raw(
        i32::try_from(terminal_id).expect("a process id fits a pid"),
    )
    .expect("the terminal's shell has a process id");
    // Waited on below by its own thread, which a shell that stays would
    // hold for good, so it's killed by its id as well.
    let _shell = Killed(group);
    rustix::process::kill_process_group(group, rustix::process::Signal::HUP)
        .expect("the terminal is hung up on, as its window closing does");
    drop(window);
    let (hung, hangs) = mpsc::channel();
    std::thread::spawn(move || {
        let mut terminal = terminal;
        // The test hears it only while it still waits.
        let _ = hung.send(terminal.0.wait());
    });
    // A runner that ignores hangups passes that on to the shell, which
    // then stays, so only where they're known to reach it is its end the
    // proof that the hangup landed.
    if hangups_reach_the_shell() {
        let hung = hangs
            .recv_timeout(PATIENCE)
            .expect("the terminal's shell goes with its window")
            .expect("the terminal's shell is waited on");
        assert!(
            !hung.success(),
            "the hangup ended the terminal's shell: {hung:?}"
        );
    }

    assert!(
        rustix::process::test_kill_process(holder.0).is_ok(),
        "the holder still runs once its window has gone"
    );
    assert!(
        held.join("hangup1.json").exists(),
        "what is held is still listed once its window has gone"
    );
    let mut window =
        UnixStream::connect(socket(&held, "hangup1")).expect("another window joins it");
    window
        .write_all(&Said::Typed(b"again\r".to_vec()).encode())
        .expect("the window types");
    sees(&mut window, "got again");
}

/// A holder told to start `program` exactly in `folder`, as a node starts
/// a lane a session sprouted, run as a machine whose runtime folder is
/// under `home`.
fn held_exactly(home: &Path, folder: &Path, program: &str) -> Command {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let mut holder = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    holder
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args([
            "--realm",
            "harbour",
            "holder",
            "--id",
            "exactly1",
            "--exactly",
        ])
        .arg("--folder")
        .arg(folder)
        .args(["--", "sh", "-c", program])
        .stdin(Stdio::null());
    holder
}

// The node judges the folder a session sprouts a lane in, and the holder
// enters it after: a link put where that folder was in between, by the
// session that writes its tree, leads into another's, so it's refused
// rather than followed (ISXEG8, a sprout's third must).
#[test]
fn a_holder_told_to_start_exactly_refuses_a_folder_that_leads_elsewhere() {
    let home = short_home();
    let home = fs::canonicalize(home.path()).expect("the home is there");
    let elsewhere = home.join("elsewhere");
    fs::create_dir(&elsewhere).expect("another's tree");
    let judged = home.join("judged");
    std::os::unix::fs::symlink(&elsewhere, &judged).expect("a link where the folder was");
    let program = "pwd -P > here; read nothing";

    let refused = held_exactly(&home, &judged, program)
        .output()
        .expect("the holder runs");
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success(), "nothing is held: {said}");
    assert!(
        said.contains("isn't where it was judged"),
        "the holder says why: {said}"
    );
    assert!(
        !elsewhere.join("here").exists(),
        "nothing ran where the link led"
    );

    let mut holder = held_exactly(&home, &elsewhere, program)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let mut said = String::new();
    BufReader::new(holder.stdout.take().expect("its standard output"))
        .read_line(&mut said)
        .expect("the holder says how it went");
    let _holder = Running(holder);
    assert_eq!(said.trim(), "held", "a folder as it was judged is held");
    let here = elsewhere.join("here");
    let begun = Instant::now();
    let mut ran = String::new();
    while !ran.ends_with('\n') {
        assert!(
            begun.elapsed() < PATIENCE,
            "its program never said where it ran"
        );
        ran = fs::read_to_string(&here).unwrap_or_default();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        Path::new(ran.trim()),
        elsewhere,
        "its program begins where it was judged to"
    );
}

/// `mycelium` run with `args` as a machine whose home is `home` and
/// whose runtime folder is under it, to its end.
fn mycelium_in(home: &Path, args: &[&str]) -> std::process::Output {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args(["--realm", "harbour"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

// How a hold ended is read whatever else its file says: a word this
// build knows nothing of, or knows as another shape, costs a reader
// how the program ended no more than that word. Round
// council-20261209T080128501-000094: an outcome was to gain what its
// record last counted, read as none where it is no count, and nothing
// held a count of any odd shape to costing the outcome that alone.
#[test]
fn how_a_hold_ended_is_read_whatever_it_says_was_counted() {
    let home = short_home();
    let held = home.path().join("r/mycelium/harbour.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("its folder of holds is made");
    let deep = format!("{}{}", "[".repeat(300), "]".repeat(300));
    let odd = [
        r#""three""#,
        "null",
        "7",
        "1e999",
        "{}",
        r#"{"joined": -1}"#,
        r#"{"joined": 1e999}"#,
        r#"{"joined": 0, "unjoined_since": 5}"#,
        r#"{"joined": 0, "unjoined_since": "a while"}"#,
        r#"{"joined": 2, "unjoined_since": "a while", "more": [1]}"#,
        deep.as_str(),
    ];
    for (at, counted) in odd.iter().enumerate() {
        let id = format!("odd{at}");
        let said = format!(
            r#"{{"id": "{id}", "command": ["sh"], "since": "2026-12-09T08:00:00Z",
                "at": "2026-12-09T08:00:01Z", "code": 3, "tail": ["its last"],
                "counted": {counted}}}"#
        );
        fs::write(held.join(format!("{id}.ended")), said).expect("one written by hand");
        let asked = mycelium_in(home.path(), &["holds", &id]);
        let answered = String::from_utf8_lossy(&asked.stderr);
        assert!(
            answered.contains("it exited 3 at 2026-12-09T08:00:01Z")
                && answered.contains("its last"),
            "how {id} ended is said whatever it counted as {counted}: {answered}"
        );
    }
}

// WCJQSG afd44ca0: since #777 every start waited three seconds on its
// program before it answered its id, so each session started into a
// hold, and each one moving into its host, came up three seconds late.
// A start answers the moment its holder holds: one whose program ends
// a second later, however it ends, has answered started by then, and
// how it ended is kept with the hold. What #777 said to the starter of
// one a room's bar refused (PUR3W9 5a0dbe59) is said after, on the
// log of the node that started it.
#[test]
fn a_start_answers_as_its_holder_holds_and_never_waits_on_its_program() {
    let home = short_home();
    let folder = home.path().to_string_lossy().into_owned();
    let began = Instant::now();
    let started = mycelium_in(
        home.path(),
        &[
            "holds",
            "add",
            "--detached",
            "--folder",
            &folder,
            "--",
            "sh",
            "-c",
            "sleep 1; echo 'refused at the bar'; exit 64",
        ],
    );
    let id = String::from_utf8_lossy(&started.stdout).trim().to_owned();
    assert!(
        started.status.success() && id.len() == 8,
        "it answers its id before its program has ended: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    // How it ended is kept with the hold, where an attach reads it. Its
    // holder keeps it as its program ends and again once its last words
    // are read (the council on this change, F3, F8, F16), so the one
    // waited for is the one holding them.
    let kept = home.path().join("r/mycelium/harbour.held");
    let mut last = None;
    let whole = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(100));
        last = Some(mycelium::hold::outcome::read(&kept, &id));
        matches!(&last, Some(Ok(Some(ended))) if ended.how() == "exited 64"
            && ended.tail.last().map(String::as_str) == Some("refused at the bar"))
    });
    assert!(
        whole,
        "how it ended, and its last words, are kept with the hold, {:?} on: {last:?}",
        began.elapsed()
    );
}

// KP0L6A (2026-12-09): a holder says its own start as when its last
// terminal left, so a session a program took up again under a new
// holder, later than the session began, read as having lost a window
// it never had. One told that none was ever joined says no time.
#[test]
fn a_holder_told_none_ever_joined_says_no_time_until_one_joins_and_leaves() {
    let home = short_home();
    let _holder = holder_told(home.path(), "never1", &["--never-joined"], "sleep 1000");
    let held = home.path().join("r/mycelium/harbour.held");
    let record = held.join("never1.json");
    let time = |said: &serde_json::Value| -> Option<jiff::Timestamp> {
        said.get("unjoined_since")?.as_str()?.parse().ok()
    };

    let none = says(&record, |said| said["joined"] == 0);
    assert!(
        none.get("unjoined_since").is_none(),
        "none ever left it, so it says no such word: {none}"
    );

    let mut window = UnixStream::connect(socket(&held, "never1")).expect("a window joins");
    let size = Said::Size(Size { rows: 24, cols: 80 });
    window
        .write_all(&size.encode())
        .expect("the window says its size");
    let one = says(&record, |said| said["joined"] == 1);
    assert_eq!(time(&one), None, "none has left it yet: {one}");

    drop(window);
    let left = says(&record, |said| said["joined"] == 0);
    assert!(time(&left).is_some(), "the last one left it then: {left}");
}

/// What `stty -a` said of a held program's terminal as the program
/// began, which the program wrote to `modes` under `home`: read
/// once it has said the last of its lines, a line of its own, failing
/// past the test's patience with what it said. Linux's cases alone
/// ask it, so it is built there alone.
#[cfg(target_os = "linux")]
fn modes_as_begun(home: &Path) -> String {
    let asked = Instant::now();
    loop {
        let said = fs::read_to_string(home.join("modes")).unwrap_or_default();
        if said.lines().any(|line| line == "read") {
            return said;
        }
        assert!(
            asked.elapsed() < PATIENCE,
            "the program never said its terminal's modes; it said {said:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A program that says its terminal's modes as it begins, then that
/// they are read, and stays. It names its file by `home`'s own path:
/// a holder lays the person's service manager's environment over its
/// program's where one answers, so the program's `$HOME` may be none
/// of the test's.
#[cfg(target_os = "linux")]
fn says_its_modes(home: &Path) -> String {
    let modes = home.join("modes");
    let modes = modes.display();
    format!("stty -a > '{modes}'; echo read >> '{modes}'; sleep 1000")
}

// A hold's first start is on the terminal's modes as opened, its
// echo on: a shell held from a terminal shows what is typed to it.
#[cfg(target_os = "linux")]
#[test]
fn a_holder_told_nothing_of_its_echo_starts_its_program_echoing() {
    let home = short_home();
    let _holder = holder(home.path(), &says_its_modes(home.path()));
    let modes = modes_as_begun(home.path());
    assert!(
        modes.split_whitespace().any(|mode| mode == "echo"),
        "its first start echoes: {modes}"
    );
}

// A program that draws each key itself takes a while to set the
// echo off, and until it has, a first start showed each key typed
// as stray words in the window. Whoever asks a holder's start says
// what it starts, and the holder reads no command for it: one told
// the echo is off sets it off at the first start as at each after.
#[cfg(target_os = "linux")]
#[test]
fn a_holder_told_no_echo_starts_its_program_with_the_echo_off() {
    let home = short_home();
    let says = says_its_modes(home.path());
    let _holder = holder_told(home.path(), "quiet1", &["--no-echo"], &says);
    let modes = modes_as_begun(home.path());
    let set = |wanted: &str| modes.split_whitespace().any(|mode| mode == wanted);
    assert!(
        set("-echo") && set("-echonl"),
        "its first start has the echo off, the line's among it: {modes}"
    );
    assert!(
        set("icanon") && set("isig"),
        "and its other modes as opened: {modes}"
    );
}

// What a holder counted goes with its record as it ends, and whoever
// starts its session again had nothing to read whether a terminal was
// ever joined to it (VTE40Q, 2026-12-09: only the holder knows at its
// end, as one may join and leave after the node last read it).
#[test]
fn how_a_hold_ended_keeps_what_its_record_last_counted() {
    let home = short_home();
    let held = home.path().join("r/mycelium/harbour.held");
    let ended = |id: &str| says(&held.join(format!("{id}.ended")), |said| said["id"] == id);

    let _plain = holder_told(home.path(), "counted1", &[], "exit 3");
    let plain = ended("counted1");
    assert_eq!(
        (
            &plain["counted"]["joined"],
            &plain["counted"]["unjoined_since"]
        ),
        (&serde_json::json!(0), &plain["since"]),
        "nobody joined it, since its start: {plain}"
    );

    let _told = holder_told(home.path(), "counted2", &["--never-joined"], "exit 3");
    let told = ended("counted2");
    assert_eq!(
        told["counted"],
        serde_json::json!({"joined": 0}),
        "nor, as it was told, before it: {told}"
    );

    let _joined = holder_told(home.path(), "counted3", &[], "read typed; exit 0");
    let mut window = UnixStream::connect(socket(&held, "counted3")).expect("a window joins");
    let size = Said::Size(Size { rows: 24, cols: 80 });
    window
        .write_all(&size.encode())
        .expect("the window says its size");
    says(&held.join("counted3.json"), |said| said["joined"] == 1);
    window
        .write_all(&Said::Typed(b"go\r".to_vec()).encode())
        .expect("the window types");
    let joined = ended("counted3");
    assert_eq!(
        joined["counted"],
        serde_json::json!({"joined": 1}),
        "one was joined as it ended: {joined}"
    );

    // One that joined and left before the end is told from none ever
    // joined by a time later than the hold began, whatever the holder
    // was told of the time before it.
    let _left = holder_told(
        home.path(),
        "counted4",
        &["--never-joined"],
        "read typed; exit 0",
    );
    let mut window = UnixStream::connect(socket(&held, "counted4")).expect("a window joins");
    window
        .write_all(&size.encode())
        .expect("the window says its size");
    says(&held.join("counted4.json"), |said| said["joined"] == 1);
    drop(window);
    says(&held.join("counted4.json"), |said| said["joined"] == 0);
    // One that says no size is no terminal, and types all the same.
    let mut unsized_one = UnixStream::connect(socket(&held, "counted4")).expect("one more joins");
    unsized_one
        .write_all(&Said::Typed(b"go\r".to_vec()).encode())
        .expect("it types");
    let left = ended("counted4");
    let time =
        |said: &serde_json::Value| -> Option<jiff::Timestamp> { said.as_str()?.parse().ok() };
    assert_eq!(left["counted"]["joined"], 0, "none was joined: {left}");
    assert!(
        time(&left["counted"]["unjoined_since"]).is_some()
            && time(&left["counted"]["unjoined_since"]) > time(&left["since"]),
        "since its last left, after it began: {left}"
    );
}

// Joel, 9 December 2026: two of his sessions on other machines lost
// their windows and nothing said which; every session he had was on
// a holder from before the count, which says none. The join keeps
// the count where its holder can't, by a mark the kernel lets go the
// moment the join dies: killed outright, it writes nothing as it
// goes, and what is held reads one fewer at once.
#[test]
fn a_join_of_a_hold_that_counts_nothing_is_counted_until_it_is_killed() {
    use std::os::unix::net::UnixListener;
    let home = short_home();
    let held = home.path().join("r/mycelium/harbour.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("its folder of holds is made");
    // A hold as a holder from before the count keeps one: this
    // process stands in for its holder, and listens as it would.
    let record = serde_json::json!({
        "id": "e0d1", "command": ["pi"], "folder": home.path(),
        "holder": std::process::id(), "pid": std::process::id(),
        "since": "2026-12-08T20:16:00Z",
    });
    fs::write(held.join("e0d1.json"), record.to_string()).expect("its record");
    let listener = UnixListener::bind(socket(&held, "e0d1")).expect("its socket");
    listener
        .set_nonblocking(true)
        .expect("it is asked without waiting");
    let joins = || {
        let join = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .env("HOME", home.path())
            .env("XDG_RUNTIME_DIR", home.path().join("r"))
            .env("XDG_STATE_HOME", home.path().join("s"))
            .env_remove("AGENTS_RUNTIME_DIR")
            .env_remove("MYCELIUM_WORKER_SOCKET")
            .args(["--realm", "harbour", "attach", "e0d1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("a join starts");
        // Looked for until it comes, so a join that never dials
        // fails this within the patience rather than hanging it.
        let asked = Instant::now();
        let joined = loop {
            match listener.accept() {
                Ok((joined, _)) => break joined,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(asked.elapsed() < PATIENCE, "the join never dialled");
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(error) => panic!("the join could not be heard: {error}"),
            }
        };
        (Running(join), joined)
    };
    // What `holds` says is joined to it, once it says `wanted`.
    let counted = |wanted: Option<u64>| {
        let asked = Instant::now();
        loop {
            let listed = mycelium_in(home.path(), &["holds"]);
            let said: Option<serde_json::Value> = String::from_utf8_lossy(&listed.stdout)
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .find(|one| one["id"] == "e0d1");
            let joined = said.as_ref().and_then(|one| one["joined"].as_u64());
            if let Some(one) = said.as_ref().filter(|_| joined == wanted) {
                return one.clone();
            }
            assert!(
                asked.elapsed() < PATIENCE,
                "the hold never counted {wanted:?} joined; it said {said:?}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    assert_eq!(counted(None)["joined"], serde_json::Value::Null, "none yet");

    let (first, _first_joined) = joins();
    counted(Some(1));
    let (second, _second_joined) = joins();
    counted(Some(2));
    // Killed outright, as no program can answer.
    drop(first);
    counted(Some(1));
    drop(second);
    // No node runs here to say when the last left; the loss is read
    // all the same, since when that join began at the least.
    let after = counted(Some(0));
    let since = |said: &serde_json::Value| said.as_str()?.parse::<jiff::Timestamp>().ok();
    assert!(
        since(&after["unjoined_since"]) > since(&after["since"]),
        "lost, and since later than the session began: {after}"
    );
}
