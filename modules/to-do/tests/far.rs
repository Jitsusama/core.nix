//! The daemon following a stand-in node: a to-do a session on another
//! machine says in its presence told the shell beside the folder's,
//! worded as one, its signal judged as this machine gives it, its check
//! left to its session, Joel's word on it kept by the daemon alone, a
//! key the folder says left the folder's, each gone once its session
//! has twice said its to-dos without it, one its session settles as it
//! ends gone with that one writing, one whose session is carried to
//! another machine kept whatever it names there, one kept on this machine's disk
//! told still by a daemon started where its session is gone, his done
//! on it sent as to any and kept beside it, so a daemon started after
//! tells it done from the first, a done resting for a session that
//! ended handed to the one that says that saying as its own, and what
//! is found of one and his word on one in no
//! file and never standing for a to-do of the folder's that takes its
//! key, an act on the far one he was shown refused once it has, his
//! done on one standing through its to-do said again until its session
//! took it, one whose session
//! goes by no address offered its put-off alone, his done handed
//! to its session through the node, sent again by itself once refused,
//! and one that session turns back waiting on him again, saying why;
//! his done on one of the folder's handed to its session the same way
//! and standing through a raising until a session took it;
//! and the stand-in node itself answering a steer asked of it before
//! its watches.
//!
//! Long because every case here follows the one stand-in node, whose
//! watches and steers the helpers below stand in: a second file would
//! hold them again.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use daemon_client::Daemon;
use serde_json::{Value, json};

mod started;
mod watching;
use started::{begun, command, written};
use watching::{take, told};

/// A stand-in node at `socket`, taking the three watches the daemon opens
/// on it, whichever comes first. To the watch of its talks it says none
/// whole, and then whatever is sent it under `talks`; to the watch of the
/// realm's machines,
/// asked when a name moves, it says two whole, the one here named
/// laptop; whatever is sent it, the sessions whole where it is a list and
/// else the watch's own word ([`changed`]), it says to the watch of its
/// sessions; a watch of any other kind it refuses, as a node does
/// one it keeps no records of. It ends with its sender, and its watches
/// with it. It answers each steer asked of it ([`steered`]), before its
/// watches are taken as after, and hands each on as the second it gives:
/// the daemon sends his done the moment it has one, whichever of its
/// links stands first.
fn node_steering(socket: &Path) -> (Sender<Value>, Receiver<Value>) {
    let listener = UnixListener::bind(socket).expect("the stand-in node's socket is bound");
    let (says, said) = mpsc::channel::<Value>();
    let (steers, asked) = mpsc::channel::<Value>();
    thread::spawn(move || {
        let mut sessions = None;
        let mut machines = None;
        let mut talks = None;
        let mut early = 0;
        while sessions.is_none() || machines.is_none() || talks.is_none() {
            let (mut watch, _) = listener.accept().expect("the daemon opens its watches");
            let wanted = asked_of(&watch, &["watch", "steer"]).unwrap_or_default();
            if wanted["ask"] == "steer" {
                steered(&mut watch, wanted, early, &steers);
                early += 1;
            } else if wanted["kind"] == "session" {
                sessions = Some(watch);
            } else if wanted["kind"] == "talk" {
                let none = json!({"id": 2, "records": []});
                writeln!(watch, "{none}").expect("the watch is told no talks");
                talks = Some(watch);
            } else if wanted["kind"] == "machine" && wanted["when"] == json!(["name"]) {
                let named = json!({"id": 2, "records": [
                    {"key": "machine:harbour", "kind": "machine", "name": "harbour",
                        "here": false},
                    {"key": "machine:laptop", "kind": "machine", "name": "laptop",
                        "here": true, "first_look_over": true},
                ]});
                writeln!(watch, "{named}").expect("the watch is told the machines");
                machines = Some(watch);
            } else {
                let refused = json!({"id": 2, "error": {"code": "unknown-kind", "message": ""}});
                // One that hung up before it asked hears nothing.
                let _ = writeln!(watch, "{refused}");
            }
        }
        let (Some(mut watch), Some(_machines), Some(mut talks)) = (sessions, machines, talks)
        else {
            return;
        };
        thread::spawn(move || steering(&listener, &steers, early));
        for sessions in said {
            let written = if let Some(talked) = sessions.get("talks") {
                writeln!(talks, "{talked}")
            } else if sessions.is_array() {
                writeln!(watch, "{}", json!({"id": 2, "records": sessions}))
            } else {
                writeln!(watch, "{sessions}")
            };
            if written.is_err() {
                return;
            }
        }
    });
    (says, asked)
}

/// The stand-in node for a case that hears no steer.
fn node(socket: &Path) -> Sender<Value> {
    node_steering(socket).0
}

/// The first ask of one of the `kinds` sent over `stream`, or none
/// where its sender hangs up before one.
fn asked_of(stream: &UnixStream, kinds: &[&str]) -> Option<Value> {
    let read = BufReader::new(stream.try_clone().expect("the stream is read too"));
    let asks = read.lines().map_while(Result::ok);
    let mut asks = asks.filter_map(|line| serde_json::from_str::<Value>(&line).ok());
    asks.find(|said| kinds.iter().any(|kind| said["ask"] == *kind))
}

/// Answers each steer asked at `listener`, `early` of them answered
/// already ([`steered`]).
fn steering(listener: &UnixListener, steers: &Sender<Value>, early: usize) {
    let incoming = listener.incoming().map_while(Result::ok);
    let each = incoming.filter_map(|stream| Some((asked_of(&stream, &["steer"])?, stream)));
    for (at, (steer, mut stream)) in each.enumerate() {
        steered(&mut stream, steer, early + at, steers);
    }
}

/// Answers the `steer` asked over `stream`, `before` of them answered
/// before it: the first refused, as a node refuses one for a session
/// whose machine is out of reach, and each after steered; and hands it
/// on as it was asked.
fn steered(stream: &mut UnixStream, steer: Value, before: usize, steers: &Sender<Value>) {
    let answer = if before == 0 {
        json!({"id": steer["id"], "error": {"code": "unsteered",
            "message": "harbour is out of reach"}})
    } else {
        json!({"id": steer["id"], "steered": {"machine": "harbour"}})
    };
    let _ = writeln!(stream, "{answer}");
    let _ = steers.send(steer);
}

/// When the process of the session on another machine began.
const BEGAN: &str = "2026-12-17T03:00:00Z";

/// A session on another machine, with QEST-F loaded, whose presence says
/// `items`, beside one on this machine, which says no machine of its own:
/// this machine's name is the node's to say, in its watch of machines.
fn elsewhere(items: &Value) -> Value {
    json!([{
        "key": "session:s-skiff", "kind": "session", "address": "SKIFF1", "here": false,
        "machine": "harbour", "state": "running",
        "presence": {"session": "s-skiff", "quest": "QEST-F", "began": BEGAN, "toDos": items},
    }, {
        "key": "session:s-home", "kind": "session", "address": "HOME01", "here": true,
        "machine": "", "state": "running", "presence": {"session": "s-home"},
    }])
}

