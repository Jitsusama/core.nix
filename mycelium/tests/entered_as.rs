//! A session's entries asked as a session over a link, of a node that
//! runs as its own process behind a link's end that runs as its own:
//! the test plays the far end, the machine that made this one, and
//! says the ask as an end does for a session its node proved. What
//! crosses back is the node's own refusal: of a session it saw begin
//! in no hold, and, of one in a hold its book says the asker started,
//! at the gate that answers its maker's link alone.
//!
//! No answer crosses here. The node is one no person works on, which
//! takes for a link's end only a process that nothing of a session,
//! an agent or a fence marks, and whatever runs these tests may be
//! marked. So that each case ends the same wherever it runs, the
//! presence it lays names the test's own process, which makes the
//! link's end the test starts that session's by its claim. The gate
//! refuses in the same words each asker it doesn't take for its
//! maker's link, and the node's log says no cause of it for this
//! ask. So each case holds, before its ask and after its answer,
//! that the node reads the far end's machine as its maker for
//! itself, and the second that the ask came to that gate and was
//! refused there; that it was the claim that refused, and that the
//! link's end vouched for its maker, are not held. An answer read
//! across a link is a test of two machines.
//!
//! The node is told its sessions run as another account, since only
//! such a node keeps which session each hold is for. No account but
//! the test's own runs anything here: the hold is a holder the test
//! starts, the presence a file the test lays where a harness of the
//! node's own account lays one, and the start that began the hold a
//! line the test lays in the node's book before the node starts, as
//! the node keeps one relayed to it, beside the record of the
//! machine that made this one, which the test lays too.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use homes::short_home;
use notify::{RecursiveMode, Watcher};
use process::{made, mycelium};
use serde_json::{Value, json};
use standing::a_worker;

mod homes;
mod process;
mod standing;

/// How long the node has to start, to look at what is held and to
/// answer.
const PATIENCE: Duration = Duration::from_secs(30);

/// The machine the node here is, and the one that made it, whose end
/// the test plays.
const HERE: &str = "kestrel";
const MAKER: &str = "tern";

/// The session that asks, on the maker's machine, and the one it
/// started here.
const ASKER: &str = "s-osprey-01";
const STARTED: &str = "s-tern-02";

/// What the node refuses an asker with that it doesn't take for its
/// maker's link.
const ONLY_ITS_MAKER: &str =
    "only the machine that made this one is answered what its sessions wrote";

/// What the node refuses an ask with that says its session runs
/// looser than strictly fenced, where what says so is no link's end.
const ONLY_A_LINK: &str = "a session of another machine is read what this machine's sessions \
                           wrote only as a link whose key proved that machine says it asks: \
                           ask through your own machine's node";

/// The hold the session started here runs in, and how far below a
/// home its socket is bound, the deepest of those bound here.
const HOLD: &str = "5e551011";
const HOLDS_SOCKET: &str = "/r/mycelium/work.held/5e551011.sock";

/// A process that is stopped once the test is done with it, however it
/// ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // Waited for only where it was told to stop.
        let _ = self.0.kill().and_then(|()| self.0.wait());
    }
}

/// A node serving in `home` as kestrel, a worker no person works on,
/// told its sessions run as another account than its own.
fn serving(home: &Path) -> Running {
    a_worker(home);
    let runtime = home.join("r").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&runtime)
        .expect("its runtime folder is made");
    let another = rustix::process::geteuid().as_raw() + 1;
    let log = fs::File::create(home.join("node.log")).expect("its log");
    let node = Running(
        mycelium(home, &["node", "--machine", HERE, "--unattended"])
            .arg("--worker-socket")
            .arg(runtime.join("work-worker.sock"))
            .args(["--worker-uid", &another.to_string()])
            .current_dir(home)
            .stderr(Stdio::from(log))
            .spawn()
            .expect("the node starts"),
    );
    made(&home.join("r"), &runtime.join("work.sock"), PATIENCE);
    node
}

/// The far end of a link dialled beside a node, which the test plays.
struct Far {
    _end: Running,
    says: mpsc::Receiver<String>,
    hears: ChildStdin,
    home: PathBuf,
}

