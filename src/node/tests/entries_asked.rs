//! The tests of a session's entries asked of the machine that runs
//! it: the person's own login asks its node, and where the record
//! shows the session on another machine the node asks that machine
//! over the link it dialled to it, whose node and reader answer.
//!
//! Two nodes run here, skiff's and tern's, joined by a pipe that
//! carries the link's own frames, so what a case holds crossed a
//! link's two ends and was judged by tern's node as it judges any
//! ask a link's end makes for another machine.

use super::carried::{carried, heard, said as says};
use super::entries_said::{asks, entries_of, entry, next, rest};
use super::recalled::{Node, began, socket_in};
use super::rooms_stopped::{persons, works_here};
use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// The session tern runs.
const FAR: &str = "s-far";

/// Where tern's node in `dir` listens.
fn terns_socket(dir: &Path) -> PathBuf {
    dir.join("tern").join("work.sock")
}

/// Leaves tern's node in `dir` a reader of entries, before it
/// starts, that keeps the line it is handed as `asked` beside the
/// socket, says `lines` as they are and then does `then`, a
/// shell's words.
fn tern_reads(dir: &Path, lines: &str, then: &str) {
    let beside = dir.join("tern");
    // This account's alone to enter, as the node asks of its socket's.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&beside)
        .expect("the node's folder");
    let (asked, said) = (beside.join("asked"), beside.join("said"));
    let script = format!(
        "read -r ask; printf '%s\\n' \"$ask\" > '{}'; cat '{}'; {then}",
        asked.display(),
        said.display()
    );
    fs::write(beside.join("entries-with"), script).expect("the reader is left");
    fs::write(said, lines).expect("what it says is left");
}

/// The line the reader of `machine`'s node in `dir` was handed,
/// where it was handed one.
fn handed(dir: &Path, machine: &str) -> Option<Value> {
    let asked = fs::read_to_string(dir.join(machine).join("asked")).ok()?;
    Some(serde_json::from_str(&asked).expect("an ask is JSON"))
}

/// Skiff's node and tern's in `dir`, skiff's dialling tern's over a
/// pipe whose key proves each end, tern keeping `maker` as the
/// machine that made it where one is given. Tern runs the session
/// [`FAR`], which skiff's node lists before this answers, and this
/// process asks each node as the person's own login.
async fn linked(dir: &Path, maker: Option<&str>) -> [Node; 2] {
    let (near_socket, far_socket) = (socket_in(dir), terns_socket(dir));
    for machine in ["skiff", "tern"] {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir.join(machine))
            .expect("the node's folder");
    }
    // Tern is a room: it declares itself a worker, as only such a
    // machine reads another as its maker.
    let declared = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    fs::write(
        far_socket.with_file_name("declared.json"),
        declared.to_string(),
    )
    .expect("what tern declares is written");
    let state = dir.join("terns-state");
    fs::create_dir_all(&state).expect("tern's state is made");
    if let Some(maker) = maker {
        fs::write(state.join("made-by"), maker).expect("its maker is kept");
    }
    let sharing = Places {
        quests: dir.join("terns-quests"),
        scratch: dir.join("terns-scratch"),
        home: dir.join("terns-home"),
        state,
    };
    let far_store = Memory::default();
    let at = jiff::Timestamp::now().to_string();
    let presence = json!({"session": FAR, "addresses": ["FARAWY"], "groups": [],
                          "busy": true, "state": "working", "at": at,
                          "owner": {"pid": P4242}});
    far_store.start_here(FAR, presence, true);
    // Ahead of any hello: when an asker began is read as a node takes
    // its connection up.
    for socket in [&near_socket, &far_socket] {
        asks_as_the_person(socket);
        began(socket, 4242);
    }
    let none = Vec::<Piped>::new();
    let far = node_sharing(
        &far_store,
        "tern",
        none,
        None,
        &far_socket,
        Some(sharing.clone()),
    );
    let dial = Piped {
        machine: "tern",
        store: far_store,
        socket: far_socket,
        held: dir.join("held"),
        proven: true,
        asks_back: false,
        shares: Some(sharing),
    };
    let near_store = Memory::default();
    let near = node_sharing(&near_store, "skiff", vec![dial], None, &near_socket, None);
    listed(near_socket, FAR).await;
    [near, far]
}

/// The line that says tern's reader reads the entries asked.
fn entering_on_tern() -> Value {
    json!({"Ok": {"Entering": {"machine": "tern"}}})
}

// The portal's ask of 10 December 2026: the person reads a session
// where they work, whichever machine runs it. Until the change
// after 11 December 2026 a node refused the entries of a session
// the record showed on another machine, naming where it ran.
#[tokio::test]
async fn the_entries_of_a_session_a_room_runs_are_said_by_the_rooms_reader() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{}{}", entry("e1", 5), entry("e2", 5));
    tern_reads(dir.path(), &lines, "true");
    let _nodes = linked(dir.path(), Some("skiff")).await;

    let ask = json!({"Entries": {"session": FAR, "after": "e0"}});
    let mut said = asks(dir.path(), &ask).await;
    assert_eq!(
        next(&mut said).await,
        entering_on_tern(),
        "the node says first which machine's reader reads them"
    );
    let (text, ended) = rest(&mut said).await;
    assert_eq!(text, lines, "each line tern's reader said, unchanged");
    assert_eq!(ended, json!("Ended"), "and then that it ended well");
    assert_eq!(
        handed(dir.path(), "tern"),
        Some(json!({"session": FAR, "after": "e0"})),
        "tern's reader is handed the ask on one line"
    );
    assert_eq!(
        handed(dir.path(), "skiff"),
        None,
        "and skiff's own hears nothing of it"
    );
}

