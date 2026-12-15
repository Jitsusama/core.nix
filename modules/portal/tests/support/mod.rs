//! A node standing in for the tests: it answers the hello, a watch of
//! cells with the records it holds when asked and then each change
//! handed to it, a get with the session it was given, or with why
//! not where that session's record says it's refused, a list of
//! its sessions with since when each wants its person, and a watch
//! of sessions by their keys, told each change the test says while
//! its watcher keeps the connection, which the stand-in counts. It
//! counts each get too, and answers none while a test keeps them.

use std::io::{BufRead, BufReader, Lines, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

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
    /// What is said under `tells` goes to whoever watches a session
    /// instead, another answer's fields or the null that hangs it up.
    pub say: Sender<Value>,
    watching: Arc<AtomicUsize>,
    opened: Arc<AtomicUsize>,
    gets: Arc<Gets>,
    _folder: Folder,
}

/// The gets a stand-in was asked: how many, and whether it keeps
/// their answers to itself, which whoever waits on one is told the
/// end of.
#[derive(Default)]
struct Gets {
    asked: AtomicUsize,
    kept: Mutex<bool>,
    given: Condvar,
}

impl StandIn {
    /// How many watches of a session it has been asked for since it
    /// started, and how many of them are open now.
    pub fn watches(&self) -> (usize, usize) {
        let read = |count: &AtomicUsize| count.load(Ordering::SeqCst);
        (read(&self.opened), read(&self.watching))
    }

    /// How many gets it has been asked since it started, answered
    /// or kept.
    pub fn gets(&self) -> usize {
        self.gets.asked.load(Ordering::SeqCst)
    }

    /// Keeps each get it is asked from here unanswered, as a node
    /// slow to say a session does, until [`Self::gives_gets`].
    pub fn keeps_gets(&self) {
        *self.gets.kept.lock().expect("whether gets are kept") = true;
    }

    /// Answers the gets it kept, and each asked from here.
    pub fn gives_gets(&self) {
        *self.gets.kept.lock().expect("whether gets are kept") = false;
        self.gets.given.notify_all();
    }
}

/// What a stand-in holds, for each connection it answers.
struct Stood {
    cells: Mutex<Value>,
    session: Value,
    said: Mutex<Receiver<Value>>,
    told: Mutex<Receiver<Value>>,
    watching: Arc<AtomicUsize>,
    opened: Arc<AtomicUsize>,
    gets: Arc<Gets>,
}

/// What a connection asked to watch.
enum Watches {
    Cells,
    Sessions,
}

/// How often a watch of a session looks whether its watcher has gone.
const LOOKS: Duration = Duration::from_millis(20);

/// The sessions held that a get or a watch naming `keys` is given:
/// each by its own key, where it has one. One given with no key is
/// given whatever is asked, under the first key asked.
fn keyed(session: &Value, keys: &Value) -> Vec<Value> {
    let keys = keys.as_array().cloned().unwrap_or_default();
    sessions(session)
        .into_iter()
        .filter(|session| session.get("key").is_none_or(|key| keys.contains(key)))
        .map(|mut session| {
            if let (None, Some(key), true) = (session.get("key"), keys.first(), session.is_object())
            {
                session["key"] = key.clone();
            }
            session
        })
        .collect()
}

