//! `mycelium act NAME --on MACHINE`: what it asks its node, once, and
//! what it says and ends with as the node runs the act, refuses it or
//! is from before named acts; and what a session on a worker machine,
//! which has no node's socket, asks of its worker socket in its place.
//! `mycelium act NAME --on MACHINE -- WORD` asks either with the one
//! word an act may take.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

mod worker;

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
    act_asked_with(home, socket, &[])
}

/// `mycelium act wake-watcher --on tern` and then `more`, asked of
/// the node at `socket` as the person asks it.
fn act_asked_with(home: &Path, socket: &Path, more: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .args(["act", "wake-watcher", "--on", "tern"])
        .args(more)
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

/// `mycelium act wake-watcher --on tern` as a session a worker's
/// node holds asks it, told the worker socket at `socket` and no
/// node's own.
fn act_asked_on_a_worker(home: &Path, socket: &Path) -> Output {
    let act = ["act", "wake-watcher", "--on", "tern"];
    worker::on_worker(home, socket, "work", &act, "")
}

// The person, 11 December 2026, again: the cell that was blocked
// stood on a worker machine, whose sessions have no node's socket,
// and `mycelium act` asked that socket alone, so no session there
// could ask an act of any machine. It asks the worker socket its
// node named to it, with the machine and the act's name alone, and
// ends as the act ended.
#[test]
fn a_session_with_no_node_socket_asks_its_act_of_the_worker_socket() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("worker.sock");
    let asked = node_saying(
        &socket,
        &[
            r#"{"Ok":{"Running":{"machine":"tern"}}}"#,
            r#"{"Out":"d29rZQo="}"#,
            r#"{"Exited":3}"#,
        ],
    );
    let ran = act_asked_on_a_worker(home.path(), &socket);
    assert_eq!(
        (
            ran.status.code(),
            String::from_utf8_lossy(&ran.stdout).as_ref()
        ),
        (Some(3), "woke\n"),
        "it writes what the act wrote and ends as the act ended; it said: {}",
        said(&ran)
    );
    let asked = asked.lock().expect("the asks kept");
    let [ask] = asked.as_slice() else {
        panic!("the worker socket is asked once: {asked:?}");
    };
    let ask: serde_json::Value = serde_json::from_str(ask).expect("a line of JSON");
    assert_eq!(
        ask,
        serde_json::json!({"Run": {"on": "tern", "act": "wake-watcher"}}),
        "a run of that socket's that names the machine and the act, and no command"
    );
}

