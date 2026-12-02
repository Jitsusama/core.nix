//! What another daemon holds, heard over its socket in version 1 of the
//! daemon interface (mycelium's PROTOCOL.md, The Daemon Interface): a
//! watch's records whole, then each change by key with only the fields
//! that differ, a dropped one as null, and the keys gone. The records are
//! held mended, as the shell's Daemon.qml holds them, so a change says
//! only which keys moved and what they now read. Each is followed on a
//! thread of its own ([`follow`]), its answers handed to the daemon's one
//! loop.
//!
//! Long because over half of it is its tests, one for each shape a
//! change on the wire takes; the following itself is under 400 lines.
//! It changes with the daemon interface, and with how the node says a
//! session again as its presence is written (`says_again`), the one
//! daemon's records read apart, since telling a change from that is
//! what every daemon following the node's sessions needs.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use serde_json::{Map, Value, json};

/// Every record a watch has heard, by key, as each now reads.
#[derive(Debug, Default)]
pub struct Held {
    records: BTreeMap<String, Value>,
    /// How many answers moved a record or took one away, so a daemon
    /// making something of what's held knows by one number whether it may
    /// need making again.
    taken: u64,
}

/// What one answer moved: the keys it made or changed, and those gone.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub changed: Vec<String>,
    pub gone: Vec<String>,
}

impl Moved {
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.gone.is_empty()
    }
}

impl Held {
    /// A record as it now reads.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.records.get(key)
    }

    /// Every record, by key.
    pub fn records(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.records
            .iter()
            .map(|(key, record)| (key.as_str(), record))
    }

    /// How many answers have moved a record, or taken one away: the same
    /// while none does, or while they restate records as they already
    /// read, and more once one does. So a reader keyed on it makes
    /// something again only once what it's made from moved.
    pub fn taken(&self) -> u64 {
        self.taken
    }

    /// Takes one answer to a watch: its records whole, which stand for
    /// every record it holds, those it no longer names gone; then each
    /// change mended into the record it names; then the keys gone. A key
    /// is said moved only once its record reads otherwise, as a node says
    /// each session again whenever its presence is written, most of it as
    /// it was. An answer to anything else moves nothing.
    pub fn took(&mut self, answer: &Value) -> Moved {
        let mut moved = Moved::default();
        if let Some(records) = answer.get("records").and_then(Value::as_array) {
            let named: Vec<_> = records.iter().filter_map(key_of).collect();
            moved.gone = self
                .records
                .keys()
                .filter(|key| !named.contains(&key.as_str()))
                .cloned()
                .collect();
            for key in &moved.gone {
                self.records.remove(key);
            }
            for record in records {
                if let Some(key) = key_of(record)
                    && self.records.get(key) != Some(record)
                {
                    self.records.insert(key.to_owned(), record.clone());
                    moved.changed.push(key.to_owned());
                }
            }
        }
        for change in answer
            .get("changed")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let (Some(key), Some(fields)) = (key_of(change), change.as_object()) else {
                continue;
            };
            // A record new here moves, as its change names its key.
            let record = self
                .records
                .entry(key.to_owned())
                .or_insert_with(|| json!({}));
            if mend(record, fields) {
                moved.changed.push(key.to_owned());
            }
        }
        for key in answer
            .get("gone")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(key) = key.as_str()
                && self.records.remove(key).is_some()
            {
                moved.gone.push(key.to_owned());
            }
        }
        if !moved.is_empty() {
            self.taken += 1;
        }
        moved
    }

    /// Whether `answer`, to a node's watch of its sessions, only says
    /// sessions held again as they read, but for when each was heard and
    /// said, as the node says each again whenever its presence is written.
    /// Each change names a session held, every field but `heard` reads as
    /// it did, its presence too but for its `at`, and its own `at` is its
    /// presence's. A session's own `at` said otherwise moves, as a closed
    /// session's end is read from it; records whole or gone always move.
    pub fn says_again(&self, answer: &Value) -> bool {
        if answer.get("records").is_some() || answer.get("gone").is_some() {
            return false;
        }
        let Some(changes) = answer.get("changed").and_then(Value::as_array) else {
            return false;
        };
        changes.iter().all(|change| {
            let was = key_of(change).and_then(|key| self.records.get(key));
            let (Some(was), Some(fields)) = (was, change.as_object()) else {
                return false;
            };
            let said_at = change.pointer("/presence/at");
            fields.iter().all(|(field, value)| match field.as_str() {
                "heard" => true,
                "at" => said_at == Some(value),
                "presence" => same_but_when(was.get("presence"), value),
                _ => was.get(field) == Some(value),
            })
        })
    }

    /// Takes an answer to a node's watch of its sessions, saying whether
    /// it moved a session by more than saying it again: weighed before
    /// it's taken, as once taken every session reads as held already.
    pub fn took_moving(&mut self, answer: &Value) -> bool {
        let again = self.says_again(answer);
        !self.took(answer).is_empty() && !again
    }
}

