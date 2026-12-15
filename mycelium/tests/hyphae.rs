//! `mycelium hyphae` as its own process: the quests a node holds listed,
//! one shown and one document of it read, asked of the node's own socket
//! on a machine and of the worker socket a worker's session was told, each
//! printed as JSON just as the node answered it. Stand-ins answer most
//! of it, as the node's own tests say a node does, and one test asks a
//! node the command itself starts, so the two can't drift apart unseen.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

mod process;
mod worker;

/// How long a node has to start, and then to have looked at its store.
const PATIENCE: Duration = Duration::from_secs(60);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A quest two documents are listed of.
const KESTRL: &str = "QEST-20261116-KESTRL";

/// A quest under it, more of whose documents its record counts.
const OSPREY: &str = "QEST-20261117-OSPREY";

/// A plan of the first.
const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

/// What its README says.
const README: &str = "# Kestrels Hover\n\nThey hover, and\tdive.\n";

/// What the second's README says, with what a terminal would follow.
const STEERS: &str = "# Dives\u{1b}[2J\n\u{202e}fast\n";

/// The first quest's record, as a node's index holds it.
fn kestrl() -> Value {
    json!({
        "key": format!("hypha:{KESTRL}"), "kind": "hypha", "id": KESTRL,
        "title": "Kestrels Hover", "status": "active", "priority": "driving",
        "parent": null,
        "documents": [{"name": "README.md", "size": 38}, {"name": PLAN, "size": 4096}],
        "heard": 1_796_000_000_000_u64,
    })
}

/// The second's, whose title holds an escape a terminal would follow.
fn osprey() -> Value {
    json!({
        "key": format!("hypha:{OSPREY}"), "kind": "hypha", "id": OSPREY,
        "title": "Ospreys \u{1b}[2JDive", "status": "paused", "priority": null,
        "parent": KESTRL,
        "documents": [{"name": "README.md", "size": 80}], "more": 2,
        "heard": 1_796_000_000_001_u64,
    })
}

/// A socket at `path` answering each line asked of it as `answer`
/// does, with every line it was asked, a connection's first marked
/// `>`.
fn stand_in(path: &Path, answer: fn(&Value) -> Value) -> Arc<Mutex<Vec<String>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let heard = heard.clone();
            std::thread::spawn(move || answered(answer, stream, &heard));
        }
    });
    asked
}

/// Answers each line asked on `stream`, keeping what was asked.
fn answered(answer: fn(&Value) -> Value, stream: UnixStream, heard: &Mutex<Vec<String>>) {
    let mut writing = stream.try_clone().expect("the socket clones");
    let mut mark = ">";
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let asked: Value = serde_json::from_str(&line).expect("a line of JSON is asked");
        heard
            .lock()
            .expect("what was asked")
            .push(format!("{mark}{asked}"));
        mark = "";
        if writeln!(writing, "{}", answer(&asked)).is_err() {
            break;
        }
    }
}

/// Each line `asked` holds, taken from it.
fn taken(asked: &Mutex<Vec<String>>) -> Vec<String> {
    std::mem::take(&mut *asked.lock().expect("what was asked"))
}

/// A socket at `path` that says `said` to each connection once it has
/// asked a line, and hangs up.
fn saying(path: &Path, said: Vec<u8>) {
    let listener = UnixListener::bind(path).expect("a socket");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut asked = String::new();
            let _ = BufReader::new(&stream).read_line(&mut asked);
            // A reader that stopped short hung up on the rest.
            let _ = stream.write_all(&said);
        }
    });
}

