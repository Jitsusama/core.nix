//! The node, asked over its socket in the daemon interface (mycelium's
//! PROTOCOL.md, The Daemon Interface): a watch of its `cell` kind, held
//! open for as long as the window is, one session's record when a cell
//! is joined, its sessions listed with since when each wants its
//! person, when who needs Joel changes, a watch of one session's
//! record, held open while the finder's choice rests on its cell, its
//! sessions listed with the hold each runs under, while a cell he had
//! started is yet to show (sprout.rs), its sessions listed with how
//! each stands, while a buffer has no cell (buffers.rs), and
//! a watch of its `said` kind, what he said to cells through it, and
//! its `murmur` kind listed, what its cells murmured, with the
//! sessions' lines where a search reads both, and a `recall`, what a
//! machine's reader found of the words typed in what sessions with
//! no log here wrote (far.rs), and a watch of its `end` kind, the
//! sessions of its machine it has seen end for good, while a line
//! waits on a cell it doesn't hold (coming.rs). Steers alone are told
//! it rather than asked of it: the one that closes a session, his
//! launcher's Close, for a cell Joel said to close (`close`), his
//! answer to what a session asks (`saw`), a line of his (line.rs)
//! and a move to pi's screen (moved.rs), each said asked at this
//! window (`his`), and a line of the machine's own (`told`), which
//! no surface of his asks.
//! Nothing is polled: the node says each cell that moved as it moves,
//! and the portal mends what it holds (daemon-serve's `watch`).

use std::io::{self, BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, Watch, spoken};
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure};

use crate::called::called;
use crate::cells;
use crate::looks::Answer;
use crate::looks::answer::Names;

/// How long to wait before asking a node that hung up again.
const AGAIN: Duration = Duration::from_secs(2);
/// How long a node may take to say one session, or its cells the first time.
const ASKING: Duration = Duration::from_secs(5);
/// The most bytes one line of an answer is read to: every session
/// the node holds, listed, is a few hundred thousand, so nothing it
/// says is near this, and a line with no end fills no memory.
const ANSWER: usize = 64 * 1024 * 1024;

/// The surface of his this window says asks a steer of his and new
/// work of his (sprout/node.rs), the one word the node takes of the
/// program its machine declares as saying where his keys go
/// (mycelium's `src/node/asker/surface/portal.rs`).
pub(crate) const SURFACE: &str = "portal";

pub mod keyed;
pub mod line;
pub mod machine;
pub mod moved;
pub(crate) mod waited;

/// Where a realm's node listens, and how the realm was named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub socket: PathBuf,
    pub realm: Option<String>,
}

/// Whether a realm's name is a plain one: some letters, figures, - and
/// _ and nothing else, so it names one file in a folder, and neither
/// the folder itself nor a path out of it.
pub fn plain(realm: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !realm.is_empty() && realm.chars().all(plain)
}

/// What names the node, each as the process was given it.
#[derive(Clone, Debug, Default)]
pub struct Named {
    /// `--socket`, the node's socket itself.
    pub socket: Option<String>,
    /// `--realm`, else `MYCELIUM_REALM`.
    pub realm: Option<String>,
    /// `AGENTS_RUNTIME_DIR`, else `XDG_RUNTIME_DIR`.
    pub runtime: Option<PathBuf>,
    /// `XDG_STATE_HOME`, else `~/.local/state`.
    pub state: Option<PathBuf>,
}

