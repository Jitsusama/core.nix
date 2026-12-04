//! What a session on a room reads of its realm, as its own process with
//! no node's socket to open: each read asked of the worker socket its
//! node named to it, and the cells of its own machine alone where that
//! socket refuses it the realm's.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

/// What a worker socket answers a hold that may not read the realm.
const REFUSED: &str = r#"{"Err":"it reads its own machine's cells alone"}"#;

/// A worker socket under `home`, answering each read of the realm as a
/// node's own socket does where `whole`, and refusing each where not,
/// with every line it was asked, a connection's first marked `>`.
fn worker(home: &Path, whole: bool) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let path = home.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            let mut mark = ">";
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                heard
                    .lock()
                    .expect("what was asked")
                    .push(format!("{mark}{line}"));
                mark = "";
                let answer = match line.as_str() {
                    r#"{"Cells":{}}"# => {
                        r#"{"Ok":{"Cells":{"realm":"work","sessions":[],"machines":[]}}}"#
                    }
                    r#""Sessions""# if whole => r#"{"Ok":{"Sessions":[]}}"#,
                    r#""Machines""# if whole => r#"{"Ok":{"Machines":[]}}"#,
                    r#""Builders""# if whole => r#"{"Ok":{"Builders":[]}}"#,
                    // The daemon interface's hello, refused as a read is:
                    // once, and hung up on.
                    hello if hello.contains(r#""ask":"hello""#) => {
                        let _ = writeln!(
                            writing,
                            r#"{{"error":{{"code":"refused","message":"no"}},"id":0}}"#
                        );
                        break;
                    }
                    _ => REFUSED,
                };
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    (path, asked)
}

/// `mycelium` asked `args` of the realm `work` under `home`, where no
/// node's socket is, told the worker socket at `worker` and that it is
/// held in `realm`, as a node tells each program it holds.
fn mycelium(home: &Path, worker: &Path, realm: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", realm)
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// What `mycelium` held in `work` did and printed, asked `args`.
fn read(home: &Path, worker: &Path, args: &[&str]) -> (Output, String) {
    let ran = mycelium(home, worker, "work", args);
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// Each line `asked` holds, taken from it.
fn taken(asked: &Mutex<Vec<String>>) -> Vec<String> {
    std::mem::take(&mut *asked.lock().expect("what was asked"))
}

// A seat moved to a cloud machine on 4 December asked `mycelium --realm
// work sessions` there and was told no node answers at its account's
// socket, which a room's session never has; so with machines, balance
// and place. Each is asked of the worker socket, which answers them as
// the node's own socket does.
#[test]
fn a_session_with_no_node_socket_reads_the_realm_through_its_worker_socket() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let (ran, printed) = read(home.path(), &worker, &["sessions"]);
    assert!(
        ran.status.success() && printed.trim() == r#"{"Ok":{"Sessions":[]}}"#,
        "the realm's sessions, as the node answers them: {ran:?}"
    );
    assert_eq!(taken(&asked), [r#">"Sessions""#]);
    let (ran, printed) = read(home.path(), &worker, &["machines"]);
    assert!(
        ran.status.success() && printed.trim() == r#"{"Ok":{"Machines":[]}}"#,
        "the realm's machines, and no line for builders it has none of: {ran:?}"
    );
    assert_eq!(taken(&asked), [r#">"Machines""#, r#">"Builders""#]);
    let (ran, _) = read(home.path(), &worker, &["balance", "-o", "json"]);
    assert!(ran.status.success(), "the realm's balance: {ran:?}");
    assert_eq!(
        taken(&asked),
        [r#">"Machines""#, r#""Sessions""#],
        "read on one connection, as of a node's own socket"
    );
    let _ = read(home.path(), &worker, &["place"]);
    let placed = taken(&asked);
    assert!(
        matches!(placed.as_slice(), [one] if one.starts_with(r#">{"Place":{"#)),
        "where work would go is asked there too: {placed:?}"
    );
    // The socket is of the node that told this process its realm, and
    // sessions name no realm, so another realm's aren't asked of it.
    let ran = mycelium(home.path(), &worker, "home", &["sessions"]);
    assert!(
        !ran.status.success() && taken(&asked).is_empty(),
        "a realm other than the one it was told is held in: {ran:?}"
    );
}

// A strict hold, and any the node can't say the fence of, is refused the
// realm and still reads its own machine's cells (#719), so its cells are
// drawn from those rather than failing.
#[test]
fn cells_refused_the_realm_are_read_of_this_machine_alone() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), false);
    let (ran, printed) = read(home.path(), &worker, &["cells", "-o", "json"]);
    assert!(
        ran.status.success() && printed.is_empty(),
        "this machine's cells, of which the stand-in holds none: {ran:?}"
    );
    let asked = taken(&asked);
    assert!(
        asked.first().map(String::as_str) == Some(r#">{"Cells":{}}"#)
            && asked.last().is_some_and(|last| last.contains("hello")),
        "this machine's, whose answer names the realm, then the realm's: {asked:?}"
    );
    let (ran, printed) = read(home.path(), &worker, &["sessions"]);
    assert_eq!(
        printed.trim(),
        REFUSED,
        "a read refused prints why, as a node's refusal prints: {ran:?}"
    );
}
