//! The stand-in node of the cases of `mycelium claims`
//! (tests/claims.rs): the socket it answers at, and how it says each
//! session a case names stands.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

/// Long before any grace: an end a node first saw then.
pub const LONG_AGO: &str = "2026-01-01T00:00:00Z";

/// A socket at `path` that answers the first line asked on each
/// connection as a node answers how sessions stand and hangs up, as
/// a worker socket does, keeping every line it was asked.
pub fn stand_in(path: &Path) -> Arc<Mutex<Vec<Value>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            let Some(Ok(line)) = BufReader::new(stream).lines().next() else {
                continue;
            };
            let asked: Value = serde_json::from_str(&line).expect("a line of JSON is asked");
            let answer = node(&asked);
            heard.lock().expect("what was asked").push(asked);
            let _ = writeln!(writing, "{answer}");
        }
    });
    asked
}

/// What a node answers `asked`: each session it knows one way, one
/// whose id begins `0f` as ended long ago by `own`, `seen` and
/// `leaving`, as a node says of a session it watched, `0c5a` by
/// `own` alone, as a node older than
/// `seen` noted it, `0c5b` by the two the other way about, `0c5c`
/// to `0c5f` by lists near the two that aren't them, `0c6a` by
/// `own` alone as this is asked and `0c6b` so with no time that
/// reads, `0c70` by `own`, `seen` then `leaving`, as a node says of
/// a session it watched, `0c71` by `own` then `seen` and no more,
/// as it says of one it didn't, `0c72` so as this is asked, `0c73`
/// by `own` then `leaving`, `0c74` by `own`, `seen` then a word
/// that is no rule of these, `0c75` by `session` then `spoke`, as
/// a node is to say the rules `0c57` ends by, any other as
/// not known, `0c9a` left out of its answer, and an ask naming
/// `0bad` or `0zad` refused.
fn node(asked: &Value) -> Value {
    let Some(ids) = asked["Stands"].as_array() else {
        return json!({"Err": "not a request: no ask of how sessions stand"});
    };
    if ids.iter().any(|id| id == "0bad" || id == "0zad") {
        return json!({"Err": "this node says nothing of how sessions stand"});
    }
    let now = jiff::Timestamp::now();
    let two_days = (now - jiff::SignedDuration::from_hours(48)).to_string();
    let now = now.to_string();
    let stands: serde_json::Map<String, Value> = (ids.iter())
        .filter_map(Value::as_str)
        .filter(|id| *id != "0c9a")
        .map(|id| {
            let stands = match id {
                "0c51" => json!({"is": "runs"}),
                "0c52" => json!({"is": "parked"}),
                "0c53" => json!({"is": "carried", "to": "kestrel"}),
                "0c00" | "0c54" | "0c64" | "0c70" | "0cff" => {
                    json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen", "leaving"]})
                }
                "0c48" => {
                    json!({"is": "ended", "since": two_days, "by": ["own", "seen", "leaving"]})
                }
                "0c55" => json!({"is": "ended", "since": now, "by": ["own", "seen", "leaving"]}),
                "0c56" => json!({"is": "ended", "since": LONG_AGO}),
                "0c57" => json!({"is": "ended", "since": LONG_AGO, "by": ["seat", "spoke"]}),
                "0c58" => {
                    json!({"is": "ended", "since": LONG_AGO,
                           "by": ["own", "seen", "leaving", "later"]})
                }
                "0c59" => {
                    json!({"is": "ended", "since": "no time", "by": ["own", "seen", "leaving"]})
                }
                "0c5a" => json!({"is": "ended", "since": LONG_AGO, "by": ["own"]}),
                "0c5b" => json!({"is": "ended", "since": LONG_AGO, "by": ["seen", "own"]}),
                "0c5c" => json!({"is": "ended", "since": LONG_AGO, "by": ["seen"]}),
                "0c5d" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "later"]}),
                "0c5e" => {
                    json!({"is": "ended", "since": LONG_AGO,
                           "by": ["later", "own", "seen", "leaving"]})
                }
                "0c5f" => {
                    json!({"is": "ended", "since": LONG_AGO,
                           "by": ["own", "seen", "leaving", "leaving"]})
                }
                "0c6a" => json!({"is": "ended", "since": now, "by": ["own"]}),
                "0c6b" => json!({"is": "ended", "since": "no time", "by": ["own"]}),
                "0c71" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen"]}),
                "0c72" => json!({"is": "ended", "since": now, "by": ["own", "seen"]}),
                "0c73" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "leaving"]}),
                "0c74" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen", "later"]}),
                "0c75" => json!({"is": "ended", "since": LONG_AGO, "by": ["session", "spoke"]}),
                ended if ended.starts_with("0f") => {
                    json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen", "leaving"]})
                }
                _ => json!({"is": "unknown"}),
            };
            (id.to_owned(), stands)
        })
        .collect();
    json!({"Ok": {"Stands": stands}})
}