// The far node judges whom it answers, and what it refuses comes
// back as the answer's end, naming it: tern here keeps no record
// that skiff made it.
#[tokio::test]
async fn what_the_far_node_refuses_ends_the_answer_naming_that_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    tern_reads(dir.path(), &entry("e1", 5), "true");
    let _nodes = linked(dir.path(), None).await;

    let mut said = asks(dir.path(), &entries_of(FAR)).await;
    assert_eq!(next(&mut said).await, entering_on_tern());
    assert_eq!(
        next(&mut said).await,
        json!({"Failed": "tern refused the entries: only the machine that made this one is \
                          answered what its sessions wrote"}),
        "tern's refusal is said as it said it, under its name"
    );
    assert_eq!(handed(dir.path(), "tern"), None, "no reader heard the ask");
}

// An asker that hangs up lets the ask go across the link: tern's
// reader, and what it left going in its group, is ended soon after.
#[tokio::test]
async fn an_asker_that_hangs_up_ends_the_far_reader_and_all_it_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let left = dir.path().join("left");
    let then = format!("sleep 300 & echo $! > '{}'; wait", left.display());
    tern_reads(dir.path(), &entry("e1", 5), &then);
    let _nodes = linked(dir.path(), Some("skiff")).await;

    let mut said = asks(dir.path(), &entries_of(FAR)).await;
    assert_eq!(next(&mut said).await, entering_on_tern());
    let piece = next(&mut said).await;
    assert!(piece.get("Out").is_some(), "{piece}");
    let started = async {
        loop {
            let pid = fs::read_to_string(&left).unwrap_or_default();
            if let Ok(pid) = pid.trim().parse::<i32>() {
                break rustix::process::Pid::from_raw(pid).expect("a process's number");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let started = tokio::time::timeout(PATIENCE, started)
        .await
        .expect("the reader says what it started");
    drop(said);

    let gone = async {
        while rustix::process::test_kill_process(started).is_ok() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, gone)
        .await
        .expect("what tern's reader started is ended with it");
}

// Only one link joins two machines, and whichever dialled first
// holds it. One the other machine dialled runs apart from this
// node, which hands that link the ask on its connection and sends
// on what the link says of it as it comes. Until the change after
// 11 December 2026 the node refused such a session, saying that a
// link the other machine dialled carried no entries yet.
#[tokio::test]
async fn a_session_reached_by_a_link_its_machine_dialled_is_asked_through_that_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let at = jiff::Timestamp::now().to_string();
    let far = json!({"session": FAR, "addresses": ["FARAWY"], "groups": [],
                     "busy": true, "state": "working", "at": at});
    (shared.store)
        .put_presence(FAR, "wren", &far)
        .expect("wren's session is kept");
    shared.read_sessions();
    let carry = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
        "entries": true,
    }});
    let (mut lines, mut writing) = carried(&shared, &carry).await;

    // The person's own login, begun when the kernel says it did.
    let mut person = persons(&shared);
    let asker = std::process::id();
    let stat = format!("{asker} (mycelium) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 4242 0 0\n");
    let procs = shared.node.with_file_name("persons-proc");
    fs::write(procs.join(asker.to_string()).join("stat"), stat).expect("its stat is written");
    person.client = Some(asker.cast_signed());
    person.client_started = start_taken(asker.cast_signed(), &person.processes, "client");

    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, person));
    asking
        .write_all(format!("{}\n", entries_of(FAR)).as_bytes())
        .await
        .expect("the ask is written whole");
    let mut said = BufReader::new(asking).lines();
    let handed = tokio::select! {
        biased;
        handed = heard(&mut lines) => handed,
        answered = next(&mut said) => panic!("the link was handed nothing: {answered}"),
    };
    assert_eq!(
        handed["asked"],
        json!({"Entries": {"session": FAR}}),
        "wren's link is handed the ask as it was made: {handed}"
    );
    let ask = &handed["ask"];
    let entering = json!({"Ok": {"Entering": {"machine": "wren"}}});
    says(&mut writing, &json!({"ask": ask, "reply": entering})).await;
    assert_eq!(
        next(&mut said).await,
        entering,
        "the node says first which machine's reader reads them"
    );
    // What wren's reader said, `one` and a line's end, and its end.
    says(
        &mut writing,
        &json!({"ask": ask, "entered": {"Out": "b25lCg=="}}),
    )
    .await;
    says(&mut writing, &json!({"ask": ask, "entered": "Ended"})).await;
    let (text, ended) = rest(&mut said).await;
    assert_eq!(text, "one\n", "each line the link said, unchanged");
    assert_eq!(ended, json!("Ended"), "and then that it ended well");
}