impl Named {
    /// The node these name, as `mycelium` itself finds it: the socket
    /// given, else the realm's under the runtime folder, the realm being
    /// the one named, else the one the node keeps in its state folder.
    ///
    /// # Errors
    ///
    /// Its configuration is wrong, 78, where nothing names a realm or
    /// the folder its socket is in, or the realm's name isn't a plain
    /// one.
    pub fn node(self) -> Result<Node, Failure> {
        let kept = || {
            // No kept realm is no realm named here: the failure below says
            // that nothing names one, and how to name it.
            let kept = std::fs::read_to_string(self.state.as_ref()?.join("mycelium/realm")).ok()?;
            Some(kept.trim().to_owned())
        };
        let realm = self
            .realm
            .clone()
            .filter(|realm| !realm.is_empty())
            .or_else(|| kept().filter(|realm| !realm.is_empty()));
        if let Some(socket) = self.socket {
            return Ok(Node {
                socket: PathBuf::from(socket),
                realm,
            });
        }
        let unnamed = |what: &str| {
            Failure::new(Exit::Config, what)
                .because("the node's socket is the realm's, under the runtime folder")
                .try_this(format!("{} --realm REALM CELL", called()))
        };
        let realm = realm.ok_or_else(|| unnamed("nothing says which realm this is"))?;
        if !plain(&realm) {
            return Err(unnamed("a realm's name is letters, figures, - and _"));
        }
        let runtime = self.runtime.ok_or_else(|| {
            Failure::new(Exit::Config, "nothing says where the runtime folder is")
                .because(
                    "the node's socket is under it, and neither AGENTS_RUNTIME_DIR nor \
                     XDG_RUNTIME_DIR names a folder, nor does getconf name a Mac's cache folder",
                )
                .try_this(format!("{} --socket PATH CELL", called()))
        })?;
        Ok(Node {
            socket: runtime.join("mycelium").join(format!("{realm}.sock")),
            realm: Some(realm),
        })
    }
}

/// What the watch's thread hands the window.
#[derive(Debug)]
pub enum Heard {
    /// An answer to the watch, to mend the cells held with.
    Answer(Value),
    /// An answer to the watch of what he said, to mend those held.
    Said(Value),
    /// An answer to the watch of the sessions that ended for good,
    /// which only a line waiting on a cell mends anything with.
    Ends(Value),
    /// The node hung up; it's asked again until it answers.
    Silent,
}

fn unavailable(node: &Node, why: &io::Error) -> Failure {
    Failure::new(
        Exit::Unavailable,
        format!("the node isn't answering at {}", node.socket.display()),
    )
    .because(why.to_string())
    .try_this("mycelium health")
}

/// Opens a watch of the node's cells and waits for them whole, then
/// follows it on a thread of its own, handing `hear` each answer after.
/// A node that hangs up is said once and asked again every two seconds;
/// its first answer then is every cell whole, which stands for all that
/// were held.
///
/// # Errors
///
/// Unavailable, 69, where the node isn't answering, or answers but
/// holds no cells, as a node from before the `cell` kind doesn't, or
/// takes the connection and then says nothing in the time a node may
/// take to say anything.
pub fn cells(node: &Node, hear: impl Fn(Heard) + Send + 'static) -> Result<Held, Failure> {
    let hears = move |answer: Option<Value>| hear(answer.map_or(Heard::Silent, Heard::Answer));
    watched(node, "cell", hears).map_err(|why| unavailable(node, &why))
}

/// Opens a watch of the sessions of the node's machine that it has
/// seen end for good (its `end` kind, each keyed `end:` and its
/// session's id) and waits for them whole, then follows it as the
/// cells' is followed, handing `hear` each answer after and nothing
/// where the node hangs up: what ended for good stays so. None where
/// the node holds no such kind, as one from before 8 December 2026
/// doesn't, or says nothing in time, which isn't that no session
/// ended: nothing follows it then, and it isn't asked again.
pub fn ends(node: &Node, hear: impl Fn(Heard) + Send + 'static) -> Option<Held> {
    let hears = move |answer: Option<Value>| {
        if let Some(answer) = answer {
            hear(Heard::Ends(answer));
        }
    };
    watched(node, "end", hears).ok()
}

/// Opens a watch of one `kind`, waits for its records whole and follows
/// it on its own thread: `hear` takes each answer, or none at a hang-up.
fn watched(
    node: &Node,
    kind: &'static str,
    hear: impl Fn(Option<Value>) + Send + 'static,
) -> io::Result<Held> {
    // The watch is opened on the thread that follows it, so the wait for
    // its first answer can be bounded here: the watch itself reads with
    // no bound, as it must once it's open, since a node with nothing
    // moving says nothing.
    let (first, opened) = mpsc::channel();
    let socket = node.socket.clone();
    thread::spawn(move || {
        let mut watch = match Watch::open(&socket, kind) {
            Ok(watch) => watch,
            Err(why) => {
                // Whoever asked has gone if this isn't heard.
                let _ = first.send(Err(why));
                return;
            }
        };
        let answer = watch.answer();
        let answered = answer.is_ok();
        if first.send(answer).is_err() || !answered {
            return;
        }
        follows(&socket, kind, Some(watch), hear);
    });
    let first = opened.recv_timeout(ASKING).unwrap_or_else(|_| {
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!(
                "it took the connection and said nothing in {} seconds",
                ASKING.as_secs()
            ),
        ))
    });
    let mut held = Held::default();
    held.took(&first?);
    Ok(held)
}

