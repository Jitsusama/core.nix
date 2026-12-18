//! What a session on a worker reads of its realm, as its own process with
//! no node's socket to open: each read asked of the worker socket its
//! node named to it, and the cells of its own machine alone where that
//! socket refuses it the realm's. And what it runs on a worker beside its
//! own, asked of that socket too where the run names the worker alone.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

/// What a worker socket answers a hold that may not read the realm.
const REFUSED: &str = r#"{"Err":"it reads its own machine's cells alone"}"#;

/// What a worker socket's node from before it read the realm answers a
/// read of it.
const OLDER: &str = r#"{"Err":"not an ask of the worker socket: unknown variant `Sessions`, expected one of `Presence`, `Cells`"}"#;

/// What a worker socket answers a run it took: where it runs, what it
/// said on its output, `hi` and a line's end, and that it ended with 3.
const RAN: &str = r#"{"Ok":{"Running":{"machine":"tern"}}}
{"Out":"aGkK"}
{"Exited":3}"#;

/// What it answers a run the worker asked then refused: that it began,
/// since a node answers so once its link has the run, and why it ran
/// nothing.
const UNRUN: &str = r#"{"Ok":{"Running":{"machine":"wren"}}}
{"Failed":"wren runs nothing for skiff: wren keeps no word of the machine that made it that skiff was given QEST-20261106-KP0L6A: no ask of a made machine's lifts that, and that isn't the person's to do by hand: a session that meets this tells its orchestrator, as a finding, that wren keeps no word that skiff was given QEST-20261106-KP0L6A"}"#;

/// What it answers a run it took, before anything of it is said.
const RUNNING: &str = r#"{"Ok":{"Running":{"machine":"tern"}}}"#;

/// How the node behind a stand-in worker socket answers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Node {
    /// It lets the hold that asks read the realm.
    Whole,
    /// It refuses it the realm, saying why beside its own machine's cells.
    Alone,
    /// It was started before it read the realm there, and says nothing of
    /// how far a hold reads.
    Older,
    /// It says the hold reads the realm, then hangs up on its read of it.
    Breaks,
}

/// The session of skiff's every stand-in holds, and tern's, which only a
/// read of the realm lists.
const HERE: &str = r#"{"key":"session:HERE01","id":"01a1","address":"HERE01","title":"Here","state":"busy","machine":"skiff","groups":[]}"#;
const FAR: &str = r#"{"key":"session:FAR001","id":"02f9","address":"FAR001","title":"Far","state":"busy","machine":"tern","groups":[]}"#;

