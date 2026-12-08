//! What `holds self` does where no worker socket is named, as in a hold
//! on the person's own machine: the hold its holder named to it is the
//! one meant, so its end is asked of the node as `holds ID end` asks
//! it, and its parked mark is written where its holder said. Only a
//! terminal in no hold at all has nothing to end or park, and is told
//! that, with the command that ends one.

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

#[test]
fn a_terminal_in_no_hold_is_told_so_and_what_ends_or_parks_one() {
    let home = tempfile::tempdir().expect("a home");
    let (socket, asked) = node(home.path());
    let socket = socket.to_str().expect("a path of text");

    for (words, next) in [
        (
            &["--socket", socket, "holds", "self", "end"][..],
            "holds ID end",
        ),
        (&["holds", "self", "park"][..], "holds self park"),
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
