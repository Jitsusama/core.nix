//! A node given `--declared` reads what its machine declares from that
//! file alone, never from the account's own configuration, even where the
//! account's says more: its agents' commands could otherwise be run as a
//! file the account writes says. It says as it starts which file it reads,
//! so its journal shows a changed one.
//!
//! And a node given `--guards` says those networks when asked which it
//! guards: a machine declares what it reaches, and its judge's node
//! which networks are guarded. One that is no network's name, as one
//! of no letters, two in one word, one begun by a dot or a dash
//! alone is, is refused as the node starts.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A declaration tainting its machine with `key`, whose strict fence runs
/// a command through `runs`.
fn declaring(key: &str, runs: &[&str]) -> String {
    serde_json::json!({
        "reach": [], "outlives": [], "costs_money": false,
        "taints": [{"key": key, "effect": "prefer_not", "why": "it says so"}],
        "fence": {"strict": {"builders": [], "forges": [], "secrets": [], "runs": runs}}
    })
    .to_string()
}

#[test]
fn a_node_given_its_declaration_never_reads_the_accounts() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let config = home.join("c").join("mycelium");
    fs::create_dir_all(&config).expect("its configuration's folder is made");
    fs::write(
        config.join("declared.json"),
        declaring("the-accounts-own", &["/bin/sh", "-c"]),
    )
    .expect("the account's declaration is written");
    let given = home.join("given.json");
    fs::write(&given, declaring("the-nodes-given", &[])).expect("the given one is written");
    let journal = home.join("journal");

    let node = Running(
        mycelium(
            home,
            &[
                "node",
                "--machine",
                "kestrel",
                "--declared",
                given.to_str().expect("a path"),
            ],
        )
        .stderr(fs::File::create(&journal).expect("its journal is made"))
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    // It says so before it listens, so the line is there once it does.
    let journal = fs::read_to_string(&journal).expect("its journal is read");
    assert!(
        journal.contains(&format!(
            "mycelium: reads what this machine declares from {}; ",
            given.display()
        )),
        "the node says which file it reads: {journal}"
    );
    let said = mycelium(home, &["machine"])
        .output()
        .expect("mycelium runs");
    drop(node);
    let said = String::from_utf8_lossy(&said.stdout);
    assert!(
        said.contains("the-nodes-given"),
        "the machine is as the given file declares: {said}"
    );
    assert!(
        !said.contains("the-accounts-own"),
        "nothing the account's own declares is read: {said}"
    );
}

/// A home of a test's own with the runtime folder a node serves in,
/// and the socket a node of the realm `work` makes there.
fn homed() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().expect("a home");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    let socket = home.path().join("r").join("mycelium").join("work.sock");
    (home, socket)
}

/// A node started to guard, running, and its journal: whole, once
/// it has ended.
struct Guarding {
    /// The node, stopped as this is dropped.
    node: Running,
    /// What tells of its journal: whole as it ends, and nothing at
    /// each change under its runtime folder.
    told: mpsc::Receiver<Option<String>>,
}

impl Guarding {
    /// What the system says the running node was started with in its
    /// environment, which Linux alone says: nothing elsewhere.
    fn environment(&self) -> Option<String> {
        let read = fs::read(format!("/proc/{}/environ", self.node.0.id())).ok()?;
        Some(String::from_utf8_lossy(&read).into_owned())
    }

    /// Stops the node and gives what it said to its journal, whole.
    fn said(self) -> String {
        drop(self.node);
        loop {
            let told = self.told.recv_timeout(PATIENCE);
            if let Some(said) = told.expect("the stopped node's journal ends") {
                return said;
            }
        }
    }
}

