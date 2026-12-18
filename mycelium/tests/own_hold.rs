//! What `holds self` does where no worker socket is named, as in a hold
//! on the person's own machine: the hold its holder named to it is the
//! one meant, so its end is asked of the node as `holds ID end` asks
//! it, and its parked mark and its next program are written where its
//! holder said. Only a terminal in no hold at all has nothing to end,
//! park or name, and is told that, with the command that does it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

/// What a node answers an end it took.
const ENDED: &str = r#"{"Ok":{"Ended":{"machine":"skiff","held":"5e551011","ending":"gently"}}}"#;

/// A stand-in node at a socket in `dir`, which answers the first line
/// asked of it [`ENDED`], and every line it was asked.
fn node(dir: &Path) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let socket = dir.join("work.sock");
    let listener = UnixListener::bind(&socket).expect("the node's socket binds");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                kept.lock().expect("kept").push(line.trim().to_owned());
                let _ = stream.write_all(format!("{ENDED}\n").as_bytes());
            }
        }
    });
    (socket, asked)
}

/// Runs `mycelium --realm work` and `words` with `home` its home, told
/// no worker socket, and of its hold only what `told` names.
fn held(home: &Path, words: &[&str], told: &[(&str, &Path)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_PARKED")
        .env_remove("MYCELIUM_AGAIN")
        .env_remove("MYCELIUM_WAKE")
        .stdin(Stdio::null());
    for (name, value) in told {
        command.env(name, value);
    }
    command.output().expect("mycelium runs")
}

fn said(output: &[u8]) -> String {
    String::from_utf8_lossy(output).into_owned()
}

// Joel, 7 December 2026, through WCJQSG: "NO BLOCKS UNLESS THEY PROVIDE
// VALUE! PERIOD!" `holds self end` typed in a hold on his own machine
// answered "no worker socket is named here, so no hold ends itself; use
// holds ID end", though its holder had named it the id to use.
#[test]
fn a_hold_told_no_worker_socket_ends_itself_by_its_node_as_the_hold_it_was_named() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, asked) = node(home.path());
    let socket = socket.to_str().expect("a path of text");

    let ran = held(
        home.path(),
        &["--socket", socket, "holds", "self", "end"],
        &[("MYCELIUM_HELD", Path::new("5e551011"))],
    );

    let why = said(&ran.stderr);
    assert!(ran.status.success(), "it ends: {why}");
    assert_eq!(
        *asked.lock().expect("kept"),
        [r#"{"End":{"held":"5e551011"}}"#],
        "its node is asked once to end the hold its holder named it"
    );
    assert!(
        said(&ran.stdout).contains(r#""Ended""#),
        "and what the node answered is printed: {}",
        said(&ran.stdout)
    );
}

// The same refusal met `holds self park`: "no hold is marked parked; its
// program writes the file MYCELIUM_PARKED names", which the command
// could read as well as the program.
#[test]
fn a_hold_told_no_worker_socket_is_marked_parked_where_its_holder_said() {
    let home = tempfile::tempdir().expect("a home");
    let mark = home.path().join("5e551011.parked");

    let ran = held(
        home.path(),
        &["holds", "self", "park"],
        &[("MYCELIUM_PARKED", &mark)],
    );

    let why = said(&ran.stderr);
    assert!(ran.status.success(), "it is marked: {why}");
    assert_eq!(
        std::fs::read(&mark).expect("the mark is written"),
        b"",
        "the mark its holder reads stands, empty"
    );
    assert!(
        said(&ran.stdout).contains("Parked"),
        "it says so, as a room's node does: {}",
        said(&ran.stdout)
    );

    // A mark that stands is left as it is, and one that can't be
    // written fails, so what quits to park next never reads it as done.
    std::fs::write(&mark, "kept").expect("a mark stands");
    let again = held(
        home.path(),
        &["holds", "self", "park"],
        &[("MYCELIUM_PARKED", &mark)],
    );
    assert!(again.status.success(), "{}", said(&again.stderr));
    assert_eq!(
        std::fs::read(&mark).expect("it stands"),
        b"kept",
        "nothing is written over a mark that stands"
    );
    let nowhere = home.path().join("none").join("5e551011.parked");
    let failed = held(
        home.path(),
        &["holds", "self", "park"],
        &[("MYCELIUM_PARKED", &nowhere)],
    );
    assert!(
        !failed.status.success() && said(&failed.stdout).is_empty(),
        "a mark that can't be written is no mark: {}",
        said(&failed.stderr)
    );
}

// A lead's ruling of 10 December 2026: the words that cut a start's
// tree ask `holds self stood` where a run begins with no tree, so its
// holder tells each later run so. Where no worker socket is named the
// folder of holds is this account's own, and the mark is written
// beside the parked mark its holder named, under the hold's own name.
#[test]
fn a_hold_told_no_worker_socket_is_marked_as_begun_with_no_tree_beside_its_parked_mark() {
    let home = tempfile::tempdir().expect("a home");
    let parked = home.path().join("5e551011.parked");
    let mark = home.path().join("5e551011.stood");

    let ran = held(
        home.path(),
        &["holds", "self", "stood"],
        &[("MYCELIUM_PARKED", &parked)],
    );

    let why = said(&ran.stderr);
    assert!(ran.status.success(), "it is marked: {why}");
    assert_eq!(
        std::fs::read(&mark).expect("the mark is written"),
        b"",
        "the mark its holder reads stands, empty"
    );
    assert!(!parked.exists(), "and it isn't marked parked");
    assert!(
        said(&ran.stdout).contains("Stood"),
        "it says so, as a room's node does: {}",
        said(&ran.stdout)
    );

    // A terminal in no hold at all has none to mark, and is told so.
    let nowhere = held(home.path(), &["holds", "self", "stood"], &[]);
    let why = said(&nowhere.stderr);
    assert!(
        !nowhere.status.success() && why.contains("runs in no hold"),
        "no hold, so none is marked: {why}"
    );
    assert!(said(&nowhere.stdout).is_empty(), "and prints nothing");
}

// The words run `holds self stood` before a start's command, so a
// node that takes the ask and never answers may not hold the start:
// the ask is made once, answered or given up within seconds, and
// never made again.
#[test]
fn a_hold_told_a_worker_socket_asks_its_node_once_and_waits_on_no_answer_for_long() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("worker.sock");
    let listener = UnixListener::bind(&socket).expect("the node's socket binds");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        // The first ask is answered; every later one is taken and
        // held open, unanswered, for as long as the test runs.
        let mut unanswered = Vec::new();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                let mut kept = kept.lock().expect("kept");
                kept.push(line.trim().to_owned());
                if kept.len() == 1 {
                    let _ = stream.write_all(b"{\"Ok\":\"Stood\"}\n");
                } else {
                    unanswered.push(stream);
                }
            }
        }
    });
    let told = [("MYCELIUM_WORKER_SOCKET", socket.as_path())];

    let ran = held(home.path(), &["holds", "self", "stood"], &told);
    assert!(ran.status.success(), "{}", said(&ran.stderr));
    assert!(
        said(&ran.stdout).contains("Stood"),
        "what its node answered is printed: {}",
        said(&ran.stdout)
    );

    let began = std::time::Instant::now();
    let unanswered = held(home.path(), &["holds", "self", "stood"], &told);
    let waited = began.elapsed();
    assert!(
        !unanswered.status.success() && said(&unanswered.stdout).is_empty(),
        "an ask never answered marks nothing: {}",
        said(&unanswered.stderr)
    );
    assert!(
        waited < std::time::Duration::from_secs(30),
        "and holds its start no longer than seconds: {waited:?}"
    );
    assert_eq!(
        *asked.lock().expect("kept"),
        [r#"{"StoodOwn":{}}"#, r#"{"StoodOwn":{}}"#],
        "each run asked its node once"
    );
}

