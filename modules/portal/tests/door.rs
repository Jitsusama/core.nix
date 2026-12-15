//! The portal's door as his launcher uses it: the command itself,
//! asked by `--to` to have a portal that runs show a cell, against a
//! door the test stands in for, and then against a portal run on a
//! pseudo-terminal with a node standing in. That portal's own
//! socket is asked too, by processes standing in for his press and
//! for a pi session's command (../daemon-client's asker.rs).

#[path = "support/kept.rs"]
mod kept;
mod support;
#[path = "door/waited.rs"]
mod waited;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixDatagram, UnixListener};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use daemon_client::asker::{self, A_SESSION_S, Asker, Whose};
use portal::cell::{Joined, Size};
use portal::frame::Frame;
use serde_json::{Value, json};
use support::{Folder, cell, start};
use test_pace::Timed;

const PORTAL: &str = env!("CARGO_BIN_EXE_portal");
/// How long an idle host may take over the whole of one case.
const PATIENCE: Duration = Duration::from_secs(20);

/// An asker standing in, a process of its own, since the window
/// reads who asks a show and a session runs these cases too: as a
/// case of its own it does nothing.
#[test]
#[ignore = "an asker standing in, run only as a case starts it"]
fn an_asker_standing_in() {
    asker::stands_in();
}

/// Runs the portal's line `words` as his launcher does, with no
/// terminal and `runtime` the login's runtime folder, a session's
/// name set where one is given; its process, its code and what it
/// said.
fn asks(runtime: &Path, words: &[&str], set: Option<&str>) -> (u32, Option<i32>, String) {
    let mut portal = Command::new(PORTAL);
    portal.args(words).env("NO_COLOR", "1");
    portal
        .env("XDG_RUNTIME_DIR", runtime)
        .env_remove("AGENTS_RUNTIME_DIR");
    for carried in A_SESSION_S {
        portal.env_remove(carried);
    }
    portal.envs(set.map(|mark| (mark, "1")));
    portal
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let running = portal.spawn().expect("the portal runs");
    let process = running.id();
    let ran = running.wait_with_output().expect("the portal ends");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (process, ran.status.code(), said)
}

#[test]
fn its_line_asks_the_door_of_the_process_named_and_ends_as_that_door_answers() {
    let home = Folder::new();
    let doors = home.0.join("portal/door");
    std::fs::create_dir_all(&doors).expect("a folder for the door");
    let door = UnixListener::bind(doors.join("4242")).expect("a door to stand in at");
    // A door that shows what it is asked first and refuses the next,
    // and says what each caller's line was.
    let answering = std::thread::spawn(move || {
        let answers = ["shown\n", "refused: it holds no cell at NOPE01\n"];
        let heard = |answer: &str| {
            let (caller, _) = door.accept().expect("a caller");
            let mut line = String::new();
            let mut lines = BufReader::new(&caller);
            lines.read_line(&mut line).expect("its line");
            (&caller)
                .write_all(answer.as_bytes())
                .expect("it is answered");
            line
        };
        answers.map(heard)
    });
    let (_, code, said) = asks(&home.0, &["--to", "4242", "GATE01"], None);
    assert_eq!(code, Some(0), "a cell shown ended otherwise: {said}");
    assert_eq!(said, "", "a cell shown said something");
    let (_, code, said) = asks(&home.0, &["--to", "4242", "NOPE01"], None);
    assert_eq!(code, Some(77), "a cell refused ended otherwise: {said}");
    let why = "it holds no cell at NOPE01";
    assert!(said.contains(why), "a cell refused said: {said}");
    let lines = answering.join().expect("the door answered both");
    assert_eq!(
        lines,
        ["show GATE01\n", "show NOPE01\n"],
        "what it was asked"
    );
    // No portal of another process has a door there.
    let (_, code, said) = asks(&home.0, &["--to", "4243", "GATE01"], None);
    assert_eq!(code, Some(69), "no door ended otherwise: {said}");
    assert!(
        said.contains("no portal of process 4243 answered"),
        "{said}"
    );
    // A command a pi session ran moves no window of his, though a
    // door is there, and a line that names no one address asks none.
    for mark in A_SESSION_S {
        let (_, code, said) = asks(&home.0, &["--to", "4243", "GATE01"], Some(mark));
        assert_eq!(code, Some(64), "{mark} ended otherwise: {said}");
        assert!(said.contains(mark), "{mark} said: {said}");
    }
    let (_, code, said) = asks(&home.0, &["--to", "4242"], None);
    assert_eq!(code, Some(64), "no cell named ended otherwise: {said}");
    assert!(
        said.contains("one cell's address"),
        "no cell named said: {said}"
    );
}