/// Follows a watch of one kind for as long as the portal runs, handing
/// `hear` each answer, and nothing once where the node hangs up or
/// refuses it; it's then asked again every two seconds, and its first
/// answer is every record whole.
fn follows(socket: &Path, kind: &str, mut watch: Option<Watch>, hear: impl Fn(Option<Value>)) {
    loop {
        let answer = match watch.as_mut() {
            Some(open) => open.answer(),
            None => Watch::open(socket, kind).and_then(|mut open| {
                let answer = open.answer();
                watch = Some(open);
                answer
            }),
        };
        if let Ok(answer) = answer {
            hear(Some(answer));
        } else {
            if watch.take().is_some() {
                hear(None);
            }
            thread::sleep(AGAIN);
        }
    }
}

/// Opens a watch of what Joel said to cells through this node, on a
/// thread of its own, handing `hear` each answer as it comes. Nothing
/// waits on it: a node that holds no such kind, or isn't answering, is
/// asked again until it does, and until then nothing he said is held.
/// Only this machine's node holds them, and only his account reads its
/// socket, so they come by no wider a door than the cells do.
pub fn talks(node: &Node, hear: impl Fn(Heard) + Send + 'static) {
    let socket = node.socket.clone();
    thread::spawn(move || {
        follows(&socket, "said", None, |answer| {
            // What was held stands while the node is silent: his own
            // words don't change for its going.
            if let Some(answer) = answer {
                hear(Heard::Said(answer));
            }
        });
    });
}

/// One session's record, as the node holds it now.
///
/// # Errors
///
/// Unavailable, 69, where the node doesn't answer in time; refused,
/// 77, where it answers that it won't say this session, which says
/// nothing of any other; not found, 66, where it holds no such session.
pub fn session(node: &Node, id: &str) -> Result<Value, Failure> {
    let get = json!({"id": 2, "ask": "get", "keys": [format!("session:{id}")]});
    asked(node, &get)
        .map_err(|why| unavailable(node, &why))?
        .map(|answer| answer["records"].get(0).cloned())
        .map_err(|refused| {
            Failure::new(
                Exit::Refused,
                format!("the node refused to say session {id}"),
            )
            .because(format!("it answered: {}", reason(&refused)))
            .try_this("mycelium sessions")
        })?
        .ok_or_else(|| {
            Failure::new(Exit::NotFound, "the node holds no session for that cell")
                .because(format!("it answered nothing for session {id}"))
                .try_this("mycelium sessions")
        })
}

/// Has the node close the session at `address`, as Joel: the steer
/// his launcher's Close sends (modules/agents/src/acts.rs), which the
/// node hands only to that session and its harness takes only from
/// him. The node's yes is that it was handed on; the session ends
/// its turn and itself after, and its cell goes from the node's
/// cells once it has.
///
/// # Errors
///
/// Unavailable, 69, where the node doesn't answer in time, which
/// isn't that it handed nothing on: asked and unanswered, it may
/// have. Refused, 77, where it answers that it won't, in its words.
pub fn close(node: &Node, address: &str) -> Result<(), Failure> {
    let address = address.to_uppercase();
    let ask = his(&address, &json!({"act": "close", "from": "joel"}));
    asked(node, &ask)
        .map_err(|why| unavailable(node, &why))?
        .map(|_| ())
        .map_err(|refused| {
            Failure::new(
                Exit::Refused,
                format!("the node refused to close {address}"),
            )
            .because(format!("it answered: {}", reason(&refused)))
            .try_this("mycelium sessions")
        })
}

