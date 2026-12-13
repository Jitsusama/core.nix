//! The daemon following a stand-in node: a to-do a session on another
//! machine says in its presence told the shell beside the folder's,
//! worded as one, its signal judged as this machine gives it, its check
//! left to its session, Joel's word on it kept as on any, a key the
//! folder says left the folder's, and each gone once its session says
//! it no more.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::mpsc::{self, Sender};
use std::thread;

use daemon_client::Daemon;
use serde_json::{Value, json};

mod started;
mod watching;
use started::{begun, command, written};
use watching::{take, told};

/// A stand-in node at `socket`: whatever is sent it, the sessions whole,
/// it says to the one watch opened on it, as a node answers a watch of
/// its sessions; a watch of any other kind it refuses, as a node does one
/// it keeps no records of. It ends with its sender.
fn node(socket: &Path) -> Sender<Value> {
    let listener = UnixListener::bind(socket).expect("the stand-in node's socket is bound");
    let (says, said) = mpsc::channel::<Value>();
    thread::spawn(move || {
        let (mut watch, _) = listener.accept().expect("the daemon opens its watch");
        let asked = BufReader::new(watch.try_clone().expect("the watch is read too"));
        let asks = asked.lines().map_while(Result::ok);
        let mut asks = asks.filter_map(|line| serde_json::from_str::<Value>(&line).ok());
        let wanted = asks.find(|ask| ask["ask"] == "watch");
        if wanted.is_none_or(|watch| watch["kind"] != "session") {
            let refused = json!({"id": 2, "error": {"code": "unknown-kind", "message": ""}});
            writeln!(watch, "{refused}").expect("the watch is told it's refused");
            return;
        }
        for sessions in said {
            let answer = json!({"id": 2, "records": sessions});
            if writeln!(watch, "{answer}").is_err() {
                return;
            }
        }
    });
    says
}

/// A session on another machine whose presence says `items`.
fn elsewhere(items: &Value) -> Value {
    json!([{
        "key": "session:s-skiff", "kind": "session", "address": "SKIFF1", "here": false,
        "machine": "harbour", "state": "running",
        "presence": {"session": "s-skiff", "toDos": items},
    }])
}

#[test]
fn a_to_do_said_on_another_machine_is_told_judged_and_goes_with_its_saying() {
    let dir = tempfile::tempdir().unwrap().keep();
    let says = node(&dir.join("node.sock"));
    let said = |id: &str, more: Value| {
        let mut item = json!({"quest": "QEST-F", "id": id, "title": id, "minutes": 2});
        for (name, value) in more.as_object().expect("more fields") {
            item[name] = value.clone();
        }
        item
    };
    // The stand-in machine booted at 04:53:20Z on 9 November.
    let items = json!([
        said(
            "booted",
            json!({"raisedAt": "2026-11-09T04:00:00Z", "done": "person",
            "readyBy": "signal:boot", "machine": "laptop"})
        ),
        said(
            "checked",
            json!({"done": "check", "doneWhen": {"check": "touch /planted"}})
        ),
        said("both", json!({"done": "person", "ready": true})),
    ]);
    says.send(elsewhere(&items))
        .expect("the stand-in node runs");
    let mut command = command(&dir, Path::new("none"));
    let socket = dir.join("daemons/to-do.sock");
    command.arg("--node").arg(dir.join("node.sock"));
    command.arg("--settled").arg(dir.join("settled.json"));
    command.arg("--words");
    command.arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/words.json"));
    command.arg("--socket").arg(&socket);
    written(
        &dir.join("waiting/QEST-F.json"),
        r#"{"v":2,"quest":"QEST-F","items":[{"id":"both","title":"The folder's"}]}"#,
    );
    let daemon = Daemon::served(begun(&mut command), socket, dir);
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
            &json!({"session": "s-skiff", "address": "SKIFF1"}),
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
    let done = json!({"id": 2, "ask": "act", "act": "done", "item": "QEST-F:checked"});
    let answer = client.ask_hearing(&done, |said| take(&mut held, said));
    assert_eq!(answer["done"], true, "Joel's word on one is kept: {answer}");
    told(&mut client, &mut held, |held| {
        held["to-do:QEST-F:checked"]["state"] == "done"
    });
    let kept = fs::read_to_string(daemon.folder().join("settled.json")).expect("his word's file");
    assert!(
        kept.contains("QEST-F:checked"),
        "in the file every word of his is kept in: {kept}"
    );
    says.send(elsewhere(&json!([])))
        .expect("the stand-in node runs");
    told(&mut client, &mut held, |held| {
        !held.contains_key("to-do:QEST-F:booted") && !held.contains_key("to-do:QEST-F:checked")
    });
    assert!(
        held.contains_key("to-do:QEST-F:both"),
        "the folder's stays when its session says none: {held:?}"
    );
}