/// The watch's word that the session on another machine changed: its
/// presence said again, with QEST-F loaded, saying `items`.
fn changed(items: &Value) -> Value {
    json!({"id": 2, "changed": [{"key": "session:s-skiff",
        "presence": {"session": "s-skiff", "quest": "QEST-F", "began": BEGAN,
            "toDos": items}}]})
}

/// An item of QEST-F as a session says one, with `more` said of it.
fn said(id: &str, more: &Value) -> Value {
    let mut item = json!({"quest": "QEST-F", "id": id, "title": id, "minutes": 2});
    for (name, value) in more.as_object().expect("more fields") {
        item[name] = value.clone();
    }
    item
}

/// The daemon's command over `dir`, to follow the stand-in node there
/// and keep what sessions elsewhere say in `state/far.json` under it,
/// and the socket it serves, its folder holding QEST-F's file with
/// `items`.
fn to_follow(dir: &Path, items: &Value) -> (Command, PathBuf) {
    let mut command = command(dir, Path::new("none"));
    let socket = dir.join("daemons/to-do.sock");
    command.arg("--node").arg(dir.join("node.sock"));
    command.arg("--far").arg(dir.join("state/far.json"));
    command.arg("--settled").arg(dir.join("settled.json"));
    command.arg("--words");
    command.arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/words.json"));
    command.arg("--socket").arg(&socket);
    folder_says(dir, items);
    (command, socket)
}

/// The daemon over `dir`, following the stand-in node there, its folder
/// holding QEST-F's file with `items`.
fn following(dir: PathBuf, items: &Value) -> Daemon {
    let (mut command, socket) = to_follow(&dir, items);
    Daemon::served(begun(&mut command), socket, dir)
}

/// The same, with what it says to its journal heard a line at a time.
/// The lines are read to the daemon's end, heard or not, so it never
/// writes to a journal nobody reads.
fn following_heard(dir: PathBuf, items: &Value) -> (Daemon, Receiver<String>) {
    let (mut command, socket) = to_follow(&dir, items);
    let mut child = begun(command.stderr(Stdio::piped()));
    let said = BufReader::new(child.stderr.take().expect("its journal is piped"));
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        for line in said.lines().map_while(Result::ok) {
            let _ = tell.send(line);
        }
    });
    (Daemon::served(child, socket, dir), told)
}

/// A daemon following a stand-in node whose session on another machine
/// says the one to-do `kept`, for him to do, once a watch of it has
/// been told that to-do: the node's sender, the daemon, its journal,
/// the watch and what it holds.
fn kept_told() -> (
    Sender<Value>,
    Daemon,
    Receiver<String>,
    daemon_client::Client,
    BTreeMap<String, Value>,
) {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    says.send(elsewhere(&json!([said("kept", &more)])))
        .expect("the stand-in node runs");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:kept")
    });
    (says, daemon, journal, client, held)
}

/// The journal's lines up to the first that holds `words`, that one
/// the last, or every line heard where none does. The wait only bounds
/// how long a daemon that never says it is waited on.
fn heard_until(journal: &Receiver<String>, words: &str) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut lines = Vec::new();
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(line) = journal.recv_timeout(left) else {
            break;
        };
        let last = line.contains(words);
        lines.push(line);
        if last {
            break;
        }
    }
    lines
}

/// The ask the record told of QEST-F's to-do `id` gives its act `act`,
/// as a row sends it, under the id `asked`.
fn ask_of(held: &BTreeMap<String, Value>, id: &str, act: &str, asked: u64) -> Value {
    let key = format!("verb:on:waiting:{act}");
    let acts = held[&format!("to-do:QEST-F:{id}")]["acts"].as_array();
    let act = acts.and_then(|acts| acts.iter().find(|one| one["key"] == key));
    let mut ask = act.map_or(Value::Null, |one| one["ask"].clone());
    ask["id"] = json!(asked);
    ask
}

/// Writes QEST-F's file in the folder under `dir`, holding `items`.
fn folder_says(dir: &Path, items: &Value) {
    let file = json!({"v": 2, "quest": "QEST-F", "items": items});
    written(&dir.join("waiting/QEST-F.json"), &file.to_string());
}

// The daemon sends his done the moment it has one, whichever of its
// links with the node stands first: a to-do kept from before is told,
// and may be answered, before the node's watches are open. So the
// stand-in node answers a steer asked of it before its watches as a
// node does, the first refused and counted as the first whenever it
// came, rather than holding it unanswered as a watch that asks nothing.
#[test]
fn the_stand_in_node_answers_a_steer_asked_before_its_watches_are_taken() {
    let dir = tempfile::tempdir().unwrap().keep();
    let socket = dir.join("node.sock");
    let (says, steers) = node_steering(&socket);
    says.send(json!([])).expect("the stand-in node runs");
    // The waits only bound how long a stand-in that never answers is
    // waited on.
    let wait = Duration::from_secs(5);
    let asked = |ask: &Value| {
        let mut stream = UnixStream::connect(&socket).expect("the stand-in node listens");
        stream
            .set_read_timeout(Some(wait))
            .expect("its read is bound");
        writeln!(stream, "{ask}").expect("the stand-in node is asked");
        let mut answer = String::new();
        let _ = BufReader::new(&stream).read_line(&mut answer);
        (
            stream,
            serde_json::from_str::<Value>(&answer).unwrap_or_default(),
        )
    };
    let early = json!({"id": 7, "ask": "steer", "address": "SKIFF1"});
    let (_early, answer) = asked(&early);
    assert_eq!(
        (&answer["id"], &answer["error"]["code"]),
        (&json!(7), &json!("unsteered")),
        "a steer asked before any watch is answered, refused as the first is: {answer}"
    );
    assert_eq!(
        steers.recv_timeout(wait).unwrap_or_default(),
        early,
        "and is handed on as it was asked"
    );
    // Its sessions are said once all three are taken, so that watch is
    // asked last.
    let watches = [
        json!({"id": 2, "ask": "watch", "kind": "talk"}),
        json!({"id": 2, "ask": "watch", "kind": "machine", "when": ["name"]}),
        json!({"id": 2, "ask": "watch", "kind": "session"}),
    ];
    let taken: Vec<_> = watches.iter().map(asked).collect();
    let said: Vec<&Value> = taken.iter().map(|(_, said)| &said["records"]).collect();
    assert_eq!(
        (said[0], &said[1][1]["name"], said[2]),
        (&json!([]), &json!("laptop"), &json!([])),
        "its watches are taken after that steer as with none: {said:?}"
    );
    let late = json!({"id": 8, "ask": "steer", "address": "SKIFF1"});
    let (_late, answer) = asked(&late);
    assert_eq!(
        (&answer["id"], &answer["steered"]["machine"]),
        (&json!(8), &json!("harbour")),
        "and the next steer is the second, steered: {answer}"
    );
}

