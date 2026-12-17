//! `mycelium update` typed by a session with no node socket, which
//! asks through the worker socket its node named to it: only the
//! command chooses which socket it asks and in which words, so only
//! this shows that the update is asked of the worker socket by the
//! daemon interface's `update`, that what the node there says it
//! asked is printed as it is, that its refusal is said in the node's
//! own words, and that the ask is refused nothing before it is made
//! where the node is another account's. One typed where a node's own
//! socket is asks that socket as ever, which is the way a refusal
//! here ends on.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

/// A home whose node, were there one, would go by `skiff`.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    let state = home.path().join("s/mycelium");
    fs::create_dir_all(&state).expect("the state folder");
    fs::write(state.join("machine"), "skiff\n").expect("the machine's name");
    home
}

/// `mycelium update skiff` under `home`, where no node's socket is,
/// told the worker socket at `worker` and that it is held in the
/// realm it asks of, as a node tells each program it holds.
fn updates(home: &Path, worker: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "update", "skiff"])
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", "work")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// A worker socket at `worker` that takes one client, reads the two
/// lines it asks, answers the hello and then `answer`, and hangs up.
/// What comes back is what it was asked.
fn answering(worker: &Path, answer: Value) -> std::thread::JoinHandle<Vec<Value>> {
    let listener = UnixListener::bind(worker).expect("a worker socket");
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("an asker connects");
        let mut lines = BufReader::new(&stream).lines();
        let mut asked = Vec::new();
        for _ in 0..2 {
            let line = lines.next().expect("an ask").expect("its ask is read");
            asked.push(serde_json::from_str(&line).expect("an ask is JSON"));
        }
        for line in [json!({"id": 0, "version": "0"}), answer] {
            (&stream)
                .write_all(format!("{line}\n").as_bytes())
                .expect("the answer is written");
        }
        asked
    })
}

/// What `ran` said on stderr.
fn said(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

#[test]
fn a_sessions_update_is_asked_of_the_worker_socket_and_what_it_asked_printed() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let updated = json!({"kind": "mycelium", "did": "asked", "sha": "0123abcd"});
    let node = answering(&worker, json!({"id": 1, "updated": updated}));
    let ran = updates(home.path(), &worker);
    // Judged before the socket's own end is waited for: a command that
    // asked it nothing leaves it waiting for good.
    assert_eq!(ran.status.code(), Some(0), "it ends well: {}", said(&ran));
    assert_eq!(
        node.join().expect("the worker socket answered"),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "update", "machine": "skiff"}),
        ],
        "asked by the daemon interface, as a launcher asks it"
    );
    let printed: Value = serde_json::from_slice(&ran.stdout).expect("a line of JSON is printed");
    assert_eq!(
        printed,
        json!({"Ok": {"Updated": updated}}),
        "what the node asked, as it said it, in the shape a node's own socket's answer prints in"
    );
}

#[test]
fn a_refusal_of_a_sessions_update_is_said_in_the_nodes_own_words() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let why = "skiff has no follower a session's ask reaches";
    let refused = json!({"id": 1, "error": {"code": "refused", "message": why}});
    let node = answering(&worker, refused);
    let ran = updates(home.path(), &worker);
    // Judged before the socket's own end is waited for, as above.
    assert!(
        said(&ran).contains(why) && ran.stdout.is_empty(),
        "its words, and nothing printed: {}",
        said(&ran)
    );
    assert_ne!(ran.status.code(), Some(0), "a refusal ends it badly");
    assert_eq!(
        node.join().expect("the worker socket answered").len(),
        2,
        "asked the hello and the update"
    );
}

#[test]
fn an_update_typed_where_a_nodes_own_socket_is_asks_that_socket_as_ever() {
    let home = home();
    let runtime = home.path().join("r/mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&runtime)
        .expect("its runtime folder is made");
    let listener = UnixListener::bind(runtime.join("work.sock")).expect("a node's socket");
    let node = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("an asker connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        (&stream)
            .write_all(b"{\"Ok\":{\"Updated\":{\"step\":\"unchanged\"}}}\n")
            .expect("the answer is written");
        asked
    });
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "update", "skiff"])
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("r"))
        .env("XDG_STATE_HOME", home.path().join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    // Judged before the socket's own end is waited for, as above.
    assert_eq!(ran.status.code(), Some(0), "it ends well: {}", said(&ran));
    assert_eq!(
        node.join().expect("the node answered"),
        "{\"Update\":{\"machine\":\"skiff\"}}\n",
        "the node's own socket is asked the update, in its own words"
    );
    let printed: Value = serde_json::from_slice(&ran.stdout).expect("a line of JSON is printed");
    assert_eq!(
        printed,
        json!({"Ok": {"Updated": {"step": "unchanged"}}}),
        "and how its updater ended is printed as it answered"
    );
}

/// Where a worker socket of another account's would stand: a name no
/// file bears, in a folder another account than the one running the
/// tests holds, which is how the command reads whose a socket that
/// isn't there is.
fn anothers(home: &Path) -> PathBuf {
    let me = fs::metadata(home).expect("the home's facts").uid();
    let folder = ["/", "/nix/store", "/etc", "/usr"]
        .into_iter()
        .map(Path::new)
        .find(|folder| fs::metadata(folder).is_ok_and(|facts| facts.uid() != me));
    let folder = folder.expect("a folder another account holds: these cases run as no system's");
    folder.join("no-node-of-this-account.sock")
}

#[test]
fn an_update_is_asked_where_the_node_is_another_accounts_and_refused_nothing_first() {
    let home = home();
    let worker = anothers(home.path());
    let ran = updates(home.path(), &worker);
    let said = said(&ran);
    assert!(
        !said.contains("takes no such ask"),
        "it is refused nothing before it is asked: {said}"
    );
    assert!(
        said.contains(&format!("no node answers at {}", worker.display())),
        "it is asked of the worker socket it was told, where nothing answers: {said}"
    );
}
