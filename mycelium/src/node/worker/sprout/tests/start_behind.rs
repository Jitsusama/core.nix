//! What the line of a plain start a cell's session asks at the
//! node's own socket keeps of who asked it. Nothing, of one that
//! says nothing of the person: its command hands its session no
//! seed to say the hash of.

use super::typed::{at_its_own_socket, stands};
use super::*;

/// A plain start to begin in `dir`'s harbour, as a session asks it
/// at the node's own socket, saying whether the person is `behind`
/// it where it says.
fn start_here(dir: &Path, behind: Option<bool>) -> Value {
    let mut start = json!({"work": {}, "command": ["pi"], "folder": dir.join("harbour")});
    if let Some(behind) = behind {
        start["behind"] = json!(behind);
    }
    json!({"Start": start})
}

/// The starts the book beside `socket` keeps. A session's naming
/// of a hold is a line of its own there, and is passed over.
fn booked(socket: &Path) -> Vec<Value> {
    let book = fs::read_to_string(socket.with_file_name("starts.jsonl")).unwrap_or_default();
    let read = |line| serde_json::from_str::<Value>(line).ok();
    let starts = |line: &Value| line.get("names").is_none();
    book.lines().filter_map(read).filter(starts).collect()
}

/// The start that book gains past its first `before`, waited for.
async fn gained(socket: &Path, before: usize) -> Value {
    // A wait for the node to keep the start, not a bound on a step.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(line) = booked(socket).into_iter().nth(before) {
            return line;
        }
        assert!(Instant::now() < deadline, "a start is kept");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// The line the book beside `socket` gains of the plain start
/// `asked` there by this process. The node answers a plain start
/// as soon as it keeps it, so its answer is no refusal and isn't
/// read; the line is.
async fn kept_of_start(socket: &Path, asked: &Value) -> Value {
    use tokio::io::AsyncWriteExt as _;
    let before = booked(socket).len();
    let mut asking = tokio::net::UnixStream::connect(socket)
        .await
        .expect("the node's socket");
    let line = format!("{asked}\n");
    asking
        .write_all(line.as_bytes())
        .await
        .expect("the node is asked");
    gained(socket, before).await
}

/// How many of `logged` say something of the person being behind
/// a start's asker.
fn said_of_the_person(logged: &[String]) -> usize {
    let of_it = |line: &&String| line.contains("the person is behind it");
    logged.iter().filter(of_it).count()
}

// A cell's plain start hands its session no seed, so there is no
// hash to say and its line says nothing of who asked; one that says
// no of the person is such a start, and the log is told nothing of
// either.
#[tokio::test]
async fn a_cells_start_at_the_nodes_own_socket_that_says_nobody_is_behind_it_keeps_no_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);

    for (how, behind) in [("nothing", None), ("no", Some(false))] {
        let before = crate::lines::said().len();
        let line = kept_of_start(&socket, &start_here(dir.path(), behind)).await;
        let logged = crate::lines::said().split_off(before);
        assert_eq!(
            line["started_by"], "7WRKR1",
            "said {how}, it counts to its cell: {line}"
        );
        assert_eq!(
            line["asked"],
            Value::Null,
            "said {how}, nothing is kept of who asked: {line}"
        );
        assert_eq!(
            said_of_the_person(&logged),
            0,
            "said {how}, the log is told of no word dropped: {logged:?}"
        );
    }
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What the node's log says, after naming the asker, of a start
/// that said the person is behind it from a process that isn't the
/// one its session's presence names its owner.
const NOT_ITS_OWN: &str = "said that the person is behind it, and none of it is kept: the \
                           node can't tell the asking process is the one its session's \
                           presence names its owner, which it can tell of no command that \
                           session runs, and of no conversation a pi host holds; its start \
                           goes on as one that said nothing of who is behind it";

/// What it says, after naming the asker, of such a start asked
/// from a hold that counts no terminals.
const UNCOUNTED_START: &str = "asked a start from a hold that counts no terminals joined to \
                               it, as one whose holder is from before the count, so nothing \
                               is kept of how that hold stood, nor of its word that the \
                               person is behind it";

/// The asker of each start here, as the node's log names it.
const WHO: &str = "the asker in 5e551011, at the node's own socket,";

/// How many of `logged` are `line`.
fn times(logged: &[String], line: &str) -> usize {
    logged.iter().filter(|said| *said == line).count()
}