/// What a machine's node answers on its own socket: the daemon
/// interface's hello and its list of the `hypha` kind, and either
/// quest asked by its id: the first's plan kept for a reason no build
/// knows yet, and of the second a README a terminal would follow, a
/// document kept for each reason a build knows, and one it answers
/// nothing of.
fn node(asked: &Value) -> Value {
    if let Some(ask) = asked["ask"].as_str() {
        let id = asked["id"].clone();
        return match (ask, asked["kind"].as_str()) {
            ("hello", _) => json!({
                "id": id, "version": 1, "domain": "node", "state": "answering", "kinds": {},
            }),
            ("list", Some("hypha")) => json!({
                "id": id, "records": [kestrl(), osprey()], "took": 0,
            }),
            _ => json!({"id": id, "error": {"message": "no such kind"}}),
        };
    }
    let named = asked.get("Hypha").unwrap_or(&asked["HyphaPiece"]);
    let (record, readme) = match named["quest"].as_str() {
        Some(KESTRL) => (kestrl(), README),
        Some(OSPREY) => (osprey(), STEERS),
        _ => return json!({"Err": "this machine holds no such quest"}),
    };
    let document = match named["document"].as_str() {
        None | Some("plans/unsaid.md") => {
            return json!({"Ok": {"Hypha": {"record": record}}});
        }
        Some("README.md") => json!({"Said": readme}),
        Some("plans/token.md") => json!({"Kept": "Token"}),
        Some("plans/long.md") => json!({"Kept": "Long"}),
        Some(_) => json!({"Kept": "Elsewhere"}),
    };
    json!({"Ok": {"Hypha": {"record": record, "document": document}}})
}

/// What a worker's node answers on its worker socket: a page of one
/// record with three more to come, the second quest after the first,
/// the first quest's record and README, and its plan kept home.
fn worker(asked: &Value) -> Value {
    let Some(named) = asked.get("Hyphae") else {
        return json!({"Err": "not an ask of the worker socket: no read of its quests"});
    };
    let Some(quest) = named["quest"].as_str() else {
        let (records, more) = match named["after"].as_str() {
            None => (vec![kestrl()], 3),
            Some(KESTRL) => (vec![osprey()], 0),
            Some(_) => {
                return json!({
                    "Err": "the quests here are still being read; ask again",
                });
            }
        };
        return json!({"Ok": {"Hyphae": {"records": records, "more": more}}});
    };
    if quest != KESTRL {
        return json!({"Err": "this machine holds no such quest"});
    }
    let document = match named["document"].as_str() {
        None => return json!({"Ok": {"Hypha": {"record": kestrl()}}}),
        Some("README.md") => json!({"Said": README}),
        Some(_) => json!({"Kept": "Home"}),
    };
    json!({"Ok": {"Hypha": {"record": kestrl(), "document": document}}})
}