#[test]
fn a_to_do_said_on_another_machine_is_told_judged_and_goes_with_its_saying() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    let planted = dir.join("planted");
    let plant = format!("touch {}", planted.display());
    // The stand-in machine booted at 04:53:20Z on 9 November.
    let items = json!([
        said(
            "booted",
            &json!({"raisedAt": "2026-11-09T04:00:00Z", "done": "person",
            "readyBy": "signal:boot", "machine": "laptop"})
        ),
        said(
            "checked",
            &json!({"done": "check", "doneWhen": {"check": plant},
            "owner": {"sandbox": "none"}})
        ),
        said("both", &json!({"done": "person", "ready": true})),
    ]);
    says.send(elsewhere(&items))
        .expect("the stand-in node runs");
    let daemon = following(dir, &json!([{"id": "both", "title": "The folder's"}]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.get("to-do:QEST-F:booted")
            .is_some_and(|booted| booted["state"] == "now")
    });
    let booted = &held["to-do:QEST-F:booted"];
    assert_eq!(
        (&booted["verdict"]["state"], &booted["name"], &booted["hue"]),
        (&json!("ready"), &json!("booted"), &json!("strong")),
        "a boot of this machine since it was raised makes it ready, worded as any: {booted}"
    );
    assert_eq!(
        (&booted["item"]["owner"], &booted["item"]["where"]),
        (
            &json!({"session": "s-skiff", "address": "SKIFF1", "machine": "harbour"}),
            &json!({"machine": "laptop"})
        ),
        "owned by the session that said it, for the machine it names"
    );
    let checked = &held["to-do:QEST-F:checked"];
    assert_eq!(
        (&checked["state"], checked.get("verdict"), &checked["side"]),
        (&json!("later"), None, &json!([{"said": "2 min"}])),
        "a check is its session's: nothing is found of it here: {checked}"
    );
    assert_eq!(
        checked["item"]["doneWhen"],
        json!({"by": "session"}),
        "and a command an item names is told to nobody"
    );
    assert_eq!(
        held["to-do:QEST-F:both"]["item"]["title"], "The folder's",
        "a key the folder says is the folder's"
    );
    assert_eq!(
        held["waiting:summary"]["to_dos"],
        json!({"now": 1, "later": 2, "done": 0}),
        "each counted once, with the folder's"
    );
    let done = ask_of(&held, "checked", "done", 2);
    assert_eq!(
        (&done["of"], &done["item"]),
        (&json!("SKIFF1/s-skiff"), &json!("QEST-F:checked")),
        "its act's ask says who says it: {done}"
    );
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "Joel's word on one is kept: {answer}");
    let kept = fs::read_to_string(daemon.folder().join("settled.json")).unwrap_or_default();
    assert!(
        !kept.contains("QEST-F:checked"),
        "by the daemon alone, in no file a to-do of the folder's is read by: {kept}"
    );
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:checked"]["state"] == "done"
    });
    // Its session says its to-dos without them twice running, which is
    // how one takes a to-do back (src/far/kept.rs).
    for _ in 0..2 {
        says.send(changed(&json!([])))
            .expect("the stand-in node runs");
    }
    told(&mut client, &mut held, |held| {
        !held.contains_key("to-do:QEST-F:booted") && !held.contains_key("to-do:QEST-F:checked")
    });
    assert!(
        held.contains_key("to-do:QEST-F:both"),
        "the folder's stays when its session says none: {held:?}"
    );
    assert!(
        !planted.exists(),
        "and the command its item named, as one outside every sandbox, never ran here"
    );
}

// A session that ends, parks or leaves the node says its to-dos no
// more, and nothing in that says one of them no longer waits on Joel.
// So each is kept on this machine's disk until its own session takes it
// back: a daemon started where the node no longer says that session
// tells it still, its owner unheard, and sends his done on it as to
// any session that hasn't ended. His done is kept beside it, so a
// daemon started after that tells it done from the first, and owes
// its session the done still.
#[test]
fn one_whose_session_is_gone_is_told_still_by_a_daemon_started_after() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    says.send(elsewhere(&json!([said("kept", &more)])))
        .expect("the stand-in node runs");
    let first = following(dir, &json!([]));
    let mut client = first.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:kept")
    });
    let book = fs::read_to_string(first.folder().join("state/far.json")).unwrap_or_default();
    assert!(
        book.contains("QEST-F:kept"),
        "what it keeps is on the disk by the time it is told: {book:?}"
    );
    drop((client, first, says));

    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("state")).expect("the folder it keeps them in");
    written(&dir.join("state/far.json"), &book);
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let home = elsewhere(&json!([]))[1].clone();
    says.send(json!([home])).expect("the stand-in node runs");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:kept")
    });
    let record = &held["to-do:QEST-F:kept"];
    assert_eq!(
        (&record["state"], &record["far"], &record["of"]),
        (&json!("now"), &json!(true), &json!("SKIFF1/s-skiff")),
        "it waits on him as it did, said by the session that said it: {record}"
    );
    assert_eq!(
        record["item"]["owner"],
        json!({"session": "s-skiff", "address": "SKIFF1", "machine": "harbour",
            "state": "unheard"}),
        "its owner not heard"
    );
    let before = heard_until(&journal, "kept from before");
    assert_eq!(
        before.last().map(String::as_str),
        Some("<6>1 to-do said on other machines is kept from before the to-do daemon started"),
        "and the journal is told how many were kept: {before:?}"
    );
    let done = ask_of(&held, "kept", "done", 2);
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his done on it is taken: {answer}");
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:kept"]["state"] == "done"
    });
    // The waits only bound how long a daemon that never sends is
    // waited on.
    let wait = Duration::from_secs(30);
    let sent = |steer: &Value| {
        let steer = &steer["steer"];
        (steer["want"].clone(), steer["value"].clone())
    };
    let its = (json!("to-do:QEST-F:kept"), json!("done"));
    let first = steers.recv_timeout(wait).unwrap_or_default();
    assert_eq!(
        (&first["address"], sent(&first)),
        (&json!("SKIFF1"), its.clone()),
        "his done is sent to its session, which hasn't ended, as to any: {first}"
    );
    let book = fs::read_to_string(daemon.folder().join("state/far.json")).unwrap_or_default();
    let kept: Value = serde_json::from_str(&book).unwrap_or_default();
    let done = &kept["kept"]["QEST-F:kept"]["done"];
    assert_eq!(
        (&done["of"], &done["raised"], done["at"].is_u64()),
        (&json!("SKIFF1/s-skiff"), &json!(1), true),
        "and is kept beside its to-do by the time its row is told done: {book}"
    );
    drop((client, daemon, says, steers));

    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("state")).expect("the folder it keeps them in");
    written(&dir.join("state/far.json"), &book);
    let (says, steers) = node_steering(&dir.join("node.sock"));
    says.send(json!([elsewhere(&json!([]))[1].clone()]))
        .expect("the stand-in node runs");
    let after = following(dir, &json!([]));
    let mut client = after.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:kept")
    });
    assert_eq!(
        held["to-do:QEST-F:kept"]["state"], "done",
        "a row he answered is told done from the first by a daemon started after"
    );
    let again = steers.recv_timeout(wait).unwrap_or_default();
    assert_eq!(
        (&again["address"], sent(&again)),
        (&json!("SKIFF1"), its),
        "which owes its session the done still: {again}"
    );
}

