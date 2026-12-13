//! What a sprout's line keeps of its asking: how the asking hold
//! stood as the node counted it, read from that hold's own record,
//! and what the asking session said the person typed, which is that
//! session's word and is dropped whole where it could not be so or
//! a command the session fenced may have said it.

use super::*;

/// Says in the record of the hold `5e551011` under `dir` how many
/// terminals are `joined` to it, and since when none is where `since`
/// names a time, as its holder would: whole, through a file beside
/// it renamed into place, so a node that reads the record meanwhile
/// reads it as it was or as it is, never emptied.
pub(super) fn stands(dir: &Path, joined: u32, since: Option<&str>) {
    let record = dir.join("held").join("5e551011.json");
    let staged = record.with_file_name(".5e551011.json.tmp");
    let kept = fs::read(&record).expect("its record");
    let mut said: Value = serde_json::from_slice(&kept).expect("a record");
    said["joined"] = json!(joined);
    said["unjoined_since"] = json!(since);
    fs::write(&staged, said.to_string()).expect("its record is written");
    fs::rename(&staged, &record).expect("its record is put in place");
}

/// Says in the stand-in for `/proc` under `dir` what the kernel says
/// of this process, which asks: `status`, its status file whole. And
/// that the hold's program, `4242`, is a pi, and `5151` a shell that
/// pi started.
pub(super) fn asks_as(dir: &Path, status: &str) {
    let procs = dir.join("proc");
    for (pid, said) in [
        (P4242, "Name:\tpi\nPPid:\t1\n".to_owned()),
        (P5151, format!("Name:\tbash\nPPid:\t{P4242}\n")),
    ] {
        let process = procs.join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        fs::write(process.join("status"), said).expect("its status is written");
    }
    let client = procs.join(std::process::id().to_string());
    fs::write(client.join("status"), status).expect("its status is written");
}

/// The status the kernel keeps of a process the hold's pi started by
/// itself and fenced in nothing, as a harness starts its own tool's.
fn its_harness() -> String {
    format!("Name:\tmycelium\nPPid:\t{P4242}\nNoNewPrivs:\t0\n")
}

/// The hash a seed of the words `first` and no link has: the SHA-256
/// of those words and one line feed, in lowercase hex.
fn hash_of(first: &str) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    let mut said = String::new();
    for byte in sha2::Sha256::digest(format!("{first}\n")) {
        let _ = write!(said, "{byte:02x}");
    }
    said
}

/// The line the book beside `socket` keeps of the start `answered`
/// names the hold of.
fn line_of(socket: &Path, answered: &Value) -> Value {
    let held = answered["Ok"]["Sprouted"]["held"].clone();
    assert!(held.is_string(), "it started: {answered}");
    let book = fs::read_to_string(socket.with_file_name("starts.jsonl")).expect("a book");
    let lines = book
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let mut its = lines.filter(|line| line["held"] == held);
    its.next().expect("the book keeps its start")
}