/// The node's ask that gives a session Joel's answer to its look,
/// at `now` in seconds since 1970: the steer his launcher's answer
/// to a want is (modules/agents/src/wants.rs, `answer_of`). A look
/// no want stands behind is named in the want's place, by its id.
/// What he gave goes under the word the steer says it by.
fn seeing(answer: &Answer, now: i64) -> Value {
    let (field, called) = match &answer.names {
        Names::Want(want) | Names::Approval(want) => ("want", want),
        Names::Look(look) => ("look", look),
    };
    let mut steer = json!({"act": "answer", "from": "joel", "at": cells::stamp(now)});
    let (given, said) = answer.given();
    steer[given] = json!(said);
    steer[field] = json!(called);
    if let Some(raised) = answer.raised {
        steer["raised"] = json!(raised);
    }
    his(&answer.address, &steer)
}

/// The node's ask that hands the session at `address` a `steer` of
/// his, said asked at this window: the word goes beside the steer
/// and never among its words, which a session reads. The node lays
/// it on the steer's line only where it proves this process is the
/// portal he runs, and a pick for a session living past another
/// machine crosses only so laid; a word it can't prove it drops,
/// refusing nothing, and a node from before reads none.
fn his(address: &str, steer: &Value) -> Value {
    let address = address.to_uppercase();
    json!({"id": 2, "ask": "steer", "address": address, "steer": steer, "surface": SURFACE})
}

/// Tells a session, as Joel, that he saw the look it wants seen,
/// which lowers that want: the node hands the steer only to that
/// session, whose harness takes it only from him and only for the
/// want or the look it names. The node says only that it handed the
/// steer on; what the session made of it is said in the talk it
/// went with, so the answer names one, and this gives its name.
///
/// # Errors
///
/// Why it wasn't told, in words for the line: the node didn't
/// answer in time, which isn't that it handed nothing on, or it
/// refused, in its words.
pub fn saw(node: &Node, answer: &Answer, now: i64) -> Result<String, String> {
    static MADE: AtomicU64 = AtomicU64::new(0);
    let made = MADE.fetch_add(1, Ordering::Relaxed);
    let talk = talk_named(now, std::process::id(), made);
    steered(node, &with_talk(seeing(answer, now), &talk)).map(|()| talk)
}

/// A name for the talk an answer goes with, unlike any other this
/// portal gives, by how many it has `made`, or another running
/// beside it or after it does, by its process and the time. The
/// node takes a name of letters, digits and hyphens no longer than
/// 64, and refuses the steer of any other.
fn talk_named(now: i64, process: u32, made: u64) -> String {
    format!("portal-{now}-{process}-{made}")
}

/// A steer asked of the node, going with the talk named `talk`: the
/// node keeps what the person said under that name, and its record
/// there says whether the session took it.
fn with_talk(mut ask: Value, talk: &str) -> Value {
    ask["steer"]["id"] = json!(talk);
    ask
}

/// One steer asked of the node, and why it wasn't taken.
fn steered(node: &Node, steer: &Value) -> Result<(), String> {
    match asked(node, steer) {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(refused)) => Err(reason(&refused).to_owned()),
        Err(_) => Err("the node didn't answer".to_owned()),
    }
}

/// The node's ask that hands the session at `address` a line as
/// the machine's own, at `now` in seconds since 1970: the steer
/// his launcher tells a session by that a press of his opened
/// nothing (modules/quickshell, `Sessions.steerUnasked`). It is no
/// ask of his, so it says no surface.
fn telling(address: &str, text: &str, now: i64) -> Value {
    let steer = json!({"at": cells::stamp(now), "from": "machine", "text": text});
    json!({"id": 2, "ask": "steer", "address": address.to_uppercase(), "steer": steer})
}

/// Hands a session a line as the machine's own, which is no word
/// of Joel's and answers nothing it asked: the node hands it only
/// to the session at `address`.
///
/// # Errors
///
/// Why it wasn't handed on, as `saw` says it.
pub fn told(node: &Node, address: &str, text: &str, now: i64) -> Result<(), String> {
    steered(node, &telling(address, text, now))
}

/// A watch of one session's record, open until this is dropped: the
/// thread that follows it then reads the connection's end and goes,
/// saying nothing more of a session nobody looks at.
#[derive(Debug)]
pub struct Watched {
    stream: UnixStream,
    dropped: Arc<AtomicBool>,
}