// His clear on a to-do a session elsewhere says is written beside the
// book at the act, in a file of the acts' own, so a daemon started
// after tells that row cleared from the first: a row he cleared never
// comes back with a start. Its session is told through the node that
// he cleared it, by an answer that is no done.
#[test]
fn one_he_cleared_is_told_cleared_still_by_a_daemon_started_after() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    says.send(elsewhere(&json!([said("kept", &more)])))
        .expect("the stand-in node runs");
    let first = following(dir, &json!([]));
    let mut client = first.client();
    let mut held = BTreeMap::new();
    let key = "to-do:QEST-F:kept";
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| held.contains_key(key));
    let mut clear = held[key]["clear"]["ask"].clone();
    clear["id"] = json!(2);
    let answer = client.ask_hearing(&clear, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his clear on it is taken: {answer}");
    told(&mut client, &mut held, |held| {
        held[key]["state"] == "cleared"
    });
    let state = first.folder().join("state");
    let book = fs::read_to_string(state.join("far.json")).unwrap_or_default();
    let cleared = fs::read_to_string(state.join("cleared.json")).unwrap_or_default();
    let kept: Value = serde_json::from_str(&cleared).unwrap_or_default();
    assert_eq!(
        (&kept["cleared"][0]["key"], &kept["cleared"][0]["of"]),
        (&json!("QEST-F:kept"), &json!("SKIFF1/s-skiff")),
        "and is on the disk by the time its row is told cleared: {cleared}"
    );
    // Past the patience the daemon gives the node for one send.
    let steer = steers.recv_timeout(Duration::from_secs(90));
    let steer = steer.unwrap_or_default();
    let steer = &steer["steer"];
    assert_eq!(
        (&steer["want"], &steer["value"], &steer["from"]),
        (&json!(key), &json!("cleared"), &json!("joel")),
        "and the node is asked to steer its session with his clear, not done"
    );
    drop((client, first, says));

    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("state")).expect("the folder it keeps them in");
    written(&dir.join("state/far.json"), &book);
    written(&dir.join("state/cleared.json"), &cleared);
    let says = node(&dir.join("node.sock"));
    says.send(json!([elsewhere(&json!([]))[1].clone()]))
        .expect("the stand-in node runs");
    let after = following(dir, &json!([]));
    let mut client = after.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| held.contains_key(key));
    let record = &held[key];
    assert_eq!(
        (
            &record["state"],
            &record["joel"]["said"],
            &record["back"]["ask"]["act"]
        ),
        (&json!("cleared"), &json!("cleared"), &json!("clearBack")),
        "a row he cleared is told cleared from the first by a daemon started after, \
         and gives the ask that brings it back: {record}"
    );
}

// His done on a to-do whose session's record reads ended rests: nothing
// reaches that session. Where another session then says that saying of
// the to-do as its own, the same count and the same words, his answer
// was to what it asks: the done is its to take, and its row never
// waits on him again.
// The ordinary end of a session whose to-do is settled: it settles and
// ends at once, in one writing of its presence, so it is never heard
// to say its to-dos without it.
#[test]
fn one_its_session_settles_as_it_ends_leaves_with_that_one_writing() {
    let (says, _daemon, journal, mut client, mut held) = kept_told();
    let ended = json!({"id": 2, "changed": [{"key": "session:s-skiff", "state": "ended",
        "presence": {"session": "s-skiff", "quest": "QEST-F", "began": BEGAN,
            "ended": "2026-12-17T06:00:00Z", "toDosHeld": []}}]});
    says.send(ended).expect("the stand-in node runs");
    let lines = heard_until(&journal, "left the list");
    assert_eq!(
        lines.last().map(String::as_str),
        Some(
            "<6>the to-do kept of QEST-F left the list: the session SKIFF1, which said it, \
             says which to-dos it still holds, and this is not one of them"
        ),
        "its session ended holding it no longer, and the journal is told so: {lines:?}"
    );
    told(&mut client, &mut held, |held| {
        !held.contains_key("to-do:QEST-F:kept")
    });
    assert_eq!(held.get("to-do:QEST-F:kept"), None, "and no row stands");
}

// A carry brings a session's to-dos of the hypha it has loaded and no
// others, so one arrives under its name and address naming as held
// less than it holds.
#[test]
fn one_whose_session_is_carried_to_another_machine_stays_through_what_it_names_there() {
    let (says, _daemon, journal, mut client, mut held) = kept_told();
    let carried = json!({"id": 2, "changed": [{"key": "session:s-skiff", "machine": "quay",
        "presence": {"session": "s-skiff", "quest": "QEST-F", "began": BEGAN,
            "toDosHeld": []}}]});
    says.send(carried).expect("the stand-in node runs");
    let lines = heard_until(&journal, "the list");
    assert_eq!(
        lines.last().map(String::as_str),
        Some(
            "<6>the to-do kept of QEST-F is kept on the list: the session SKIFF1, which said \
             it, runs on another machine than it said it from, so nothing says whether it \
             still waits"
        ),
        "carried, its session names nothing held where it arrives, and the to-do is kept: \
         {lines:?}"
    );
    let done = ask_of(&held, "kept", "done", 2);
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(
        answer["done"], true,
        "its row stands, so his done on it is taken: {answer}"
    );
}