/// What `mycelium hyphae` and `words` did, asked of the node's socket
/// at `socket` by name, with what it printed.
fn on_a_machine(home: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .arg("hyphae")
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env_remove("AGENTS_RUNTIME_DIR")
        // No worker socket of the session running the tests, as one on
        // a worker is told.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// What `mycelium hyphae` and `words` did as a worker's process, told
/// the worker socket at `socket`, with what it printed.
fn on_a_worker_machine(home: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let mut args = vec!["hyphae"];
    args.extend(words);
    let ran = worker::on_worker(home, socket, "work", &args, "");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// The one line of JSON `printed` is.
fn line(printed: &str) -> Value {
    assert_eq!(printed.lines().count(), 1, "one line is printed: {printed}");
    serde_json::from_str(printed).expect("a line of JSON")
}

/// A home with a socket's path in it.
fn home() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("stand-in.sock");
    (home, socket)
}

// Hyphae step 2 (BRIF-20261201-KW38WA), 5 December 2026: a node held
// each quest's record since #902 and nothing but a session's own code
// could read one. KP0L6A 06cecc13: the word reads what the node already
// answers, with no second reading of the store.
#[test]
fn a_machine_lists_the_quests_its_node_holds() {
    let (home, socket) = home();
    let asked = stand_in(&socket, node);

    let (ran, printed) = on_a_machine(home.path(), &socket, &["list", "-o", "json"]);
    assert!(ran.status.success(), "it lists them: {ran:?}");
    assert_eq!(
        line(&printed),
        json!({"records": [kestrl(), osprey()], "more": 0}),
        "each record as the node holds it, in one page"
    );
    let heard = taken(&asked);
    assert!(
        heard.iter().any(|line| line.contains(r#""kind":"hypha""#)),
        "the node's own records of the kind are listed: {heard:?}"
    );

    let (ran, printed) = on_a_machine(home.path(), &socket, &["list"]);
    assert!(ran.status.success(), "it lists them for a person: {ran:?}");
    let rows: Vec<&str> = printed.lines().collect();
    assert_eq!(rows.len(), 2, "a row a quest: {printed}");
    for said in [KESTRL, "active", "driving", "Kestrels Hover"] {
        assert!(rows[0].contains(said), "the first says {said}: {printed}");
    }
    for said in [OSPREY, "paused", "Ospreys \\u{1b}[2JDive"] {
        assert!(rows[1].contains(said), "the second says {said}: {printed}");
    }
    assert!(
        !printed.contains('\u{1b}'),
        "a title's escape reaches no terminal: {printed:?}"
    );

    let (ran, printed) = on_a_machine(home.path(), &socket, &["list", "--after", KESTRL, "--json"]);
    assert!(ran.status.success(), "it lists those after one: {ran:?}");
    assert_eq!(
        line(&printed),
        json!({"records": [osprey()], "more": 0}),
        "only the quests after the one named"
    );
}

#[test]
fn a_machine_shows_a_quest_and_a_document_as_its_node_answers() {
    let (home, socket) = home();
    let asked = stand_in(&socket, node);

    let (ran, printed) = on_a_machine(home.path(), &socket, &["show", KESTRL, "-o", "json"]);
    assert!(ran.status.success(), "it shows the quest: {ran:?}");
    assert_eq!(
        line(&printed),
        json!({"record": kestrl()}),
        "the node's answer, and no document where none was asked"
    );
    assert_eq!(
        taken(&asked),
        [format!(">{}", json!({"Hypha": {"quest": KESTRL}}))],
        "the node is asked the quest alone, and nothing else"
    );

    let (ran, printed) = on_a_machine(home.path(), &socket, &["show", KESTRL]);
    assert!(ran.status.success(), "it shows the quest: {ran:?}");
    for said in [
        KESTRL,
        "Kestrels Hover",
        "active",
        "driving",
        "README.md",
        "38",
        PLAN,
        "4096",
    ] {
        assert!(printed.contains(said), "a person is told {said}: {printed}");
    }

    let (ran, printed) = on_a_machine(home.path(), &socket, &["show", KESTRL, "README.md"]);
    assert!(ran.status.success(), "it reads the document: {ran:?}");
    assert_eq!(printed, README, "the document, whole and nothing else");

    // A reason this build doesn't know is printed as the node said it.
    let (ran, printed) = on_a_machine(home.path(), &socket, &["show", KESTRL, PLAN, "--json"]);
    assert!(ran.status.success(), "the node answered: {ran:?}");
    assert_eq!(
        line(&printed),
        json!({"record": kestrl(), "document": {"Kept": "Elsewhere"}}),
        "the node's answer unchanged"
    );
    let (ran, printed) = on_a_machine(home.path(), &socket, &["show", KESTRL, PLAN]);
    assert!(!ran.status.success(), "a document kept isn't read: {ran:?}");
    assert_eq!(printed, "", "and nothing is printed as the document");
    let told = String::from_utf8_lossy(&ran.stderr);
    assert!(
        told.contains(PLAN) && told.contains("Elsewhere"),
        "a person is told which and the node's word for why: {told}"
    );
}

#[test]
fn a_machine_reads_quests_through_the_worker_socket_it_was_told() {
    let (home, socket) = home();
    let asked = stand_in(&socket, worker);

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["list", "-o", "json"]);
    assert!(ran.status.success(), "it lists them: {ran:?}");
    assert_eq!(
        line(&printed),
        json!({"records": [kestrl()], "more": 3}),
        "the page as the node answered it"
    );
    assert_eq!(
        taken(&asked),
        [format!(">{}", json!({"Hyphae": {}}))],
        "a connection's first and only ask"
    );

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["list"]);
    assert!(ran.status.success(), "it lists them for a person: {ran:?}");
    assert!(
        printed.contains("3 more") && printed.contains(&format!("--after {KESTRL}")),
        "a person is told how many more and how to ask on: {printed}"
    );
    taken(&asked);

    let (ran, printed) = on_a_worker_machine(
        home.path(),
        &socket,
        &["list", "--after", KESTRL, "-o", "json"],
    );
    assert!(ran.status.success(), "it lists the next page: {ran:?}");
    assert_eq!(line(&printed), json!({"records": [osprey()], "more": 0}));
    assert_eq!(
        taken(&asked),
        [format!(">{}", json!({"Hyphae": {"after": KESTRL}}))],
        "the next page is asked from after the last"
    );

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["show", KESTRL, "--json"]);
    assert!(ran.status.success(), "it shows the quest: {ran:?}");
    assert_eq!(line(&printed), json!({"record": kestrl()}));
    assert_eq!(
        taken(&asked),
        [format!(">{}", json!({"Hyphae": {"quest": KESTRL}}))],
        "the quest is asked alone"
    );

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["show", KESTRL, "README.md"]);
    assert!(ran.status.success(), "it reads the document: {ran:?}");
    assert_eq!(printed, README, "the document, whole and nothing else");
    assert_eq!(
        taken(&asked),
        [format!(
            ">{}",
            json!({"Hyphae": {"quest": KESTRL, "document": "README.md"}})
        )],
        "the document is asked by its name"
    );
}

