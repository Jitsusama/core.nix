//! What a session does where the node on its machine runs as
//! another account, so it has no node socket and asks through the
//! worker socket that node named to it: what that socket takes,
//! what the holds ask of it and what asks no node are asked as
//! they were, whoever holds the socket.

use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The code a refusal ends with, by core.nix's terminal kit's table.
const REFUSED: i32 = 77;

/// A home whose node, were there one, would go by `skiff`: the name
/// a node records for every command on its machine to read.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    let state = home.path().join("s/mycelium");
    fs::create_dir_all(&state).expect("the state folder");
    fs::write(state.join("machine"), "skiff\n").expect("the machine's name");
    home
}

/// Where a worker socket of another account's would stand: a name no
/// file bears, in a folder another account than the one running the
/// tests holds, which is how the command reads whose a socket that
/// isn't there is. The test's account can make no socket that is
/// another's, so none stands there.
fn anothers(home: &Path) -> PathBuf {
    let me = fs::metadata(home).expect("the home's facts").uid();
    let folder = ["/", "/nix/store", "/etc", "/usr"]
        .into_iter()
        .map(Path::new)
        .find(|folder| fs::metadata(folder).is_ok_and(|facts| facts.uid() != me));
    let Some(folder) = folder else {
        panic!(
            "account {me} holds each of /, /nix/store, /etc and /usr that is here, so no \
             folder stands for another account's: these cases run as an account that \
             isn't the system's own"
        )
    };
    folder.join("no-node-of-this-account.sock")
}

/// `mycelium` asked `words` of the realm `work` under `home`, where no
/// node's socket is, told the worker socket at `worker` and that it
/// is held in `realm`, as a node tells each program it holds.
fn told(home: &Path, worker: &Path, realm: &str, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work"])
        .args(words)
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

/// `mycelium` asked `words` as [`told`] asks them, held in the realm
/// it asks of.
fn asked(home: &Path, worker: &Path, words: &[&str]) -> Output {
    told(home, worker, "work", words)
}

/// What `ran` said on stderr.
fn said(ran: &Output) -> String {
    String::from_utf8(ran.stderr.clone()).expect("stderr is text")
}

// A read the worker socket takes is asked of it whoever holds it:
// where nothing answers there it fails on that socket, named by its
// path, and is refused nothing.
#[test]
fn a_read_the_worker_socket_takes_is_asked_of_it_and_refused_nothing() {
    let home = home();
    let worker = anothers(home.path());
    let ran = asked(home.path(), &worker, &["sessions"]);
    let stderr = said(&ran);
    assert!(
        stderr.starts_with(&format!(
            "mycelium: no node answers at {}: ",
            worker.display()
        )),
        "`sessions` is asked of the worker socket it was told: {stderr}"
    );
    assert_ne!(
        ran.status.code(),
        Some(REFUSED),
        "`sessions` ends as a run that failed, not as one refused: {stderr}"
    );
}

// What a session does through the worker socket, or with no node at
// all, goes on as it did where the node is another account's: a read
// of the machines, of its holds and of one hold, the end of its own
// hold, a join of a hold by its id, its cells and their networks,
// and a judgement of the placements and of the timings its machine
// keeps, each read from that machine's own lines. None is told
// whose the node is, and none ends as refused.
#[test]
fn what_a_session_does_without_a_nodes_socket_is_refused_nothing() {
    let home = home();
    let worker = anothers(home.path());
    for words in [
        &["machines"][..],
        &["holds"][..],
        &["holds", "7bf12940"][..],
        &["held"][..],
        &["holds", "self", "end"][..],
        &["attach", "7bf12940"][..],
        &["cells"][..],
        &["networks"][..],
        &["placements", "--hours", "1"][..],
        &["timings", "--hours", "1"][..],
    ] {
        let ran = asked(home.path(), &worker, words);
        let stderr = said(&ran);
        assert!(
            !stderr.contains("another account's"),
            "{words:?} is told nothing of whose the node is: {stderr}"
        );
        assert_ne!(
            ran.status.code(),
            Some(REFUSED),
            "{words:?} doesn't end as refused: {stderr}"
        );
    }
}

// A worker socket the asker's own account holds is its own node's,
// which is then only stopped or starting: an act a node alone does
// is asked of that node's socket as it was, and fails on no node
// answering there, which is what is true. So does one whose holder
// can't be told, its folder not there either: nothing says the node
// is another's.
#[test]
fn an_act_asked_where_the_node_is_the_askers_own_is_asked_of_its_socket() {
    let home = home();
    let worker = home.path().join("r/worker.sock");
    for whose in ["nobody's that can be told", "the asker's own"] {
        let ran = asked(home.path(), &worker, &["starts"]);
        let stderr = said(&ran);
        assert!(
            stderr.starts_with(&format!(
                "mycelium: no node answers at {}: ",
                home.path().join("r/mycelium/work.sock").display()
            )),
            "`starts` isn't asked of the node's own socket where the worker socket is \
             {whose}: {stderr}"
        );
        assert_ne!(
            ran.status.code(),
            Some(REFUSED),
            "`starts` ends as refused where the worker socket is {whose}: {stderr}"
        );
        // The folder a socket not there is read by, the asker's own
        // from here on.
        fs::create_dir_all(home.path().join("r")).expect("the folder the socket stands in");
    }
}