#[test]
fn his_done_resting_for_a_session_that_ended_goes_to_one_that_says_it_as_its_own() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    says.send(elsewhere(&json!([said("passed", &more)])))
        .expect("the stand-in node runs");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    // Told before its session ends: a watch that has heard nothing of
    // the node yet holds no such to-do either.
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:passed")
    });
    let mut ended = elsewhere(&json!([]));
    ended[0]["presence"] = json!({"session": "s-skiff", "quest": "QEST-F",
        "ended": "2026-12-17T04:00:00Z"});
    says.send(ended.clone()).expect("the stand-in node runs");
    told(&mut client, &mut held, |held| {
        let passed = held.get("to-do:QEST-F:passed");
        passed.is_none_or(|passed| passed["item"]["owner"]["state"] == "ended")
    });
    assert!(
        held.contains_key("to-do:QEST-F:passed"),
        "it stays listed once its session has ended, its owner ended: {held:?}"
    );
    let done = ask_of(&held, "passed", "done", 2);
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his done on it is taken: {answer}");
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:passed"]["state"] == "done"
    });
    let mut sessions = ended;
    let heir = json!({
        "key": "session:s-yawl", "kind": "session", "address": "YAWL02", "here": false,
        "machine": "harbour", "state": "running",
        "presence": {"session": "s-yawl", "quest": "QEST-F",
            "toDos": [said("passed", &more)]},
    });
    sessions.as_array_mut().expect("the sessions").push(heir);
    says.send(sessions).expect("the stand-in node runs");
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:passed"]["of"] == "YAWL02/s-yawl"
    });
    assert_eq!(
        held["to-do:QEST-F:passed"]["state"], "done",
        "said by another as its own, it is told done from the first, never waiting on him"
    );
    // The wait only bounds how long a daemon that never sends is waited
    // on.
    let first = steers
        .recv_timeout(Duration::from_secs(30))
        .unwrap_or_default();
    assert_eq!(
        (
            &first["address"],
            &first["steer"]["want"],
            &first["steer"]["value"]
        ),
        (
            &json!("YAWL02"),
            &json!("to-do:QEST-F:passed"),
            &json!("done")
        ),
        "the first send of his done is to that session, none having gone to the one \
         that ended: {first}"
    );
    let told_of = heard_until(&journal, "is owed the session YAWL02 now");
    assert_eq!(
        told_of.last().map(String::as_str),
        Some(
            "<6>the done given on \"QEST-F:passed\" rested for the session SKIFF1, which has \
             ended, and is owed the session YAWL02 now, which says that to-do as its own"
        ),
        "and the journal is told whose it is now: {told_of:?}"
    );
}

#[test]
fn his_done_resting_for_a_session_that_ended_goes_to_one_that_only_loads_its_hypha() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    says.send(elsewhere(&json!([said("loaded", &more)])))
        .expect("the stand-in node runs");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    let mut ended = elsewhere(&json!([]));
    ended[0]["presence"] = json!({"session": "s-skiff", "quest": "QEST-F",
        "ended": "2026-12-17T04:00:00Z"});
    says.send(ended.clone()).expect("the stand-in node runs");
    told(&mut client, &mut held, |held| {
        let loaded = held.get("to-do:QEST-F:loaded");
        loaded.is_some_and(|loaded| loaded["item"]["owner"]["state"] == "ended")
    });
    let done = ask_of(&held, "loaded", "done", 2);
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his done on it is taken: {answer}");
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:loaded"]["state"] == "done"
    });
    // A session that takes the hypha up says none of the ended one's
    // to-dos: no to-do reads otherwise by it.
    let mut sessions = ended;
    let next = json!({
        "key": "session:s-yawl", "kind": "session", "address": "YAWL02", "here": false,
        "machine": "harbour", "state": "running",
        "presence": {"session": "s-yawl", "quest": "QEST-F", "toDos": [], "toDosHeld": []},
    });
    sessions.as_array_mut().expect("the sessions").push(next);
    says.send(sessions).expect("the stand-in node runs");
    // The wait only bounds how long a daemon that never sends is waited
    // on.
    let first = steers
        .recv_timeout(Duration::from_secs(30))
        .unwrap_or_default();
    assert_eq!(
        (
            &first["address"],
            &first["steer"]["want"],
            &first["steer"]["value"],
            &first["steer"]["raised"]
        ),
        (
            &json!("YAWL02"),
            &json!("to-do:QEST-F:loaded"),
            &json!("done"),
            &json!(1)
        ),
        "the first send of his done is to the session with the hypha loaded, under the \
         saying he answered, none having gone to the one that ended: {first}"
    );
    let told_of = heard_until(&journal, "is owed the session YAWL02 now");
    assert_eq!(
        told_of.last().map(String::as_str),
        Some(
            "<6>the done given on \"QEST-F:loaded\" for the session SKIFF1, which has ended, \
             is owed the session YAWL02 now, which has that to-do's hypha loaded"
        ),
        "and the journal is told whose it is now: {told_of:?}"
    );
    assert_eq!(
        (
            &held["to-do:QEST-F:loaded"]["state"],
            &held["to-do:QEST-F:loaded"]["of"]
        ),
        (&json!("done"), &json!("SKIFF1/s-skiff")),
        "it stays his done on the to-do the ended session said, never waiting on him"
    );
}

// A session elsewhere can name any key, a quest of this machine's own
// among them, with a signal already true. What is found of its to-do is
// kept apart from the folder's: in no file the harness here reads or the
// daemon reads back as it starts, and gone the moment the folder says
// that key, whose own to-do is then judged by what it says itself. So is
// Joel's word on its to-do: his done on a far session's words is never
// his done on the folder's to-do that takes the key after.
#[test]
fn what_is_found_of_one_said_elsewhere_never_stands_for_the_folders() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    // The stand-in machine booted at 04:53:20Z on 9 November.
    let booted = json!({"raisedAt": "2026-11-09T04:00:00Z", "doneWhen": {"signal": "boot"}});
    let named = said(
        "named",
        &json!({"raisedAt": "2026-11-09T04:00:00Z", "done": "signal:boot", "machine": "laptop"}),
    );
    let asked = said("asked", &json!({"done": "person"}));
    says.send(elsewhere(&json!([named, asked])))
        .expect("the stand-in node runs");
    let daemon = following(dir, &json!([said("homes", &booted)]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    let found = |held: &BTreeMap<String, Value>, id: &str, state: &str| {
        held.get(&format!("to-do:QEST-F:{id}"))
            .is_some_and(|one| one["verdict"]["state"] == state)
    };
    told(&mut client, &mut held, |held| {
        found(held, "named", "done") && found(held, "homes", "done")
    });
    let verdicts = daemon.folder().join("verdicts.json");
    let kept = fs::read_to_string(&verdicts).expect("the verdicts are written");
    assert!(
        kept.contains("QEST-F:homes") && !kept.contains("QEST-F:named"),
        "only what is found of the folder's goes in the file: {kept}"
    );
    let done = ask_of(&held, "asked", "done", 2);
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(
        answer["done"], true,
        "Joel's done on one is taken: {answer}"
    );
    let word = fs::read_to_string(daemon.folder().join("settled.json")).unwrap_or_default();
    assert!(
        !word.contains("QEST-F:asked"),
        "and is in no file the folder's to-do of that key is read by: {word}"
    );
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:asked"]["state"] == "done"
    });
    let waits = json!({"title": "The folder's", "doneWhen": {"signal": "signin:never"}});
    let own = json!({"title": "The folder's"});
    folder_says(
        daemon.folder(),
        &json!([
            said("homes", &json!({})),
            said("named", &waits),
            said("asked", &own)
        ]),
    );
    let folders = |held: &BTreeMap<String, Value>, id: &str| {
        held[&format!("to-do:QEST-F:{id}")]["item"]["title"] == "The folder's"
    };
    told(&mut client, &mut held, |held| {
        folders(held, "named") && folders(held, "asked")
    });
    let asked = &held["to-do:QEST-F:asked"];
    assert_eq!(
        (&asked["state"], asked.get("joel")),
        (&json!("later"), None),
        "the folder's to-do of a key he marked done as a far session's isn't done by it: {asked}"
    );
    // The row he was shown was the far session's: its act, sent late,
    // is on a to-do that is no longer the one shown.
    let late = client.ask_hearing(&done, |said| take(&mut held, said));
    let word = fs::read_to_string(daemon.folder().join("settled.json")).unwrap_or_default();
    assert_eq!(
        (&late["error"]["code"], word.contains("QEST-F:asked")),
        (&json!("changed"), false),
        "an act on the far to-do is refused once the folder holds its key: {late}, {word}"
    );
    // The folder's own, as the shell asks of what it lists itself.
    let plain = json!({"id": 3, "ask": "act", "act": "done", "item": "QEST-F:asked"});
    let answer = client.ask_hearing(&plain, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his done on the folder's: {answer}");
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:asked"]["state"] == "done"
    });
    let word = fs::read_to_string(daemon.folder().join("settled.json")).expect("his word's file");
    assert!(
        word.contains("QEST-F:asked"),
        "and his done on the folder's is in his word's file: {word}"
    );
    let named = &held["to-do:QEST-F:named"];
    assert_eq!(
        (&named["state"], &named["verdict"]["state"]),
        (&json!("later"), &json!("waiting")),
        "the folder's to-do of that key is judged by its own signal, not found done: {named}"
    );
    let kept = fs::read_to_string(&verdicts).expect("the verdicts are written");
    assert!(
        kept.contains("QEST-F:named"),
        "and what is found of it, the folder's now, is written: {kept}"
    );
}