/// What a worker's node answers where it holds the first quest and
/// read the second from tern, a worker beside it: its index's page
/// with the second listed as read elsewhere, and the second and its
/// README said as read from tern. The machine's name holds what a
/// terminal would follow, as no mesh name does, to be seen escaped.
fn worker_that_read(asked: &Value) -> Value {
    let Some(named) = asked.get("Hyphae") else {
        return json!({"Err": "not an ask of the worker socket: no read of its quests"});
    };
    let from = "tern\u{1b}[2J";
    match (named["quest"].as_str(), named["document"].as_str()) {
        (None, _) => {
            let read = json!({"from": from, "record": osprey()});
            json!({"Ok": {"Hyphae": {"records": [kestrl()], "more": 0, "elsewhere": [read]}}})
        }
        (Some(OSPREY), None) => json!({"Ok": {"Hypha": {"record": osprey(), "from": from}}}),
        (Some(OSPREY), Some(_)) => {
            let document = json!({"Said": README});
            json!({"Ok": {"Hypha": {"record": osprey(), "document": document, "from": from}}})
        }
        (Some(_), _) => json!({"Err": "this machine holds no such quest"}),
    }
}

// KP0L6A 42c233e0 (5 December 2026), on Joel's "a mycelial network
// that is self supporting and growing": "say in `hyphae list` on a
// room which machine each quest it doesn't hold was heard of from."
// A room's node says so on its worker socket since #1150, and the
// command drew none of it: a person was shown a sibling's copy of a
// quest exactly as the copy of the machine that made the room (our
// councils 000059 and 000065).
#[test]
fn a_person_on_a_worker_machine_is_told_which_machine_a_quest_it_doesnt_hold_was_read_from() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, worker_that_read);

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["list"]);
    assert!(ran.status.success(), "it lists them: {ran:?}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines,
        [
            &format!("{KESTRL}  active  driving  Kestrels Hover"),
            "Read from other machines, each as it was last read:",
            &format!("tern\\u{{1b}}[2J  {OSPREY}  paused  -  Ospreys \\u{{1b}}[2JDive"),
        ],
        "what the node holds, then each quest read elsewhere with its machine, escaped"
    );

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["show", OSPREY]);
    assert!(ran.status.success(), "it shows the quest: {ran:?}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines,
        [
            "read from tern\\u{1b}[2J",
            &format!("{OSPREY}  Ospreys \\u{{1b}}[2JDive"),
            &format!("status paused  parent {KESTRL}"),
            "README.md  80 bytes",
            "and 2 more documents",
        ],
        "a quest another machine answered says whose copy it is"
    );

    // A document is printed whole and nothing else, so whose copy
    // it is goes where no pipe of the document takes it.
    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["show", OSPREY, "README.md"]);
    assert!(ran.status.success(), "it reads the document: {ran:?}");
    assert_eq!(printed, README, "the document, whole and nothing else");
    let told = String::from_utf8_lossy(&ran.stderr);
    assert!(
        told.contains("read from tern\\u{1b}[2J") && !told.contains('\u{1b}'),
        "and stderr says which machine it was read from: {told:?}"
    );
}