#[test]
fn its_line_tells_a_door_whose_window_said_nothing_from_no_door_at_all() {
    let home = Folder::new();
    let doors = home.0.join("portal/door");
    std::fs::create_dir_all(&doors).expect("a folder for the door");
    let door = UnixListener::bind(doors.join("4242")).expect("a door to stand in at");
    // A door whose window is too slow to say what came of the ask.
    let slow = "unanswered: its window didn't answer in time\n";
    let answering = std::thread::spawn(move || {
        let (caller, _) = door.accept().expect("a caller");
        let mut line = String::new();
        let mut lines = BufReader::new(&caller);
        lines.read_line(&mut line).expect("its line");
        (&caller)
            .write_all(slow.as_bytes())
            .expect("it is answered");
        line
    });
    let (_, code, said) = asks(&home.0, &["--to", "4242", "GATE01"], None);
    assert_eq!(code, Some(69), "a slow window ended otherwise: {said}");
    let unsaid = "the portal of process 4242 didn't say whether it shows GATE01";
    assert!(said.contains(unsaid), "a slow window said: {said}");
    let why = "its window didn't answer in time";
    assert!(said.contains(why), "a slow window's why: {said}");
    let none = "no portal of process 4242 answered";
    assert!(!said.contains(none), "a door that answered said: {said}");
    let line = answering.join().expect("the door answered");
    assert_eq!(line, "show GATE01\n", "what it was asked");
    // An address past 64 letters names no one cell, so no door is
    // asked: none is at this number, and it isn't said as silent.
    let long = "a".repeat(65);
    let (_, code, said) = asks(&home.0, &["--to", "4243", &long], None);
    assert_eq!(code, Some(64), "65 letters ended otherwise: {said}");
    let takes = "--to takes one cell's address of at most 64 letters";
    assert!(said.contains(takes), "65 letters said: {said}");
}

/// Starts `portal GATE01` on a pseudo-terminal, in `home` and against
/// the node at `socket`, with what it says of itself sent to the
/// socket `journal` under its runtime folder, as Joel runs it.
fn started(home: &Folder, socket: &Path) -> Joined {
    begun(home, socket, &[])
}

/// Starts it as [`started`] does, `with` these options before the
/// cell it names.
fn begun(home: &Folder, socket: &Path, with: &[&str]) -> Joined {
    begun_carrying(home, socket, with, None)
}

/// Starts it as [`begun`] does, its own process carrying the name
/// `mark` of a session's where one is given, as a portal a
/// session's command began does.
fn begun_carrying(home: &Folder, socket: &Path, with: &[&str], mark: Option<&str>) -> Joined {
    let runtime = home.0.join("run");
    let tools = home.0.join("bin");
    std::fs::create_dir(&tools).expect("a folder for the stand-ins");
    // Neither the desktop's shell nor a mycelium this machine has is
    // reached by a portal a test runs. A shell writes each, so the
    // file is never open for writing here as the portal starts.
    let written = Command::new("sh")
        .arg("-c")
        .arg("for name in qs mycelium; do printf '#!/bin/sh\\n' > \"$1/$name\"; done; chmod 755 \"$1\"/*")
        .arg("sh")
        .arg(&tools)
        .status()
        .expect("a shell to write the stand-ins");
    assert!(written.success(), "the stand-ins weren't written");
    let path = std::env::var("PATH").expect("a path to find a shell on");
    let mut words: Vec<String> = [
        "env",
        "-u",
        A_SESSION_S[0],
        "-u",
        A_SESSION_S[1],
        "-u",
        A_SESSION_S[2],
        "-u",
        "KITTY_WINDOW_ID",
        &format!("HOME={}", home.0.display()),
        &format!("PATH={}:{path}", tools.display()),
        "XDG_CONFIG_HOME=",
        "XDG_STATE_HOME=",
        "AGENTS_RUNTIME_DIR=",
        &format!("XDG_RUNTIME_DIR={}", runtime.display()),
        &format!("PORTAL_JOURNAL={}", runtime.join("journal").display()),
        &format!("KITTY_LISTEN_ON=unix:{}", runtime.join("kitty").display()),
        "TERM=xterm-kitty",
        "KITTY_PID=4100",
        PORTAL,
        "--socket",
        &socket.display().to_string(),
    ]
    .into_iter()
    .chain(with.iter().copied())
    .chain(["GATE01"])
    .map(str::to_owned)
    .collect();
    // Set after each of a session's names is taken off, and before
    // the program is named.
    let set = words.iter().position(|word| word.starts_with("HOME="));
    if let (Some(mark), Some(set)) = (mark, set) {
        words.insert(set, format!("{mark}=1"));
    }
    let size = Size {
        columns: 80,
        rows: 25,
        square: (0, 0),
    };
    Joined::start(&words, size, |_| {}).expect("the portal starts")
}