/// What the stand-in answers `line`, or nothing where it hangs up.
fn answer(node: Node, line: &str) -> Option<String> {
    let skiff = r#"{"name":"skiff","state":"ready"}"#;
    let whole = node == Node::Whole;
    if line == r#"{"Cells":{}}"# {
        let reach = match node {
            Node::Whole | Node::Breaks => r#","whole":true"#,
            Node::Alone => r#","alone":"its hold runs in the strict fence""#,
            Node::Older => "",
        };
        return Some(format!(
            r#"{{"Ok":{{"Cells":{{"realm":"work","sessions":[{HERE}],"machines":[{skiff}]{reach}}}}}}}"#
        ));
    }
    // The program a session names for its own hold's next start: the
    // node answers which hold it named, or why it named none, and one
    // that breaks answers a line that is neither.
    if line.starts_with(r#"{"AgainOwn":"#) && node != Node::Older {
        let said = match node {
            Node::Whole => r#"{"Ok":{"Named":{"held":"5e551011"}}}"#,
            Node::Alone => r#"{"Err":"this process runs in no hold here"}"#,
            Node::Older | Node::Breaks => "{}",
        };
        return Some(said.to_owned());
    }
    // A hold marked parked for the session in it: the node answers
    // that it is, or why not, and one that breaks a line that is
    // neither.
    if line == r#"{"ParkOwn":{}}"# && node != Node::Older {
        let said = match node {
            Node::Whole => r#"{"Ok":"Parked"}"#,
            Node::Alone => r#"{"Err":"this process runs in no hold here"}"#,
            Node::Older | Node::Breaks => "{}",
        };
        return Some(said.to_owned());
    }
    // A run a session asks of a worker beside its own: where it runs
    // and what it says, a line each, as a node answers one it took;
    // of wren, that it began and then that wren refused it, as a worker
    // asked answers what it doesn't let; or why the node took none.
    // One that breaks says where it runs and hangs up ([`answered`]).
    if line.starts_with(r#"{"Run":"#) && node != Node::Older {
        let said = match node {
            Node::Whole if line.contains(r#""on":"wren""#) => UNRUN,
            Node::Whole => RAN,
            Node::Breaks => RUNNING,
            _ => r#"{"Err":"this process runs in no hold here"}"#,
        };
        return Some(said.to_owned());
    }
    // A carry a session asks of itself: that the node carries it on, or
    // why it told no session; one that breaks a line that is neither.
    if line.starts_with(r#"{"CarryOwn":"#) && node != Node::Older {
        let said = match node {
            Node::Whole => r#"{"Ok":{"Carrying":{"quest":"QEST-20261106-KP0L6A","to":"tern"}}}"#,
            Node::Alone => r#"{"Err":"this process runs in no hold here"}"#,
            Node::Older | Node::Breaks => "{}",
        };
        return Some(said.to_owned());
    }
    if node == Node::Older {
        return Some(OLDER.to_owned());
    }
    // The daemon interface, as a read of the cells speaks it: its hello,
    // then a list of each kind, every ask with an id.
    if line.contains(r#""ask":"#) {
        if !whole {
            return None;
        }
        let id = line
            .split(r#""id":"#)
            .nth(1)
            .and_then(|rest| rest.split([',', '}']).next())
            .unwrap_or("0");
        let records = if line.contains(r#""kind":"session""#) {
            format!("{HERE},{FAR}")
        } else if line.contains(r#""kind":"machine""#) {
            format!(r#"{skiff},{{"name":"tern","state":"ready"}}"#)
        } else {
            String::new()
        };
        return Some(if line.contains(r#""ask":"hello""#) {
            format!(r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#)
        } else {
            format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
        });
    }
    Some(match line {
        r#""Sessions""# if whole => r#"{"Ok":{"Sessions":[]}}"#.to_owned(),
        r#""Machines""# if whole => r#"{"Ok":{"Machines":[]}}"#.to_owned(),
        r#""Builders""# if whole => r#"{"Ok":{"Builders":[]}}"#.to_owned(),
        _ => REFUSED.to_owned(),
    })
}

/// A worker socket under `home`, answering each read of the realm as a
/// node's own socket does where `whole`, and refusing each where not,
/// with every line it was asked, a connection's first marked `>`.
fn worker(home: &Path, whole: bool) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    worker_of(home, if whole { Node::Whole } else { Node::Alone })
}

/// A worker socket under `home` whose node answers as `node` says, with
/// every line it was asked, a connection's first marked `>`.
fn worker_of(home: &Path, node: Node) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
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
            let heard = heard.clone();
            // Each on its own, as a node answers them: a machine named
            // is asked on a second while the first still stands.
            std::thread::spawn(move || answered(node, stream, &heard));
        }
    });
    (path, asked)
}

/// Answers each line asked on `stream` as `node` does, until it is
/// refused or hangs up, keeping what was asked in `heard`.
fn answered(node: Node, stream: UnixStream, heard: &Mutex<Vec<String>>) {
    let mut writing = stream.try_clone().expect("the socket clones");
    let mut mark = ">";
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        heard
            .lock()
            .expect("what was asked")
            .push(format!("{mark}{line}"));
        mark = "";
        let Some(answer) = answer(node, &line) else {
            break;
        };
        if writeln!(writing, "{answer}").is_err() {
            break;
        }
        // A node that breaks hangs up on a run it said it took.
        if node == Node::Breaks && answer == RUNNING {
            break;
        }
    }
}

/// `mycelium` asked `args` of the realm `work` under `home`, where no
/// node's socket is, told the worker socket at `worker` and that it is
/// held in `realm`, as a node tells each program it holds.
fn mycelium(home: &Path, worker: &Path, realm: &str, args: &[&str]) -> Output {
    told(home, worker, Some(realm), args)
}

/// `mycelium` asked `args` as [`mycelium`] asks them, told it is held in
/// `realm`, or told no realm at all.
fn told(home: &Path, worker: &Path, realm: Option<&str>, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env_remove("MYCELIUM_REALM")
        .stdin(Stdio::null());
    if let Some(realm) = realm {
        command.env("MYCELIUM_REALM", realm);
    }
    command.output().expect("mycelium runs")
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
    // Told no realm, nothing says the socket's node is of the one asked.
    for args in [&["sessions"][..], &["machines"], &["balance"], &["place"]] {
        let ran = told(home.path(), &worker, None, args);
        assert!(
            !ran.status.success() && taken(&asked).is_empty(),
            "{args:?} of a realm it wasn't told it is held in: {ran:?}"
        );
    }
}

