//! What another daemon holds, heard over its socket in version 1 of the
//! daemon interface (mycelium's PROTOCOL.md, The Daemon Interface): a
//! watch's records whole, then each change by key with only the fields
//! that differ, a dropped one as null, and the keys gone. The records are
//! held mended, as the shell's Daemon.qml holds them, so a change says
//! only which keys moved and what they now read. Each is followed on a
//! thread of its own ([`follow`]), its answers handed to the daemon's one
//! loop.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

pub use self::standing::Stood;
use self::standing::{Standing, Told};

/// Every record a watch has heard, by key, as each now reads.
#[derive(Debug, Default)]
pub struct Held {
    records: BTreeMap<String, Value>,
    /// How many answers moved a record or took one away, so a daemon
    /// making something of what's held knows by one number whether it may
    /// need making again.
    taken: u64,
    /// The count `taken` stood at as each record last read otherwise,
    /// by key, so a reader that keeps something made of one record
    /// knows by one number whether that record moved since.
    moved: BTreeMap<String, u64>,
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

    /// What [`Held::taken`] read as the record at `key` last moved: the
    /// same while that record reads as it did, whatever else moves, and
    /// more once it reads otherwise. None for a key not held.
    pub fn moved_at(&self, key: &str) -> Option<u64> {
        self.moved.get(key).copied()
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
        for key in &moved.gone {
            self.moved.remove(key);
        }
        for key in &moved.changed {
            // One both changed and gone in an answer is gone.
            if self.records.contains_key(key) {
                self.moved.insert(key.clone(), self.taken);
            }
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
    /// The node names `gone` in every change, empty where none went, so
    /// an empty one is read as none said: read as one gone, no answer on
    /// the wire would ever say a session again.
    pub fn says_again(&self, answer: &Value) -> bool {
        let none_gone = |gone: &Value| gone.as_array().is_some_and(Vec::is_empty);
        let gone = answer.get("gone").is_some_and(|gone| !none_gone(gone));
        if answer.get("records").is_some() || gone {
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

/// `words` cut to [`WORDS`] characters, never inside one, each control
/// character in them a space: a daemon's words are said in one line
/// wherever they're said, and move nothing on a terminal that shows them.
fn bounded(words: &str) -> String {
    let plain = |one: char| if one.is_control() { ' ' } else { one };
    let mut cut: String = words.trim().chars().take(WORDS).map(plain).collect();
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
    let hands = Hands {
        heard,
        stood: None,
        to,
    };
    thread::spawn(move || followed(&socket, &asked, &hands, AGAIN, &Instant::now, &mut journal));
}

/// Follows a daemon's watch asking what `asked` says, as
/// [`follow_asking`] does, and hands its holder how the watch stands as
/// well, as `stood` names it: away once it ends or can't be opened, and
/// answering ahead of its first answer after that ([`Stood`]).
pub fn follow_standing<Heard: Send + 'static>(
    socket: PathBuf,
    asked: Value,
    heard: fn(Value) -> Heard,
    stood: fn(Stood) -> Heard,
    to: Sender<Heard>,
) {
    let hands = Hands {
        heard,
        stood: Some(stood),
        to,
    };
    thread::spawn(move || followed(&socket, &asked, &hands, AGAIN, &Instant::now, &mut journal));
}

/// Says a line of a followed watch to the journal.
fn journal(line: &str) {
    eprintln!("{line}");
}

/// Where a followed watch's answers go, and how it stands where its
/// holder asked for that.
struct Hands<Heard> {
    heard: fn(Value) -> Heard,
    stood: Option<fn(Stood) -> Heard>,
    to: Sender<Heard>,
}

impl<Heard> Hands<Heard> {
    /// Says what a turn of the standing of the watch `watch` tells, to
    /// the journal through `say` and to the holder; false once the
    /// holder has gone.
    fn tell(&self, watch: &str, told: Told, say: &mut dyn FnMut(&str)) -> bool {
        if let Some(line) = told.line {
            say(&format!("{watch} {line}"));
        }
        match (told.stood, self.stood) {
            (Some(stood), Some(names)) => self.to.send(names(stood)).is_ok(),
            _ => true,
        }
    }
}

/// Follows the watch until its holder has gone, opening it again
/// `again` after each end or refused opening, each line for the journal
/// going through `say` and naming the socket and what was asked of it,
/// since one daemon may follow several watches at a socket. What is said
/// and handed on of its standing, and what bounds that, is
/// [`Standing`]'s, each turn taken at the instant `now` gives.
fn followed<Heard>(
    socket: &Path,
    asked: &Value,
    hands: &Hands<Heard>,
    again: Duration,
    now: &dyn Fn() -> Instant,
    say: &mut dyn FnMut(&str),
) {
    let named = format!("the watch at {} asking {asked}", socket.display());
    let mut standing = Standing::default();
    loop {
        let went = match Watch::asking(socket, asked) {
            Ok(mut watch) => loop {
                match watch.answer() {
                    Ok(answer) => {
                        let told = standing.answered(now());
                        if !hands.tell(&named, told, say)
                            || hands.to.send((hands.heard)(answer)).is_err()
                        {
                            return;
                        }
                    }
                    Err(ended) => break format!("ended: {ended}"),
                }
            },
            Err(shut) => format!("can't be opened: {shut}"),
        };
        if !hands.tell(&named, standing.went(went, now()), say) {
            return;
        }
        thread::sleep(again);
    }
}

mod standing;
#[cfg(test)]
mod tests;