#[test]
fn a_portal_that_runs_shows_the_cell_its_door_is_asked_for_and_journals_who_asked() {
    let cells = json!([cell(
        "GATE01",
        "\u{3c0} - Gate on a Room - core.nix",
        "moving"
    )]);
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let node = start(cells, session);
    let home = Folder::new();
    let runtime = home.0.join("run");
    std::fs::create_dir(&runtime).expect("a runtime folder");
    let heard = UnixDatagram::bind(runtime.join("journal")).expect("a socket to hear on");
    // The pause between one look for the door and the next.
    heard
        .set_read_timeout(Some(Duration::from_millis(100)))
        .expect("a wait that ends");
    let _portal = started(&home, &node.socket);
    // The mirror comes to its node once the portal has begun, as
    // work he found in his launcher may have.
    let mirror = cell("MIRROR", "\u{3c0} - The Mirror Builds - world", "quiet");
    node.say
        .send(json!({"changed": [mirror]}))
        .expect("the stand-in hears");
    let mut entries = Vec::new();
    let mut entry = vec![0; 64 * 1024];
    let started = Timed::start();
    // Its door is named by its process, which only it says; and it
    // holds the mirror once its node has said it.
    let (caller, door) = loop {
        assert!(
            started.within(PATIENCE),
            "no door of the portal's showed the mirror: it {}; its node was asked to watch \
             {:?} sessions; it journalled {entries:?}",
            started.said(PATIENCE),
            node.watches()
        );
        if let Ok(read) = heard.recv(&mut entry) {
            entries.push(String::from_utf8_lossy(&entry[..read]).into_owned());
        }
        let doors = std::fs::read_dir(runtime.join("portal/door")).ok();
        let door = doors.and_then(|mut doors| doors.next()?.ok());
        let Some(door) = door.map(|door| door.file_name().to_string_lossy().into_owned()) else {
            continue;
        };
        let (caller, code, _) = asks(&runtime, &["--to", &door, "mirror"], None);
        if code == Some(0) {
            break (caller, door);
        }
    };
    // A cell its node holds none of is refused, by the window itself.
    let (_, code, said) = asks(&runtime, &["--to", &door, "NOPE01"], None);
    assert_eq!(code, Some(77), "a cell it holds none of: {said}");
    assert!(
        said.contains("it holds no cell at NOPE01"),
        "it said: {said}"
    );
    while let Ok(read) = heard.recv(&mut entry) {
        entries.push(String::from_utf8_lossy(&entry[..read]).into_owned());
    }
    // The journal says which process asked, where this kernel says.
    let by = if cfg!(target_os = "linux") {
        format!("portal ({caller})")
    } else {
        "a process the door didn't name".to_owned()
    };
    let opening = format!("MESSAGE=asked from outside by {by} to show mirror: opening, ");
    let said = entries.iter().find(|entry| entry.starts_with(&opening));
    let said = said.unwrap_or_else(|| panic!("{opening:?} wasn't journalled: {entries:?}"));
    assert!(
        said.contains("\nPORTAL_ASKED_CAME=opening\n"),
        "it said: {said}"
    );
    let refused = entries.iter().any(|entry| {
        entry.contains(" to show NOPE01: refused, it holds no cell at NOPE01\n")
            && entry.contains("\nPORTAL_ASKED_CAME=refused\n")
    });
    assert!(refused, "the refusal wasn't journalled: {entries:?}");
    // Its own process carries none of a session's names, and it
    // says nothing of carrying one.
    let carries = entries.iter().any(|entry| entry.contains(CARRIES));
    assert!(!carries, "it said it carries a session's name: {entries:?}");
}

