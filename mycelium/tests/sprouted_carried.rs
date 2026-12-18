//! `mycelium holds <id> carry --to <machine> --why <why>` as a
//! worker's session asks it: the carry of a lane its cell sprouted
//! on a machine beside its own, by the id its sprout was answered.
//! No node's own socket is there, so the carry goes to the worker
//! socket its shell was told, naming the hold, the machine and the
//! reason and nothing else; what that socket answers is printed, and
//! what it refuses fails in its words. Words that name no carry
//! whole ask nothing and say what to type.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

/// A worker socket at `home`'s `worker.sock` whose node, standing
/// in, answers the asks put to it with `answers`, a connection each
/// and in turn, and listens no more after the last: the asks it was
/// put, each as it was said.
fn worker_answering(home: &Path, answers: Vec<Value>) -> Arc<Mutex<Vec<String>>> {
    let listener = UnixListener::bind(home.join("worker.sock")).expect("the worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for answer in answers {
            let Ok((client, _)) = listener.accept() else {
                return;
            };
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            kept.lock().expect("the asks kept").push(ask);
            let _ = writeln!(&client, "{answer}");
        }
    });
    asked
}

/// Runs `mycelium holds` with `named` after it, as a session under
/// `home` whose shell was told the worker socket there: whether it
/// ran well, what it printed and what it said of a failure.
fn holds(home: &Path, named: &[&str]) -> (bool, String, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "holds"])
        .args(named)
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_WORKER_SOCKET", home.join("worker.sock"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran.status.success(), printed, said)
}

// A cell ends a lane it sprouted beside by the id its sprout was
// answered, and carries it by that id too: the worker socket judges
// whose lane it is, so the command says no more than it was typed.
#[test]
fn a_sessions_carry_of_a_hold_asks_the_worker_socket_to_carry_what_its_cell_sprouted_beside() {
    let home = tempfile::tempdir().expect("a temporary home");
    let lane = json!({"machine": "wren", "held": "3e3e3e3e", "to": "heron"});
    let carried = json!({"Ok": {"CarriedStarted": lane}});
    let refusing = json!({"Err": "asked of the worker socket"});
    let asked = worker_answering(home.path(), vec![carried.clone(), refusing]);
    let carry = |named: &[&str]| holds(home.path(), named);
    let why = "wren is to be emptied";

    let (ran, printed, said) = carry(&["3e3e3e3e", "carry", "--to", "heron", "--why", why]);
    assert!(ran, "the worker socket's answer carries it well: {said}");
    assert_eq!(
        serde_json::from_str::<Value>(&printed).expect("its answer is JSON"),
        carried,
        "printed as the node answered"
    );
    let (ran, _, said) = carry(&["0a0a0a0a", "carry", "--to", "heron", "--why", why]);
    assert!(
        !ran && said.contains("asked of the worker socket"),
        "a refusal is the node's, and fails: {said}"
    );
    let asks: Vec<Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| serde_json::from_str(line).expect("an ask is JSON"))
        .collect();
    assert_eq!(
        asks,
        [
            json!({"CarryStarted": {"held": "3e3e3e3e", "to": "heron", "why": why}}),
            json!({"CarryStarted": {"held": "0a0a0a0a", "to": "heron", "why": why}}),
        ],
        "each names its hold, where it goes and why, and nothing else"
    );
}

// Words that ask no carry are refused where they are typed, with no
// node asked, each saying what to type: a carry that says no machine
// or no reason, one of the hold it is typed in, and the two words
// beside any other act.
#[test]
fn a_carry_typed_short_or_of_its_own_hold_is_refused_saying_what_to_type() {
    let home = tempfile::tempdir().expect("a temporary home");
    let asked = worker_answering(home.path(), vec![json!({"Err": "asked"})]);
    let refused = |named: &[&str]| {
        let (ran, _, said) = holds(home.path(), named);
        assert!(!ran, "{named:?} asks no carry, and fails: {said}");
        said
    };
    let why = "tern is to be emptied";

    let whole = "7e7e7e7e carry where, and why? `mycelium holds 7e7e7e7e carry --to MACHINE \
                 --why WHY`";
    for named in [
        ["7e7e7e7e", "carry"].as_slice(),
        &["7e7e7e7e", "carry", "--to", "wren"],
        &["7e7e7e7e", "carry", "--why", why],
    ] {
        let said = refused(named);
        assert!(
            said.contains(whole),
            "{named:?} names no carry whole, and is told the call: {said}"
        );
    }
    let said = refused(&["self", "carry", "--to", "wren", "--why", why]);
    assert!(
        said.contains("`mycelium carry HYPHA --to MACHINE --itself --why WHY`"),
        "a session's own hold is no lane it sprouted, and its own carry is named: {said}"
    );
    for named in [
        ["7e7e7e7e", "end", "--to", "wren"].as_slice(),
        &["7e7e7e7e", "--why", why],
        &["--to", "wren"],
    ] {
        let said = refused(named);
        assert!(
            said.contains("--to and --why are for holds ID carry"),
            "{named:?} says a carry's words beside another act: {said}"
        );
    }
    assert_eq!(
        *asked.lock().expect("the asks kept"),
        Vec::<String>::new(),
        "and the worker socket was asked nothing"
    );
}