#[test]
fn a_refusal_and_a_document_kept_home_are_said_and_fail() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, worker);

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["list", "--after", OSPREY]);
    assert!(!ran.status.success(), "a refusal fails: {ran:?}");
    assert_eq!(printed, "", "and prints nothing");
    let told = String::from_utf8_lossy(&ran.stderr);
    assert!(
        told.contains("the quests here are still being read; ask again"),
        "in the node's own words: {ran:?}"
    );
    assert!(
        !told.contains("restart"),
        "and a refusal is no older node's: {told}"
    );

    let (ran, _) = on_a_worker_machine(home.path(), &socket, &["show", OSPREY, "-o", "json"]);
    assert!(!ran.status.success(), "a quest not held fails: {ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("this machine holds no such quest"),
        "in the node's own words: {ran:?}"
    );

    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["show", KESTRL, PLAN]);
    assert!(!ran.status.success(), "a document kept home isn't read");
    assert_eq!(printed, "", "and nothing is printed as the document");
    let told = String::from_utf8_lossy(&ran.stderr);
    assert!(
        told.contains(PLAN) && told.contains("keep its documents home"),
        "a person is told which and why: {told}"
    );

    let (ran, printed) =
        on_a_worker_machine(home.path(), &socket, &["show", KESTRL, PLAN, "--json"]);
    assert!(ran.status.success(), "asked as JSON, the node answered");
    assert_eq!(
        line(&printed),
        json!({"record": kestrl(), "document": {"Kept": "Home"}}),
        "and its answer is printed unchanged"
    );
}

/// What a person is told where `ran` failed as a command does that
/// said why: its exit is one, as a panic's isn't, and it printed
/// nothing.
fn told(ran: &Output) -> String {
    let told = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(ran.status.code(), Some(1), "it fails in words: {told}");
    assert!(ran.stdout.is_empty(), "and prints nothing: {ran:?}");
    told
}

// The word's own round (F1, F11, F38): a line that was JSON and no
// object panicked the command, one cut short read as no JSON, and
// nothing held what a person is told of a node that answers wrongly.
#[test]
fn an_answer_that_is_none_fails_in_words() {
    let home = tempfile::tempdir().expect("a home");
    let long = vec![b'x'; 4 * 1024 * 1024 + 2];
    let older = br#"{"Err": "not an ask of the worker socket: unknown variant `Hyphae`"}"#;
    let cases: [(&[u8], &str); 9] = [
        (b"[]\n", "as none is answered"),
        (b"\"busy\"\n", "as none is answered"),
        (b"7\n", "as none is answered"),
        (b"{\"Ok\": {\"Sessions\": []}}\n", "as none is answered"),
        (b"no JSON\n", "answered no JSON"),
        (b"", "hung up before it answered"),
        (b"{\"Ok\": {\"Hyphae\": {\"records\": [", "hung up part way"),
        (&long, "which is more than any page or document"),
        (older, "worker socket, and a session starts no node"),
    ];
    for (at, (said, why)) in cases.iter().enumerate() {
        let socket = home.path().join(format!("{at}.sock"));
        let mut said = said.to_vec();
        if at == 8 {
            said.push(b'\n');
        }
        saying(&socket, said);
        let (ran, _) = on_a_worker_machine(home.path(), &socket, &["list", "-o", "json"]);
        let told = told(&ran);
        assert!(told.contains(why), "case {at} is told {why}: {told}");
    }

    // A machine's older node knows no such request, and says so as
    // its own socket does.
    let socket = home.path().join("older.sock");
    let older = br#"{"Err": "not a request: unknown variant `Hypha`, expected `Send`"}"#;
    saying(&socket, [&older[..], b"\n"].concat());
    let (ran, _) = on_a_machine(home.path(), &socket, &["show", KESTRL]);
    let told = told(&ran);
    assert!(
        told.contains("restart it") && !told.contains("worker socket"),
        "a machine's older node is said to be one, and no room's: {told}"
    );
    // Its list is the daemon interface's, and fails as the node's too.
    let (ran, _) = on_a_machine(home.path(), &socket, &["list"]);
    let unlisted = format!("the node at {} didn't list its quests", socket.display());
    assert!(
        self::told(&ran).contains(&unlisted),
        "which node, and what of it: {ran:?}"
    );

    // A page whose last record's id is no quest's says how many more
    // and no command to run, since a person would run what it named.
    let socket = home.path().join("no-id.sock");
    let page = br#"{"Ok": {"Hyphae": {"records": [{"id": "x; echo steered"}], "more": 2}}}"#;
    saying(&socket, [&page[..], b"\n"].concat());
    let (ran, printed) = on_a_worker_machine(home.path(), &socket, &["list"]);
    assert!(ran.status.success(), "the page is listed: {ran:?}");
    assert!(
        printed.ends_with("\n2 more\n") && !printed.contains("--after"),
        "how many more, and nothing to run: {printed}"
    );
}