/// What a node started with `--guards` once before each of `networks`
/// did first: served at `socket`, and it is handed running, or ended,
/// and what it said to its journal and the status it ended with are.
/// With `again`, its unit names a queue's record in its environment
/// by [`NOT_WHOLE`], a name not whole from the root: the node says so
/// in its journal, leaves the name out and starts itself again, as
/// it does for a unit's word of a take key; without it, none of the
/// unit's words that start a node again is in its environment. It
/// waits on the two, hearing each change under the home's runtime
/// folder and the journal's end; one that does neither in time is
/// stopped, and what it said by then is told.
fn guarding(
    home: &Path,
    socket: &Path,
    (networks, again): (&[&str], bool),
) -> Result<Guarding, (String, Option<i32>)> {
    let mut args = vec!["node", "--machine", "kestrel"];
    for network in networks {
        args.extend(["--guards", network]);
    }
    let mut node = mycelium(home, &args);
    for word in STARTS_AGAIN_UNSAID {
        node.env_remove(word);
    }
    if again {
        node.env("MYCELIUM_QUEUE_RECORD", NOT_WHOLE);
    }
    let mut node = node
        .stderr(Stdio::piped())
        .spawn()
        .expect("the node starts");
    let mut journal = node.stderr.take().expect("its journal");
    let mut node = Running(node);
    let (telling, told) = mpsc::channel();
    let ended = telling.clone();
    std::thread::spawn(move || {
        let mut said = String::new();
        let _ = journal.read_to_string(&mut said);
        let _ = ended.send(Some(said));
    });
    let mut watcher = notify::recommended_watcher(move |_| {
        let _ = telling.send(None);
    })
    .expect("a watcher");
    watcher
        .watch(&home.join("r"), RecursiveMode::Recursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + PATIENCE;
    while !socket.exists() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            let said = Guarding { node, told }.said();
            panic!("the node neither served nor ended; it said: {said}");
        }
        if let Ok(Some(said)) = told.recv_timeout(left) {
            let status = node.0.wait().expect("the ended node's status");
            return Err((said, status.code()));
        }
    }
    Ok(Guarding { node, told })
}

/// A queue's record named by no whole name, as a unit's word may.
const NOT_WHOLE: &str = "no-record";

/// What a node says in its journal, and nowhere else than on its way
/// to starting itself again, where its unit named [`NOT_WHOLE`].
const STARTS_AGAIN: &str =
    "mycelium: this node is told of no queue's record: no-record isn't named whole from the root";

/// The unit's words that start a node again and say nothing of it,
/// which the process a case starts would else inherit from the machine the
/// suite runs in.
const STARTS_AGAIN_UNSAID: [&str; 4] = [
    "MYCELIUM_START_COUNTED",
    "MYCELIUM_OWN_BUILD",
    "MYCELIUM_HOLDS_KEPT",
    "MYCELIUM_BOOT_BEGINS_NONE",
];

/// What the node at `socket` answers the line `ask`.
fn asked(socket: &Path, ask: &str) -> Value {
    let mut node = UnixStream::connect(socket).expect("the node is reached");
    node.set_read_timeout(Some(PATIENCE))
        .expect("a wait is set");
    writeln!(node, "{ask}").expect("the ask is written");
    let mut answer = String::new();
    BufReader::new(node)
        .read_line(&mut answer)
        .expect("an answer is read");
    serde_json::from_str(&answer).expect("an answer in JSON")
}