// A presence may say any number of to-dos: only its first sixteen are
// listed (far.rs's own cases), and what the daemon makes of that is said
// to its journal, at warning.
#[test]
fn a_signal_of_the_folders_is_judged_only_for_the_machine_it_names() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    says.send(elsewhere(&json!([])))
        .expect("the stand-in node runs");
    // The stand-in machine booted at 04:53:20Z on 9 November, and the
    // stand-in node names it laptop.
    let booted = |machine: &str| {
        json!({"raisedAt": "2026-11-09T04:00:00Z", "doneWhen": {"signal": "boot"},
            "where": {"machine": machine}})
    };
    let items = json!([
        said("here", &booted("Laptop")),
        said("away", &booted("harbour")),
        said("loose", &booted("the desk")),
    ]);
    let daemon = following(dir, &items);
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    let state = |held: &BTreeMap<String, Value>, id: &str| {
        let one = held.get(&format!("to-do:QEST-F:{id}"));
        one.map_or(Value::Null, |one| one["verdict"]["state"].clone())
    };
    // One pass judges all three, so once this machine's own are found
    // done the other's has been judged as it will be.
    told(&mut client, &mut held, |held| {
        state(held, "here") == "done" && state(held, "loose") == "done"
    });
    assert_eq!(
        state(&held, "away"),
        Value::Null,
        "this machine's boot was taken for the boot of the machine an item names"
    );
    let kept = fs::read_to_string(daemon.folder().join("verdicts.json"));
    let kept = kept.expect("the verdicts are written");
    assert!(
        kept.contains("QEST-F:here") && !kept.contains("QEST-F:away"),
        "a verdict was written of an item that names another machine: {kept}"
    );
}

#[test]
fn the_journal_is_told_of_a_session_that_says_more_than_are_listed() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    let items: Vec<Value> = (0..17)
        .map(|at| said(&format!("item-{at:02}"), &json!({"done": "person"})))
        .collect();
    says.send(elsewhere(&json!(items)))
        .expect("the stand-in node runs");
    let (_daemon, journal) = following_heard(dir, &json!([]));
    let lines = heard_until(&journal, "to-dos");
    assert_eq!(
        lines.last().map(String::as_str),
        Some(
            "<4>the session SKIFF1 on another machine says more than 16 to-dos, and those past \
             its first 16 aren't listed"
        ),
        "the journal is told, at warning: {lines:?}"
    );
}

// His done is not undone by a raising alone (DM2UB0, 2026-12-18): its
// session counts each time it says the to-do anew, and while no word
// has come that the session took his done, one said again asking the
// same stays done and his done is sent for the saying said now. Once
// its session took the done, one it says again waits on him again.
#[test]
fn his_done_stands_through_its_to_do_said_again_until_its_session_took_it() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let again = |count: u64| {
        // Said again in place it waits since when it did, and raised
        // again once its session took his done, since another time.
        let hour = if count < 3 { 19 } else { 20 };
        let more = json!({"done": "person", "ready": true, "said": count,
            "raisedAt": format!("2026-12-17T{hour}:00:00.000Z")});
        elsewhere(&json!([said("again", &more)]))
    };
    says.send(again(1)).expect("the stand-in node runs");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    let state = |held: &BTreeMap<String, Value>| {
        let record = held.get("to-do:QEST-F:again");
        record.map_or(Value::Null, |record| record["state"].clone())
    };
    told(&mut client, &mut held, |held| state(held) == "now");
    let done = ask_of(&held, "again", "done", 2);
    assert_eq!(
        done["said"]
            .as_str()
            .map(|said| said.starts_with("1 [\"again\"")),
        Some(true),
        "its act's ask says what its row shows, the saying's count first: {done}"
    );
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(
        answer["done"], true,
        "his done on its first saying: {answer}"
    );
    told(&mut client, &mut held, |held| state(held) == "done");
    // The waits only bound how long a daemon that never sends is
    // waited on. The stand-in node refuses the first steer it is asked.
    let wait = Duration::from_secs(30);
    let refused = steers.recv_timeout(wait).unwrap_or_default();
    assert_eq!(
        refused["steer"]["raised"], 1,
        "his done is sent for the saying he answered: {refused}"
    );
    says.send(again(2)).expect("the stand-in node runs");
    let sent = std::iter::from_fn(|| steers.recv_timeout(wait).ok());
    let borne = sent.take(3).find(|steer| steer["steer"]["raised"] == 2);
    let borne = borne.unwrap_or_default();
    assert_eq!(
        (
            &borne["address"],
            &borne["steer"]["want"],
            &borne["steer"]["value"]
        ),
        (
            &json!("SKIFF1"),
            &json!("to-do:QEST-F:again"),
            &json!("done")
        ),
        "said again by a session no word of whose taking had come, his done is sent \
         to it for the saying it says now: {borne}"
    );
    let stands = heard_until(&journal, "stands though")
        .pop()
        .unwrap_or_default();
    assert_eq!(
        stands,
        "<6>the done given on \"QEST-F:again\" stands though the session SKIFF1 says that \
         to-do again: no word that the session took the done had come, so the done is \
         sent to it again for the saying it says now, and the to-do stays done for the \
         person",
        "and the journal is told so"
    );
    says.send(talked(&borne["steer"]["id"], "delivered", ""))
        .expect("the stand-in node runs");
    heard_until(&journal, "was taken");
    let mut afresh = BTreeMap::new();
    take(
        &mut afresh,
        &daemon.client().ask(&json!({"id": 1, "ask": "watch"})),
    );
    assert_eq!(
        (state(&afresh), state(&held)),
        (json!("done"), json!("done")),
        "and it stays done for him all the while"
    );
    says.send(again(3)).expect("the stand-in node runs");
    told(&mut client, &mut held, |held| state(held) == "now");
    assert_eq!(
        held["to-do:QEST-F:again"].get("joel"),
        None,
        "said again by its session after that session took his done, it waits on him \
         again"
    );
    let late = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(
        late["error"]["code"], "changed",
        "and a press on its row as it read before that saying is refused: {late}"
    );
}