impl Drop for Watched {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Relaxed);
        // A connection the node ended already has nothing left to shut.
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

/// Watches one session's record on a connection and a thread of its
/// own, handing `hear` the record whole when the node first says it
/// and again each time the node says it changed, mended; and nothing
/// where the node holds no such session, or once the watch ends under
/// it, as when the node hangs up or refuses it. Nothing is heard once
/// what this gives is dropped.
///
/// # Errors
///
/// Nothing listens at the node's socket.
pub fn watching(
    node: &Node,
    id: &str,
    hear: impl Fn(Option<Value>) + Send + 'static,
) -> io::Result<Watched> {
    let key = format!("session:{id}");
    let watch = json!({"id": 2, "ask": "watch", "kind": "session", "keys": [key]});
    let stream = said(node, &watch)?;
    let watched = Watched {
        stream: stream.try_clone()?,
        dropped: Arc::default(),
    };
    let dropped = Arc::clone(&watched.dropped);
    thread::spawn(move || {
        let mut held = Held::default();
        let mut reader = BufReader::new(stream);
        let mut lines = (&mut reader).lines();
        // The watch reads with no bound, since a session with nothing
        // moving says nothing, and ends at the connection's end, at a
        // line from outside the interface or where the node refuses.
        while let Some(Ok(answer)) = lines.next().map(|line| spoken(&line?)) {
            let Some(answer) = answer.filter(|answer| answer.get("id") == Some(&json!(2))) else {
                continue;
            };
            if answer.get("error").is_some() {
                break;
            }
            held.took(&answer);
            if dropped.load(Ordering::Relaxed) {
                return;
            }
            hear(held.get(&key).cloned());
        }
        // A watch given up from this side is shut at the node too,
        // which would else keep saying changes to nobody until what
        // holds the watch is dropped. One the node ended has nothing
        // left to shut.
        let _ = reader.get_ref().shutdown(Shutdown::Both);
        if !dropped.load(Ordering::Relaxed) {
            hear(None);
        }
    });
    Ok(watched)
}

/// Why a recall has no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unrecalled {
    /// The node is from before the word, and has no answer however
    /// often it is asked.
    Unknown,
    /// It refused this ask, or didn't answer it in time.
    Unsaid,
}

/// What a machine's reader found in what `sessions` wrote, each as
/// the node's `recall` takes one, at most `most` lines of each: the
/// node's answer whole. The reader is given `within` thousandths of
/// a second, and the node as long as any ask more to say so. Only
/// Joel's own login is answered, at the socket only his account
/// reads.
///
/// # Errors
///
/// The node knows no such word, which is told from one that refused
/// this ask or didn't answer: the first is never asked again.
pub fn recall(
    node: &Node,
    sessions: &[Value],
    most: usize,
    within: u64,
) -> Result<Value, Unrecalled> {
    let recall = json!({"id": 2, "ask": "recall", "sessions": sessions,
        "most": most, "within": within});
    let waited = Duration::from_millis(within) + ASKING;
    match asked_within(node, &recall, waited) {
        Ok(Ok(answer)) => Ok(answer),
        Ok(Err(refused)) if refused.get("code") == Some(&json!("unknown-ask")) => {
            Err(Unrecalled::Unknown)
        }
        _ => Err(Unrecalled::Unsaid),
    }
}

/// A connection to the node with the hello every client opens with
/// said on it, and one ask after, whose id is 2.
fn said(node: &Node, ask: &Value) -> io::Result<UnixStream> {
    let mut stream = UnixStream::connect(&node.socket)?;
    let hello = json!({"id": 1, "ask": "hello"});
    writeln!(stream, "{hello}\n{ask}")?;
    Ok(stream)
}

/// One thing asked of the node on a connection of its own, and what
/// it answered: its answer whole, or its own words where it refused.
fn asked(node: &Node, ask: &Value) -> io::Result<Result<Value, Value>> {
    asked_within(node, ask, ASKING)
}