/// What a window whose own process carries a session's name says
/// of it once, as it starts.
const CARRIES: &str = "this window's own process carries ";

#[test]
fn a_portal_whose_own_process_carries_a_session_s_name_says_so_once_as_it_starts() {
    let gate = cell("GATE01", "\u{3c0} - Gate on a Room - core.nix", "quiet");
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let node = start(json!([gate]), session);
    let home = Folder::new();
    let runtime = home.0.join("run");
    std::fs::create_dir(&runtime).expect("a runtime folder");
    let heard = UnixDatagram::bind(runtime.join("journal")).expect("a socket to hear on");
    // The pause between one look at the journal and the next.
    heard
        .set_read_timeout(Some(Duration::from_millis(100)))
        .expect("a wait that ends");
    let mark = A_SESSION_S[1];
    let _portal = begun_carrying(&home, &node.socket, &[], Some(mark));
    let mut entries = Vec::new();
    let mut entry = vec![0; 64 * 1024];
    let started = Timed::start();
    let said = format!("MESSAGE={CARRIES}{mark}");
    // It says so as its socket is served, and a show can be asked.
    loop {
        assert!(
            started.within(PATIENCE),
            "{said:?} wasn't journalled: it {}; it journalled {entries:?}",
            started.said(PATIENCE)
        );
        if let Ok(read) = heard.recv(&mut entry) {
            entries.push(String::from_utf8_lossy(&entry[..read]).into_owned());
        }
        let sockets = std::fs::read_dir(runtime.join("portal/windows")).ok();
        let served = sockets.is_some_and(|mut sockets| sockets.next().is_some());
        if served && entries.iter().any(|entry| entry.starts_with(&said)) {
            break;
        }
    }
    // Whatever else it says as it starts is read until it says no
    // more for a look's length.
    while let Ok(read) = heard.recv(&mut entry) {
        entries.push(String::from_utf8_lossy(&entry[..read]).into_owned());
    }
    let times = entries.iter().filter(|entry| entry.starts_with(&said));
    assert_eq!(times.count(), 1, "{said:?} once: it journalled {entries:?}");
}

// A show asked of a portal that still waited for its cell was let
// go, or kept until its caller had given up, so his launcher's Go
// To on a cell whose window was still coming opened a second one.
#[test]
fn a_portal_still_waiting_for_its_cell_says_at_once_that_it_is_the_one_opening_it() {
    let (_portal, _node, _home, runtime) = waiting_for_the_gate();
    // Its door is there before its cell is.
    let door = door_of_one_that_waits(&runtime);
    // Its node holds no cell yet and none comes while it is asked,
    // so what its callers are told is the wait's own answer.
    told_at_once(&runtime, &door);
}

// A portal that waits said in its record that it opened no cell,
// so one who asks which window a show of a cell should go to, and
// tries a window on that cell first, had nothing to tell the
// window that waits for it from any other.
#[test]
fn a_portal_still_waiting_for_its_cell_says_in_its_record_which_it_is_opening() {
    let (_portal, _node, _home, runtime) = waiting_for_the_gate();
    // Its record says so before its door is there.
    let _door = door_of_one_that_waits(&runtime);
    let mut caller = daemon_client::Client::connect(&socket_of_the_one(&runtime));
    let listed = caller.ask(&json!({"id": 1, "ask": "list", "kind": "window"}));
    let said = &listed["records"][0];
    assert_eq!(said["opening"], "GATE01", "the cell it waits for: {said}");
    assert_eq!(said["shows"], Value::Null, "it shows no cell yet: {said}");
}