// A command a session runs reaches the node's own socket as its pi
// does, and a model writes its commands, so the word that the
// person is behind a start is its session's only from that
// session's own pi. Asked by a process below it, the start begins
// and keeps nothing of the word, and the log says so once; of a
// hold nothing counts it keeps nothing either, said in a start's
// own words.
#[tokio::test]
async fn a_start_at_the_nodes_own_socket_drops_that_word_from_a_process_below_its_sessions_pi() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;

    let before = crate::lines::said().len();
    let line = kept_of_start(&socket, &start_here(dir.path(), Some(true))).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    assert_eq!(
        times(&logged, &format!("{WHO} {UNCOUNTED_START}")),
        1,
        "said once of a hold nothing counts: {logged:?}"
    );

    stands(dir.path(), 1, None);
    let before = crate::lines::said().len();
    let line = kept_of_start(&socket, &start_here(dir.path(), Some(true))).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(
        line["started_by"], "7WRKR1",
        "the start begins, counted to its cell: {line}"
    );
    assert_eq!(
        line["asked"],
        Value::Null,
        "nothing is kept of a word its pi's command said: {line}"
    );
    assert_eq!(
        times(&logged, &format!("{WHO} {NOT_ITS_OWN}")),
        1,
        "said once of a process below its pi: {logged:?}"
    );

    // A presence that says its pi began at the very tick the asker
    // did names that pi all the same, and no process below it.
    let zeros = "0 ".repeat(17);
    let stat = format!("{P4242} (pi) S 1 {zeros}500 0 0\n");
    let its_pi = dir.path().join("proc").join(P4242.to_string());
    fs::write(its_pi.join("stat"), stat).expect("when its pi started is written");
    let mut said = presence("01b2", "7WRKR1");
    said["owner"] = json!({"pid": P4242, "startTicks": 500});
    store.start_here("01b2", said, true);
    let before = crate::lines::said().len();
    let line = kept_of_start(&socket, &start_here(dir.path(), Some(true))).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(
        (&line["started_by"], &line["asked"]),
        (&json!("7WRKR1"), &Value::Null),
        "its cell's start, and nothing kept of the word: {line}"
    );
    assert_eq!(
        times(&logged, &format!("{WHO} {NOT_ITS_OWN}")),
        1,
        "said once of a process begun at its pi's own tick: {logged:?}"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What names, to a run of the test program, the node's socket it
/// asks at as a session's own pi would ([`Pi`]).
const ASKS_AT: &str = "MYCELIUM_TEST_PI_ASKS_AT";

/// Whether this run of the test program stands in for a session's
/// pi ([`Pi`]): it then says it stands, past the harness, and asks
/// the node at the socket it was named each line it is handed, on
/// a connection it keeps, until it is handed no more. A test that
/// stands one in asks this first and ends where it says so.
fn asks_as_a_pi() -> bool {
    use std::io::{BufRead as _, Write as _};
    let Some(at) = std::env::var_os(ASKS_AT) else {
        return false;
    };
    io::stdout()
        .write_all(b"ready\n")
        .expect("it says it stands");
    let mut asked = Vec::new();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let mut asking = std::os::unix::net::UnixStream::connect(&at).expect("the node's socket");
        asking
            .write_all(format!("{line}\n").as_bytes())
            .expect("the node is asked");
        asked.push(asking);
    }
    true
}

/// A session's own pi, as the kernel names it at the node's socket:
/// this test program run again as one test alone, which asks the
/// node what it is handed rather than test anything
/// ([`asks_as_a_pi`]). A node in a test runs in the test's own
/// process, and no presence that names the node's process owns a
/// session, so a session's pi is another process.
struct Pi {
    /// It, killed as this drops.
    running: crate::stand_in::Process,
    /// What hands it each line to ask.
    hands: std::process::ChildStdin,
}

impl Pi {
    /// One that asks at `socket`, run as the test `test`, named as
    /// `module_path!` and its own name say it, once it says it
    /// stands.
    fn at(socket: &Path, test: &str) -> Self {
        use std::io::BufRead as _;
        use std::os::unix::process::CommandExt as _;
        use std::process::{Command, Stdio};
        let this = std::env::current_exe().expect("this test program");
        let (_, test) = test.split_once("::").expect("a test in a crate");
        let mut child = Command::new(this)
            .args([test, "--exact"])
            .env(ASKS_AT, socket)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .process_group(0)
            .spawn()
            .expect("the pi's stand-in starts");
        let hands = child.stdin.take().expect("its input");
        let output = child.stdout.take().expect("its output");
        let running = crate::stand_in::Process::of(child);
        // The test harness says what it runs before the stand-in speaks.
        let mut said = io::BufReader::new(output).lines();
        let stands = said.any(|said| said.is_ok_and(|said| said.trim() == "ready"));
        assert!(stands, "the pi's stand-in says it stands");
        Self { running, hands }
    }

