//! A node standing in for the tests: it answers the hello, a watch of
//! cells with the records it holds when asked and then each change
//! handed to it, a get with the session it was given, or with why
//! not where that session's record says it's refused, and a list of
//! its sessions with since when each wants its person.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{Value, json};

/// A folder of the test's own, gone with it.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new() -> Self {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let unique = format!(
            "portal-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&path).expect("a folder of the test's own");
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct StandIn {
    pub socket: PathBuf,
    /// Hands the watch another answer's fields, as `{"changed": [..]}`;
    /// `{"holds": [..]}` is said to nobody, and is the cells a watch
    /// opened from then on is answered with; null hangs the watch up.
    pub say: Sender<Value>,
    _folder: Folder,
}

/// Answers one connection's asks, and then, where it asked to watch,
/// tells it each change the test says, until the test says to hang up.
fn answer(
    mut stream: UnixStream,
    cells: &Mutex<Value>,
    session: &Value,
    said: &Mutex<Receiver<Value>>,
) {
    let mut lines = BufReader::new(stream.try_clone().expect("its other end")).lines();
    let mut watched = false;
    while let Some(Ok(line)) = lines.next() {
        let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
        let id = asked["id"].clone();
        let answer = match asked["ask"].as_str() {
            Some("hello") => json!({"id": id, "version": 1, "domain": "node"}),
            // Cells are all it holds to watch.
            Some("watch") if asked["kind"] == "cell" => {
                watched = true;
                json!({"id": id, "records": *cells.lock().expect("the cells held")})
            }
            // A session is got only by its own key, where it has one;
            // a list of them is each of the node's sessions.
            Some("get") => {
                let asked = asked["keys"].as_array().cloned().unwrap_or_default();
                let held: Vec<Value> = sessions(session)
                    .into_iter()
                    .filter(|session| session.get("key").is_none_or(|key| asked.contains(key)))
                    .collect();
                // A session it was told to refuse is answered with
                // why, as a node answers what it won't say: an error
                // of a code and a message (docs/daemons.md).
                let refused = held
                    .iter()
                    .find_map(|session| session.get("refused").and_then(Value::as_str));
                match refused {
                    Some(why) => daemon_serve::asks::error(&id, "refused", why),
                    None => json!({"id": id, "records": held}),
                }
            }
            // Sessions are listed as a node lists them: each that has
            // a key, cut to the fields asked for and whole where none
            // are. One given as unlisted has the node answer with no
            // list at all.
            Some("list") if asked["kind"] == "session" => {
                let held = sessions(session);
                let listed: Vec<Value> = held
                    .iter()
                    .filter_map(|session| cut(session, asked["fields"].as_array()))
                    .collect();
                if held.iter().any(|session| session["unlisted"] == true) {
                    json!({ "id": id })
                } else {
                    json!({"id": id, "records": listed})
                }
            }
            _ => json!({"id": id, "error": "not here"}),
        };
        if writeln!(stream, "{answer}").is_err() || watched {
            break;
        }
    }
    if !watched {
        return;
    }
    let said = said.lock().expect("the changes to say");
    while let Ok(mut change) = said.recv() {
        if change.is_null() {
            break;
        }
        if let Some(held) = change.get("holds") {
            *cells.lock().expect("the cells held") = held.clone();
            continue;
        }
        change["id"] = json!(2);
        if writeln!(stream, "{change}").is_err() {
            break;
        }
    }
}

/// A session's record as a list gives it: with its key and kind
/// always, and of the rest only what the paths in `fields` name, each
/// a path of keys joined by dots, or all of it where no fields are
/// asked for (mycelium's PROTOCOL.md, The Daemon Interface). None for
/// one that has no key.
fn cut(session: &Value, fields: Option<&Vec<Value>>) -> Option<Value> {
    let mut listed = json!({"key": session.get("key")?, "kind": "session"});
    let Some(fields) = fields else {
        let mut whole = session.clone();
        whole["kind"] = json!("session");
        return Some(whole);
    };
    for path in fields.iter().filter_map(Value::as_str) {
        let keys: Vec<&str> = path.split('.').collect();
        let found = keys.iter().try_fold(session, |at, key| at.get(key));
        if let Some(found) = found {
            let into = keys.iter().fold(&mut listed, |at, key| &mut at[*key]);
            *into = found.clone();
        }
    }
    Some(listed)
}

/// The sessions a stand-in was given: several, or the one.
fn sessions(session: &Value) -> Vec<Value> {
    match session {
        Value::Array(all) => all.clone(),
        one => vec![one.clone()],
    }
}

pub fn start(cells: Value, session: Value) -> StandIn {
    let folder = Folder::new();
    let socket = folder.0.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a socket to stand in on");
    let (say, said) = mpsc::channel::<Value>();
    let said = Arc::new(Mutex::new(said));
    let cells = Arc::new(Mutex::new(cells));
    let held = Arc::clone(&cells);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let (cells, session, said) = (Arc::clone(&held), session.clone(), Arc::clone(&said));
            thread::spawn(move || answer(stream, &cells, &session, &said));
        }
    });
    StandIn {
        socket,
        say,
        _folder: folder,
    }
}

/// A session's cell as the node says it.
pub fn cell(address: &str, title: &str, standing: &str) -> Value {
    json!({"key": format!("cell:{address}"), "kind": "cell", "type": "session",
        "name": address, "title": title, "id": format!("id-{address}"), "standing": standing})
}