// What a waiting portal's door answers its socket answers too, by
// a thread of its own: no case asked it there, so one handed the
// wait's thread again would have held a launcher's row and passed.
#[test]
fn a_portal_still_waiting_for_its_cell_answers_a_show_at_its_socket_as_at_its_door() {
    // A Mac's window refuses every show at its socket.
    if !cfg!(target_os = "linux") {
        return;
    }
    let (_portal, _node, _home, runtime) = waiting_for_the_gate();
    let _door = door_of_one_that_waits(&runtime);
    let socket = socket_of_the_one(&runtime);
    let mut caller = Asker::started(&socket, &runtime, &Whose::His);
    let asked = Timed::start().short_of(portal::door::PATIENCE);
    let gate = caller.asks(&json!({"id": 2, "ask": "show", "address": "GATE01"}));
    let state = &gate["shown"]["state"];
    assert_eq!(*state, "opening", "the cell it waits for: {gate}");
    let mirror = caller.asks(&show_the_mirror());
    let code = &mirror["error"]["code"];
    assert_eq!(*code, "no-answer", "a cell it doesn't wait for: {mirror}");
    let held = asked.said(TWO_ASKS);
    assert!(asked.within(TWO_ASKS), "a caller was held: the two {held}");
}

/// The socket the one portal under `runtime` serves at.
fn socket_of_the_one(runtime: &Path) -> PathBuf {
    let sockets = std::fs::read_dir(runtime.join("portal/windows")).ok();
    let socket = sockets.and_then(|mut sockets| sockets.next()?.ok());
    socket.expect("a socket of the portal's own").path()
}

/// A portal begun to wait for the gate, against a node standing in
/// that holds no cell, in a home of the test's own: the portal,
/// its node, that home and its runtime folder.
fn waiting_for_the_gate() -> (Joined, support::StandIn, Folder, PathBuf) {
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let node = start(json!([]), session);
    let (portal, home, runtime) = waiting_at(&node.socket);
    (portal, node, home, runtime)
}

/// A portal begun to wait for the gate against the node at
/// `socket`, in a home of the test's own: the portal, that home
/// and its runtime folder.
fn waiting_at(socket: &Path) -> (Joined, Folder, PathBuf) {
    let home = Folder::new();
    let runtime = home.0.join("run");
    std::fs::create_dir(&runtime).expect("a runtime folder");
    let portal = begun(&home, socket, &["--wait"]);
    (portal, home, runtime)
}

/// How long an idle host may take to ask a waiting portal's door
/// twice and be answered: two programs begun and ended, far short
/// of the five seconds a caller gives a window that says nothing.
const TWO_ASKS: Duration = Duration::from_secs(1);

/// Asks the `door` of a portal that waits for the gate to show the
/// gate and then the mirror, and holds that each is told as it
/// asks: the gate that it is opening there, the mirror let go.
fn told_at_once(runtime: &Path, door: &str) {
    let asked = Timed::start().short_of(portal::door::PATIENCE);
    let (_, code, said) = asks(runtime, &["--to", door, "GATE01"], None);
    assert_eq!(code, Some(0), "the cell it waits for: {said}");
    let (_, code, said) = asks(runtime, &["--to", door, "MIRROR"], None);
    assert_eq!(code, Some(69), "a cell it doesn't wait for: {said}");
    assert!(
        said.contains("let the ask go unheard"),
        "a show of another cell wasn't let go: {said}"
    );
    assert!(
        asked.within(TWO_ASKS),
        "a caller was held: the two {}",
        asked.said(TWO_ASKS)
    );
}

// A node that took the wait's connection and said nothing held the
// wait's one thread for as long as a node may take to say anything,
// and a show was heard only between two such asks: its caller gave
// up first, and his Go To opened a second window.
#[test]
fn a_portal_waiting_on_a_node_that_says_nothing_answers_a_show_all_the_same() {
    let home = Folder::new();
    let runtime = home.0.join("run");
    std::fs::create_dir(&runtime).expect("a runtime folder");
    let socket = home.0.join("node.sock");
    let silent = UnixListener::bind(&socket).expect("a node to stand in");
    // Each connection is taken and kept, and nothing is said on it.
    std::thread::spawn(move || {
        let kept: Vec<_> = silent.incoming().map_while(Result::ok).collect();
        drop(kept);
    });
    let _portal = begun(&home, &socket, &["--wait"]);
    let door = door_of_one_that_waits(&runtime);
    told_at_once(&runtime, &door);
}

