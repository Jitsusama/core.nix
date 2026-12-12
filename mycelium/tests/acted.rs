//! `mycelium act NAME --on MACHINE`: what it asks its node, once, and
//! what it says and ends with as the node runs the act, refuses it or
//! is from before named acts.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

/// A node at `socket` answering each ask with `lines`, one connection
/// an ask as the command makes them, keeping each ask it was given.
fn node_saying(socket: &Path, lines: &'static [&'static str]) -> Arc<Mutex<Vec<String>>> {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        while let Ok((client, _)) = listener.accept() {
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            kept.lock().expect("the asks kept").push(ask);
            for line in lines {
                let _ = writeln!(&client, "{line}");
            }
        }
    });
    asked
}

/// `mycelium act wake-watcher --on tern`, asked of the node at
/// `socket` as the person asks it.
fn act_asked(home: &Path, socket: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .args(["act", "wake-watcher", "--on", "tern"])
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

/// What the command said on its standard error.
fn said(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

// The person, 11 December 2026: "we need to support running commands
// across machines connected to the mycelium", having just run one by
// hand as root on a machine of his to let a cell use it. The command
// asks its node for the act by its name and its machine alone, writes
// what the act writes as it comes and ends as the act ended.
#[test]
fn an_act_is_asked_by_name_of_the_node_and_ends_as_it_ended() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_saying(
        &socket,
        &[
            r#"{"Ok":{"Running":{"machine":"tern"}}}"#,
            r#"{"Out":"d29rZQo="}"#,
            r#"{"Exited":3}"#,
        ],
    );
    let ran = act_asked(home.path(), &socket);
    assert_eq!(
        ran.status.code(),
        Some(3),
        "the command ends as the act ended on its machine; it said: {}",
        said(&ran)
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "woke\n",
        "what the act wrote is written as it came"
    );
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(
        asked.as_slice(),
        [r#"{"Act":{"name":"wake-watcher","on":"tern"}}"#.to_owned() + "\n"],
        "the node is asked once, for the act by its name and its machine and no other word"
    );
}

// An act its node refuses ran nowhere: the command says the node's
// own words, ends as a run that couldn't run does, and asks nothing
// again, since a second ask might run what the first was refused.
#[test]
fn an_act_the_node_refuses_says_its_words_and_is_asked_once() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_saying(
        &socket,
        &[r#"{"Err":"tern declares no act named wake-watcher; it declares: mend-road"}"#],
    );
    let ran = act_asked(home.path(), &socket);
    assert_eq!(
        ran.status.code(),
        Some(255),
        "an act refused ends as a run that couldn't run; it said: {}",
        said(&ran)
    );
    assert!(
        said(&ran).contains(
            "mycelium act: tern declares no act named wake-watcher; it declares: mend-road"
        ),
        "the refusal is said in the node's words: {}",
        said(&ran)
    );
    assert_eq!(
        asked.lock().expect("the asks kept").len(),
        1,
        "a refused act is asked once and never again"
    );
}

// A node from before named acts reads no request in the ask, and says
// so in words about the wire that tell the person nothing. The command
// says what it means: nothing ran, and the node takes acts once it is
// started on a build that has them.
#[test]
fn an_act_asked_of_a_node_from_before_acts_says_nothing_ran_and_why() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_saying(
        &socket,
        &[r#"{"Err":"not a request: unknown variant `Act`, expected one of `Place`, `Run`"}"#],
    );
    let ran = act_asked(home.path(), &socket);
    assert_eq!(
        ran.status.code(),
        Some(255),
        "an act no node took ends as a run that couldn't run; it said: {}",
        said(&ran)
    );
    assert!(
        said(&ran).contains(
            "mycelium act: this machine's node is from before named acts, so nothing ran. \
             What mends it is a build of mycelium here that has them, this command's build \
             or a later, which is for whoever keeps this machine to bring about. No ask \
             from here runs an act until then: a session that meets this tells its \
             orchestrator, as a finding"
        ),
        "an older node's answer is said as what it means, with what mends it, whose that \
         is and who is told: {}",
        said(&ran)
    );
    assert!(
        !said(&ran).contains("unknown variant"),
        "the wire's own words for it are left out: {}",
        said(&ran)
    );
    assert_eq!(
        asked.lock().expect("the asks kept").len(),
        1,
        "an older node is asked once"
    );
}