// The word's own round (F3, F17, F21, F30): only the first quest was
// shown to a person, so nothing held that a record's words are
// escaped, that its parent and what it holds more of are said, that a
// document goes into a pipe whole, or what is said of one kept for a
// known reason.
#[test]
fn a_person_is_shown_a_quest_with_nothing_that_steers() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, node);

    let (ran, printed) = on_a_machine(home.path(), &socket, &["show", OSPREY]);
    assert!(ran.status.success(), "it shows the quest: {ran:?}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines,
        [
            &format!("{OSPREY}  Ospreys \\u{{1b}}[2JDive"),
            &format!("status paused  parent {KESTRL}"),
            "README.md  80 bytes",
            "and 2 more documents",
        ],
        "its title escaped, what it says and no priority it doesn't"
    );

    let (ran, _) = on_a_machine(home.path(), &socket, &["show", OSPREY, "README.md"]);
    assert!(ran.status.success(), "it reads the document: {ran:?}");
    assert_eq!(
        ran.stdout,
        STEERS.as_bytes(),
        "into a pipe a document is whole, each byte as it was written"
    );

    for (name, why) in [
        ("plans/token.md", "it holds something shaped like a token"),
        ("plans/long.md", "it is longer than an answer may be"),
        ("plans/unsaid.md", "and nothing of plans/unsaid.md"),
        ("plans/a\u{1b}[2Jb.md", "plans/a\\u{1b}[2Jb.md of"),
    ] {
        let (ran, _) = on_a_machine(home.path(), &socket, &["show", OSPREY, name]);
        let told = told(&ran);
        assert!(told.contains(why), "{name:?} is told {why}: {told}");
        assert!(!told.contains('\u{1b}'), "and nothing steers: {told:?}");
    }
}

// The word's own round (F7, F37): a machine listed from after any
// word at all, where a room's node refuses what is no quest's id, and
// said the node lists no quest where it lists none after the one named.
#[test]
fn a_machine_lists_from_after_a_quests_id_as_a_worker_machine_does() {
    let (home, socket) = home();
    let asked = stand_in(&socket, node);

    let (ran, _) = on_a_machine(home.path(), &socket, &["list", "--after", "../x"]);
    let told = told(&ran);
    assert!(
        told.contains("the index is listed from after a quest's id"),
        "in the words a room's node refuses it in: {told}"
    );
    assert_eq!(taken(&asked), [""; 0], "and the node is asked nothing");

    let (ran, printed) = on_a_machine(home.path(), &socket, &["list", "--after", OSPREY]);
    assert!(ran.status.success(), "none after the last is no failure");
    assert_eq!(
        printed,
        format!("The node lists no quest after {OSPREY}.\n"),
        "and is said as none after it, not as none at all"
    );
}