impl Far {
    /// The next frame the end says, within what is left until `by`.
    fn next(&self, by: Instant) -> Value {
        let left = by.saturating_duration_since(Instant::now());
        let line = self.says.recv_timeout(left).unwrap_or_else(|_| {
            panic!(
                "the link said no more of what was waited for\n{}",
                logs(&self.home)
            )
        });
        serde_json::from_str(&line)
            .unwrap_or_else(|error| panic!("no JSON line ({error}): {line}\n{}", logs(&self.home)))
    }

    /// Says `frame` to the end.
    fn say(&mut self, frame: &Value) {
        writeln!(self.hears, "{frame}").expect("the far end says it");
    }

    /// Asks as `ask` for the whole of `session`'s entries as the
    /// session [`ASKER`], and answers what the end says of that ask,
    /// each `Entered` in order to the one that ends it.
    fn entries_as(&mut self, ask: u64, session: &str) -> Vec<Value> {
        self.entries_by(ask, session, false)
    }

    /// [`Self::entries_as`], the ask saying where `looser` that the
    /// asking machine's node judged [`ASKER`] to run looser than
    /// strictly fenced.
    fn entries_by(&mut self, ask: u64, session: &str, looser: bool) -> Vec<Value> {
        let mut asked = json!({"ask": ask, "asked": {"session": session}, "asker": ASKER});
        if looser {
            asked["looser"] = json!(true);
        }
        self.say(&json!({ "Entries": asked }));
        let by = Instant::now() + PATIENCE;
        let mut said = Vec::new();
        loop {
            let frame = self.next(by);
            if frame["Entered"]["ask"] != json!(ask) {
                continue;
            }
            let entered = frame["Entered"]["entered"].clone();
            let over = entered.get("Out").is_none() && entered != json!("Quiet");
            said.push(entered);
            if over {
                return said;
            }
        }
    }
}

/// A link's end beside `home`'s node, come in by a key pinned by a
/// hand to the machine that made this one, once the far end said
/// hello as that machine and that its way in releases this one, as a
/// maker's does, in a hello otherwise the end's own.
fn linked(home: &Path) -> Far {
    let mut end = Running(
        mycelium(home, &["ssh", "--from", MAKER])
            .env("SSH_ORIGINAL_COMMAND", "mycelium link --realm work")
            .env("PATH", found_first())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(
                fs::File::create(home.join("link.log")).expect("its log"),
            ))
            .spawn()
            .expect("the link starts"),
    );
    let mut said = BufReader::new(end.0.stdout.take().expect("what it says is kept"));
    let hears = end.0.stdin.take().expect("what it hears is kept");
    let (telling, says) = mpsc::channel();
    std::thread::spawn(move || {
        loop {
            let mut line = String::new();
            let read = said.read_line(&mut line);
            let over = !matches!(read, Ok(read) if read > 0);
            if telling.send(line).is_err() || over {
                break;
            }
        }
    });
    let mut far = Far {
        _end: end,
        says,
        hears,
        home: home.to_owned(),
    };
    let mut ours = far.next(Instant::now() + PATIENCE);
    ours["Hello"]["machine"] = json!(MAKER);
    ours["Hello"]["releases"] = json!(true);
    far.say(&ours);
    far
}

/// A holder under `home` as the hold [`HOLD`], whose command names
/// `session` as the one it starts and whose program waits on what
/// never comes.
fn holding(home: &Path, session: &str) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let log = fs::File::create(home.join("holder.log")).expect("its log");
    let mut holder = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args(["--realm", "work", "holder", "--id", HOLD, "--folder"])
        .arg(home)
        .args(["--", "sh", "-c", "exec cat", "pi", "--session", session])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(log))
        .spawn()
        .map(Running)
        .expect("the holder starts");
    let mut said = String::new();
    BufReader::new(holder.0.stdout.take().expect("its standard output"))
        .read_line(&mut said)
        .expect("the holder says how it went");
    assert_eq!(
        said.trim(),
        "held",
        "the holder holds its program\n{}",
        logs(home)
    );
    holder
}