/// Whether a presence reads as it did, but for when it was said.
fn same_but_when(was: Option<&Value>, now: &Value) -> bool {
    let (Some(was), Some(now)) = (was.and_then(Value::as_object), now.as_object()) else {
        return false;
    };
    was.len() == now.len()
        && was.contains_key("at") == now.contains_key("at")
        && now
            .iter()
            .all(|(field, value)| field == "at" || was.get(field) == Some(value))
}

fn key_of(record: &Value) -> Option<&str> {
    record.get("key").and_then(Value::as_str)
}

/// A change's fields laid over its record, a null taking the field away,
/// saying whether any field now reads otherwise.
fn mend(record: &mut Value, fields: &Map<String, Value>) -> bool {
    let Some(record) = record.as_object_mut() else {
        return false;
    };
    let mut moved = false;
    for (field, value) in fields {
        if value.is_null() {
            moved |= record.remove(field).is_some();
        } else if record.get(field) != Some(value) {
            record.insert(field.clone(), value.clone());
            moved = true;
        }
    }
    moved
}

/// A watch held open on a daemon's socket.
pub struct Watch {
    lines: BufReader<UnixStream>,
    pub held: Held,
}

impl Watch {
    /// Opens a watch of one kind on the daemon at `socket`, after the
    /// hello every client of the interface opens with.
    pub fn open(socket: &Path, kind: &str) -> io::Result<Self> {
        Self::asking(socket, &json!({ "kind": kind }))
    }

    /// Opens a watch asking what `asked` says, such as a place's rows
    /// alone (`{"kind": "row", "place": "displays"}`), after the hello.
    pub fn asking(socket: &Path, asked: &Value) -> io::Result<Self> {
        let mut stream = UnixStream::connect(socket)?;
        let hello = json!({"id": 1, "ask": "hello"});
        let mut watch = json!({"id": 2, "ask": "watch"});
        if let (Some(watch), Some(asked)) = (watch.as_object_mut(), asked.as_object()) {
            for (field, value) in asked {
                watch.entry(field.clone()).or_insert_with(|| value.clone());
            }
        }
        writeln!(stream, "{hello}\n{watch}")?;
        Ok(Self {
            lines: BufReader::new(stream),
            held: Held::default(),
        })
    }

    /// Waits for the next answer to the watch and takes it, passing over
    /// any that move nothing; an end of the connection is an error, so
    /// whoever holds the watch opens it again.
    pub fn heard(&mut self) -> io::Result<Moved> {
        loop {
            let answer = self.answer()?;
            let moved = self.held.took(&answer);
            if !moved.is_empty() {
                return Ok(moved);
            }
        }
    }

    /// Waits for the next answer to the watch, as it was said, passing
    /// over the hello's, for whoever holds the records elsewhere. An
    /// answer with no id at all is a daemon outside the interface, as a
    /// node from before it answers, and ends the watch in its own words,
    /// since waiting on would leave whoever follows it waiting for ever.
    pub fn answer(&mut self) -> io::Result<Value> {
        loop {
            let mut line = String::new();
            if self.lines.read_line(&mut line)? == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "the daemon hung up",
                ));
            }
            let Some(answer) = spoken(&line)? else {
                continue;
            };
            if answer.get("id") != Some(&json!(2)) {
                continue;
            }
            if let Some(error) = answer.get("error") {
                return Err(io::Error::other(format!(
                    "the watch was refused: {}",
                    reason(error)
                )));
            }
            return Ok(answer);
        }
    }
}

/// The most characters of a daemon's own words said on: a page shows
/// them on one status line, and a daemon outside the interface may say
/// anything, of any length.
const WORDS: usize = 200;

