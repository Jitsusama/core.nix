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
fn stands(dir: &Path, joined: u32, since: Option<&str>) {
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
fn asks_as(dir: &Path, status: &str) {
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
    // of a hold whose terminals nobody counted.
    let uncounted = asks(&worker, json!({"Sprout": {"words": ["Count nothing"]}})).await;
    let line = line_of(&socket, &uncounted);
    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");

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
    let dropped = "7WRKR1 in 5e551011 said what was typed, but the node can't tell the asking \
                   process is one its pi started itself that may still gain privileges, as no \
                   fenced command is, so none of it is kept: its sprout starts all the same";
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
        let told: Vec<&String> = logged.iter().filter(|line| *line == dropped).collect();
        assert_eq!(told.len(), 1, "said once of one {how}: {logged:?}");
    }
    asks_as(dir.path(), &its_harness());
    let before = crate::lines::said().len();
    let kept = line_of(&socket, &asks(&worker, said).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(kept["asked"]["typed"], typed, "its pi's own: {kept}");
    assert!(!logged.iter().any(|line| line == dropped), "{logged:?}");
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
