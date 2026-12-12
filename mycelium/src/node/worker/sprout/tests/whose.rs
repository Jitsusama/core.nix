//! Whose the hold a sprout is asked from at the node's own socket
//! is, where the reading of `typed.rs` fell short: a hold two
//! sessions' pis run beside in, and one whose session changes
//! between the reading of how it stood and the count of the start.
//! Held to Linux, as every case that reads a start kept at that
//! socket.

use super::typed::{
    asks_as, at_its_own_socket, kept_of, not_its_alone, sees_as, sprout_here, stands,
};
use super::*;

/// How long a wait of the case that holds a sprout at a pipe may
/// last before the case fails.
#[cfg(target_os = "linux")]
const WAITS: Duration = Duration::from_secs(20);

/// What the kernel says of a pi no hold here runs.
#[cfg(target_os = "linux")]
const IN_NO_HOLD: &str = "Name:\tpi\nPPid:\t1\n";

/// A pipe in a file's place, which whoever opens that file to read
/// waits at until its other end is written and let go, so a test
/// holds a reader where it reads. As this drops, the file is put
/// back saying `says`, and whoever waits to open either end of the
/// pipe goes on: so a reader that comes late reads the file, and
/// none waits past a test that failed.
#[cfg(target_os = "linux")]
struct Pipe {
    at: PathBuf,
    says: &'static str,
}

#[cfg(target_os = "linux")]
impl Pipe {
    /// A pipe put where the file `at` is, whole, by a rename.
    fn in_place_of(at: &Path, says: &'static str) -> Self {
        use rustix::fs::{CWD, FileType, Mode, mknodat};
        let staged = at.with_file_name("status.pipe");
        let its_own = Mode::RUSR | Mode::WUSR;
        mknodat(CWD, &staged, FileType::Fifo, its_own, 0).expect("a pipe is made");
        fs::rename(&staged, at).expect("the pipe is put in place");
        Self {
            at: at.to_owned(),
            says,
        }
    }