/// Lays `session`'s presence in the mesh under `home`, as a harness of
/// the node's own account lays one, saying it runs in the hold
/// [`HOLD`] as this test's own process, so whatever the test starts
/// is that session's to the node.
fn present(home: &Path, session: &str) {
    let presence = home
        .join("s")
        .join("pi")
        .join("agentic-harness.pi")
        .join("mesh-workflow")
        .join("presence");
    fs::create_dir_all(&presence).expect("the mesh's presences");
    let wake = home
        .join("r")
        .join("mycelium")
        .join("work.held")
        .join(format!("{HOLD}.wake"));
    let said = json!({"session": session, "addresses": ["TERN02"], "groups": [],
                      "state": "listening", "wake": wake,
                      "owner": {"pid": std::process::id()},
                      "at": jiff::Timestamp::now().to_string()});
    fs::write(presence.join(format!("{session}.json")), said.to_string())
        .expect("its presence is laid");
}

/// Lays for the node under `home`, before it starts, the record
/// that `MAKER` made its machine, with no mark that a link's end
/// said so first, and in its book of starts the line of a start
/// `MAKER` relayed that its node proved `asker` asked, begun anew
/// and landed here as the hold [`HOLD`].
fn booked(home: &Path, asker: &str) {
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), format!("{MAKER}\n")).expect("its maker is laid");
    let at = jiff::Timestamp::now().as_millisecond();
    let who = json!({"by": {"cell": "4UHC5Q"}, "at": at, "words": "7e".repeat(32),
                     "asker": asker});
    let line = json!({"at": at, "by": "Person", "program": "sh", "asked": who,
                      "relayed_from": MAKER, "machine": HERE, "held": HOLD});
    fs::write(state.join("starts.jsonl"), format!("{line}\n")).expect("the book's line");
}

/// Which machine the node under `home` says made its own, which it
/// says only of one it reads so for itself.
fn made_by(home: &Path) -> Option<String> {
    let said = mycelium(home, &["machines", "-o", "json"])
        .output()
        .expect("the word runs");
    let said = String::from_utf8_lossy(&said.stdout);
    let answer: Value = serde_json::from_str(said.lines().next().unwrap_or_default())
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {said}\n{}", logs(home)));
    let own = (answer["Ok"]["Machines"].as_array()?.iter()).find(|own| own["name"] == HERE)?;
    own["made_by"].as_str().map(str::to_owned)
}

/// The search path with the build under test named first, so an end
/// that looks each minute for another build installed finds its own.
fn found_first() -> std::ffi::OsString {
    let own = Path::new(env!("CARGO_BIN_EXE_mycelium")).parent();
    let rest = std::env::var_os("PATH").unwrap_or_default();
    let folders = own
        .map(Path::to_owned)
        .into_iter()
        .chain(std::env::split_paths(&rest));
    std::env::join_paths(folders).expect("a search path")
}

/// What the node refuses an ask with, as its end says it, where it
/// saw the session asked of begin in no hold.
fn no_hold() -> String {
    format!(
        "{HERE} refused the entries: session {ASKER} reads none of session {STARTED}'s \
         entries: {HERE}'s node saw it begin in no hold; ask its quest for them"
    )
}

/// What the node, the link's end and the holder under `home` said
/// in their logs.
fn logs(home: &Path) -> String {
    let read = |log: &str| fs::read_to_string(home.join(log)).unwrap_or_default();
    format!(
        "node: {}\nlink: {}\nholder: {}",
        read("node.log"),
        read("link.log"),
        read("holder.log")
    )
}

/// Waits for something under `home` to change, or a moment where
/// nothing does, so an ask refused is asked again a moment on at
/// the latest.
fn changed(home: &Path) {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(home, RecursiveMode::Recursive)
        .expect("the folder is watched");
    let _ = told.recv_timeout(Duration::from_millis(250));
}