/// What a line a daemon said is, as the interface reads it: an answer,
/// nothing (a blank line), or the end of the conversation, since every
/// answer on the interface is an object carrying its ask's id and a line
/// that isn't comes from a daemon outside it, as a node from before the
/// interface. Its words are said only where that node gives them, as
/// `{"Err": "<words>"}`, and never whole, so nothing past the fields a
/// reader asked for reaches a person.
///
/// # Errors
///
/// A line outside the interface.
pub fn spoken(line: &str) -> io::Result<Option<Value>> {
    if line.trim().is_empty() {
        return Ok(None);
    }
    let answer = serde_json::from_str::<Value>(line).ok();
    if let Some(answer) = answer.filter(|answer| answer.get("id").is_some()) {
        return Ok(Some(answer));
    }
    let said = serde_json::from_str::<Value>(line)
        .ok()
        .and_then(|answer| answer.get("Err").and_then(Value::as_str).map(bounded));
    Err(io::Error::other(said.map_or_else(
        || "the daemon doesn't speak the daemon interface".to_owned(),
        |words| format!("the daemon doesn't speak the daemon interface: {words}"),
    )))
}

/// Why a daemon refused, in words a person reads: its message, or an
/// error that is only words, else its code, and the error's JSON never.
fn reason(error: &Value) -> String {
    error
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| error.as_str())
        .or_else(|| error.get("code").and_then(Value::as_str))
        .map_or_else(|| "it gave no reason".to_owned(), bounded)
}

/// `words` cut to [`WORDS`] characters, never inside one.
fn bounded(words: &str) -> String {
    let mut cut: String = words.trim().chars().take(WORDS).collect();
    if words.trim().chars().nth(WORDS).is_some() {
        cut.push_str("...");
    }
    cut
}

/// How long to wait before opening a watch again once its daemon has gone,
/// as while the node starts again on a switch: the one clock a daemon
/// following another keeps, and only while that one is away.
const AGAIN: Duration = Duration::from_secs(2);

/// Follows a daemon's watch of `kind` at `socket`, handing each answer to
/// `to` as `heard` names it, opening it again each time it ends, until
/// the loop it hands to has gone.
pub fn follow<Heard: Send + 'static>(
    socket: PathBuf,
    kind: &'static str,
    heard: fn(Value) -> Heard,
    to: Sender<Heard>,
) {
    follow_asking(socket, json!({ "kind": kind }), heard, to);
}