// A worker's node from before it took an act there reads no such
// ask, and says so in its parser's words. The session is told what
// that means and who to tell, since it starts no node, and a
// refusal of the node's own is said as it came. Either is asked
// once and ends as a run that couldn't run.
#[test]
fn an_act_a_worker_socket_refuses_is_said_once_and_an_older_nodes_as_what_it_means() {
    const OLDER: &[&str] = &[
        r#"{"Err":"not an ask of the worker socket: unknown field `act`, expected `on` or `command`"}"#,
    ];
    const UNHELD: &[&str] = &[r#"{"Err":"this process runs in no hold here"}"#];
    for (answer, told) in [
        (
            OLDER,
            "mycelium act: the node here was started before it took an act through its \
             worker socket, and a session starts no node: tell your orchestrator, as a \
             finding, that this machine's node runs a build from before it",
        ),
        (UNHELD, "mycelium act: this process runs in no hold here"),
    ] {
        let home = tempfile::tempdir().expect("a home");
        let socket = home.path().join("worker.sock");
        let asked = node_saying(&socket, answer);
        let ran = act_asked_on_a_worker(home.path(), &socket);
        assert_eq!(
            ran.status.code(),
            Some(255),
            "an act no node took ends as a run that couldn't run; it said: {}",
            said(&ran)
        );
        assert!(
            said(&ran).contains(told),
            "it says {told:?}: {}",
            said(&ran)
        );
        assert_eq!(
            asked.lock().expect("the asks kept").len(),
            1,
            "and it is asked once"
        );
    }
}

/// The word these cases ask an act with, and the words that say it.
const WORD: &str = "https://pages.example/a?b=1&c=$HOME";
const WITH_A_WORD: &[&str] = &["--", WORD];

// Cloud machines are to have the same access as the person's own. A
// session on one reads a signed-in page through the machine that
// holds the sign-in, so the command hands an act the one word it may
// take, after `--`, to its node or to its worker socket, as it was
// typed and beside nothing else. One word and no more: a second is
// no part of the first, and joined they would be a word nobody
// typed, so nothing is asked and the command ends as one misused.
#[test]
fn an_act_is_asked_with_its_one_word_of_the_node_and_of_a_worker_socket() {
    const RUNS: &[&str] = &[
        r#"{"Ok":{"Running":{"machine":"tern"}}}"#,
        r#"{"Exited":0}"#,
    ];
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let of_node = node_saying(&socket, RUNS);
    let ran = act_asked_with(home.path(), &socket, WITH_A_WORD);
    assert_eq!(ran.status.code(), Some(0), "it said: {}", said(&ran));
    let ask = of_node.lock().expect("the asks kept").join("");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&ask).expect("one line of JSON"),
        serde_json::json!({"Act": {"name": "wake-watcher", "on": "tern", "with": WORD}}),
        "the node is asked once, for the act with its word as typed"
    );
    let worker = home.path().join("worker.sock");
    let asked = node_saying(&worker, RUNS);
    let words = ["act", "wake-watcher", "--on", "tern", "--", WORD];
    let ran = worker::on_worker(home.path(), &worker, "work", &words, "");
    assert_eq!(ran.status.code(), Some(0), "it said: {}", said(&ran));
    let ask = asked.lock().expect("the asks kept").join("");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&ask).expect("one line of JSON"),
        serde_json::json!({"Run": {"on": "tern", "act": "wake-watcher", "with": WORD}}),
        "and the worker socket once, for a run that names the act and its word"
    );
    let ran = act_asked_with(home.path(), &socket, &["--", WORD, "another"]);
    assert_eq!(
        (
            ran.status.code(),
            of_node.lock().expect("the asks kept").len()
        ),
        (Some(64), 1),
        "two words are refused as the command's misuse, with no node asked again: {}",
        said(&ran)
    );
}

// A node from before an act's word reads no request in an ask that
// says one, and a worker's node no ask of its socket, each in its
// parser's words. The command says what that means, what mends it
// and who is told, and asks once.
#[test]
fn an_acts_word_asked_of_a_node_from_before_it_says_nothing_ran_and_why() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_saying(
        &socket,
        &[r#"{"Err":"not a request: unknown field `with`, expected `name` or `on`"}"#],
    );
    let ran = act_asked_with(home.path(), &socket, WITH_A_WORD);
    assert_eq!(ran.status.code(), Some(255), "it said: {}", said(&ran));
    assert!(
        said(&ran).contains(
            "mycelium act: this machine's node is from before an act's word, so nothing \
             ran. What mends it is a build of mycelium here that reads one, this command's \
             build or a later, which is for whoever keeps this machine to bring about. No \
             ask from here hands an act a word until then: a session that meets this \
             tells its orchestrator, as a finding"
        ),
        "an older node's answer is said as what it means: {}",
        said(&ran)
    );
    assert!(
        !said(&ran).contains("unknown field") && !said(&ran).contains("pages.example"),
        "the wire's own words are left out, and the word is never said back: {}",
        said(&ran)
    );
    assert_eq!(asked.lock().expect("the asks kept").len(), 1);
    let worker = home.path().join("worker.sock");
    let asked = node_saying(
        &worker,
        &[r#"{"Err":"not an ask of the worker socket: unknown field `with`, expected `on`"}"#],
    );
    let words = ["act", "wake-watcher", "--on", "tern", "--", WORD];
    let ran = worker::on_worker(home.path(), &worker, "work", &words, "");
    assert_eq!(ran.status.code(), Some(255), "it said: {}", said(&ran));
    assert!(
        said(&ran).contains(
            "mycelium act: the node here was started before it took an act's word through \
             its worker socket, and a session starts no node: tell your orchestrator, as a \
             finding, that this machine's node runs a build from before it"
        ),
        "a worker's older node is said as what it means too: {}",
        said(&ran)
    );
    assert_eq!(asked.lock().expect("the asks kept").len(), 1);
}