// A lead's ruling of 11 December 2026: a node is started with the
// networks it guards, `--guards` once for each, and says them to
// whoever asks at its socket, in the order given. Whoever starts a
// machine's node reads its start line for the word and this answer
// for the network before the machine takes a later build. It says
// them in its journal too, as it starts, so a name given wrongly
// shows where the start is read (our council 000009): once, where
// its unit's word has it start itself again as where none does
// (our council 000010), and that it guards none where it is started
// so (our council 000016), since no network is guarded but by a
// start's word. The names are of each kind a name may be made of.
// That the node did start itself again shows by what it says on its
// way to that alone, which stands before the networks (our council
// 000011), and, where the system says what a process was started
// with, by its unit's word being gone from what runs (our council
// 000012); the node that guards none is started so too, so its
// journal is one that was read and holds something.
#[test]
fn a_node_started_to_guard_networks_says_them_at_its_socket_and_in_its_journal() {
    let line = "mycelium: guards each network its start names, and reads a machine that always \
                reaches one as a worker: moorage-link, 10.Net_b\n";
    let opens = "mycelium: guards";
    assert!(line.starts_with(opens), "the line opens so");
    for again in [false, true] {
        let (home, socket) = homed();
        let named = ["moorage-link", "10.Net_b", "moorage-link"];
        let node = guarding(home.path(), &socket, (&named, again));
        let node = node.unwrap_or_else(|(said, _)| panic!("the node starts: {said}"));
        let said = asked(&socket, "{\"Guarded\": {}}");
        let runs_with = node.environment();
        let journal = node.said();
        assert_eq!(
            said,
            json!({"Ok": {"Guarded": ["moorage-link", "10.Net_b"]}}),
            "each network once, in the order it was first given"
        );
        assert_eq!(
            (journal.matches(opens).count(), journal.contains(line)),
            (1, true),
            "its journal says the same, in one line of guarding, started again ({again}) or not: \
             {journal}"
        );
        let (starts_again, says) = (journal.find(STARTS_AGAIN), journal.find(line));
        assert_eq!(
            starts_again.is_some(),
            again,
            "it says it is told of no queue's record only where its unit named one: {journal}"
        );
        if again {
            assert!(
                starts_again < says,
                "and said the networks after that: {journal}"
            );
            assert!(
                runs_with.is_none_or(|with| !with.contains("MYCELIUM_QUEUE_RECORD")),
                "and what serves was started again, without its unit's word"
            );
        }
    }
    let (home, socket) = homed();
    let node = guarding(home.path(), &socket, (&[], true));
    let node = node.unwrap_or_else(|(said, _)| panic!("the node starts: {said}"));
    let said = asked(&socket, "{\"Guarded\": {}}");
    let journal = node.said();
    assert_eq!(
        said,
        json!({"Ok": {"Guarded": []}}),
        "none named, none said"
    );
    let unguarded = " alone, the one network the source names, since its start names none, \
                     and reads a machine that always reaches it as a worker\n";
    assert_eq!(
        (journal.matches(opens).count(), journal.contains(unguarded)),
        (1, true),
        "and its journal says so, in one line of guarding: {journal}"
    );
    let starts_again = journal.find(STARTS_AGAIN);
    assert!(
        starts_again.is_some() && starts_again < journal.find(unguarded),
        "after it has started itself again: {journal}"
    );
}

// The start holds a network's name to a shape, so a word mistyped
// out of it, as one of no letters, two in one word, one with a
// blank beside it, one begun by a dot or an underscore, or a dash
// alone, isn't read as guarding while it guards nothing:
// the node doesn't start, shows the name, says the start that works
// and ends as a command asked wrongly does. A letter that is none
// of a to z is out of the shape, as one that looks like one would
// be, and a backtick is shown as its code point, since the words
// name a call.
#[test]
fn a_node_started_to_guard_what_is_no_networks_name_ends_showing_it_and_the_start_that_works() {
    for (wrong, shown) in [
        ("", "\"\""),
        ("moorage,cove", "\"moorage,cove\""),
        ("moorage ", "\"moorage \""),
        ("moor age", "\"moor age\""),
        ("_moorage", "\"_moorage\""),
        (".moorage", "\".moorage\""),
        ("-", "\"-\""),
        ("moor\u{e2}ge", "\"moor\u{e2}ge\""),
        ("moor`age", "\"moor\\u{60}age\""),
    ] {
        let (home, socket) = homed();
        let ended = match guarding(home.path(), &socket, (&["moorage", wrong], false)) {
            Ok(_node) => panic!("a node started to guard {wrong:?}"),
            Err(ended) => ended,
        };
        let said = format!(
            "mycelium: --guards names a network as {shown}, and a start guards a network only \
             by a name of the letters a to z in either case, digits, dots, dashes and \
             underscores that begins with a letter or a digit, so a network of any other name \
             is guarded by no start: start the node with each network's name after a --guards \
             of its own, as `mycelium node --guards NETWORK` does for one, or with no --guards \
             to guard none by its start\n"
        );
        assert_eq!(
            ended,
            (said, Some(64)),
            "the refusal, whole, nothing else in its journal, and a wrong ask's status"
        );
    }
}