    /// Says in the stand-in for `/proc` under `dir` what the kernel
    /// says of it: a pi the hold's program started, begun `ticks`
    /// after the machine did, that sees the disk whole and stands
    /// in `dir`'s harbour.
    fn runs_in(&self, dir: &Path, ticks: u64) {
        let pid = self.running.pid();
        let process = dir.join("proc").join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        let status = format!("Name:\tpi\nPPid:\t{P4242}\nNoNewPrivs:\t0\n");
        fs::write(process.join("status"), status).expect("its status is written");
        let zeros = "0 ".repeat(17);
        let stat = format!("{pid} (pi) S {P4242} {zeros}{ticks} 0 0\n");
        fs::write(process.join("stat"), stat).expect("when it started is written");
        for (name, to) in [("root", Path::new("/")), ("cwd", &dir.join("harbour"))] {
            std::os::unix::fs::symlink(to, process.join(name)).expect("it is said");
        }
    }

    /// The session `01b2`, present in `store` as owned by this pi,
    /// begun `ticks` after the machine did.
    fn owns_its_session(&self, store: &Memory, ticks: u64) {
        let mut said = presence("01b2", "7WRKR1");
        said["owner"] = json!({"pid": self.running.pid(), "startTicks": ticks});
        store.start_here("01b2", said, true);
    }

    /// The line the book beside `socket` gains of the start `asked`
    /// that this pi asks there.
    async fn kept_of(&mut self, socket: &Path, asked: &Value) -> Value {
        use std::io::Write as _;
        let before = booked(socket).len();
        writeln!(self.hands, "{asked}").expect("the pi is handed its ask");
        gained(socket, before).await
    }
}

// A session the person is behind starts another, by a plain start
// its own pi asks at the node's socket, to do what he asked for,
// and that one is held from it unless its start says he is behind
// its asker. The node keeps that word, beside its own count of the
// asking hold's terminals and with no hash of a seed the start
// never had, of the very process the hold's one session names its
// owner; of one that took that process's number since, begun at
// another tick, it keeps nothing and says so.
#[tokio::test]
async fn a_start_at_the_nodes_own_socket_keeps_that_word_from_its_sessions_own_pi_alone() {
    const TEST: &str =
        "a_start_at_the_nodes_own_socket_keeps_that_word_from_its_sessions_own_pi_alone";
    if asks_as_a_pi() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let mut pi = Pi::at(&socket, &format!("{}::{TEST}", module_path!()));
    pi.runs_in(dir.path(), 700);
    let asked = start_here(dir.path(), Some(true));

    pi.owns_its_session(&store, 699);
    let before = crate::lines::said().len();
    let line = pi.kept_of(&socket, &asked).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(
        line["asked"],
        Value::Null,
        "nothing is kept of one begun at another tick than its session says: {line}"
    );
    assert_eq!(
        times(&logged, &format!("{WHO} {NOT_ITS_OWN}")),
        1,
        "said once of a process its session doesn't name: {logged:?}"
    );

    pi.owns_its_session(&store, 700);
    let before = crate::lines::said().len();
    let line = pi.kept_of(&socket, &asked).await;
    let logged = crate::lines::said().split_off(before);
    let kept = &line["asked"];
    assert_eq!(
        kept["by"],
        json!({"cell": "7WRKR1"}),
        "asked by its session's cell: {line}"
    );
    assert_eq!(kept["at"], line["at"], "counted when its line was: {line}");
    assert_eq!(
        (kept.get("joined"), kept.get("behind")),
        (Some(&json!(1)), Some(&json!(true))),
        "its word is kept beside the node's own count: {line}"
    );
    assert_eq!(
        kept.get("words"),
        None,
        "with no hash of a seed it never had: {line}"
    );
    assert_eq!(
        said_of_the_person(&logged),
        0,
        "and the log is told of no word dropped: {logged:?}"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