// A portal started to wait is a window like any other once its cell
// is there: a show of another cell is its window's to answer, and
// no longer let go as the wait let it.
#[test]
fn a_portal_that_waited_shows_the_cell_its_door_is_asked_for_once_its_own_is_there() {
    let gate = cell("GATE01", "\u{3c0} - Gate on a Room - core.nix", "moving");
    let mirror = cell("MIRROR", "\u{3c0} - The Mirror Builds - world", "quiet");
    let (_portal, node, _home, runtime) = waiting_for_the_gate();
    let door = door_of_one_that_waits(&runtime);
    // Its node holds no cell yet, so it waits, and its wait lets a
    // show of another cell go.
    let (_, code, said) = asks(&runtime, &["--to", &door, "MIRROR"], None);
    let let_go = said.contains("let the ask go unheard");
    assert!(let_go, "a show in its wait ended {code:?} and said: {said}");
    // Then both cells come to its node, and its wait's watch is told.
    node.say
        .send(json!({"changed": [gate, mirror]}))
        .expect("the stand-in hears");
    let asked = Timed::start();
    // An ask that comes before its wait is over is let go still:
    // its caller asks again.
    loop {
        let (_, code, said) = asks(&runtime, &["--to", &door, "mirror"], None);
        if code == Some(0) {
            break;
        }
        assert!(
            asked.within(PATIENCE),
            "a portal that waited never showed the mirror: it {} and last said: {said}",
            asked.said(PATIENCE)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

// A show asked once a portal's wait was over, as it still asked
// its node how its cell is joined, was kept for a window not yet
// there: a node slow to say so held the caller until it gave up,
// and his Go To opened a second window.
#[test]
fn a_portal_that_waited_answers_a_show_itself_until_its_window_runs() {
    let gate = cell("GATE01", "\u{3c0} - Gate on a Room - core.nix", "moving");
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let node = start(json!([]), session);
    // What stands before its node keeps to itself how the gate is
    // joined, as a node slow to say a session does.
    let slow = kept::Kept::before(&node.socket);
    let (_portal, _home, runtime) = waiting_at(&slow.socket);
    let door = door_of_one_that_waits(&runtime);
    node.say
        .send(json!({"changed": [gate]}))
        .expect("the stand-in hears");
    let came = Timed::start();
    while slow.gets() == 0 {
        assert!(
            came.within(PATIENCE),
            "a portal whose cell came never asked how it is joined: it {}",
            came.said(PATIENCE)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // No window runs yet, so each show is answered as in the wait.
    let (_, code, said) = asks(&runtime, &["--to", &door, "MIRROR"], None);
    assert!(
        said.contains("let the ask go unheard"),
        "a show was kept for a window not yet there: it ended {code:?} and said: {said}"
    );
    let (_, code, said) = asks(&runtime, &["--to", &door, "GATE01"], None);
    assert_eq!(code, Some(0), "the cell it is joining: {said}");
    slow.gives();
    // Once its window runs a show is the window's to answer: its
    // node holds no mirror, and it says so.
    let asked = Timed::start();
    loop {
        let (_, code, said) = asks(&runtime, &["--to", &door, "MIRROR"], None);
        if code == Some(77) {
            break;
        }
        assert!(
            asked.within(PATIENCE),
            "a portal that joined its cell never answered as a window: it {} and last said: {said}",
            asked.said(PATIENCE)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The door of the one portal under `runtime`, named as its line
/// names it, once that portal has opened it: one that waits has as
/// it begins to.
fn door_of_one_that_waits(runtime: &Path) -> String {
    let waited = Timed::start();
    loop {
        assert!(
            waited.within(PATIENCE),
            "no door of a portal that waits: it {}",
            waited.said(PATIENCE)
        );
        let doors = std::fs::read_dir(runtime.join("portal/door")).ok();
        let door = doors.and_then(|mut doors| doors.next()?.ok());
        if let Some(door) = door {
            break door.file_name().to_string_lossy().into_owned();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A portal begun on the gate, against a node standing in that
/// holds these `others` beside it, in a home of the test's own:
/// the portal, its node, that home and its runtime folder.
fn on_the_gate(others: &[serde_json::Value]) -> (Joined, support::StandIn, Folder, PathBuf) {
    let gate = cell("GATE01", "\u{3c0} - Gate on a Room - core.nix", "quiet");
    let held: Vec<_> = [gate].into_iter().chain(others.iter().cloned()).collect();
    let joins = json!(["sh", "-c", "echo the held cell; cat"]);
    // Each is held here and joined the same way, so any can be shown.
    let session = |cell: &serde_json::Value| {
        let key = format!("session:{}", cell["id"].as_str().unwrap_or_default());
        json!({"key": key, "held": "h1", "here": true, "attach": joins})
    };
    let sessions: Vec<_> = held.iter().map(session).collect();
    let node = start(json!(held), json!(sessions));
    let home = Folder::new();
    let runtime = home.0.join("run");
    std::fs::create_dir(&runtime).expect("a runtime folder");
    let portal = started(&home, &node.socket);
    (portal, node, home, runtime)
}

/// Waits for the portal run under `runtime` to say at a socket of
/// its own that it shows the gate: that socket, and its record.
fn serving_the_gate(runtime: &Path) -> (PathBuf, serde_json::Value) {
    let started = Timed::start();
    // Its socket is named by its process, which only it says, and is
    // there before its window is: the record says the gate once it is.
    loop {
        let sockets = std::fs::read_dir(runtime.join("portal/windows")).ok();
        let socket = sockets.and_then(|mut sockets| sockets.next()?.ok());
        let said = socket.map(|socket| {
            let mut caller = daemon_client::Client::connect(&socket.path());
            let hello = caller.ask(&json!({"id": 1, "ask": "hello"}));
            assert_eq!(hello["domain"], "ostiole-window", "its domain: {hello}");
            let listed = caller.ask(&json!({"id": 2, "ask": "list", "kind": "window"}));
            (socket.path(), listed["records"][0].clone())
        });
        match said {
            Some(said) if said.1["shows"]["address"] == "GATE01" => return said,
            said => assert!(
                started.within(PATIENCE),
                "no socket of the portal's said it shows the gate: it {}; it said {said:?}",
                started.said(PATIENCE)
            ),
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_portal_that_runs_serves_how_its_window_stands_at_a_socket_of_its_own() {
    let (_portal, _node, _home, runtime) = on_the_gate(&[]);
    let (socket, record) = serving_the_gate(&runtime);
    let process = socket.file_name().unwrap_or_default().to_string_lossy();
    assert_eq!(
        record["key"],
        format!("window:{process}"),
        "its key: {record}"
    );
    assert_eq!(
        record["process"].to_string(),
        process,
        "its process: {record}"
    );
    // Its terminal's, as that terminal names itself to what it runs.
    assert_eq!(record["terminal"], 4100, "its terminal: {record}");
    assert_eq!(
        record["shows"]["name"], "Gate on a Room",
        "its cell: {record}"
    );
    assert_eq!(
        record["buffers"],
        json!(["GATE01"]),
        "its buffers: {record}"
    );
}

/// How long an idle host may take from a show asked at a window's
/// socket to the frame that says where the cell stands: no wait
/// he can feel between his Return in the launcher and the window.
const A_MOMENT: Duration = Duration::from_millis(50);

/// What the terminal of `portal` shows: the window's line says of
/// a cell that it was asked for from outside, opening it and once
/// shown.
fn drawn(portal: &Joined) -> String {
    let mut frame = Frame::new(80, 25);
    portal.draw(&mut frame);
    let rows: Vec<_> = (0..25).map(|row| frame.row_text(row)).collect();
    rows.join("\n")
}

/// A show of the mirror, as a row of his launcher asks it.
fn show_the_mirror() -> Value {
    json!({"id": 9, "ask": "show", "address": "MIRROR"})
}

#[test]
fn a_portal_that_runs_shows_the_cell_its_socket_is_asked_for_and_draws_so_within_a_moment() {
    // A Mac's window reads no asker and refuses every show at its
    // socket (../who-asked), so there is none to take there.
    if !cfg!(target_os = "linux") {
        return;
    }
    let mirror = cell("MIRROR", "\u{3c0} - The Mirror Builds - world", "quiet");
    let (portal, _node, _home, runtime) = on_the_gate(&[mirror]);
    let (socket, record) = serving_the_gate(&runtime);
    // His own press: a process that runs for no session.
    let mut caller = Asker::started(&socket, &runtime, &Whose::His);
    let drawn = || drawn(&portal);
    let said_so = || drawn().contains("from outside");
    assert!(!said_so(), "its line spoke of outside before any show");
    let asked = Timed::start();
    let shown = caller.asks(&show_the_mirror());
    while !said_so() {
        assert!(
            asked.within(A_MOMENT),
            "no frame said the mirror was asked for: it {}; answered {shown}; it drew\n{}",
            asked.said(A_MOMENT),
            drawn()
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        asked.within(A_MOMENT),
        "the frame came late: it {}",
        asked.said(A_MOMENT)
    );
    let came = &shown["shown"];
    assert_eq!(came["window"], record["key"], "which window: {shown}");
    // The window answers as it takes the ask, before the join it
    // then begins has come: no cell it doesn't hold is shown yet.
    assert_eq!(came["state"], "opening", "what came of it: {shown}");
    // And the record says the mirror, opening or shown.
    let listed = caller.asks(&json!({"id": 10, "ask": "list", "kind": "window"}));
    let stands = &listed["records"][0];
    let on = [&stands["opening"], &stands["shows"]["address"]];
    assert!(on.contains(&&json!("MIRROR")), "its record: {stands}");
}

#[test]
fn a_portal_that_runs_refuses_a_show_a_pi_session_s_command_asks_and_stays_on_its_cell() {
    // A Mac's window refuses every show, and in other words than
    // these: which name an asker carries is read on Linux alone.
    if !cfg!(target_os = "linux") {
        return;
    }
    let mirror = cell("MIRROR", "\u{3c0} - The Mirror Builds - world", "quiet");
    let (portal, _node, _home, runtime) = on_the_gate(&[mirror]);
    let (socket, record) = serving_the_gate(&runtime);
    let list = json!({"id": 10, "ask": "list", "kind": "window"});
    for mark in A_SESSION_S {
        let mut session = Asker::started(&socket, &runtime, &Whose::ASessionS(mark));
        let said = session.asks(&show_the_mirror());
        let code = &said["error"]["code"];
        assert_eq!(*code, "not-the-persons", "one that carries {mark}: {said}");
        let words = said["error"]["message"].as_str().unwrap_or_default();
        let why = format!("{mark} is set where this was asked from");
        assert!(words.contains(&why), "one that carries {mark}: {said}");
        // What is open is its to read all the same, and the window
        // is where it was: on the gate, opening nothing.
        let listed = session.asks(&list);
        let stands = &listed["records"][0];
        assert_eq!(stands["key"], record["key"], "its record: {listed}");
        let on = &stands["shows"]["address"];
        assert_eq!(*on, "GATE01", "{mark} moved the window: {stands}");
        let opening = &stands["opening"];
        assert_eq!(*opening, Value::Null, "{mark} opened a cell: {stands}");
    }
    // What a session's command started carries none itself, and is
    // refused for what its starter carries: taking the names off
    // what one starts is not enough to pass for his press.
    let mark = "SUBAGENT_RUN_ID";
    let mut child = Asker::started(&socket, &runtime, &Whose::StartedByASessionS(mark));
    let said = child.asks(&show_the_mirror());
    let code = &said["error"]["code"];
    assert_eq!(*code, "not-the-persons", "one a session started: {said}");
    let words = said["error"]["message"].as_str().unwrap_or_default();
    let starter = child.started_as();
    let why = format!("{mark} is set for process {starter}, which started");
    assert!(words.contains(&why), "one a session started: {said}");
    // And the window is where it was for that one too.
    let listed = child.asks(&list);
    let stands = &listed["records"][0];
    let on = &stands["shows"]["address"];
    assert_eq!(*on, "GATE01", "one a session started moved it: {stands}");
    let opening = &stands["opening"];
    assert_eq!(*opening, Value::Null, "it opened a cell: {stands}");
    let drew = drawn(&portal);
    let spoke = drew.contains("from outside");
    assert!(!spoke, "its line spoke of a show it refused:\n{drew}");
    // His own press, asked of the same window after, is taken.
    let mut his = Asker::started(&socket, &runtime, &Whose::His);
    let shown = his.asks(&show_the_mirror());
    let state = &shown["shown"]["state"];
    assert_eq!(*state, "opening", "his own press after: {shown}");
}