// The person's word, 11 December 2026: a seat a cell started to do a
// review he typed for waited for a second word from him, since a
// start a cell makes carried nothing of his line. The node keeps,
// with the start, how the asking hold stood and what its session said
// was typed, for the seat to weigh.
#[tokio::test]
async fn a_sprouts_line_keeps_how_its_hold_stood_and_what_its_asker_says_was_typed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, given) = sprouting(dir.path(), &socket, None);
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;

    // A holder from before the count says none, and nothing is kept
    // of a hold whose terminals nobody counted, which the log says.
    let before = crate::lines::said().len();
    let uncounted = asks(&worker, json!({"Sprout": {"words": ["Count nothing"]}})).await;
    let logged = crate::lines::said().split_off(before);
    let line = line_of(&socket, &uncounted);
    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let said = format!("7WRKR1 in 5e551011 {UNCOUNTED}");
    let told = logged.iter().filter(|line| **line == said).count();
    assert_eq!(told, 1, "said once of a hold nothing counts: {logged:?}");

    // The node's own reading, whatever the ask says.
    stands(dir.path(), 0, Some("2026-12-11T15:38:00Z"));
    let plain = asks(&worker, json!({"Sprout": {"words": ["Read the change"]}})).await;
    let line = line_of(&socket, &plain);
    let asked = &line["asked"];
    assert_eq!(asked["by"], json!({"cell": "7WRKR1"}), "{line}");
    assert_eq!(line["at"], asked["at"], "counted when its line was: {line}");
    // Its command hands the lane no seed, so the hash is of what the
    // lane is told first, which its seat can hash as handed.
    let ran = fs::read_to_string(&given).expect("the holder was started");
    let told = ran.lines().rfind(|word| word.starts_with("The cell "));
    let first = told.expect("its first words");
    assert!(first.contains("\"Read the change\""), "{first}");
    assert_eq!(asked["words"], hash_of(first), "of those words: {line}");
    assert_eq!(asked["joined"], 0, "nobody was joined to it: {line}");
    assert_eq!(asked["unjoined_since"], "2026-12-11T15:38:00Z", "{line}");
    assert_eq!(asked["typed"], Value::Null, "and it said nothing typed");

    stands(dir.path(), 1, None);
    asks_as(dir.path(), &its_harness());
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12", "https://quay.example/changes/7"]});
    let said = json!({"Sprout": {"words": ["Review the change"], "typed": typed}});
    let line = line_of(&socket, &asks(&worker, said).await);
    let asked = &line["asked"];
    assert_eq!(asked["typed"], typed, "what it said was typed: {line}");
    assert_eq!(asked["joined"], 1, "beside the node's own count: {line}");
    assert_eq!(asked["unjoined_since"], Value::Null, "{line}");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A harness bounds what it says was typed before it asks, and a start