// A strict hold, and any the node can't say the fence of, is refused the
// realm and still reads its own machine's cells (#719), so its cells are
// drawn from those rather than failing, and the command says why.
#[test]
fn cells_refused_the_realm_are_read_of_this_machine_alone() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), false);
    let (ran, printed) = read(home.path(), &worker, &["cells", "-o", "json"]);
    assert!(
        ran.status.success() && printed.contains("HERE01") && printed.contains("skiff"),
        "this machine's cells are drawn: {ran:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("this machine's cells alone: its hold runs in the strict fence"),
        "and it says they are this machine's alone, and why: {said}"
    );
    assert_eq!(
        taken(&asked),
        [r#">{"Cells":{}}"#],
        "this machine's, whose answer says how far its hold reads, and no more"
    );
    // Drawn for a person rather than printed as lines, they are read
    // the same way (#719's fix-after).
    let (ran, printed) = read(home.path(), &worker, &["cells"]);
    assert!(
        ran.status.success() && printed.contains("HERE01") && printed.contains("skiff"),
        "this machine's cells are drawn for a person too: {ran:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("this machine's cells alone: its hold runs in the strict fence"),
        "and the person is told they are this machine's alone, and why: {said}"
    );
    assert_eq!(
        taken(&asked),
        [r#">{"Cells":{}}"#],
        "through the same one ask of the worker socket"
    );
    let (ran, printed) = read(home.path(), &worker, &["sessions"]);
    assert_eq!(
        printed.trim(),
        REFUSED,
        "a read refused prints why, as a node's refusal prints: {ran:?}"
    );
}

// The realm's cells, read through a worker socket that lets its hold read
// them: this machine's first, whose answer names the realm and says so,
// then the realm's on a connection of its own.
#[test]
fn cells_of_the_realm_are_read_through_a_worker_socket_that_lets_its_hold() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let (ran, printed) = read(home.path(), &worker, &["cells", "-o", "json"]);
    assert!(
        ran.status.success()
            && ["HERE01", "FAR001", "skiff", "tern"]
                .iter()
                .all(|cell| printed.contains(cell)),
        "the realm's cells, another machine's among them: {ran:?}"
    );
    assert!(ran.stderr.is_empty(), "with nothing more to say: {ran:?}");
    let asked = taken(&asked);
    assert!(
        asked.first().map(String::as_str) == Some(r#">{"Cells":{}}"#)
            && asked
                .get(1)
                .is_some_and(|hello| hello.starts_with('>') && hello.contains("hello")),
        "this machine's, then the realm's on its own connection: {asked:?}"
    );
}

// A read of the realm that fails is an error, as on a node's own socket:
// one machine's cells in its place would pass for the realm's (council on
// #778).
#[test]
fn a_read_of_the_realms_cells_that_fails_is_never_this_machines_in_its_place() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker_of(home.path(), Node::Breaks);
    let (ran, printed) = read(home.path(), &worker, &["cells", "-o", "json"]);
    assert!(
        !ran.status.success() && printed.is_empty(),
        "it fails, drawing nothing: {ran:?}"
    );
}

// A machine's node still running a build from before it read the realm
// there answers each read as an ask it doesn't know. The command says
// who to tell of it, and cells are still this machine's.
#[test]
fn a_node_from_before_it_read_the_realm_says_who_to_tell() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker_of(home.path(), Node::Older);
    for args in [&["sessions"][..], &["place"]] {
        let (ran, printed) = read(home.path(), &worker, args);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && printed.is_empty() && said.contains("starts no node"),
            "{args:?} fails, saying what to do: {ran:?}"
        );
    }
    let (ran, printed) = read(home.path(), &worker, &["cells", "-o", "json"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success() && printed.contains("HERE01") && said.contains("starts no node"),
        "its cells are this machine's, and it says why: {ran:?}"
    );
}

// Machines and balance are reads of the realm too, so an older node's
// answer to them says what to do as well, where it said only that the
// ask was unknown to it (the owner's round on #778).
#[test]
fn machines_and_balance_of_a_node_from_before_say_who_to_tell_too() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker_of(home.path(), Node::Older);
    for args in [
        &["machines"][..],
        &["machines", "-o", "text"],
        &["machines", "tern"],
        &["machines", "tern", "-o", "text"],
        &["balance"],
    ] {
        let (ran, printed) = read(home.path(), &worker, args);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && printed.is_empty() && said.contains("starts no node"),
            "{args:?} fails, saying what to do: {ran:?}"
        );
    }
}