// The word's own round (F15): nothing held that the word is one that
// asks a worker socket, so a session held in another realm than it
// asked was told nothing of the socket it was told.
#[test]
fn a_session_held_in_another_realm_is_told_its_worker_socket_wasnt_asked() {
    let (home, socket) = home();
    let asked = stand_in(&socket, worker);
    let ran = worker::on_worker(home.path(), &socket, "home", &["hyphae", "list"], "");
    let told = told(&ran);
    let unasked = format!("the worker socket at {} wasn't asked", socket.display());
    assert!(
        told.contains("no node answers at") && told.contains(&unasked),
        "no node of the realm asked, and why its own wasn't: {told}"
    );
    assert_eq!(taken(&asked), [""; 0], "which was asked nothing");

    // Nor is it asked where a socket is named, in its own realm too:
    // the socket named is, as a node's own.
    let own = home.path().join("named.sock");
    let named = stand_in(&own, node);
    let at = own.to_string_lossy();
    let words = ["--socket", &*at, "hyphae", "show", KESTRL, "--json"];
    let ran = worker::on_worker(home.path(), &socket, "work", &words, "");
    assert!(ran.status.success(), "the socket named answers: {ran:?}");
    assert_eq!(
        (taken(&named), taken(&asked)),
        (
            vec![format!(">{}", json!({"Hypha": {"quest": KESTRL}}))],
            vec![]
        ),
        "the socket named is asked as a node's own, and the worker socket nothing"
    );
}

/// What `mycelium hyphae` and `words` did, asked of the node whose
/// folders are under `home`, with what it printed.
fn of_its_node(home: &Path, words: &[&str]) -> (Output, String) {
    let mut args = vec!["hyphae"];
    args.extend(words);
    let ran = process::mycelium(home, &args)
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

// The stand-ins answer as this repository's tests of a node say one
// does. Asked of a node itself, the word reads its store's quest
// through it: the record the node indexed and the document it sends.
#[test]
fn a_node_the_command_starts_answers_the_word_itself() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let quest = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(KESTRL);
    fs::create_dir_all(quest.join("plans")).expect("the quest's folders are made");
    let readme = "---\nstatus: active\npriority: driving\n---\n\n# Kestrels Hover\n";
    fs::write(quest.join("README.md"), readme).expect("its README is written");
    fs::write(quest.join(PLAN), "# Hovers\n\nInto the wind.\n").expect("its plan is written");
    let _node = Running(
        process::mycelium(home, &["node", "--machine", "kestrel"])
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    process::made(&home.join("r"), &socket, PATIENCE);

    // The node looks at its store as it is first asked and waits five
    // seconds on that look, past which it lists what it held before,
    // which is nothing: so on a machine too busy to look in five it
    // is asked until that look has ended.
    let deadline = Instant::now() + PATIENCE;
    let page = loop {
        let (listed, printed) = of_its_node(home, &["list", "-o", "json"]);
        let listed = listed.status.success();
        let page = if listed { line(&printed) } else { Value::Null };
        if page["records"]
            .as_array()
            .is_some_and(|held| !held.is_empty())
        {
            break page;
        }
        assert!(
            Instant::now() < deadline,
            "the node never listed its quest: {printed}"
        );
        std::thread::sleep(Duration::from_millis(250));
    };
    let record = &page["records"][0];
    assert_eq!(
        (&page["more"], page["records"].as_array().map(Vec::len)),
        (&json!(0), Some(1)),
        "one page of the one quest: {page}"
    );
    assert_eq!(
        json!([
            record["id"],
            record["title"],
            record["status"],
            record["priority"]
        ]),
        json!([KESTRL, "Kestrels Hover", "active", "driving"]),
        "the record as the node indexed it: {record}"
    );
    let names: Vec<&Value> = record["documents"]
        .as_array()
        .map(|documents| documents.iter().map(|named| &named["name"]).collect())
        .unwrap_or_default();
    assert_eq!(names, ["README.md", PLAN], "each document it names");

    let (shown, printed) = of_its_node(home, &["show", KESTRL, "-o", "json"]);
    assert!(shown.status.success(), "the node shows its quest");
    let answer = line(&printed);
    assert_eq!(
        (&answer["record"]["id"], answer.get("document")),
        (&json!(KESTRL), None),
        "its record, and no document where none was asked: {answer}"
    );

    let (read, printed) = of_its_node(home, &["show", KESTRL, PLAN]);
    assert!(read.status.success(), "the node sends its plan");
    assert_eq!(printed, "# Hovers\n\nInto the wind.\n", "whole");

    let (held, _) = of_its_node(home, &["show", OSPREY]);
    let told = told(&held);
    assert!(
        told.contains("no such quest"),
        "a quest the node doesn't hold fails as one it doesn't hold: {told}"
    );
}