// A to-do of a session that goes by no address of an address's shape
// is listed, but a done on it could be told to nobody, so it offers
// its put-off alone.
#[test]
fn one_whose_session_goes_by_no_address_offers_its_put_off_alone() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    let mut nameless = elsewhere(&json!([said("again", &more)]));
    nameless[0]["address"] = json!("a-session-id-and-no-address");
    says.send(nameless).expect("the stand-in node runs");
    let daemon = following(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        let record = held.get("to-do:QEST-F:again");
        record.is_some_and(|record| record["of"] == "/s-skiff")
    });
    let record = &held["to-do:QEST-F:again"];
    assert_eq!(
        (
            ask_of(&held, "again", "done", 3),
            &ask_of(&held, "again", "notNow", 3)["of"],
            &record["far"]
        ),
        (json!({"id": 3}), &json!("/s-skiff"), &json!(true)),
        "one whose session goes by no address is far and offers its put-off alone: {record}"
    );
}

// His done on a to-do a session elsewhere said is handed to that
// session through the node, asked to steer it by its address, and is
// sent again by itself once the node refuses it, the journal told of
// the refusal and of the send that got there.
#[test]
fn his_done_is_steered_to_its_session_and_sent_again_by_itself_once_refused() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1});
    says.send(elsewhere(&json!([said("handed", &more)])))
        .expect("the stand-in node runs");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:handed")
    });
    let done = ask_of(&held, "handed", "done", 2);
    let before = jiff::Timestamp::from_millisecond(jiff::Timestamp::now().as_millisecond());
    let before = before.expect("now, to the millisecond");
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his done on it: {answer}");
    // The waits only bound how long a daemon that never sends is
    // waited on.
    let wait = Duration::from_secs(30);
    let first = steers.recv_timeout(wait).unwrap_or_default();
    let at = first["steer"]["at"].clone();
    let id = first["steer"]["id"].clone();
    assert_eq!(
        first,
        json!({"id": 2, "ask": "steer", "address": "SKIFF1", "steer": {
            "act": "answer", "want": "to-do:QEST-F:handed", "from": "joel",
            "value": "done", "raised": 1, "at": at, "id": id}}),
        "to steer its session by its address with an answer of done to that saying"
    );
    assert!(
        id.as_str().is_some_and(|id| id.starts_with("answer-")),
        "under the name of a talk its session says how it went on: {id}"
    );
    let gave = at
        .as_str()
        .and_then(|at| at.parse::<jiff::Timestamp>().ok());
    assert!(
        gave.is_some_and(|gave| before <= gave && gave <= jiff::Timestamp::now())
            && at.as_str().map(str::len) == Some(24),
        "given when he gave it, as the harness writes a time: {at}, asked after {before}"
    );
    let missed = heard_until(&journal, "hasn't reached");
    let line = missed.last().map_or("", String::as_str);
    assert!(
        line.starts_with("<4>a done given on \"QEST-F:handed\" hasn't reached the session SKIFF1,")
            && line.contains("the node said \"harbour is out of reach\""),
        "the journal is told of the send refused, in the node's words: {missed:?}"
    );
    let mut again = steers.recv_timeout(wait).unwrap_or_default();
    let anew = again["steer"]["id"].clone();
    assert!(
        anew.is_string() && anew != id,
        "sent again by itself, under a name of its own: {anew} after {id}"
    );
    again["steer"]["id"] = id;
    assert_eq!(again, first, "the same done");
    let reached = heard_until(&journal, "reached the inbox");
    assert_eq!(
        reached.last().map(String::as_str),
        Some(
            "<6>the done given on \"QEST-F:handed\" reached the inbox of the session SKIFF1 \
             on send 2"
        ),
        "and the journal is told of the send that got there: {reached:?}"
    );
}

/// What the stand-in node's watch of its talks is told as the session
/// SKIFF1 says `stage` of the send named `id`, with `why`.
fn talked(id: &Value, stage: &str, why: &str) -> Value {
    let id = id.as_str().unwrap_or_default();
    json!({"talks": {"id": 2, "changed": [{"key": format!("talk:SKIFF1/{id}"),
        "kind": "talk", "address": "SKIFF1", "id": id,
        "lines": [{"stage": stage, "why": why, "at": "2026-12-17T20:00:00.000Z"}]}]}})
}

/// Whether the record of QEST-F's to-do `turned` says his done on it
/// awaits its session's word.
fn awaits(held: &BTreeMap<String, Value>) -> bool {
    let record = &held["to-do:QEST-F:turned"];
    record["state"] == "done" && record["awaiting"]["since"].is_string()
}

