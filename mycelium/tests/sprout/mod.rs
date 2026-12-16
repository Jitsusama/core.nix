//! What the tests that run `mycelium sprout` against a node standing in
//! share: a home kept in git and a checkout in it, the node and its
//! answers, and the command as a worker's session asks it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

/// A home kept in git, with a folder of notes in it that isn't a
/// repository of its own.
pub fn home_in_git() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    std::fs::create_dir(home.path().join(".git")).expect("home in git");
    std::fs::create_dir(home.path().join("notes")).expect("a folder in home");
    home
}

/// How a node standing in answers one ask, given the line it was asked.
pub type Answer = Box<dyn FnOnce(&str) -> serde_json::Value + Send>;

/// An answer that is `value`, whatever was asked.
pub fn always(value: serde_json::Value) -> Answer {
    Box::new(move |_| value)
}

/// A node at `socket` answering its asks in turn with `answers`, one ask
/// a connection as the client makes them, keeping each ask it was given.
/// An ask of what the node guards takes no turn and is not kept
/// ([`node_answering_apart`]).
pub fn node_answering(socket: &Path, answers: Vec<Answer>) -> Arc<Mutex<Vec<String>>> {
    node_answering_apart(socket, answers).0
}

/// Each ask in `asked`, read as JSON, in the order asked.
pub fn asks_of(asked: &Mutex<Vec<String>>) -> Vec<serde_json::Value> {
    let asked = asked.lock().expect("the asks kept");
    asked
        .iter()
        .map(|ask| serde_json::from_str(ask).expect("an ask is JSON"))
        .collect()
}

/// What a node standing in keeps of the asks it is given, for its test
/// to read.
pub type Kept<T> = Arc<Mutex<Vec<T>>>;

/// The line a command asks its node what networks it guards by.
const GUARDED_ASKED: &str = "{\"Guarded\":{}}\n";

/// As [`node_answering`], and beside the asks kept, for each ask of
/// what the node guards, how many asks were kept before it. Such an
/// ask is refused as a node from before it refuses it, on its own
/// connection, and takes none of `answers`; once those are given the
/// node listens no more, so one put after the last is not heard.
pub fn node_answering_apart(socket: &Path, answers: Vec<Answer>) -> (Kept<String>, Kept<usize>) {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let guarded = Arc::new(Mutex::new(Vec::new()));
    let (kept, apart) = (Arc::clone(&asked), Arc::clone(&guarded));
    std::thread::spawn(move || {
        for answer in answers {
            let (client, ask) = loop {
                let Ok((client, _)) = listener.accept() else {
                    return;
                };
                let mut ask = String::new();
                let _ = BufReader::new(&client).read_line(&mut ask);
                if ask != GUARDED_ASKED {
                    break (client, ask);
                }
                let before = kept.lock().expect("the asks kept").len();
                apart.lock().expect("the asks apart").push(before);
                let refused = "not a request: unknown variant `Guarded`";
                let _ = writeln!(&client, "{}", serde_json::json!({"Err": refused}));
            };
            let answered = answer(&ask);
            kept.lock().expect("the asks kept").push(ask);
            let _ = writeln!(&client, "{answered}");
        }
    });
    (asked, guarded)
}

/// A checkout in a home whose node records this machine as tern, so a
/// sprout from it is judged here.
pub fn checkout_on_tern() -> (tempfile::TempDir, std::path::PathBuf) {
    let home = home_in_git();
    let rows = home.path().join("src/rows");
    std::fs::create_dir_all(rows.join(".git")).expect("a checkout");
    let state = home.path().join("s/mycelium");
    std::fs::create_dir_all(&state).expect("the node's state");
    std::fs::write(state.join("machine"), "tern").expect("this machine's name");
    (home, rows)
}

/// `mycelium sprout` with `named` then its words, to ask from `cwd` as
/// a worker's session told the worker socket `worker` and reaching no
/// node's own; or, told none, as the person, whose node's own socket
/// isn't there.
pub fn worker_sprout(home: &Path, cwd: &Path, worker: Option<&Path>, named: &[&str]) -> Command {
    let mut sprout = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    match worker {
        Some(worker) => sprout.env("MYCELIUM_WORKER_SOCKET", worker),
        None => sprout.env_remove("MYCELIUM_WORKER_SOCKET"),
    };
    sprout
        .args(["--realm", "work", "sprout"])
        .args(named)
        .args(["make", "tea"])
        .current_dir(cwd)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_REALM", "work")
        // Nor what the tests' own machine declares, which a sprout
        // reads from here and would ask its node by.
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("AGENTS_RUNTIME_DIR");
    sprout
}

/// What [`worker_sprout`] said and whether it ran well.
pub fn worker_sprouts(
    home: &Path,
    cwd: &Path,
    worker: Option<&Path>,
    named: &[&str],
) -> (bool, String) {
    let ran = worker_sprout(home, cwd, worker, named)
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran.status.success(), said)
}