// A machine named, to machines or to cells, is asked of the worker
// socket as the realm's machines are (second council on #778).
#[test]
fn a_machine_named_is_asked_of_the_worker_socket_too() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let (ran, _) = read(home.path(), &worker, &["machines", "tern"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("no machine of the realm or builder is tern"),
        "the stand-in's realm has no machines to find it among: {ran:?}"
    );
    let mut heard = taken(&asked);
    heard.sort();
    assert_eq!(
        heard,
        [r#">"Builders""#, r#">"Machines""#],
        "the realm's machines and builders are asked there"
    );
    let (ran, _) = read(home.path(), &worker, &["cells", "tern", "-o", "json"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("no machine of the realm or builder is tern"),
        "a machine's cell says what machines says of it: {ran:?}"
    );
    assert_eq!(
        taken(&asked).last().map(String::as_str),
        Some(r#">"Machines""#),
        "asked of the socket the cells were read of"
    );
}

// A session on an agents' machine could have its node name its hold's next
// program only by speaking the worker socket itself, since the held folder
// there is the node's alone: no command asked it, so a person at a
// machine's shell couldn't, and each harness had to.
#[test]
fn a_session_names_its_own_holds_next_program_by_a_command() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let asks = || -> Vec<serde_json::Value> {
        taken(&asked)
            .iter()
            .map(|ask| serde_json::from_str(ask.trim_start_matches('>')).expect("an ask"))
            .collect()
    };

    // What a worker's node names: pi reopening a session by its bare id.
    let words = ["holds", "self", "again", "--", "pi", "--session", "01a2-ab"];
    let (ran, printed) = read(home.path(), &worker, &words);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it named it: {said}");
    assert_eq!(
        asks(),
        [serde_json::json!({
            "AgainOwn": {"command": ["pi", "--session", "01a2-ab"], "at_once": false}
        })],
        "asked of the worker socket, once"
    );
    assert!(
        printed.contains("5e551011"),
        "it says which hold: {printed}"
    );

    let words = [
        "holds",
        "self",
        "again",
        "--at-once",
        "--",
        "pi",
        "--session",
        "01a2-ab",
    ];
    let (ran, _) = read(home.path(), &worker, &words);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it named it to start at once: {said}");
    assert_eq!(
        asks(),
        [serde_json::json!({
            "AgainOwn": {"command": ["pi", "--session", "01a2-ab"], "at_once": true}
        })],
        "to start at once as its program next parks"
    );
}

// Our round on the command (000047): the stand-in named a hold for
// every ask, so a command that printed a refusal and ended well, which
// a harness about to park reads as its next program named, passed.
#[test]
fn a_naming_refused_or_answered_wrongly_fails_saying_why_and_prints_nothing() {
    let words = ["holds", "self", "again", "--", "pi"];
    for (node, why) in [
        (Node::Alone, "this process runs in no hold here"),
        (Node::Older, "not an ask of the worker socket"),
        (Node::Breaks, "answered neither"),
    ] {
        let home = tempfile::tempdir().expect("a home");
        let (worker, _) = worker_of(home.path(), node);
        let (ran, printed) = read(home.path(), &worker, &words);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains(why),
            "it fails saying {why:?}: {said}"
        );
        assert!(printed.is_empty(), "and prints nothing: {printed}");
    }
}

// A room's seat that quits to park says so in the file its holder
// names it, in a folder that is its node's alone to write (9R6RA6's
// finding f263790d): it asks the node to write it, by a command, as
// it ends its hold and names its next program by one.
#[test]
fn a_session_has_its_own_hold_marked_parked_by_a_command() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let (ran, printed) = read(home.path(), &worker, &["holds", "self", "park"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it is marked: {said}");
    assert_eq!(
        taken(&asked),
        [r#">{"ParkOwn":{}}"#],
        "asked of the worker socket, once, naming no hold"
    );
    assert!(printed.contains("Parked"), "it says so: {printed}");

    // A refusal fails with the node's why, and so does a line that is
    // neither: what quits to park next never reads one as marked.
    for (node, why) in [
        (Node::Alone, "this process runs in no hold here"),
        (Node::Older, "not an ask of the worker socket"),
        (Node::Breaks, "answered neither"),
    ] {
        let home = tempfile::tempdir().expect("a home");
        let (worker, _) = worker_of(home.path(), node);
        let (ran, printed) = read(home.path(), &worker, &["holds", "self", "park"]);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains(why),
            "it fails saying {why:?}: {said}"
        );
        assert!(printed.is_empty(), "and prints nothing: {printed}");
    }

    // Another hold is marked by none but its own program, so naming
    // one asks the node nothing.
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker_of(home.path(), Node::Whole);
    let (ran, _) = read(home.path(), &worker, &["holds", "5e551011", "park"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("by holds self park"),
        "another's is refused: {said}"
    );
    assert!(taken(&asked).is_empty(), "and the node is asked nothing");
}

// Joel, 5 December 2026 (b4b38cff): "a mycelial network that is self
// supporting and growing". A room ran a command for the room beside
// it and no seat could ask one: `mycelium run` asked the node's own
// socket, which a room's session never has (KP0L6A 13322842). A run
// that names one room and nothing else asks the worker socket its
// node named to it, with the room and the command alone.
#[test]
fn a_session_with_no_node_socket_asks_its_run_of_the_worker_socket() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let run = ["run", "--need", "machine=tern", "--", "echo", "hi"];
    let (ran, printed) = read(home.path(), &worker, &run);
    assert_eq!(
        (ran.status.code(), printed.as_str()),
        (Some(3), "hi\n"),
        "it prints what the run said and ends as the run did: {ran:?}"
    );
    let heard = taken(&asked);
    let [_, line] = heard.as_slice() else {
        panic!("the worker socket is asked which machine this is, then the run: {heard:?}");
    };
    let said: serde_json::Value =
        serde_json::from_str(line.strip_prefix('>').expect("a connection's first line"))
            .expect("a line of JSON");
    assert_eq!(
        said,
        serde_json::json!({"Run": {"on": "tern", "command": ["echo", "hi"]}}),
        "the room and the command, and nothing else"
    );
    any_other_run_asks_the_nodes_own_socket(home.path(), &worker, &asked);
}

// Until 7 December 2026 `mycelium carry --itself` asked only
// the node's own socket and opened its state, which a room's session
// has neither of, so no seat could ask to be carried to the room
// beside. It asks the worker socket its node named to it, with the
// quest, the room and why alone.
#[test]
fn a_session_with_no_node_socket_asks_its_own_carry_of_the_worker_socket() {
    let quest = "QEST-20261106-KP0L6A";
    let why = "skiff is short of memory";
    let carry = ["carry", quest, "--to", "tern", "--itself", "--why", why];
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), true);
    let (ran, printed) = read(home.path(), &worker, &carry);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "its node carries it on: {said}");
    assert_eq!(
        taken(&asked),
        [format!(
            r#">{{"CarryOwn":{{"quest":"{quest}","to":"tern","why":"{why}"}}}}"#
        )],
        "asked of the worker socket, once, naming no session"
    );
    assert!(printed.contains("Carrying"), "it says so: {printed}");

    for (node, refused) in [
        (Node::Alone, "this process runs in no hold here"),
        (
            Node::Older,
            "took a session's carry of itself through its worker socket, and",
        ),
        (Node::Breaks, "answered neither"),
    ] {
        let home = tempfile::tempdir().expect("a home");
        let (worker, _) = worker_of(home.path(), node);
        let (ran, printed) = read(home.path(), &worker, &carry);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains(refused),
            "it fails saying {refused:?}: {said}"
        );
        assert!(printed.is_empty(), "and prints nothing: {printed}");
    }

    // An orchestrator's carry, and one held in another realm or told
    // none, ask the node's own as they did.
    let ordered = ["carry", quest, "--to", "tern", "--why", why];
    for ran in [
        mycelium(home.path(), &worker, "work", &ordered),
        mycelium(home.path(), &worker, "home", &carry),
        told(home.path(), &worker, None, &carry),
    ] {
        assert!(
            !ran.status.success(),
            "no node's own socket is there: {ran:?}"
        );
    }
    assert_eq!(
        taken(&asked),
        [""; 0],
        "and the worker socket is asked none"
    );
}