// His done handed to a session is not taken until that session says
// so: one it turns back waits on him again, its record saying why and
// how often, the journal told how long the why is and none of its
// letters, kept on this machine's disk; a done there is sent anew under
// a new name, and one the session takes is told taken.
#[test]
fn his_done_its_session_turns_back_waits_on_him_again_saying_why_until_it_is_taken() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let more = json!({"done": "person", "ready": true, "said": 1,
        "raisedAt": "2026-12-17T19:00:00.000Z"});
    says.send(elsewhere(&json!([said("turned", &more)])))
        .expect("the stand-in node runs");
    let kept = dir.join("state/far.json");
    let (daemon, journal) = following_heard(dir, &json!([]));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    told(&mut client, &mut held, |held| {
        held.contains_key("to-do:QEST-F:turned")
    });
    let state = |held: &BTreeMap<String, Value>| held["to-do:QEST-F:turned"]["state"].clone();
    let mark = |held: &BTreeMap<String, Value>| held["to-do:QEST-F:turned"]["turnedBack"].clone();
    // The waits only bound how long a daemon that never sends is
    // waited on. The stand-in node refuses the first steer it is asked.
    let wait = Duration::from_secs(30);
    let mut asked = 2;
    let mut handed = |client: &mut daemon_client::Client, held: &mut BTreeMap<String, Value>| {
        let done = ask_of(held, "turned", "done", asked);
        asked += 1;
        let answer = client.ask_hearing(&done, |said| take(held, said));
        assert_eq!(answer["done"], true, "his done on it: {answer}");
        steers.recv_timeout(wait).unwrap_or_default()["steer"]["id"].clone()
    };
    let refused = handed(&mut client, &mut held);
    let first = steers.recv_timeout(wait).unwrap_or_default()["steer"]["id"].clone();
    assert!(
        refused.is_string() && first.is_string() && refused != first,
        "each send names a talk of its own: {refused} and then {first}"
    );
    told(&mut client, &mut held, |held| state(held) == "done");
    let why = "nothing here waits for it any more, so nothing took it";
    says.send(talked(&refused, "failed", why))
        .expect("the stand-in node runs");
    says.send(talked(&first, "failed", why))
        .expect("the stand-in node runs");
    told(&mut client, &mut held, |held| state(held) == "now");
    let back = mark(&held);
    assert_eq!(
        (
            &back["why"],
            &back["times"],
            &back["last"],
            back["at"].is_string()
        ),
        (&json!(why), &json!(1), &back["at"], true),
        "turned back by its session it waits on him again, its record saying why, once, \
         and since when; a word under the name of a send the node refused is none: {back}"
    );
    let last = |words: &str| heard_until(&journal, words).pop().unwrap_or_default();
    assert_eq!(
        last("was turned back"),
        "<4>the done given on \"QEST-F:turned\" for the session SKIFF1 was turned back by \
         that session: 54 letters of why",
        "the journal is told so, and how long the why is"
    );
    let written = fs::read_to_string(&kept).unwrap_or_default();
    let written = serde_json::from_str::<Value>(&written).unwrap_or_default();
    let beside = &written["kept"]["QEST-F:turned"];
    assert_eq!(
        (&beside["turned"]["why"], beside.get("done")),
        (&json!(why), None),
        "the mark is kept beside its to-do, and his done there no longer: {beside}"
    );
    let second = handed(&mut client, &mut held);
    assert!(
        second.is_string() && second != first,
        "a done on the row that came back is sent under a new name: {second} after {first}"
    );
    told(&mut client, &mut held, |held| state(held) == "done");
    says.send(talked(&second, "failed", ""))
        .expect("the stand-in node runs");
    told(&mut client, &mut held, |held| state(held) == "now");
    let again = mark(&held);
    assert_eq!(
        (&again["at"], &again["times"], &again["why"]),
        (&back["at"], &json!(2), &json!("")),
        "turned back again it keeps when it first was, and counts: {again}"
    );
    assert_eq!(
        last("was turned back again"),
        "<4>the done given on \"QEST-F:turned\" for the session SKIFF1 was turned back \
         again, 2 times: no why given",
        "and the journal is told how often"
    );
    let third = handed(&mut client, &mut held);
    // Handed, its record says it awaits its session's word, until that
    // session takes it.
    told(&mut client, &mut held, awaits);
    says.send(talked(&third, "delivered", ""))
        .expect("the stand-in node runs");
    told(&mut client, &mut held, |held| !awaits(held));
    assert_eq!(
        (last("was taken").as_str(), state(&held)),
        (
            "<6>the done given on \"QEST-F:turned\" was taken by the session SKIFF1",
            json!("done")
        ),
        "one its session takes is told taken, and stays his word"
    );
}

// His done on a to-do of this machine's folder was kept in a file no
// harness reads, so the session that said the to-do never heard it.
// It is handed to that session as a far one's is, and until a session
// took it the to-do raised again asking the same stays done.
#[test]
fn his_done_on_one_of_the_folders_is_steered_to_its_session_and_stands_through_a_raising() {
    let dir = tempfile::tempdir().unwrap().keep();
    let (says, steers) = node_steering(&dir.join("node.sock"));
    let home = elsewhere(&json!([]))[1].clone();
    says.send(json!([home.clone()]))
        .expect("the stand-in node runs");
    let near = |count: u64, raised: &str| {
        let owner = json!({"address": "HOME01", "session": "s-home", "sandbox": "none"});
        let more = json!({"done": "person", "ready": true, "said": count, "raisedAt": raised,
            "owner": owner});
        json!([said("near", &more)])
    };
    let daemon = following(dir.clone(), &near(3, "2026-12-18T09:00:00.000Z"));
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    let key = "to-do:QEST-F:near";
    told(&mut client, &mut held, |held| held.contains_key(key));
    let done = json!({"id": 2, "ask": "act", "act": "done", "item": "QEST-F:near"});
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "his done on it is taken: {answer}");
    told(&mut client, &mut held, |held| held[key]["state"] == "done");
    // A session takes a done only on a to-do of the hypha it has
    // loaded, so nothing is sent until the node says this one has.
    let unsent = steers.recv_timeout(Duration::from_millis(300)).ok();
    assert_eq!(
        unsent, None,
        "his done is sent to no session that runs without the to-do's hypha loaded"
    );
    let mut loaded = home;
    loaded["presence"] = json!({"session": "s-home", "quest": "QEST-F", "toDos": [],
        "toDosHeld": []});
    says.send(json!([loaded])).expect("the stand-in node runs");
    // The waits only bound how long a daemon that never sends is
    // waited on.
    let patience = Duration::from_secs(30);
    let sent = |steer: &Value| {
        let answer = &steer["steer"];
        let (to, want) = (steer["address"].clone(), answer["want"].clone());
        (to, want, answer["value"].clone(), answer["raised"].clone())
    };
    let its = |raised: u64| (json!("HOME01"), json!(key), json!("done"), json!(raised));
    let first = steers.recv_timeout(patience).unwrap_or_default();
    assert_eq!(
        (sent(&first), &first["steer"]["from"]),
        (its(3), &json!("joel")),
        "his done on the folder's is sent to the session that said it, by its address \
         and for the saying it says: {first}"
    );
    // The stand-in node refused that first send, so no session took
    // his done as the to-do is raised again.
    folder_says(&dir, &near(4, "2026-12-18T10:00:00.000Z"));
    // The refused send of the saying before may be tried once more
    // first, where the daemon is slow to hear the folder.
    let mut again = steers.recv_timeout(patience).unwrap_or_default();
    while sent(&again) == its(3) {
        again = steers.recv_timeout(patience).unwrap_or_default();
    }
    assert_eq!(
        sent(&again),
        its(4),
        "raised again asking the same, it is sent for the saying said now: {again}"
    );
    told(&mut client, &mut held, |held| {
        held[key]["item"]["said"] == 4
    });
    assert_eq!(
        (
            &held[key]["state"],
            &held[key]["joel"]["said"],
            held[key]["joel"].get("anew")
        ),
        (&json!("done"), &json!("done"), None),
        "and stays done for him: a done no session took is not undone by a raising"
    );
}