/// One thing asked as `asked` asks it, the node given `waited` to
/// say its answer whole, counted by a clock from when it was asked
/// (waited.rs): a node that says a byte now and then, or lines
/// that answer nothing, is waited on no longer than one that says
/// nothing.
fn asked_within(node: &Node, ask: &Value, waited: Duration) -> io::Result<Result<Value, Value>> {
    let mut stream = BufReader::new(said(node, ask)?);
    let until = Instant::now() + waited;
    let unanswered = |why: io::Error| match why.kind() {
        io::ErrorKind::TimedOut => {
            let seconds = waited.as_secs();
            let silent = format!("it took the ask and gave no answer in {seconds} seconds");
            io::Error::new(io::ErrorKind::TimedOut, silent)
        }
        _ => why,
    };
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let Some(line) = waited::line(&mut stream, left, ANSWER).map_err(unanswered)? else {
            break;
        };
        let Some(answer) = spoken(&line)? else {
            continue;
        };
        if answer.get("id") == Some(&json!(2)) {
            return Ok(match answer.get("error") {
                Some(refused) => Err(refused.clone()),
                None => Ok(answer),
            });
        }
    }
    Err(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "the node hung up",
    ))
}

/// The fields of a session `waits` asks the node for: since when it
/// has wanted its person, and what its want points him at where
/// that is a look, with what the look offers him, which is all that
/// tells a look that asks nothing of him from one he answers
/// (looks/shows.rs). They are whether it runs `here` and the eight
/// of [`LINES`] a look is read from, its want's kind to whether it
/// takes his words, said once there so the two asks can't come to
/// read a look differently.
pub const WAITS: [&str; 9] = {
    let mut fields = ["here"; 9];
    let mut next = 1;
    while next < fields.len() {
        fields[next] = LINES[next + 3];
        next += 1;
    }
    fields
};

/// Every session the node holds, each with since when it has wanted
/// its person (`wants.since`), the look its want points him at with
/// what that offers ([`WAITS`]) and nothing else of it but its key:
/// a session's record is hundreds of fields, and the list is asked
/// whenever who needs Joel changes. A session that wants nothing is
/// listed with no time.
///
/// # Errors
///
/// Unavailable, 69, where the node doesn't answer in time; refused,
/// 77, where it answers that it won't list them so, as a node from
/// before a list took `fields` does, or with no list at all: an
/// answer that names no record isn't every session saying no time.
pub fn waits(node: &Node) -> Result<Vec<Value>, Failure> {
    let list = json!({"id": 2, "ask": "list", "kind": "session", "fields": WAITS});
    asked(node, &list)
        .map_err(|why| unavailable(node, &why))?
        .map(|answer| answer["records"].as_array().cloned())
        .map_err(|refused| unlisted().because(format!("it answered: {}", reason(&refused))))?
        .ok_or_else(|| unlisted().because("it answered with no list of them"))
}

/// The fields of a session `lines` asks the node for, each a path
/// of dotted steps the node keeps whole: what a look is read from
/// is among them, and its test holds that nothing it reads isn't.
/// Whether the session runs `here` is the node's own word of it,
/// by which a file it points at is one of this machine's; the
/// machine its presence says it was relayed from is said of one
/// this machine only hears of, whose asks are answered there. The
/// last six are what a to-do is read from (looks/todos.rs): what
/// its session waits on him to do, which of them it holds still,
/// the quest it has loaded and whether it runs, sleeps or ended.
pub const LINES: [&str; 21] = [
    "here",
    "presence.strip",
    "presence.looks",
    "events",
    "wants.kind",
    "wants.since",
    "wants.said",
    "wants.asked",
    "wants.ask.look",
    "wants.ask.choices",
    "wants.ask.raised",
    "wants.ask.allowOther",
    "wants.ask.recommended",
    "wants.panel",
    "presence.relayedFrom",
    "presence.toDos",
    "presence.toDosHeld",
    "presence.quest",
    "presence.state",
    "presence.ended",
    "state",
];