// KP0L6A c21be50e, 11 December 2026: a room's cell that names its own
// hold by its id is refused in words that name `holds self end`, so
// that call is held by a run. Told a worker socket, as a cell on a
// room is, it asks that socket once to end the hold its asker runs
// in, naming none, and asks the node's own socket nothing though it
// is told a hold's id as well. That the ask ends its asker's hold is
// shown where the worker socket is served
// (`src/node/worker/sprout/tests/ends_with.rs`).
#[test]
fn a_hold_told_a_worker_socket_asks_it_to_end_the_hold_it_runs_in_and_names_none() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, of_the_node) = node(home.path());
    let socket = socket.to_str().expect("a path of text");
    let worker = home.path().join("worker.sock");
    let listener = UnixListener::bind(&worker).expect("the worker socket binds");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                kept.lock().expect("kept").push(line.trim().to_owned());
                let _ = stream.write_all(b"{\"Ok\":\"Ending\"}\n");
            }
        }
    });

    let ran = held(
        home.path(),
        &["--socket", socket, "holds", "self", "end"],
        &[
            ("MYCELIUM_WORKER_SOCKET", worker.as_path()),
            ("MYCELIUM_HELD", Path::new("5e551011")),
        ],
    );

    let why = said(&ran.stderr);
    assert!(ran.status.success(), "it was refused: {why}");
    assert_eq!(
        *asked.lock().expect("kept"),
        [r#"{"EndOwn":{}}"#],
        "the worker socket was asked other than once to end its asker's hold, naming none"
    );
    assert!(
        of_the_node.lock().expect("kept").is_empty(),
        "the node's own socket was asked as well"
    );
    assert!(
        said(&ran.stdout).contains("Ending"),
        "what the worker socket answered wasn't printed: {}",
        said(&ran.stdout)
    );
}