/// Waits up to [`PATIENCE`] for the log of the node under `home` to
/// hold `words`, hearing each change under `home`.
fn logged(home: &Path, words: &str) {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(home, RecursiveMode::Recursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + PATIENCE;
    while !fs::read_to_string(home.join("node.log")).is_ok_and(|log| log.contains(words)) {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(
            !left.is_zero(),
            "the node never said {words:?}\n{}",
            logs(home)
        );
        // A watch that fails or times out has the log read again.
        let _ = told.recv_timeout(left);
    }
}

// The judge of the ask comes before the gate for the maker's link.
// All the node keeps is as in the case below but the hold, and the
// end the test started is a session's own by the presence laid,
// which that gate refuses; what crosses back is the judge's word of
// the hold.
#[test]
fn an_ask_of_a_session_the_node_saw_begin_in_no_hold_is_refused_back_in_the_nodes_words() {
    let dir = short_home(HOLDS_SOCKET.len());
    let home = dir.path();
    booked(home, ASKER);
    present(home, STARTED);
    let _node = serving(home);
    let mut far = linked(home);
    assert_eq!(made_by(home).as_deref(), Some(MAKER), "{}", logs(home));

    let said = far.entries_as(1, STARTED);

    assert_eq!(
        said,
        [json!({"Failed": no_hold()})],
        "the node's own refusal\n{}",
        logs(home)
    );
    assert_eq!(made_by(home).as_deref(), Some(MAKER), "{}", logs(home));
}

// A session its own machine's node judged to run looser than
// strictly fenced is read any session this node keeps, and the
// word that says so is another node's: it crosses in the frame,
// the link's end hands it on, and the node weighs who says it
// before anything it keeps. All is as in the case above, where the
// hold refused; said looser, the ask comes instead to the gate for
// a link's word, which refuses here whatever runs the test, since
// the presence marks the end the test started as that session's.
#[test]
fn an_ask_said_looser_comes_to_the_gate_that_weighs_a_links_word() {
    let dir = short_home(HOLDS_SOCKET.len());
    let home = dir.path();
    booked(home, ASKER);
    present(home, STARTED);
    let _node = serving(home);
    let mut far = linked(home);
    assert_eq!(made_by(home).as_deref(), Some(MAKER), "{}", logs(home));

    let said = far.entries_by(1, STARTED, true);

    let refusal = format!("{HERE} refused the entries: {ONLY_A_LINK}");
    assert_eq!(
        said,
        [json!({"Failed": refusal})],
        "refused where a link's word of a session's fence is weighed\n{}",
        logs(home)
    );
    logged(
        home,
        "entries: refused an asker that said a session of \"tern\" runs looser",
    );
}

// The hold, the presence and the book's line are all an asker needs
// of this node's records, so the judge of the ask refuses nothing
// and it comes to the gate that answers the maker's link alone.
// That gate refuses here whatever runs the test, since the presence
// names the test's process and so marks the end the test started as
// that session's. It says the same words for each cause it has not
// to take an asker for its maker's link, so which of them refused
// is not held.
#[test]
fn an_ask_the_hold_and_the_book_allow_is_refused_at_the_gate_for_its_makers_link() {
    let dir = short_home(HOLDS_SOCKET.len());
    let home = dir.path();
    // The book's line is read as the node starts, and its sessions
    // before it takes a client, so each stands before the node does.
    booked(home, ASKER);
    let _hold = holding(home, STARTED);
    present(home, STARTED);
    let _node = serving(home);
    let mut far = linked(home);
    assert_eq!(made_by(home).as_deref(), Some(MAKER), "{}", logs(home));

    // Which hold each session is in the node looks at apart from
    // taking clients, first as it starts, so an ask may come before
    // that look has ended, and is asked again until it has.
    let by = Instant::now() + PATIENCE;
    let unseen = [json!({"Failed": no_hold()})];
    let mut ask = 0;
    let said = loop {
        ask += 1;
        let said = far.entries_as(ask, STARTED);
        if said != unseen {
            break said;
        }
        assert!(
            Instant::now() < by,
            "the node saw the session in no hold to the end\n{}",
            logs(home)
        );
        changed(home);
    };

    let refusal = format!("{HERE} refused the entries: {ONLY_ITS_MAKER}");
    assert_eq!(
        said,
        [json!({"Failed": refusal})],
        "past the hold and the book, refused where its maker's link alone is answered\n{}",
        logs(home)
    );
    logged(
        home,
        "entries: refused an asker that said a link's words what this machine's sessions wrote",
    );
    assert_eq!(made_by(home).as_deref(), Some(MAKER), "{}", logs(home));
}