/// Every session the node holds, each with the three lines it keeps
/// above its prompt (`presence.strip`), what it says it did lately
/// (`events`), what it points him at where its want is a look, or
/// asks him where it is a question with answers (its `wants`, cut
/// to its kind, since when, its words, the look and what it
/// offers), every look its presence says stands (`presence.looks`)
/// and nothing else of it but its key, as the node lists
/// them cut to those: what a search across the cells reads and the
/// looks are read from, which the cells' own records don't hold.
/// None where the node isn't answering, or won't list them so:
/// nothing is then known of what any cell says, which isn't that
/// they say nothing.
/// After them, what its cells murmured, each a record of its own
/// kind by its key; a node that didn't say those either says none
/// of it, so what was last read stands.
pub fn lines(node: &Node) -> Option<Vec<Value>> {
    let list = json!({"id": 2, "ask": "list", "kind": "session", "fields": LINES});
    let answer = asked(node, &list).ok()?.ok()?;
    let mut listed = answer.get("records")?.as_array().cloned()?;
    listed.extend(murmurs(node)?);
    Some(listed)
}

/// What this machine's cells murmured in their quests' webs over the
/// last day, as the node lists its `murmur` kind, each cut to the
/// cell that said it (`writer`), its words (`text`) and when (`at`).
/// None of them where the node refuses the list, as one from before
/// the kind does: what the sessions say stands without them. None
/// where it didn't answer, which isn't that nothing was murmured.
/// They are read by the door the cells are, the node's socket, which
/// only his account reads.
fn murmurs(node: &Node) -> Option<Vec<Value>> {
    let fields = ["writer", "text", "at"];
    let list = json!({"id": 2, "ask": "list", "kind": "murmur", "fields": fields});
    let Ok(answer) = asked(node, &list).ok()? else {
        return Some(Vec::new());
    };
    let listed = answer.get("records").and_then(Value::as_array);
    Some(listed.cloned().unwrap_or_default())
}

/// Every session the node holds, each with the hold it runs under
/// (`held`), the machine that runs it (`machine`) and nothing else
/// of it but its key: what a cell just started is found by, where
/// the node that started it said no address (sprout.rs). None where
/// the node isn't answering or won't list them so, which isn't that
/// no session holds it.
pub fn holds(node: &Node) -> Option<Vec<Value>> {
    let fields = ["held", "machine"];
    let list = json!({"id": 2, "ask": "list", "kind": "session", "fields": fields});
    let answer = asked(node, &list).ok()?.ok()?;
    answer.get("records")?.as_array().cloned()
}

/// Every session the node holds, each with how it stands (`state`:
/// busy, idle, ended or unreachable), the machine that runs it
/// (`machine`), when its record last changed (`at`), since when its
/// machine hasn't been reached (`presence.unreachableSince`),
/// whether its machine's node brings it back after a boot
/// (`returning`, which a node from before 11 December 2026 leaves
/// out), what it says it is for (`presence.worksOn`), the word it
/// says of when its run began (`presence.began`, which a host from
/// before 16 December 2026 leaves out), the address its cell went
/// by (`address`) and nothing else of it but its key:
/// what tells a buffer whose session ended from one whose machine
/// isn't reached and from one that is to come, what such a buffer
/// was about, the node holding a session's record after it holds no
/// cell for it, which sessions answered to the name a line waits
/// on, and whether a session waited for is in another run. None where the node isn't answering or won't list them
/// so, which isn't that no session ended.
pub fn states(node: &Node) -> Option<Vec<Value>> {
    let fields = [
        "state",
        "machine",
        "at",
        "presence.unreachableSince",
        "returning",
        "presence.worksOn",
        "presence.began",
        "address",
    ];
    let list = json!({"id": 2, "ask": "list", "kind": "session", "fields": fields});
    let answer = asked(node, &list).ok()?.ok()?;
    answer.get("records")?.as_array().cloned()
}

/// The failure where the node gave no list of its sessions' waits,
/// still to be told why.
fn unlisted() -> Failure {
    Failure::new(
        Exit::Refused,
        "the node refused to say how long its sessions have waited",
    )
    .try_this("mycelium health")
}

/// Why the node refused, in the words Joel reads in the window held:
/// its message, as the daemons' interface gives an error one
/// (docs/daemons.md), or an error that is only words, else its code,
/// and never the error's JSON. Words that say nothing are passed
/// over for the next that do, so the window never reads "it
/// answered:" with nothing after it.
fn reason(refused: &Value) -> &str {
    [refused.get("message"), Some(refused), refused.get("code")]
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .find(|words| !words.trim().is_empty())
        .unwrap_or("no reason")
}

#[cfg(test)]
mod tests;