// Council 000034 (F10, F27): a run the node answered and that never
// ran, or never ended, ends 255 and says why: the room asked refuses
// a run it wasn't given the quest of after the node here said it
// began, in the words its own end says.
#[test]
fn a_run_asked_of_the_worker_socket_that_never_ran_ends_255_saying_why() {
    let tern = ["run", "--need", "machine=tern", "--", "echo", "hi"];
    let wren = ["run", "--need", "machine=wren", "--", "echo", "hi"];
    for (node, run, why) in [
        (
            Node::Alone,
            tern,
            "mycelium: this process runs in no hold here\n",
        ),
        (
            Node::Whole,
            wren,
            "mycelium: wren runs nothing for skiff: wren keeps no word of the machine that \
             made it that skiff was given QEST-20261106-KP0L6A: no ask of a made machine's \
             lifts that, and that isn't the person's to do by hand: a session that meets this \
             tells its orchestrator, as a finding, that wren keeps no word that skiff was given \
             QEST-20261106-KP0L6A\n",
        ),
        (
            Node::Breaks,
            tern,
            "mycelium: the node hung up before the run ended\n",
        ),
        (
            Node::Older,
            tern,
            "mycelium: the node here was started before it took a run through its worker \
             socket, and a session starts no node: tell your orchestrator, as a finding, \
             that this machine's node runs a build from before it (not an ask of the worker \
             socket: unknown variant `Sessions`, expected one of `Presence`, `Cells`)\n",
        ),
    ] {
        let home = tempfile::tempdir().expect("a home");
        let (worker, _) = worker_of(home.path(), node);
        let (ran, printed) = read(home.path(), &worker, &run);
        assert_eq!(
            (ran.status.code(), printed.as_str()),
            (Some(255), ""),
            "{why}: it never ran, or never ended: {ran:?}"
        );
        assert_eq!(String::from_utf8_lossy(&ran.stderr), why, "and says why");
    }
}

