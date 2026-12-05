//! `mycelium hyphae` as its own process: the quests a node holds listed,
//! one shown and one document of it read, asked of the node's own socket
//! on a machine and of the worker socket a room's session was told, each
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
mod room;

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

/// What a machine's node answers on its own socket: the daemon
/// interface's hello and its list of the `hypha` kind, and one quest
/// asked by its id, whose plan it keeps for a reason no build knows yet.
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
    let named = &asked["Hypha"];
    if named["quest"] != KESTRL {
        return json!({"Err": "this machine holds no such quest"});
    }
    let document = match named["document"].as_str() {
        None => return json!({"Ok": {"Hypha": {"record": kestrl()}}}),
        Some("README.md") => json!({"Said": README}),
        Some(_) => json!({"Kept": "Elsewhere"}),
    };
    json!({"Ok": {"Hypha": {"record": kestrl(), "document": document}}})
}

/// What a room's node answers on its worker socket: a page of one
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
        // a room is told.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// What `mycelium hyphae` and `words` did as a room's process, told
/// the worker socket at `socket`, with what it printed.
fn on_a_room(home: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let mut args = vec!["hyphae"];
    args.extend(words);
    let ran = room::roomed(home, socket, "work", &args, "");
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
fn a_room_reads_quests_through_the_worker_socket_it_was_told() {
    let (home, socket) = home();
    let asked = stand_in(&socket, worker);

    let (ran, printed) = on_a_room(home.path(), &socket, &["list", "-o", "json"]);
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

    let (ran, printed) = on_a_room(home.path(), &socket, &["list"]);
    assert!(ran.status.success(), "it lists them for a person: {ran:?}");
    assert!(
        printed.contains("3 more") && printed.contains(&format!("--after {KESTRL}")),
        "a person is told how many more and how to ask on: {printed}"
    );
    taken(&asked);

    let (ran, printed) = on_a_room(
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

    let (ran, printed) = on_a_room(home.path(), &socket, &["show", KESTRL, "--json"]);
    assert!(ran.status.success(), "it shows the quest: {ran:?}");
    assert_eq!(line(&printed), json!({"record": kestrl()}));
    assert_eq!(
        taken(&asked),
        [format!(">{}", json!({"Hyphae": {"quest": KESTRL}}))],
        "the quest is asked alone"
    );

    let (ran, printed) = on_a_room(home.path(), &socket, &["show", KESTRL, "README.md"]);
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

#[test]
fn a_refusal_and_a_document_kept_home_are_said_and_fail() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, worker);

    let (ran, printed) = on_a_room(home.path(), &socket, &["list", "--after", OSPREY]);
    assert!(!ran.status.success(), "a refusal fails: {ran:?}");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("the quests here are still being read; ask again"),
        "in the node's own words: {ran:?}"
    );

    let (ran, _) = on_a_room(home.path(), &socket, &["show", OSPREY, "-o", "json"]);
    assert!(!ran.status.success(), "a quest not held fails: {ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("this machine holds no such quest"),
        "in the node's own words: {ran:?}"
    );

    let (ran, printed) = on_a_room(home.path(), &socket, &["show", KESTRL, PLAN]);
    assert!(!ran.status.success(), "a document kept home isn't read");
    assert_eq!(printed, "", "and nothing is printed as the document");
    let told = String::from_utf8_lossy(&ran.stderr);
    assert!(
        told.contains(PLAN) && told.contains("keep its documents home"),
        "a person is told which and why: {told}"
    );

    let (ran, printed) = on_a_room(home.path(), &socket, &["show", KESTRL, PLAN, "--json"]);
    assert!(ran.status.success(), "asked as JSON, the node answered");
    assert_eq!(
        line(&printed),
        json!({"record": kestrl(), "document": {"Kept": "Home"}}),
        "and its answer is printed unchanged"
    );
}

/// What `mycelium hyphae` and `words` printed, asked of the node whose
/// folders are under `home`, and whether it succeeded.
fn of_its_node(home: &Path, words: &[&str]) -> (bool, String) {
    let mut args = vec!["hyphae"];
    args.extend(words);
    let ran = process::mycelium(home, &args)
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran.status.success(), printed)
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

    // The node looks at its store as it is first asked, so it is asked
    // until that look has ended.
    let deadline = Instant::now() + PATIENCE;
    let page = loop {
        let (listed, printed) = of_its_node(home, &["list", "-o", "json"]);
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
    assert!(shown, "the node shows its quest");
    let answer = line(&printed);
    assert_eq!(
        (&answer["record"]["id"], answer.get("document")),
        (&json!(KESTRL), None),
        "its record, and no document where none was asked: {answer}"
    );

    let (read, printed) = of_its_node(home, &["show", KESTRL, PLAN]);
    assert!(read, "the node sends its plan");
    assert_eq!(printed, "# Hovers\n\nInto the wind.\n", "whole");

    let (held, printed) = of_its_node(home, &["show", OSPREY]);
    assert!(!held, "a quest the node doesn't hold fails");
    assert_eq!(printed, "", "and prints nothing");
}