// past the bound is started with the word dropped whole: never
// refused, and never cut to what would fit.
#[tokio::test]
async fn a_sprout_whose_typed_word_could_not_be_so_starts_and_keeps_none_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    stands(dir.path(), 1, None);
    asks_as(dir.path(), &its_harness());
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let line = "7e".repeat(32);
    let nine: Vec<String> = (0..9).map(|n| format!("harbour#{n}")).collect();
    for unfit in [
        json!({"line": line, "at": 1, "changes": nine}),
        json!({"line": line, "at": 1, "changes": []}),
        json!({"line": line, "at": 1, "changes": ["h".repeat(513)]}),
        json!({"line": line, "at": 1, "changes": [""]}),
        json!({"line": line, "at": 1, "changes": ["harbour#12", 7]}),
        json!({"line": "7E".repeat(32), "at": 1, "changes": ["harbour#12"]}),
        json!({"line": line, "at": -1, "changes": ["harbour#12"]}),
        json!({"line": line, "changes": ["harbour#12"]}),
        json!("harbour#12"),
        json!(null),
    ] {
        let said = json!({"Sprout": {"words": ["Review the change"], "typed": unfit}});
        let kept = line_of(&socket, &asks(&worker, said).await);
        assert_eq!(kept["asked"]["typed"], Value::Null, "of {unfit}: {kept}");
        assert_eq!(kept["asked"]["joined"], 1, "its hold's count stands");
    }
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A session's fenced command reaches the worker socket as its
// harness does, and a model writes its commands, so one could say a
// line was typed that no person typed (found by a read of this
// change, 11 December 2026). The node keeps the word only from a
// process the kernel shows the session's pi started by itself and
// fenced in nothing, and the sprout starts all the same.
#[tokio::test]
async fn a_sprout_keeps_what_was_said_typed_only_from_a_process_its_pi_started_unfenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    stands(dir.path(), 1, None);
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1, "changes": ["harbour#12"]});
    let said = json!({"Sprout": {"words": ["Review the change"], "typed": typed}});
    let dropped = format!("7WRKR1 in 5e551011 {DROPPED}");
    for (how, status) in [
        (
            "barred from gaining privileges, as each fenced command is",
            format!("Name:\tmycelium\nPPid:\t{P4242}\nNoNewPrivs:\t1\n"),
        ),
        (
            "of a kernel that says nothing of privileges",
            format!("Name:\tmycelium\nPPid:\t{P4242}\n"),
        ),
        (
            "started by a shell its pi started",
            format!("Name:\tmycelium\nPPid:\t{P5151}\nNoNewPrivs:\t0\n"),
        ),
    ] {
        asks_as(dir.path(), &status);
        let before = crate::lines::said().len();
        let kept = line_of(&socket, &asks(&worker, said.clone()).await);
        let logged = crate::lines::said().split_off(before);
        assert_eq!(kept["asked"]["typed"], Value::Null, "one {how}: {kept}");
        assert_eq!(kept["asked"]["joined"], 1, "its hold's count stands");
        let told: Vec<&String> = logged.iter().filter(|line| **line == dropped).collect();
        assert_eq!(told.len(), 1, "said once of one {how}: {logged:?}");
    }
    asks_as(dir.path(), &its_harness());
    let before = crate::lines::said().len();
    let kept = line_of(&socket, &asks(&worker, said).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(kept["asked"]["typed"], typed, "its pi's own: {kept}");
    assert!(!logged.contains(&dropped), "{logged:?}");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What the node's log says, after naming the asker, of what was
/// said typed by a process it can't tell is its session's harness.
pub(super) const DROPPED: &str = "said what was typed, and none of it is kept: the node \
                                  can't tell the asking process is one its pi started \
                                  itself that may still gain privileges, which it can \
                                  tell of no fenced command, and of no process where the \
                                  kernel doesn't say; its sprout goes on as one that \
                                  said nothing typed";

/// What the node's log says, after naming the asker, of a sprout
/// asked from a hold whose terminals nothing counted.
const UNCOUNTED: &str = "asked a sprout from a hold that counts no terminals joined to it, as \
                         one whose holder is from before the count, so nothing is kept of how \
                         that hold stood";

/// Says in the stand-in for `/proc` under `dir` what this process
/// sees as its root and that it stands in `cwd`, so the node judges
/// a sprout it asks at the node's own socket on the disk as it sees
/// it.
pub(super) fn sees_as(dir: &Path, cwd: &Path) {
    let client = dir.join("proc").join(std::process::id().to_string());
    for (name, to) in [("root", Path::new("/")), ("cwd", cwd)] {
        std::os::unix::fs::symlink(to, client.join(name)).expect("it is said");
    }
}

/// The session `01b2`, answering to `7WRKR1`, present in `store` as
/// its own pi writes it where sessions run as the node's account,
/// naming the hold's program its owner, once the node at `socket`
/// lists it held: so a process below that program asks as that cell.
async fn present_as_its_pi_says(store: &Memory, socket: &Path) {
    let mut said = presence("01b2", "7WRKR1");
    said["owner"] = json!({"pid": P4242});
    store.start_here("01b2", said, true);
    let held = |one: &Session| one.held.is_some();
    let listed = crate::node::tests::listed_as(socket.to_owned(), "01b2", held).await;
    assert_eq!(listed.held.as_deref(), Some("5e551011"), "{listed:?}");
}

/// The line the book beside `socket` keeps of the start the sprout
/// `asked` at that socket, the node's own, makes: the first line it
/// gains. The node answers a sprout only once a session of it is
/// present, which none here is, so no answer is waited on; one that
/// comes before the line is a refusal, and fails. Held to Linux with
/// the cases that ask so, the only ones a start is kept for at this
/// socket.
#[cfg(target_os = "linux")]
pub(super) async fn kept_of(
    socket: &Path,
    asked: impl std::fmt::Display + Send + 'static,
) -> Value {
    use std::io::{Read as _, Write as _};
    let book = socket.with_file_name("starts.jsonl");
    let socket = socket.to_owned();
    let kept = move || {
        let lines = || -> Vec<Value> {
            let book = fs::read_to_string(&book).unwrap_or_default();
            let whole = book.lines().map(serde_json::from_str);
            whole.map_while(Result::ok).collect()
        };
        let before = lines().len();
        let mut asking =
            std::os::unix::net::UnixStream::connect(&socket).expect("the node's socket");
        let line = format!("{asked}\n");
        asking.write_all(line.as_bytes()).expect("it is asked");
        let short = Some(Duration::from_millis(20));
        asking.set_read_timeout(short).expect("a short read");
        let began = Instant::now();
        loop {
            if let Some(line) = lines().into_iter().nth(before) {
                return line;
            }
            let mut answer = [0_u8; 2048];
            if let Ok(read @ 1..) = asking.read(&mut answer) {
                let answer = String::from_utf8_lossy(&answer[..read]);
                panic!("answered before a start was kept: {answer}");
            }
            assert!(
                began.elapsed() < Duration::from_secs(20),
                "no start was kept"
            );
        }
    };
    tokio::task::spawn_blocking(kept)
        .await
        .expect("the ask's run")
}

/// A sprout of a review of `change`, asked at the node's own socket
/// from `dir`'s harbour of skiff itself, saying `typed` was typed.
pub(super) fn sprout_here(dir: &Path, change: &str, typed: &Value) -> Value {
    let harbour = dir.join("harbour");
    json!({"Sprout": {"words": ["review", change], "folder": harbour, "on": "skiff",
                      "typed": typed}})
}

/// A node that runs: what stops it, and its task.
pub(super) type Running = (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
);

/// A node in `dir` as [`sprouting`] makes it, run at `socket` over
/// `store`, with this process standing in `dir`'s harbour below the
/// hold's pi, which its session's presence names its owner, as on a
/// machine whose sessions run as the node's account.
pub(super) async fn at_its_own_socket(dir: &Path, socket: &Path, store: &Memory) -> Running {
    let (node_given, _given) = sprouting(dir, socket, None);
    at_its_own_socket_given(dir, socket, store, node_given).await
}

/// The same, of a node given `node_given`, which [`sprouting`] made
/// for `dir` and `socket`.
pub(super) async fn at_its_own_socket_given(
    dir: &Path,
    socket: &Path,
    store: &Memory,
    node_given: crate::node::Given,
) -> Running {
    asks_as(dir, &its_harness());
    let harbour = dir.join("harbour");
    fs::create_dir(&harbour).expect("a folder to work in");
    sees_as(dir, &harbour);
    let (stop, node) = alone_with(store, socket, node_given);
    present_as_its_pi_says(store, socket).await;
    (stop, node)
}

// Every session on the person's own machine asks its node's own
// socket, where a sprout said nothing of its asking: a lane a cell
// started there for a review he typed for was told nothing of it
// (11 December 2026). The node reads the asking hold there as it
// does at a worker socket, and keeps what the session said typed on
// the same terms. Held to Linux: off it a node reads no asker's
// view of the disk, so an agent's sprout at this socket is refused
// always and no start is kept to read.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_keeps_how_its_hold_stood_and_what_was_said_typed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;

    let asked = &line["asked"];
    assert_eq!(asked["by"], json!({"cell": "7WRKR1"}), "{line}");
    assert_eq!(line["at"], asked["at"], "counted when its line was: {line}");
    assert_eq!(asked["typed"], typed, "what it said was typed: {line}");
    assert_eq!(asked["joined"], 1, "beside the node's own count: {line}");
    assert_eq!(asked["unjoined_since"], Value::Null, "{line}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// What a node drops of a sprout at its own socket it says in its
// log, naming the asking hold, and the sprout starts all the same:
// of a hold nothing counts, and of what a process it can't tell is
// its session's harness said was typed. Held to Linux, as the case
// above is and for its reason: off it no such sprout starts.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_says_in_the_log_what_it_keeps_none_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    let who = "the asker in 5e551011, at the node's own socket,";

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let uncounted = format!("{who} {UNCOUNTED}, nor of what it said was typed");
    let told = logged.iter().filter(|line| **line == uncounted).count();
    assert_eq!(told, 1, "said once of a hold nothing counts: {logged:?}");

    stands(dir.path(), 1, None);
    asks_as(
        dir.path(),
        &format!("Name:\tmycelium\nPPid:\t{P4242}\nNoNewPrivs:\t1\n"),
    );
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#13", &typed)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"]["typed"], Value::Null, "a fenced one: {line}");
    assert_eq!(line["asked"]["joined"], 1, "its hold's count stands");
    let dropped = format!("{who} {DROPPED}");
    let told = logged.iter().filter(|line| **line == dropped).count();
    assert_eq!(told, 1, "said once of a fenced one: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What the node's log says of a sprout that said what was typed,
/// asked at the node's own socket from the hold `5e551011`, which
/// isn't one session's alone: `sessions` are owned in it, and
/// `on_its_line` of them on the asker's line.
#[cfg(target_os = "linux")]
pub(super) fn not_its_alone(sessions: u32, on_its_line: u32) -> String {
    format!(
        "the asker in 5e551011, at the node's own socket, asked a sprout from a hold that \
         isn't one session's alone: {sessions} sessions here are owned, as their presences \
         say, by a process in that hold, {on_its_line} of them on the asker's line, so whose \
         terminals its count tells of can't be said, and nothing is kept of how that hold \
         stood, nor of what it said was typed"
    )
}

// A hold's terminals are the one session's it was started for. A
// pi that session starts runs in the hold too, and so does every
// session of a pi that hosts several, and each asked as its own
// cell yet was credited with the hold's terminals and kept what it
// said was typed beside them (found by a read of the change that
// brought the reading to this socket, 11 December 2026). Nothing is
// kept of a hold that more than one session's owner stands in,
// on the asker's line or off it; the log says so, and the sprout
// starts all the same. Held to Linux, as the cases above are.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_keeps_nothing_of_a_hold_that_isnt_one_sessions_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    let told = not_its_alone(2, 2);
    let listed = |_: &Session| true;

    // A pi the hold's pi started, present as a session of its own,
    // whose tool asks.
    let below = crate::stand_in::pid(6161);
    let process = dir.path().join("proc").join(below.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    fs::write(
        process.join("status"),
        format!("Name:\tpi\nPPid:\t{P4242}\n"),
    )
    .expect("its status is written");
    let mut said = presence("01c3", "7BELOW");
    said["owner"] = json!({"pid": below});
    store.start_here("01c3", said, true);
    crate::node::tests::listed_as(socket.clone(), "01c3", listed).await;
    asks_as(
        dir.path(),
        &format!("Name:\tmycelium\nPPid:\t{below}\nNoNewPrivs:\t0\n"),
    );
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#14", &typed)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "a pi its pi started: {line}");
    let said = logged.iter().filter(|line| **line == told).count();
    assert_eq!(said, 1, "said once of a pi its pi started: {logged:?}");

    // A second session the hold's own pi says it owns, as a pi that
    // hosts several does, the asker naming the first as its own;
    // the pi below stands off the asker's line now, and its
    // session is in the hold all the same.
    let told = not_its_alone(3, 2);
    let mut said = presence("01d4", "7BESIDE");
    said["owner"] = json!({"pid": P4242});
    store.start_here("01d4", said, true);
    crate::node::tests::listed_as(socket.clone(), "01d4", listed).await;
    asks_as(dir.path(), &its_harness());
    let client = dir.path().join("proc").join(std::process::id().to_string());
    fs::write(client.join("environ"), "PI_SESSION_ID=01b2\0").expect("it is said");
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#15", &typed)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "one of a host's: {line}");
    let said = logged.iter().filter(|line| **line == told).count();
    assert_eq!(said, 1, "said once of one of a host's: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A hold a session's command started runs below that session's
// pi, and is no hold of that session's: its terminals are whoever
// joined it. A sprout asked from within it counted toward that
// session's cell, the nearest owned on the asker's line, and was
// credited with the hold's terminals all the same. Nothing is kept
// of a hold no session on the asker's line is owned in while one
// is owned above it, and the log says so with its nought. Held to
// Linux, as the cases above are and for their reason.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_keeps_nothing_of_a_hold_its_cell_is_owned_above() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    let told = not_its_alone(0, 0);

    // The hold's program is started by a pi above it, which the
    // session's presence now names its owner.
    let above = dir.path().join("proc").join(P5353.to_string());
    fs::create_dir_all(&above).expect("its folder is made");
    fs::write(above.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    let program = dir.path().join("proc").join(P4242.to_string());
    fs::write(
        program.join("status"),
        format!("Name:\tpi\nPPid:\t{P5353}\n"),
    )
    .expect("its status is written");
    let mut said = presence("01b2", "7WRKR1");
    said["owner"] = json!({"pid": P5353});
    store.start_here("01b2", said, true);
    let unheld = |one: &Session| one.held.is_none();
    crate::node::tests::listed_as(socket.clone(), "01b2", unheld).await;

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#16", &typed)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "a hold below its pi: {line}");
    let said = logged.iter().filter(|line| **line == told).count();
    assert_eq!(said, 1, "said once of a hold below its pi: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// An agent's sprout is judged on the disk as its asker sees it, so
// where the node can't read the asker's folders it is refused and
// no start is kept, whatever it said was typed. Off Linux a node
// reads no asker's folders at all, so every agent's sprout at its
// own socket ends so, in the words held whole here: a Mac's run of
// the two cases above, 11 December 2026, met them. On Linux the
// asker here is left with no folder it stands in to be read.
#[tokio::test]
async fn an_agents_sprout_at_the_nodes_own_socket_is_refused_where_its_folders_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let asker = dir.path().join("proc").join(std::process::id().to_string());
    fs::remove_file(asker.join("cwd")).expect("where it stands is said no more");
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let refused = asks(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;

    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("an agent's sprout is judged on the disk as it sees it, and ")
            && why.ends_with("; the person can start it"),
        "not refused as a sprout whose asker's folders can't be read: {refused}"
    );
    if cfg!(not(target_os = "linux")) {
        assert_eq!(
            why,
            "an agent's sprout is judged on the disk as it sees it, and the asker's folders \
             can't be read here; the person can start it",
            "off Linux, in these words whole"
        );
    }
    let book = socket.with_file_name("starts.jsonl");
    match fs::read_to_string(book) {
        Ok(kept) => assert_eq!(kept, "", "and no start is kept"),
        Err(unread) => assert_eq!(
            unread.kind(),
            io::ErrorKind::NotFound,
            "a book that can't be read shows no start kept: {unread}"
        ),
    }
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What the node's log says, after naming the socket, of a sprout
/// whose line said what was typed twice.
const TWICE: &str = "said what was typed, and none of it is kept: its line said it twice, and \
                     two readers would keep either; it goes on as one that said nothing typed";

/// What the node's log says, after naming the socket, of a sprout
/// whose line said what was typed in a shape its read keeps none of.
const SHAPELESS: &str = "said what was typed, and none of it is kept: what its line said is \
                         no shape this node reads; it goes on as one that said nothing typed";

/// `sprout`, a sprout's ask, as a line that says `typed` once more
/// after all it says: a line no value makes, since a value holds a
/// key once.
fn saying_also(sprout: &Value, typed: &Value) -> String {
    let line = sprout.to_string();
    let open = line.strip_suffix("}}").expect("an ask of one word");
    format!("{open},\"typed\":{typed}}}}}")
}

/// What the worker socket at `worker` answers a connection opening
/// with `line`, written as it stands.
async fn asks_line(worker: &Path, line: String) -> Value {
    use std::io::{BufRead as _, Write as _};
    let worker = worker.to_owned();
    let asked = move || {
        let mut asking =
            std::os::unix::net::UnixStream::connect(&worker).expect("the worker socket");
        let line = format!("{line}\n");
        asking.write_all(line.as_bytes()).expect("it is asked");
        let mut answer = String::new();
        let mut answers = io::BufReader::new(asking);
        answers.read_line(&mut answer).expect("the node answers");
        serde_json::from_str(&answer).expect("a line of JSON")
    };
    tokio::task::spawn_blocking(asked)
        .await
        .expect("the ask's run")
}

// No start is refused for what was said typed, yet a line that said
// it twice was refused whole, by the read that takes no key of a
// sprout twice (a lead's ruling, 11 December 2026: mended in the
// code). It starts, keeps neither, since two readers would keep
// either, and the log says so once, however the key's letters are
// spelled. Every other key is held to what it was: one said twice
// beside it still refuses the line.
#[tokio::test]
async fn a_sprout_whose_line_says_what_was_typed_twice_starts_and_keeps_none_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    stands(dir.path(), 1, None);
    asks_as(dir.path(), &its_harness());
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1, "changes": ["harbour#12"]});
    let sprout = json!({"Sprout": {"words": ["Review the change"], "typed": typed}});
    let twice = format!("a sprout at a worker socket {TWICE}");

    let before = crate::lines::said().len();
    let answered = asks_line(&worker, saying_also(&sprout, &typed)).await;
    let logged = crate::lines::said().split_off(before);
    let kept = line_of(&socket, &answered);
    assert_eq!(kept["asked"]["typed"], Value::Null, "neither: {kept}");
    assert_eq!(kept["asked"]["joined"], 1, "its hold's count stands");
    let told = logged.iter().filter(|line| **line == twice).count();
    assert_eq!(told, 1, "said once of the line: {logged:?}");

    let spelled = format!(
        "{{\"Sprout\":{{\"words\":[\"Review the change\"],\"\\u0074yped\":{typed},\
         \"typ\\u0065d\":{typed}}}}}"
    );
    let kept = line_of(&socket, &asks_line(&worker, spelled).await);
    assert_eq!(
        kept["asked"]["typed"],
        Value::Null,
        "nor spelled so: {kept}"
    );

    let both = format!(
        "{{\"Sprout\":{{\"typed\":{typed},\"words\":[\"Review\"],\
         \"words\":[\"Read\"],\"typed\":{typed}}}}}"
    );
    refused_saying(&asks_line(&worker, both).await, "duplicate field `words`");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The same at the node's own socket, where every session of a
// machine whose sessions run as its node's account asks; and what
// a line there says typed in a shape the node's read keeps none
// of, which its command leaves out before it asks and another
// client may not, is said in the log too. Held to Linux, as the
// cases above that read a start kept at this socket are.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_says_what_its_line_said_typed_that_it_reads_none_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1, "changes": ["harbour#12"]});
    let sprout = sprout_here(dir.path(), "harbour#12", &typed);
    let twice = format!("a sprout at the node's own socket {TWICE}");

    let before = crate::lines::said().len();
    let line = kept_of(&socket, saying_also(&sprout, &typed)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"]["typed"], Value::Null, "neither: {line}");
    assert_eq!(line["asked"]["joined"], 1, "its hold's count stands");
    let told = logged.iter().filter(|line| **line == twice).count();
    assert_eq!(told, 1, "said once of the line: {logged:?}");

    let unfit = json!({"line": "7e".repeat(32), "at": 1, "changes": []});
    let shapeless = format!("a sprout at the node's own socket {SHAPELESS}");
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#13", &unfit)).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"]["typed"], Value::Null, "none of it: {line}");
    assert_eq!(line["asked"]["joined"], 1, "its hold's count stands");
    let told = logged.iter().filter(|line| **line == shapeless).count();
    assert_eq!(told, 1, "said once of its shape: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// What was said typed in a shape the node's read keeps none of was
// dropped with nothing said, so a harness that wrote it wrong was
// told by no one. The log says it once, the sprout starts all the
// same, and one that says `null`, as one that says nothing, is
// said nothing of.
#[tokio::test]
async fn a_sprout_whose_typed_word_is_no_shape_the_node_reads_is_said_so_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    stands(dir.path(), 1, None);
    asks_as(dir.path(), &its_harness());
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let unfit = json!({"line": "7e".repeat(32), "at": 1, "changes": []});
    let shapeless = format!("a sprout at a worker socket {SHAPELESS}");

    let said = json!({"Sprout": {"words": ["Review the change"], "typed": unfit}});
    let before = crate::lines::said().len();
    let kept = line_of(&socket, &asks(&worker, said).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(kept["asked"]["typed"], Value::Null, "none of it: {kept}");
    let told = logged.iter().filter(|line| **line == shapeless).count();
    assert_eq!(told, 1, "said once of its shape: {logged:?}");

    let said = json!({"Sprout": {"words": ["Review the change"], "typed": null}});
    let before = crate::lines::said().len();
    let kept = line_of(&socket, &asks(&worker, said).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(kept["asked"]["typed"], Value::Null, "it said none: {kept}");
    let told = logged.iter().filter(|line| line.contains(SHAPELESS));
    assert_eq!(told.count(), 0, "and is said nothing of: {logged:?}");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// How a hold stood is the node's word alone: a session that says it
// of itself is refused, as it is any word the socket doesn't take.
#[tokio::test]
async fn a_sprout_that_says_how_its_own_hold_stood_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, given) = sprouting(dir.path(), &socket, None);
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    for (word, said) in [
        ("asked_of", json!({"address": "7WRKR1", "joined": 1})),
        ("joined", json!(1)),
        ("unjoined_since", json!("2026-12-11T15:38:00Z")),
        (
            "asked",
            json!({"by": "person", "at": 1, "words": "c0".repeat(32)}),
        ),
    ] {
        let mut sprout = json!({"Sprout": {"words": ["Review the change"]}});
        sprout["Sprout"][word] = said;
        refused_saying(&asks(&worker, sprout).await, word);
    }
    assert!(!given.exists(), "and nothing was started");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