// Council 000034 (F6, F13, F28): only a run that names one machine
// and nothing else but its cores and what it tolerates, asked of the
// realm its process is held in, is a worker machine's session's. Any
// other asks the node's own socket as it did, so a session where the
// person works, told a worker socket too, is answered as before
// while its node is away. Checked beside the session's own run,
// since it holds on the code from before one too.
fn any_other_run_asks_the_nodes_own_socket(home: &Path, worker: &Path, asked: &Mutex<Vec<String>>) {
    for more in [
        &[][..],
        &["--need", "system=linux"],
        &["--need", "machine=tern", "--need", "machine=wren"],
        &["--need", "machine=tern", "--need", "system=linux"],
        &["--need", "machine=tern", "--prefer", "system=linux"],
        &["--need", "machine=tern", "--may-wait"],
        &["--need", "machine=tern", "--lasts", "90m"],
        &["--need", "machine=tern", "--folder", "/"],
    ] {
        let args: Vec<&str> = (["run"].into_iter())
            .chain(more.iter().copied())
            .chain(["--", "true"])
            .collect();
        let (ran, printed) = read(home, worker, &args);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && printed.is_empty() && said.contains("no node answers at"),
            "{more:?} asks the node's own socket, which isn't there: {ran:?}"
        );
    }
    let words = ["run", "--need", "machine=tern", "--", "true"];
    for ran in [
        mycelium(home, worker, "home", &words),
        told(home, worker, None, &words),
    ] {
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains("no node answers at"),
            "one held in another realm, or told none, asks the node's own too: {ran:?}"
        );
    }
    assert_eq!(taken(asked), [""; 0], "and the worker socket is asked none");
}

// A session starts no node, so where its node was started before it took a
// session's share, the refusal names no call: it says the build that node
// wants and who to tell of it. The node's own answer is said back in
// quotes, with no backtick left in it.
#[test]
fn a_sessions_share_asked_of_a_node_started_before_it_took_one_says_who_to_tell() {
    let quest = "QEST-20261210-MADE01";
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker_of(home.path(), Node::Older);
    let (ran, printed) = read(home.path(), &worker, &["share", quest]);
    let said = String::from_utf8_lossy(&ran.stderr);
    let ask = format!(r#">{{"ShareOwn":{{"quest":"{quest}"}}}}"#);
    assert_eq!(taken(&asked), [ask], "asked of the worker socket, once");
    let told = "so nothing is shared, and no ask of a seat's shares a hypha here until this \
        room's node runs a build that does. Starting it on one isn't the person's to do by \
        hand: tell your orchestrator, as a finding, that this room's node runs a build from \
        before a seat's share of a hypha (\"not an ask of the worker socket: unknown variant \
        \\u{60}Sessions\\u{60}";
    assert!(!ran.status.success(), "it fails: {said}");
    assert!(
        said.contains(told),
        "saying who to tell and of what: {said}"
    );
    assert!(!said.contains('`'), "with no backtick, so no call: {said}");
    assert!(printed.is_empty(), "and prints nothing: {printed}");
}
