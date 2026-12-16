//! What the tests of `mycelium vita` share: a stand-in that answers as
//! a node does, each kind with the records a test gives it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value, json};

/// What a stand-in node holds: each kind it serves and that kind's
/// records. A kind it holds none of it refuses, in a node's words.
pub type Held = Map<String, Value>;

/// A socket at `path` answering the daemon interface's hello and each
/// list of a kind `held` holds, refusing any other kind as a node
/// refuses one it doesn't serve; with every list it was asked.
pub fn stand_in(path: &Path, held: Held) -> Arc<Mutex<Vec<Value>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                let ask: Value = serde_json::from_str(&line).expect("a line of JSON is asked");
                let answer = answered(&held, &ask);
                heard.lock().expect("what was asked").push(ask);
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    asked
}

/// What a node holding `held` answers `ask`.
fn answered(held: &Held, ask: &Value) -> Value {
    let id = ask["id"].clone();
    if ask["ask"] == "hello" {
        return json!({"id": id, "version": 1, "domain": "node", "state": "answering", "kinds": {}});
    }
    let kind = ask["kind"].as_str().unwrap_or_default();
    match held.get(kind) {
        Some(records) if ask["ask"] == "list" => json!({"id": id, "records": records, "took": 0}),
        _ => json!({"id": id, "error": {
            "code": "unknown-kind", "message": format!("this node holds no \"{kind}\""),
        }}),
    }
}