/// Tells a connection that watches a session each change the test
/// says, until the test hangs it up or its watcher shuts it, when the
/// watch, counted since it was answered, is counted no more.
fn follows(mut stream: UnixStream, lines: Lines<BufReader<UnixStream>>, stood: &Stood) {
    let gone = Arc::new(AtomicBool::new(false));
    let left = Arc::clone(&gone);
    // A watcher says nothing more: its lines end when it shuts.
    thread::spawn(move || {
        let _ = lines.count();
        left.store(true, Ordering::SeqCst);
    });
    while !gone.load(Ordering::SeqCst) {
        let told = stood.told.lock().expect("the changes to tell");
        let change = told.recv_timeout(LOOKS);
        drop(told);
        match change {
            Ok(mut change) if !change.is_null() => {
                change["id"] = json!(2);
                if writeln!(stream, "{change}").is_err() {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Ok(_) | Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // The thread that reads its lines holds the connection open too.
    let _ = stream.shutdown(Shutdown::Both);
    stood.watching.fetch_sub(1, Ordering::SeqCst);
}

/// Answers one connection's asks, and then, where it asked to watch,
/// tells it each change the test says, until the test says to hang up.
fn answer(mut stream: UnixStream, stood: &Stood) {
    let (cells, session, said) = (&stood.cells, &stood.session, &stood.said);
    let mut lines = BufReader::new(stream.try_clone().expect("its other end")).lines();
    let mut watched = None;
    while let Some(Ok(line)) = lines.next() {
        let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
        let id = asked["id"].clone();
        let answer = match asked["ask"].as_str() {
            Some("hello") => json!({"id": id, "version": 1, "domain": "node"}),
            Some("watch") if asked["kind"] == "cell" => {
                watched = Some(Watches::Cells);
                json!({"id": id, "records": *cells.lock().expect("the cells held")})
            }
            // Sessions are watched by their keys, as they are got.
            Some("watch") if asked["kind"] == "session" => {
                watched = Some(Watches::Sessions);
                stood.watching.fetch_add(1, Ordering::SeqCst);
                stood.opened.fetch_add(1, Ordering::SeqCst);
                json!({"id": id, "records": keyed(session, &asked["keys"])})
            }
            // A session is got only by its own key, where it has one;
            // a list of them is each of the node's sessions.
            Some("get") => {
                // Counted as it is asked, and answered once no test
                // keeps it.
                stood.gets.asked.fetch_add(1, Ordering::SeqCst);
                let kept = stood.gets.kept.lock().expect("whether gets are kept");
                drop(stood.gets.given.wait_while(kept, |kept| *kept));
                let held = keyed(session, &asked["keys"]);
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
                    .filter(|record| !murmur(record))
                    .filter_map(|session| cut(session, "session", asked["fields"].as_array()))
                    .collect();
                if held.iter().any(|session| session["unlisted"] == true) {
                    json!({ "id": id })
                } else {
                    json!({"id": id, "records": listed})
                }
            }
            // What the cells murmured is listed as its own kind: the
            // records given whose keys say they are murmurs. A
            // stand-in given none holds no such kind, as a node from
            // before it doesn't, and says so below.
            Some("list") if asked["kind"] == "murmur" && sessions(session).iter().any(murmur) => {
                let held = sessions(session);
                let murmurs = held.iter().filter(|record| murmur(record));
                let listed: Vec<Value> = murmurs
                    .filter_map(|record| cut(record, "murmur", asked["fields"].as_array()))
                    .collect();
                json!({"id": id, "records": listed})
            }
            _ => json!({"id": id, "error": "not here"}),
        };
        if writeln!(stream, "{answer}").is_err() || watched.is_some() {
            break;
        }
    }
    match watched {
        None => return,
        Some(Watches::Sessions) => return follows(stream, lines, stood),
        Some(Watches::Cells) => {}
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

/// Whether a record given to a stand-in is of something murmured,
/// which its key says, and not a session.
fn murmur(record: &Value) -> bool {
    let key = record["key"].as_str();
    key.is_some_and(|key| key.starts_with("murmur:"))
}

/// A record of `kind` as a list gives it: with its key and kind
/// always, and of the rest only what the paths in `fields` name, each
/// a path of keys joined by dots, or all of it where no fields are
/// asked for (mycelium's PROTOCOL.md, The Daemon Interface). None for
/// one that has no key.
fn cut(session: &Value, kind: &str, fields: Option<&Vec<Value>>) -> Option<Value> {
    let mut listed = json!({"key": session.get("key")?, "kind": kind});
    let Some(fields) = fields else {
        let mut whole = session.clone();
        whole["kind"] = json!(kind);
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
    let (say, says) = mpsc::channel::<Value>();
    let (cells_hear, said) = mpsc::channel::<Value>();
    let (sessions_hear, told) = mpsc::channel::<Value>();
    // What the test says goes to the watch it is said of, for as long
    // as the test is there to say anything.
    thread::spawn(move || {
        for mut said in says {
            let sent = match said.get_mut("tells").map(Value::take) {
                Some(told) => sessions_hear.send(told),
                None => cells_hear.send(said),
            };
            if sent.is_err() {
                break;
            }
        }
    });
    let (watching, opened) = (Arc::<AtomicUsize>::default(), Arc::<AtomicUsize>::default());
    let gets = Arc::<Gets>::default();
    let stood = Arc::new(Stood {
        cells: Mutex::new(cells),
        session,
        said: Mutex::new(said),
        told: Mutex::new(told),
        watching: Arc::clone(&watching),
        opened: Arc::clone(&opened),
        gets: Arc::clone(&gets),
    });
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let stood = Arc::clone(&stood);
            thread::spawn(move || answer(stream, &stood));
        }
    });
    StandIn {
        socket,
        say,
        watching,
        opened,
        gets,
        _folder: folder,
    }
}

/// A session's cell as the node says it.
pub fn cell(address: &str, title: &str, standing: &str) -> Value {
    json!({"key": format!("cell:{address}"), "kind": "cell", "type": "session",
        "name": address, "title": title, "id": format!("id-{address}"), "standing": standing})
}