/// A stand-in worker socket in `dir` that answers each first line
/// asked of it `answer`, and every line it was asked.
fn worker(dir: &Path, answer: &'static str) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let socket = dir.join("worker.sock");
    let listener = UnixListener::bind(&socket).expect("the worker socket binds");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                kept.lock().expect("kept").push(line.trim().to_owned());
                let _ = stream.write_all(format!("{answer}\n").as_bytes());
            }
        }
    });
    (socket, asked)
}

// IYQJPY's measure of 18 December 2026: a parked session's wake on a
// cloud machine took three seconds, most of it pi starting cold. A
// session that has said it parks asks its node, by this command, to
// have its program frozen where it stands; refused, it quits to park
// as it did before, so each refusal fails and ends on that.
#[test]
fn a_hold_told_a_worker_socket_asks_it_to_freeze_its_own_program_and_parks_where_refused() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, asked) = worker(home.path(), r#"{"Ok":"Frozen"}"#);
    let told = [("MYCELIUM_WORKER_SOCKET", socket.as_path())];

    let ran = held(home.path(), &["holds", "self", "freeze"], &told);

    let why = said(&ran.stderr);
    assert!(ran.status.success(), "its program is frozen: {why}");
    assert_eq!(
        *asked.lock().expect("kept"),
        [r#"{"FreezeOwn":{}}"#],
        "the worker socket is asked once, naming no hold"
    );
    assert!(
        said(&ran.stdout).contains("Frozen"),
        "what the node answered is printed once it runs again: {}",
        said(&ran.stdout)
    );

    // Another hold's program is frozen by none but itself, so naming
    // one asks the node nothing.
    let other = held(home.path(), &["holds", "5e551011", "freeze"], &told);
    assert!(
        !other.status.success() && said(&other.stderr).contains("by holds self freeze"),
        "another's is refused: {}",
        said(&other.stderr)
    );
    assert_eq!(
        asked.lock().expect("kept").len(),
        1,
        "and the node is asked nothing"
    );

    // A node's refusal fails with its why, which ends on the park.
    let short = tempfile::tempdir().expect("a home");
    let refusal = r#"{"Err":"skiff is short of memory, so 5e551011's program isn't kept frozen: park instead"}"#;
    let (socket, _) = worker(short.path(), refusal);
    let told = [("MYCELIUM_WORKER_SOCKET", socket.as_path())];
    let refused = held(short.path(), &["holds", "self", "freeze"], &told);
    let why = said(&refused.stderr);
    assert!(
        !refused.status.success() && why.trim_end().ends_with("park instead"),
        "a refusal fails, ending on what to do: {why}"
    );
    assert!(said(&refused.stdout).is_empty(), "and prints nothing");

    // Only a machine's node has a program frozen, so a hold told no
    // worker socket is told to park.
    let alone = held(home.path(), &["holds", "self", "freeze"], &[]);
    let why = said(&alone.stderr);
    assert!(
        !alone.status.success() && why.contains("so park instead"),
        "with no worker socket named it fails, saying what to do: {why}"
    );
    assert!(said(&alone.stdout).is_empty(), "and prints nothing");
}

// KP0L6A 5b10b930, 8 December 2026, on Joel's word of the day before
// that every machine does every thing: `holds self again` typed in a
// hold on his own machine answered "no worker socket is named here, so
// no hold names its own next program", though its holder had named it
// the file its next program goes in, and the one that starts it at once.
#[test]
fn a_hold_told_no_worker_socket_names_its_next_program_where_its_holder_said() {
    let home = tempfile::tempdir().expect("a home");
    let (naming, wake) = (
        home.path().join("5e551011.again"),
        home.path().join("5e551011.wake"),
    );
    let told = [
        ("MYCELIUM_HELD", Path::new("5e551011")),
        ("MYCELIUM_AGAIN", naming.as_path()),
        ("MYCELIUM_WAKE", wake.as_path()),
    ];
    let words = ["holds", "self", "again", "--", "pi", "--session", "01a2-ab"];

    let ran = held(home.path(), &words, &told);

    let why = said(&ran.stderr);
    assert!(ran.status.success(), "it is named: {why}");
    assert_eq!(
        said(&std::fs::read(&naming).expect("its next program is named")),
        r#"["pi","--session","01a2-ab"]"#,
        "the command is written whole where its holder reads it"
    );
    assert!(!wake.exists(), "and nothing wakes it unasked");
    assert_eq!(
        said(&ran.stdout).trim(),
        r#"{"Ok":{"Named":{"held":"5e551011"}}}"#,
        "it says so, as a room's node does"
    );
    let left: Vec<_> = std::fs::read_dir(home.path())
        .expect("its folder")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with('.'))
        .collect();
    assert!(left.is_empty(), "nothing half written is left: {left:?}");

    // Asked to start it at once, its wake is written too, as a program
    // that wakes itself writes it.
    let mut at_once = vec!["holds", "self", "again", "--at-once", "--", "pi"];
    at_once.extend(["--session", "01a2-cd"]);
    let ran = held(home.path(), &at_once, &told);
    assert!(ran.status.success(), "{}", said(&ran.stderr));
    assert_eq!(
        said(&std::fs::read(&naming).expect("it is named again")),
        r#"["pi","--session","01a2-cd"]"#,
        "the later naming stands"
    );
    assert!(wake.exists(), "and its wake stands");

    // A wake that can't be written leaves no naming half made.
    let nowhere = home.path().join("none").join("5e551011.wake");
    let told = [
        ("MYCELIUM_HELD", Path::new("5e551011")),
        ("MYCELIUM_AGAIN", naming.as_path()),
        ("MYCELIUM_WAKE", nowhere.as_path()),
    ];
    let failed = held(home.path(), &at_once, &told);
    assert!(
        !failed.status.success() && said(&failed.stdout).is_empty(),
        "it is named nothing: {}",
        said(&failed.stderr)
    );
    assert!(!naming.exists(), "and the naming is taken back");
}

#[test]
fn a_terminal_in_no_hold_is_told_so_and_what_ends_parks_or_names_one() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, asked) = node(home.path());
    let socket = socket.to_str().expect("a path of text");

    for (words, next) in [
        (
            &["--socket", socket, "holds", "self", "end"][..],
            "holds ID end",
        ),
        (&["holds", "self", "park"][..], "holds self park"),
        (
            &["holds", "self", "again", "--", "pi"][..],
            "holds ID again",
        ),
    ] {
        let ran = held(home.path(), words, &[]);
        let why = said(&ran.stderr);
        assert!(!ran.status.success(), "{words:?} does nothing: {why}");
        assert!(
            why.contains("runs in no hold") && why.contains(next),
            "{words:?} says why, and what does it: {why}"
        );
        assert!(said(&ran.stdout).is_empty(), "and prints nothing");
    }
    assert!(
        asked.lock().expect("kept").is_empty(),
        "the node is asked nothing"
    );
}
