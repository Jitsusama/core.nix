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
//! waits on a cell it doesn't hold (coming.rs). One thing alone is told
//! it rather than asked of it: the steer that closes a session, his
//! launcher's Close, for a cell Joel said to close (`close`).
//! Nothing is polled: the node says each cell that moved as it moves,
//! and the portal mends what it holds (daemon-serve's `watch`).

use std::io::{self, BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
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
/// How long a node may take to say one session, or its cells the first
/// time.
const ASKING: Duration = Duration::from_secs(5);
/// The most bytes one line of an answer is read to: every session
/// the node holds, listed, is a few hundred thousand, so nothing it
/// says is near this, and a line with no end fills no memory.
const ANSWER: usize = 64 * 1024 * 1024;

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
    let steer = json!({"act": "close", "from": "joel"});
    let ask = json!({"id": 2, "ask": "steer", "address": address, "steer": steer});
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
fn seeing(answer: &Answer, now: i64) -> Value {
    let (field, called) = match &answer.names {
        Names::Want(want) => ("want", want),
        Names::Look(look) => ("look", look),
    };
    let mut steer = json!({"act": "answer", "from": "joel",
        "at": cells::stamp(now), "value": answer.value()});
    steer[field] = json!(called);
    if let Some(raised) = answer.raised {
        steer["raised"] = json!(raised);
    }
    json!({"id": 2, "ask": "steer", "address": answer.address.to_uppercase(), "steer": steer})
}

/// Tells a session, as Joel, that he saw the look it wants seen,
/// which lowers that want: the node hands the steer only to that
/// session, whose harness takes it only from him and only for the
/// want or the look it names.
///
/// # Errors
///
/// Why it wasn't told, in words for the line: the node didn't
/// answer in time, which isn't that it handed nothing on, or it
/// refused, in its words.
pub fn saw(node: &Node, answer: &Answer, now: i64) -> Result<(), String> {
    match asked(node, &seeing(answer, now)) {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(refused)) => Err(reason(&refused).to_owned()),
        Err(_) => Err("the node didn't answer".to_owned()),
    }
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

/// Every session the node holds, each with since when it has wanted
/// its person (`wants.since`) and nothing else of it but its key: a
/// session's record is hundreds of fields, and the list is asked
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
    let fields = ["wants.since"];
    let list = json!({"id": 2, "ask": "list", "kind": "session", "fields": fields});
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
/// by which a file it points at is one of this machine's.
pub const LINES: [&str; 11] = [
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
];

/// Every session the node holds, each with the three lines it keeps
/// above its prompt (`presence.strip`), what it says it did lately
/// (`events`), what it points him at where its want is a look (its
/// `wants`, cut to since when, its words, the look and what it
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
/// out), what it says it is for (`presence.worksOn`), the address
/// its cell went by (`address`) and nothing else of it but its key:
/// what tells a buffer whose session ended from one whose machine
/// isn't reached and from one that is to come, what such a buffer
/// was about, the node holding a session's record after it holds no
/// cell for it, and which sessions answered to the name a line
/// waits on. None where the node isn't answering or won't list them
/// so, which isn't that no session ended.
pub fn states(node: &Node) -> Option<Vec<Value>> {
    let fields = [
        "state",
        "machine",
        "at",
        "presence.unreachableSince",
        "returning",
        "presence.worksOn",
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
mod tests {
    use std::path::Path;

    use super::*;

    fn named(socket: Option<&str>, realm: Option<&str>) -> Named {
        Named {
            socket: socket.map(str::to_owned),
            realm: realm.map(str::to_owned),
            runtime: Some(PathBuf::from("/run/user/1000")),
            state: None,
        }
    }

    #[test]
    fn having_seen_a_look_is_the_steer_his_launcher_s_answer_is() {
        let answer = Answer {
            address: "mirror".to_owned(),
            names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
            raised: Some(3),
            picked: None,
        };
        let asked = seeing(&answer, 1_796_731_200);
        let steer = json!({"act": "answer", "want": "look@2026-12-08T11:00:00.000Z",
            "from": "joel", "at": "2026-12-08T12:00:00.000Z", "value": "seen", "raised": 3});
        let whole = json!({"id": 2, "ask": "steer", "address": "MIRROR", "steer": steer});
        assert_eq!(asked, whole);
        // A want its session doesn't count names no raising.
        let uncounted = Answer {
            raised: None,
            ..answer
        };
        let steer = &seeing(&uncounted, 0)["steer"];
        assert_eq!(steer.get("raised"), None, "{steer}");
        // A look no want stands behind is named by its id, in the
        // want's place, with the raising its presence says.
        let stood = Answer {
            names: Names::Look("L7".to_owned()),
            raised: Some(0),
            ..uncounted.clone()
        };
        let steer = json!({"act": "answer", "look": "L7", "from": "joel",
            "at": "2026-12-08T12:00:00.000Z", "value": "seen", "raised": 0});
        let whole = json!({"id": 2, "ask": "steer", "address": "MIRROR", "steer": steer});
        assert_eq!(seeing(&stood, 1_796_731_200), whole);
        // A node that isn't there is said, never taken as told.
        let nowhere = Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let went = saw(&nowhere, &uncounted, 0);
        assert_eq!(went, Err("the node didn't answer".to_owned()));
    }

    #[test]
    fn a_refusal_is_said_by_its_message_its_words_or_its_code_and_never_its_json() {
        for (refused, said) in [
            (
                json!({"code": "refused", "message": "not yours to read"}),
                "not yours to read",
            ),
            (json!("the node is starting"), "the node is starting"),
            (json!({"code": "unknown-kind"}), "unknown-kind"),
            (json!({"detail": [1, 2]}), "no reason"),
            // Words that say nothing aren't the reason.
            (json!({"code": "refused", "message": ""}), "refused"),
            (json!({"code": " ", "message": " "}), "no reason"),
            (json!(""), "no reason"),
        ] {
            assert_eq!(reason(&refused), said, "the reason for {refused}");
        }
    }

    #[test]
    fn a_realm_s_node_listens_under_the_runtime_folder() {
        let node = named(None, Some("work")).node().expect("a realm names it");
        assert_eq!(node.socket, Path::new("/run/user/1000/mycelium/work.sock"));
        assert_eq!(node.realm.as_deref(), Some("work"));
    }

    #[test]
    fn no_runtime_folder_is_said_by_the_names_that_would_name_one() {
        let named = Named {
            realm: Some("work".to_owned()),
            ..Named::default()
        };
        let failure = named.node().expect_err("no folder holds its socket");
        assert_eq!(failure.code(), Exit::Config.code());
        let said = failure.json(false).to_string();
        assert!(
            said.contains("XDG_RUNTIME_DIR") && said.contains("portal --socket PATH CELL"),
            "the failure sends him to name a realm he has named: {said}"
        );
    }

    #[test]
    fn a_line_to_type_names_the_program_as_it_was_started() {
        let then = |named: Named| {
            let refused = crate::called::started_by("ostiole", || named.node());
            refused.expect_err("nothing names its node").then
        };
        let folderless = Named {
            realm: Some("work".to_owned()),
            ..Named::default()
        };
        let socket = Some("ostiole --socket PATH CELL".to_owned());
        assert_eq!(then(folderless), socket, "with no runtime folder");
        let realm = Some("ostiole --realm REALM CELL".to_owned());
        assert_eq!(then(Named::default()), realm, "with no realm");
    }

    #[test]
    fn a_socket_given_is_the_node_s_whatever_the_realm() {
        let node = named(Some("/tmp/node.sock"), None)
            .node()
            .expect("a socket names it");
        assert_eq!(node.socket, Path::new("/tmp/node.sock"));
        assert_eq!(node.realm, None);
    }

    #[test]
    fn no_realm_and_a_realm_that_is_a_path_are_refused_as_configuration() {
        for realm in [None, Some("../elsewhere")] {
            let failure = named(None, realm).node().expect_err("nothing names a node");
            assert_eq!(failure.code(), Exit::Config.code());
        }
    }

    #[test]
    fn a_node_that_isn_t_there_is_said_unavailable() {
        let node = Node {
            socket: PathBuf::from("/nowhere/at/all.sock"),
            realm: None,
        };
        let failure = cells(&node, |_| {}).expect_err("nothing listens there");
        assert_eq!(failure.code(), Exit::Unavailable.code());
    }
}