/// Follows a daemon's watch asking what `asked` says, as [`follow`]
/// follows one of a kind.
pub fn follow_asking<Heard: Send + 'static>(
    socket: PathBuf,
    asked: Value,
    heard: fn(Value) -> Heard,
    to: Sender<Heard>,
) {
    thread::spawn(move || {
        let mut said: Option<String> = None;
        loop {
            if let Ok(mut watch) = Watch::asking(&socket, &asked) {
                let ended = loop {
                    match watch.answer() {
                        Ok(answer) => {
                            if to.send(heard(answer)).is_err() {
                                return;
                            }
                        }
                        Err(ended) => break ended.to_string(),
                    }
                };
                // A daemon outside the interface ends every watch in
                // the same words, every two seconds, so the journal
                // hears them once until they change.
                if said.as_deref() != Some(ended.as_str()) {
                    eprintln!("the watch at {} ended: {ended}", socket.display());
                    said = Some(ended);
                }
            }
            thread::sleep(AGAIN);
        }
    });
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    use std::thread;

    use super::*;

    #[test]
    fn a_watch_holds_its_records_mended_by_each_change() {
        let mut held = Held::default();
        let whole = json!({"id": 2, "records": [
            {"key": "session:a", "title": "A", "step": "edit"},
            {"key": "session:b", "title": "B"}
        ]});
        let moved = held.took(&whole);
        assert_eq!(
            moved.changed,
            ["session:a", "session:b"],
            "the records whole"
        );
        let change = json!({"id": 2, "changed": [{"key": "session:a", "step": null, "told": "1"}],
            "gone": ["session:b", "session:never"]});
        let moved = held.took(&change);
        assert_eq!(moved.changed, ["session:a"], "the key a change names");
        assert_eq!(moved.gone, ["session:b"], "only a key it held is gone");
        let a = held.get("session:a").expect("a is held");
        assert_eq!(
            a,
            &json!({"key": "session:a", "title": "A", "told": "1"}),
            "a null takes its field away"
        );
    }

    #[test]
    fn records_whole_again_stand_for_all_it_holds() {
        let mut held = Held::default();
        held.took(&json!({"records": [{"key": "a"}, {"key": "b"}]}));
        let moved = held.took(&json!({"records": [{"key": "b", "said": 1}]}));
        assert_eq!(moved.gone, ["a"], "one no longer named is gone");
        assert_eq!(held.records().count(), 1);
    }

    // A node says a session again at every presence it writes, the fields
    // it says the same each time, so a holder taking every key named as
    // moved made its rows again about four times a second (perf of the
    // launcher's agents, 2026-12-02).
    #[test]
    fn an_answer_saying_records_as_they_already_read_moves_nothing() {
        let mut held = Held::default();
        held.took(&json!({"records": [{"key": "a", "said": 1}]}));
        assert!(
            held.took(&json!({"records": [{"key": "a", "said": 1}]}))
                .is_empty(),
            "the records whole as they're held"
        );
        assert!(
            held.took(&json!({"changed": [{"key": "a", "said": 1, "never": null}]}))
                .is_empty(),
            "a change to what a record reads, a field it never had taken away"
        );
        assert_eq!(
            held.took(&json!({"changed": [{"key": "a", "said": 2}]}))
                .changed,
            ["a"],
            "a change that moves a field"
        );
        assert_eq!(
            held.took(&json!({"records": [{"key": "a", "said": 2}, {"key": "b"}]}))
                .changed,
            ["b"],
            "the records whole, one of them new"
        );
    }

    // A session said again, about four times a second across them, made
    // the launcher's agents and quests daemons make their rows each time.
    #[test]
    fn a_session_said_again_but_for_when_is_said_again() {
        let said = |at: &str, busy: bool| json!({"session": "a", "at": at, "busy": busy});
        let (first, again) = ("2026-12-02T07:00:00.000Z", "2026-12-02T07:00:05.000Z");
        let mut held = Held::default();
        held.took(
            &json!({"records": [{"key": "session:a", "standing": "running",
            "heard": 1, "at": first, "presence": said(first, false)}]}),
        );
        let change = |fields: Value| json!({"changed": [fields]});
        assert!(
            held.says_again(&change(json!({"key": "session:a", "heard": 2, "at": again,
                "presence": said(again, false)}))),
            "heard again, with only when it was said moved"
        );
        assert!(
            !held.says_again(&change(json!({"key": "session:a", "heard": 2, "at": again,
                "presence": said(again, true)}))),
            "a session gone busy"
        );
        assert!(
            !held.says_again(&change(json!({"key": "session:a", "at": again}))),
            "a time of its own, as a closed session's end is read"
        );
        assert!(
            !held.says_again(&change(json!({"key": "session:a", "standing": "parked"}))),
            "a session standing otherwise"
        );
        assert!(
            !held.says_again(&change(json!({"key": "session:b", "heard": 2}))),
            "a session not held"
        );
        assert!(
            !held.says_again(&json!({"records": [], "gone": ["session:a"]})),
            "records whole, or one gone"
        );
        assert!(
            !held.says_again(&json!({"id": 1, "version": 1})),
            "an answer to anything else"
        );
    }

    // Weighed after the answer is taken, every session said again reads as
    // held already, so both daemons that make rows of sessions take an
    // answer through one door that weighs it first.
    #[test]
    fn a_session_moves_only_by_more_than_being_said_again() {
        let said = |at: &str, busy: bool| json!({"session": "a", "at": at, "busy": busy});
        let (first, again) = ("2026-12-02T07:00:00.000Z", "2026-12-02T07:00:05.000Z");
        let mut held = Held::default();
        assert!(
            held.took_moving(&json!({"records": [
                {"key": "session:a", "standing": "running", "heard": 1, "at": first,
                 "presence": said(first, false)},
                {"key": "session:b", "standing": "running", "heard": 1, "at": first,
                 "presence": said(first, false)}]})),
            "two sessions first heard"
        );
        let quiet = said(again, false);
        let again_of = |key: &str| json!({"key": key, "heard": 2, "at": again, "presence": quiet});
        assert!(
            !held.took_moving(&json!({"changed": [again_of("session:a"), again_of("session:b")]})),
            "both said again at once, only when each was said new"
        );
        assert_eq!(
            held.get("session:b").map(|one| one["heard"].clone()),
            Some(json!(2)),
            "held as said again all the same"
        );
        assert!(
            held.took_moving(&json!({"changed": [again_of("session:a"),
                {"key": "session:b", "heard": 3, "at": again, "presence": said(again, true)}]})),
            "one said again beside one gone busy"
        );
        assert!(
            held.took_moving(
                &json!({"changed": [{"key": "session:a", "heard": 4, "at": again,
                "presence": {"session": "a", "at": again}}]})
            ),
            "a presence that lost a field"
        );
        assert!(
            held.took_moving(&json!({"changed": [{"key": "session:a", "standing": null}]})),
            "a field taken away by a null"
        );
        assert!(
            held.took_moving(&json!({"gone": ["session:b"]})),
            "a session gone alone"
        );
        assert!(
            !held.took_moving(&json!({"gone": ["session:b"]})),
            "one gone already"
        );
    }

    #[test]
    fn an_answer_to_anything_else_moves_nothing() {
        let mut held = Held::default();
        assert!(
            held.took(&json!({"id": 1, "version": 1, "domain": "node"}))
                .is_empty(),
            "a hello's answer moved something"
        );
    }

    #[test]
    fn it_counts_the_answers_that_moved_what_it_holds() {
        let mut held = Held::default();
        held.took(&json!({"records": [{"key": "a", "step": 1}]}));
        held.took(&json!({"id": 1, "version": 1, "domain": "node"}));
        held.took(&json!({"gone": ["b"]}));
        assert_eq!(held.taken(), 1, "only the records moved it");
        held.took(&json!({"changed": [{"key": "a", "step": 2}]}));
        assert_eq!(held.taken(), 2, "a change moved it again");
        held.took(&json!({"changed": [{"key": "a", "step": 2}]}));
        assert_eq!(held.taken(), 2, "a change restating a record moves nothing");
        held.took(&json!({"gone": ["a"]}));
        assert_eq!(held.taken(), 3, "a record taken away counts");
    }

    #[test]
    fn over_its_socket_a_watch_hears_each_change_and_its_end() {
        let folder =
            std::env::temp_dir().join(format!("daemon-serve-watch-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("node.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
        let daemon = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the watch connects");
            let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
            let mut said = Vec::new();
            for _ in 0..2 {
                let mut line = String::new();
                asks.read_line(&mut line).expect("an ask");
                said.push(line);
            }
            let mut stream = stream;
            let answers = [
                json!({"id": 1, "version": 1, "domain": "node"}),
                json!({"id": 2, "records": [{"key": "session:a", "title": "A"}]}),
                json!({"id": 2, "changed": []}),
                json!({"id": 2, "changed": [{"key": "session:a", "title": "Again"}]}),
            ];
            for answer in answers {
                writeln!(stream, "{answer}").expect("an answer");
            }
            said
        });
        let mut watch = Watch::open(&socket, "session").expect("the watch opens");
        assert_eq!(watch.heard().expect("the records").changed, ["session:a"]);
        assert_eq!(
            watch.heard().expect("a change").changed,
            ["session:a"],
            "an answer moving nothing is passed over"
        );
        let title = watch
            .held
            .get("session:a")
            .and_then(|a| a.get("title"))
            .cloned();
        assert_eq!(title, Some(json!("Again")));
        let said = daemon.join().expect("the stand-in daemon ends");
        assert!(
            said[0].contains("\"hello\""),
            "it opens with hello: {}",
            said[0]
        );
        assert!(
            said[1].contains("\"watch\"") && said[1].contains("\"session\""),
            "then watches its kind: {}",
            said[1]
        );
        assert!(
            watch.heard().is_err(),
            "the daemon hanging up ends the watch"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_answer_outside_the_interface_ends_the_watch_in_its_words() {
        let folder =
            std::env::temp_dir().join(format!("daemon-serve-foreign-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("node.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
        // A node from before the interface answers each line in its own
        // shape, with no id, and keeps the connection open.
        let daemon = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the watch connects");
            let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
            let mut stream = stream;
            for _ in 0..2 {
                let mut line = String::new();
                asks.read_line(&mut line).expect("an ask");
                let refused = json!({"Err": "not a request: unknown variant `id`"});
                writeln!(stream, "{refused}").expect("an answer");
            }
            stream
        });
        let mut watch = Watch::open(&socket, "cell").expect("the watch opens");
        // A watch that waits on regardless fails here in seconds rather
        // than holding the build, as it held the sites' page at connecting.
        watch
            .lines
            .get_ref()
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("a bound on the wait");
        let ended = watch
            .heard()
            .expect_err("an answer with no id ends the watch");
        assert!(
            ended.to_string().contains("not a request"),
            "it ends in the daemon's words: {ended}"
        );
        drop(daemon.join().expect("the stand-in daemon ends"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_refused_watch_ends_in_the_refusals_own_message() {
        let folder =
            std::env::temp_dir().join(format!("daemon-serve-refused-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("node.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
        let daemon = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the watch connects");
            let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
            let mut stream = stream;
            for id in 1..=2 {
                let mut line = String::new();
                asks.read_line(&mut line).expect("an ask");
                let answer = if id == 1 {
                    json!({"id": 1, "version": 1})
                } else {
                    json!({"id": 2, "error": {
                        "code": "unknown-kind",
                        "message": "this node holds no \"forage\"",
                    }})
                };
                writeln!(stream, "{answer}").expect("an answer");
            }
            stream
        });
        let mut watch = Watch::open(&socket, "forage").expect("the watch opens");
        watch
            .lines
            .get_ref()
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("a bound on the wait");
        let ended = watch.heard().expect_err("a refusal ends the watch");
        assert_eq!(
            ended.to_string(),
            "the watch was refused: this node holds no \"forage\"",
            "a person reads the daemon's message, not its JSON"
        );
        drop(daemon.join().expect("the stand-in daemon ends"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_line_outside_the_interface_ends_with_its_words_bounded_or_none() {
        assert_eq!(
            spoken("\n").expect("a blank line is nothing"),
            None,
            "a blank line is passed over"
        );
        assert_eq!(
            spoken(r#"{"id": 2, "records": []}"#).expect("an answer"),
            Some(json!({"id": 2, "records": []})),
            "an answer with an id is an answer"
        );
        for (line, said) in [
            (
                "plain text, not JSON",
                "the daemon doesn't speak the daemon interface",
            ),
            ("[1, 2]", "the daemon doesn't speak the daemon interface"),
            (
                r#"{"Sessions": [{"title": "private"}]}"#,
                "the daemon doesn't speak the daemon interface",
            ),
        ] {
            let ended = spoken(line).expect_err("a line outside the interface ends it");
            assert_eq!(ended.to_string(), said, "no words but an Err's: {line}");
        }
        let long = format!(r#"{{"Err": "{}"}}"#, "é".repeat(WORDS + 5));
        let ended = spoken(&long).expect_err("an old node's refusal ends it");
        assert_eq!(
            ended.to_string(),
            format!(
                "the daemon doesn't speak the daemon interface: {}...",
                "é".repeat(WORDS)
            ),
            "its words are cut at the most, between characters"
        );
    }

    #[test]
    fn a_refusal_without_a_message_says_its_words_or_code_never_its_json() {
        for (error, said) in [
            (json!("the node is starting"), "the node is starting"),
            (json!({"code": "unknown-kind"}), "unknown-kind"),
            (json!({"detail": [1, 2]}), "it gave no reason"),
            (json!({"code": 4, "message": 5}), "it gave no reason"),
        ] {
            assert_eq!(reason(&error), said, "the reason for {error}");
        }
    }

    #[test]
    fn a_watch_asks_for_what_its_given_but_its_own_id() {
        let folder =
            std::env::temp_dir().join(format!("daemon-serve-asking-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("windows.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
        let daemon = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the watch connects");
            let mut asks = BufReader::new(stream);
            let mut said = Vec::new();
            for _ in 0..2 {
                let mut line = String::new();
                asks.read_line(&mut line).expect("an ask");
                said.push(line);
            }
            said
        });
        let _watch = Watch::asking(
            &socket,
            &json!({"kind": "row", "place": "displays", "id": 9}),
        )
        .expect("the watch opens");
        let said = daemon.join().expect("the stand-in daemon ends");
        let watch: Value = serde_json::from_str(&said[1]).expect("the watch is JSON");
        assert_eq!(
            watch,
            json!({"id": 2, "ask": "watch", "kind": "row", "place": "displays"}),
            "its place asked for, its id kept as the watch's"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }
}