    /// Puts the file back and lets go whoever waits to open an end.
    fn put_away(&self) -> io::Result<()> {
        use rustix::fs::{Mode, OFlags};
        // Both ends at once: it waits on nobody, and an open that
        // waited for the other end has it.
        let both = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let ends = rustix::fs::open(&self.at, both, Mode::empty())?;
        let staged = self.at.with_file_name("status.plain");
        fs::write(&staged, self.says)?;
        fs::rename(&staged, &self.at)?;
        drop(ends);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
impl Drop for Pipe {
    fn drop(&mut self) {
        let put_away = self.put_away();
        // A case failing already says its own failure.
        if !std::thread::panicking() {
            put_away.expect("the pipe is put away");
        }
    }
}

/// A node in `dir` as [`at_its_own_socket`] makes it, which nothing
/// runs: it serves no socket and looks at nothing by itself, so
/// nothing reads beside what a case asks of it. It takes this
/// process for its asker, as a node takes up a connection of it.
#[cfg(target_os = "linux")]
fn asked_by_hand(dir: &Path, socket: &Path, store: &Memory) -> Shared<Memory> {
    use crate::link::membership::Membership as _;
    let (given, _given) = sprouting(dir, socket, None);
    let harbour = dir.join("harbour");
    fs::create_dir(&harbour).expect("a folder to work in");
    sees_as(dir, &harbour);
    let membership = crate::link::membership::Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
    let at = (membership.hello(), socket.to_owned());
    let (mut node, _) = Shared::of(store.clone(), at, given, to_dial);
    let client = i32::try_from(std::process::id()).expect("a process's id");
    node.client = Some(client);
    node.client_user = Some(rustix::process::geteuid().as_raw());
    node.client_started = crate::node::started_at(Some(client), &node.processes);
    node
}

/// Each line the book of starts beside `socket` keeps, none where
/// no start was kept there yet; read while nothing writes it.
#[cfg(target_os = "linux")]
fn booked(socket: &Path) -> Vec<Value> {
    let book = match fs::read_to_string(socket.with_file_name("starts.jsonl")) {
        Ok(book) => book,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("the book of starts can't be read: {error}"),
    };
    let line = |line| serde_json::from_str(line).expect("a line of the book");
    book.lines().map(line).collect()
}

/// Says in the stand-in for `/proc` under `dir` that `pid` is a pi
/// the hold's program, `4242`, started.
fn a_pi_below(dir: &Path, pid: i32) {
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    fs::write(
        process.join("status"),
        format!("Name:\tpi\nPPid:\t{P4242}\n"),
    )
    .expect("its status is written");
}

/// The status the kernel keeps of a process the pi `pid` started by
/// itself and fenced in nothing.
fn a_tool_of(pid: i32) -> String {
    format!("Name:\tmycelium\nPPid:\t{pid}\nNoNewPrivs:\t0\n")
}

// Only the sessions owned on the asker's own line were counted, so
// a hold two sessions' pis ran beside in, below one program, read
// as the asker's session's alone: its start kept the hold's
// terminals and what it said was typed, though they are as much
// the other's (found by a read of the change that brought the
// count, 11 December 2026). Every session owned in the hold is
// counted, wherever in it, and the log says how many of them are
// on the asker's line.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_keeps_nothing_of_a_hold_two_sessions_run_beside_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    // Two pis the hold's program started, each a session's own, and
    // the program no session's: this process is a tool of the first.
    let (first, second) = (crate::stand_in::pid(6262), crate::stand_in::pid(6363));
    a_pi_below(dir.path(), first);
    a_pi_below(dir.path(), second);
    let mut said = presence("01b2", "7WRKR1");
    said["owner"] = json!({"pid": first});
    store.start_here("01b2", said, true);
    let mut said = presence("01c3", "7BESIDE");
    said["owner"] = json!({"pid": second});
    store.start_here("01c3", said, true);
    crate::node::tests::listed_as(socket.clone(), "01c3", |_| true).await;
    asks_as(dir.path(), &a_tool_of(first));

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "two beside each other: {line}");
    let told = not_its_alone(2, 1);
    let said = logged.iter().filter(|line| **line == told).count();
    assert_eq!(said, 1, "said once of two beside each other: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// How a hold stood was read on one reading of the sessions standing
// here and the start counted on a later one, with reads of the disk
// between, so a session that came to stand in between was charged
// the start and credited with the terminals and the typed word of
// the one the hold was read for (found by the same read). What was
// read is kept only of a start that counts toward the cell it was
// read for, and the log says what was dropped.
//
// The sprout is held between the two readings here by a pipe where
// the kernel says what the pi of a session beside is: whether that
// pi runs in the asker's hold is read off the thread that serves
// the sprout, once the sessions are read, and before the start is
// counted. The node is asked by hand and run by nothing, so nothing
// reads beside the sprout, and each wait has a bound. Until 12
// December 2026 the pipe stood where the machine's declaring is
// read, at a node that ran: such a node reads that file on its
// serving thread too, as it measures its machine each minute, and
// where that reading came to the pipe the case's one thread slept
// in it for good, being the only one that would write the other
// end: 87 runs of 6305 on a machine kept busy, none of 5000 on a
// quiet one.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_whose_cell_changes_before_its_start_is_counted_keeps_nothing_of_how_it_stood() {
    use std::io::Write as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let node = asked_by_hand(dir.path(), &socket, &store);
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    // A pi the hold's pi started, no session's yet, whose tool asks:
    // it asks as the hold's own session, the nearest owned above it.
    let below = crate::stand_in::pid(6161);
    a_pi_below(dir.path(), below);
    asks_as(dir.path(), &a_tool_of(below));
    // The hold's own session, and one beside whose pi no hold runs.
    let aside = crate::stand_in::pid(6464);
    let status = dir.path().join("proc").join(aside.to_string());
    fs::create_dir_all(&status).expect("its folder is made");
    let status = status.join("status");
    fs::write(&status, IN_NO_HOLD).expect("its status is written");
    for (session, cell, owner) in [
        ("01b2", "7WRKR1", crate::stand_in::pid(4242)),
        ("01d4", "7ASIDE", aside),
    ] {
        let mut said = presence(session, cell);
        said["owner"] = json!({"pid": owner});
        store.start_here(session, said, true);
    }
    node.read_sessions();
    let pipe = Pipe::in_place_of(&status, IN_NO_HOLD);

    let (before, booked_before) = (crate::lines::said().len(), booked(&socket).len());
    let asking = tokio::spawn({
        let mut sprout = sprout_here(dir.path(), "harbour#12", &typed);
        let sprout = serde_json::from_value(sprout["Sprout"].take()).expect("a sprout");
        let node = node.clone();
        async move { node.sprouted_within(sprout, Duration::ZERO).await }
    });
    // The pipe's other end opens once the sprout reads it, the
    // sessions read by then, and is written once the case says.
    let (reached, reading) = tokio::sync::oneshot::channel();
    let (goes_on, go) = std::sync::mpsc::channel::<()>();
    let writer = std::thread::spawn({
        let status = status.clone();
        move || -> io::Result<()> {
            let mut end = fs::OpenOptions::new().write(true).open(status)?;
            let _ = reached.send(());
            // Written all the same where the case said nothing in
            // time or failed, so the reader goes on either way.
            let _ = go.recv_timeout(WAITS);
            end.write_all(IN_NO_HOLD.as_bytes())
        }
    });
    let held = tokio::time::timeout(WAITS, reading).await;
    held.expect("the sprout reads the pipe within the bound")
        .expect("the pipe's other end opened");
    // Whatever reads that status after reads a file.
    drop(pipe);
    let mut said = presence("01c3", "7BELOW");
    said["owner"] = json!({"pid": below});
    store.start_here("01c3", said, true);
    node.read_sessions();
    goes_on.send(()).expect("the pipe's writer waits");
    let answered = tokio::time::timeout(WAITS, asking).await;
    let answered = answered
        .expect("the sprout answers within the bound")
        .expect("the ask's run");
    let written = writer.join().expect("the writer's run");
    written.expect("the pipe is written");
    let line = booked(&socket).into_iter().nth(booked_before);
    let line = line.unwrap_or_else(|| panic!("no start was kept: {answered:?}"));
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "another's by its count: {line}");
    let told = "a sprout at the node's own socket was read as asked by the cell 7WRKR1 where \
                the node read how its asker stood, and its start counts toward the cell \
                7BELOW: the sessions standing here changed between the two readings, so \
                nothing is kept of how its asker stood, nor of what it said was typed";
    let said = logged.iter().filter(|line| *line == told).count();
    assert_eq!(said, 1, "said once of the change between: {logged:?}");
}
