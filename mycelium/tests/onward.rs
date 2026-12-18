//! A take asked to go onward, as `mycelium take --onward` asks it of a
//! node: the word reaches the node, which answers by it.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start and to answer its watch, and then
/// how long it has to answer its take and to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped when the test is done with it, however it
/// ends: one left running holds a home that is gone.
struct Running(std::process::Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Kills the node `pid` where the test isn't done with it within
/// [`PATIENCE`], which it says by the first of what this answers,
/// sent to or let go. A node that never answers a take, or doesn't
/// end when told, so fails the test with what it said, where it would
/// hang it; the second says whether this killed it, since a node so
/// killed reads otherwise as one the machine killed for memory.
fn bounded(pid: rustix::process::Pid) -> (mpsc::Sender<()>, Arc<AtomicBool>) {
    let (done, waited) = mpsc::channel();
    let killed = Arc::new(AtomicBool::new(false));
    let fired = Arc::clone(&killed);
    std::thread::spawn(move || {
        if waited.recv_timeout(PATIENCE) == Err(mpsc::RecvTimeoutError::Timeout) {
            // Said only of a kill that was taken: a node that ended by
            // itself as the wait ran out was killed by nothing here.
            let sent = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
            fired.store(sent.is_ok(), Ordering::SeqCst);
        }
    });
    (done, killed)
}

// KP0L6A ae8eebc8, 6 December 2026: a take asks for its build to go
// onward with a word of its own, which a person says as `--onward`.
// A harness asked so is refused by the node in words no other take
// is, so the answer tells that the word reached it. KP0L6A a64e853f,
// 7 December 2026: the word names its rooms, as `--onward ROOM,ROOM`.
#[test]
fn a_take_asked_with_onward_says_the_word_to_its_node() {
    let (answered, ended) = asked_of_a_node(&["--onward", "wren,osprey"]);
    assert!(
        answered.contains("a harness goes onward to no machine"),
        "the node heard that the take asks for a passing: {answered}{ended}"
    );
    // Our council 000150 (F1, F9, F25), 7 December 2026: the refusal
    // is the same whichever word was said, so nothing told the rooms
    // named from every room. The node's log says the word it heard.
    assert!(
        ended.contains(", to go onward to osprey, wren, by "),
        "and heard the rooms it names, and no others: {ended}"
    );
}

// KP0L6A a64e853f, 7 December 2026: the word went to every room in
// reach, whoever said it and whatever they meant. Every room is asked
// for in so many words now, and those words reach the node as the
// word did.
#[test]
fn a_take_asked_onward_to_all_says_so_to_its_node() {
    let (answered, ended) = asked_of_a_node(&["--onward-to-all"]);
    assert!(
        answered.contains("a harness goes onward to no machine"),
        "the node heard that the take asks for a passing: {answered}{ended}"
    );
    assert!(
        ended.contains(", to go onward to every worker machine, by "),
        "and heard that every room is meant, which only these words say: {ended}"
    );
}

// And said bare the word names no agents' machines, so the command refuses
// it where it is typed, before any node is asked: no node runs here.
#[test]
fn a_bare_onward_is_refused_where_it_is_typed_and_says_to_name_the_machines() {
    let home = tempfile::tempdir().expect("a home");
    let build = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-mycelium";
    let asked = mycelium(
        home.path(),
        &["take", "tern", "mycelium", build, "--onward"],
    )
    .output()
    .expect("a take is asked");
    let said = String::from_utf8_lossy(&asked.stderr);
    assert!(
        !asked.status.success()
            && said.contains("names the machines it may reach, and this names none")
            && said.contains("`--onward MACHINE,MACHINE`")
            && said.contains("`--onward-to-all`"),
        "it ends {} and says: {said}",
        asked.status
    );
    for both in [
        ["--onward", "wren", "--onward-to-all"],
        ["--onward-to-all", "--onward", "wren"],
    ] {
        let mut words = vec!["take", "tern", "mycelium", build];
        words.extend(both);
        let asked = mycelium(home.path(), &words)
            .output()
            .expect("a take is asked");
        let said = String::from_utf8_lossy(&asked.stderr);
        assert!(
            !asked.status.success() && said.contains("cannot be used with"),
            "rooms named and every room are two words, and one take says one: {said}"
        );
    }
}

// Our council 000150 (F5, F27), 7 December 2026: `--onward` takes the
// word after it as its rooms, so said before the machine it takes
// the machine's name. The take then names no build it can read, and
// ends where it is typed, before any node is asked: no node runs here.
#[test]
fn onward_said_before_the_machine_ends_where_it_is_typed() {
    let home = tempfile::tempdir().expect("a home");
    let build = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-mycelium";
    let asked = mycelium(
        home.path(),
        &["take", "--onward", "tern", "mycelium", build],
    )
    .output()
    .expect("a take is asked");
    let said = String::from_utf8_lossy(&asked.stderr);
    assert!(
        !asked.status.success() && said.contains("invalid value") && said.contains("<KIND>"),
        "it ends {} and says: {said}",
        asked.status
    );
}

// A person reads the word's help before saying it, so the help says
// what the word's refusal does: what it names are machines. The help
// is read as its words alone, since it is wrapped to the terminal.
#[test]
fn the_help_of_a_take_names_what_onward_takes_as_machines() {
    let home = tempfile::tempdir().expect("a home");
    let asked = mycelium(home.path(), &["take", "--help"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("the help is asked");
    // A help that never ends fails the case with that said, where it
    // would hang it.
    let (done, killed) = bounded(rustix::process::Pid::from_child(&asked));
    let asked = asked.wait_with_output().expect("the help ends");
    drop(done);
    let said = String::from_utf8_lossy(&asked.stdout);
    let ended = format!(
        "{}, killed by this case's bound: {}",
        asked.status,
        killed.load(Ordering::SeqCst)
    );
    assert!(
        said.contains("--onward [<MACHINES>]"),
        "the help names what the word takes as machines; it ended {ended} and says: {said}"
    );
    let words = said.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("Said with no machines it is refused."),
        "the help says what the word said bare comes to: {said}"
    );
    assert!(
        words.contains("onward to every worker machine in reach of each machine that takes it"),
        "the help says whom the wider word reaches: {said}"
    );
}

/// What a take of a harness asked of a node with `word` after it is
/// answered, and after it how the node ended where that is worth
/// saying. The node is one of the test's own, started for the take and
/// told to stop after it, and must end well.
fn asked_of_a_node(word: &[&str]) -> (String, String) {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = home.join("said");
    let node = mycelium(home, &["node", "--machine", "tern"])
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let mut node = Running(node);
    // It serves once it answers, since a socket bound is not yet a
    // node that hears a take.
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let mut watching = UnixStream::connect(&socket).expect("the node answers");
    watching
        .set_read_timeout(Some(PATIENCE))
        .expect("a wait that ends");
    watching
        .write_all(b"{\"Watch\":{\"groups\":\">\",\"recent\":0}}\n")
        .expect("a watch asked");
    let mut first = String::new();
    BufReader::new(&watching)
        .read_line(&mut first)
        .expect("the watch answered");
    assert!(first.contains("Watching"), "it serves: {first}");

    // Our council 000133, F16: the take and the node's end had no
    // bound, so either could hang the test with the node alive.
    let pid = rustix::process::Pid::from_child(&node.0);
    let (done, killed) = bounded(pid);
    let build = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-harness";
    let mut words = vec!["take", "tern", "harness", build];
    words.extend(word);
    let asked = mycelium(home, &words).output().expect("a take is asked");
    let answered = format!(
        "{}{}",
        String::from_utf8_lossy(&asked.stdout),
        String::from_utf8_lossy(&asked.stderr)
    );
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = node.0.wait().expect("the node ends");
    drop(done);
    let said = fs::read_to_string(&said).unwrap_or_default();
    // Our council 000136, F11: a node the bound killed failed the test
    // with no word that the test's own bound did it.
    let bound = if killed.load(Ordering::SeqCst) {
        format!("; this test killed the node, which wasn't done with within {PATIENCE:?}")
    } else {
        String::new()
    };
    assert!(status.success(), "the node ended {status}: {said}{bound}");
    (answered, format!("; it said: {said}{bound}"))
}
