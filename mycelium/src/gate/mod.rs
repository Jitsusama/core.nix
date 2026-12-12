//! The one program a worker may have this machine run, where its node
//! names the worker: nix-offload's gate, `nix-offload answer QUEST
//! COMMIT`, which a machine with no way to the builders asks of one with
//! a way, and its lend, `nix-offload lend QUEST ID`, by which a worker
//! borrows a builder of its own through the machine that holds the
//! cloud's keys. A node refuses a worker every start, since a worker runs
//! on a machine others may administer; this is the single opening, and
//! it is kept narrow:
//!
//! - Only the workers named, one a line, in the file the node's
//!   `--answers-for` gives, read again at every ask, so a worker taken
//!   off it, or the file emptied, is refused from the next ask on with no
//!   restart. A worker is named by the name its link is pinned to, never
//!   by anything it says. A lend asks of its own list, the file
//!   `--lends-for` gives, so a worker may gate without borrowing, or
//!   borrow without gating.
//! - A lend's run is told the worker's name last, as its link is pinned
//!   to it, so the program knows who borrows without taking the
//!   worker's word for it.
//! - Only that program, by the store path `--answers-with` gives, run
//!   with its act and two arguments and through no shell, so the worker
//!   never chooses the binary, a folder, an environment or another
//!   argument ([`asked`]).
//! - One answer a worker at a time of each act, and [`AT_ONCE`] of each
//!   on this machine, refused past that rather than queued, each ended with all it
//!   started at [`LIMIT`] or when the node lets it go ([`ended`]).
//! - Of what the worker writes of a quest it was given, only a gate's
//!   request and bundle, and a lend's request, are taken, each a new
//!   file ([`take`]), and of what the gate or lend writes, nothing is
//!   served back to it but the result: its log stays here
//!   ([`withheld`]). The files of its outbox are
//!   taken the same way, but only where the node's own list names it
//!   ([`outbox`]), so taking them needs no gate.
//!
//! Every answer, take and refusal is said in the node's journal, with a
//! word for why ([`Refused::word`]).

pub mod outbox;
pub mod take;

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rustix::process::{Pid, Signal};

use crate::share::ledger::is_quest;
use crate::wire::Start;

pub use take::{take, take_from};

/// How many answers of each act run on this machine at once.
pub const AT_ONCE: usize = 2;

/// The longest an answer runs: the two hours a gate's asker waits for
/// its result, as nix-offload's ask does unless told otherwise, and the
/// minutes its result takes to cross, past which nobody reads it.
pub const LIMIT: Duration = Duration::from_secs(125 * 60);

/// How long an answer past [`LIMIT`] is given to end once asked, before
/// all it started is killed.
pub const GRACE: Duration = Duration::from_secs(10);

/// The program a worker's start names, as it names it.
const PROGRAM: &str = "nix-offload";
/// Where in a quest's scratch the gates are, as nix-offload keeps them.
const GATES: &str = "scratch/handover/gates/";
/// Where in a quest's scratch the lends are, as nix-offload keeps them.
const LENDS: &str = "scratch/handover/lends/";

/// What a worker may ask the program to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Act {
    /// Gate a commit: `answer QUEST COMMIT`.
    Answer,
    /// Lend the worker a builder: `lend QUEST ID`, the worker's name
    /// added last by this machine.
    Lend,
}

impl Act {
    /// The word the program is asked it by.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Answer => "answer",
            Self::Lend => "lend",
        }
    }

    /// What the journal and a run's held name call one of it.
    #[must_use]
    pub fn noun(self) -> &'static str {
        match self {
            Self::Answer => "gate",
            Self::Lend => "lend",
        }
    }

    /// The act `word` asks, if any.
    fn asked(word: &str) -> Option<Self> {
        [Self::Answer, Self::Lend]
            .into_iter()
            .find(|act| act.word() == word)
    }

    /// Where in a quest's scratch its folders are, one for each ask.
    fn folder(self) -> &'static str {
        match self {
            Self::Answer => GATES,
            Self::Lend => LENDS,
        }
    }
}
/// A gate's request, in its folder.
pub const REQUEST: &str = "request.json";
/// The commits a gate is asked for, in its folder.
pub const BUNDLE: &str = "gate.bundle";
/// What the gate or lend found, in its folder: the one file of it a
/// worker is served.
pub const RESULT: &str = "result.json";
/// The most a request may hold, as nix-offload reads one.
pub const LARGEST_REQUEST: u64 = 16 << 10;
/// The most a bundle may hold, as nix-offload reads one.
pub const LARGEST_BUNDLE: u64 = 64 << 20;

/// Why a worker's ask, or a file it sent, isn't taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The worker isn't named for the act, or no file names any:
    /// answering it is off for it.
    Unlisted,
    /// Another program than the gate's, or the gate's asked another act
    /// than an answer or a lend.
    Program,
    /// Other arguments than a quest and a commit, or a lend's id.
    Arguments,
    /// A quest that isn't a quest's id.
    Quest,
    /// A commit, or a lend's id, that isn't forty lowercase hex digits.
    Commit,
    /// A folder named to run in.
    Folder,
    /// A start marked as a carry.
    Carry,
    /// This worker's answer of the act still runs.
    Busy,
    /// [`AT_ONCE`] answers of the act run here.
    Full,
    /// A file that is neither a gate's request nor its bundle, in a
    /// gate's folder named for its commit, nor a lend's request, in its
    /// folder named for its id, nor a file of the outbox
    /// named as [`outbox::sent`] takes.
    Name,
    /// An outbox file from a worker the node's list doesn't name.
    Unnamed,
    /// An outbox file past the [`outbox::MOST`] its quest's outbox holds
    /// here.
    Many,
    /// A quest this machine didn't give the worker, or no quest's id.
    NotGiven,
    /// A file this machine never asked the worker for.
    Unasked,
    /// A file already there, which nothing a worker sends writes over.
    Exists,
    /// More than the most such a file may hold.
    Large,
    /// A link, or what isn't a folder, on the way to the gate's folder.
    Link,
    /// What came doesn't hold what its hash says.
    Hash,
    /// The file couldn't be written, and is gone again.
    Write,
}

impl Refused {
    /// The one word the journal says it with.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Unlisted => "unlisted",
            Self::Program => "program",
            Self::Arguments => "arguments",
            Self::Quest => "quest",
            Self::Commit => "commit",
            Self::Folder => "folder",
            Self::Carry => "carry",
            Self::Busy => "busy",
            Self::Full => "full",
            Self::Name => "name",
            Self::Unnamed => "unnamed",
            Self::Many => "many",
            Self::NotGiven => "not-given",
            Self::Unasked => "unasked",
            Self::Exists => "exists",
            Self::Large => "large",
            Self::Link => "link",
            Self::Hash => "hash",
            Self::Write => "write",
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let why = match self {
            Self::Unlisted => "this machine answers no such ask for it",
            Self::Program => "it may ask only `nix-offload answer` or `nix-offload lend`",
            Self::Arguments => "a gate takes a quest and a commit, a lend a quest and an id",
            Self::Quest => "that names no quest",
            Self::Commit => "a commit or a lend's id is forty lowercase hex digits",
            Self::Folder => "a gate runs in no folder of the asker's",
            Self::Carry => "a gate carries nothing",
            Self::Busy => "its last ask of the kind still runs",
            Self::Full => "this machine runs as many of the kind as it takes",
            Self::Name => {
                "only a gate's request and bundle, a lend's request, and an outbox's plainly \
                 named files, are taken"
            }
            Self::Unnamed => "this machine takes no outbox from it",
            Self::Many => "its outbox here holds as many files as it takes",
            Self::NotGiven => "that quest wasn't given to it here",
            Self::Unasked => "the file wasn't asked for",
            Self::Exists => "the file is here already",
            Self::Large => "the file is larger than such a file may be",
            Self::Link => "a link or a file stands where its folder goes",
            Self::Hash => "the file doesn't hold what its hash says",
            Self::Write => "the file couldn't be written",
        };
        write!(f, "{why} ({})", self.word())
    }
}

/// What this machine answers its workers' gates and lends with, and who
/// it answers.
#[derive(Debug)]
pub struct Gates {
    /// The gate's program, by its store path.
    program: PathBuf,
    /// The file naming the workers whose gates it answers, one a line.
    listed: PathBuf,
    /// The file naming the workers it lends builders, one a line, if it
    /// lends any.
    lends: Option<PathBuf>,
    /// The workers whose answer of each act runs now.
    running: Mutex<HashSet<(Act, String)>>,
}

impl Gates {
    /// Answers with `program` the workers `listed` names, or none where
    /// `program` isn't a full path, since a name alone would be found on
    /// a search path.
    ///
    /// # Errors
    ///
    /// When `program` isn't a full path.
    pub fn new(program: PathBuf, listed: PathBuf) -> Result<Self, String> {
        if !program.is_absolute() {
            return Err(format!(
                "--answers-with needs the gate's full path, not {}",
                program.display()
            ));
        }
        Ok(Self {
            program,
            listed,
            lends: None,
            running: Mutex::new(HashSet::new()),
        })
    }

    /// These gates, lending builders as well to the workers `listed`
    /// names: a list of its own, apart from the gates', since borrowing
    /// a builder is a right of its own.
    #[must_use]
    pub fn lending(self, listed: PathBuf) -> Self {
        Self {
            lends: Some(listed),
            ..self
        }
    }

    /// Whether `worker` is named now for `act`: none is where its file
    /// is gone, so taking it away stops every answer of it, and none is
    /// lent where no lends are named at all.
    #[must_use]
    pub fn lists(&self, act: Act, worker: &str) -> bool {
        match act {
            Act::Answer => named(&self.listed, worker),
            Act::Lend => self
                .lends
                .as_deref()
                .is_some_and(|listed| named(listed, worker)),
        }
    }

    /// The gate or lend `worker` asks with `start`, its place among those
    /// of its act running taken until it is dropped, or why not.
    ///
    /// # Errors
    ///
    /// When the start asks anything but a gate or a lend, `worker` isn't
    /// named for its act, or as many of its act run as may.
    pub fn admit(self: &Arc<Self>, worker: &str, start: &Start) -> Result<Answer, Refused> {
        // The act is read first, but only its list judges the worker, so
        // an unlisted worker learns no more than that.
        let act = start
            .command
            .get(1)
            .and_then(|word| Act::asked(word))
            .unwrap_or(Act::Answer);
        if !self.lists(act, worker) {
            return Err(Refused::Unlisted);
        }
        let (act, quest, id) = asked(&start.command)?;
        if start.folder.is_some() {
            return Err(Refused::Folder);
        }
        if start.carries {
            return Err(Refused::Carry);
        }
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        let place = (act, worker.to_owned());
        if running.contains(&place) {
            return Err(Refused::Busy);
        }
        if running
            .iter()
            .filter(|(running, _)| *running == act)
            .count()
            >= AT_ONCE
        {
            return Err(Refused::Full);
        }
        running.insert(place);
        Ok(Answer {
            gates: Arc::clone(self),
            act,
            worker: worker.to_owned(),
            quest: quest.to_owned(),
            id: id.to_owned(),
        })
    }

    /// How many answers run now.
    #[must_use]
    pub fn running(&self) -> usize {
        self.running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}

/// Whether the file `listed` names `worker` on a line of its own now.
fn named(listed: &Path, worker: &str) -> bool {
    fs::read_to_string(listed).is_ok_and(|names| names.lines().any(|name| name.trim() == worker))
}

/// A worker's gate or lend, admitted, holding its place until dropped.
#[derive(Debug)]
pub struct Answer {
    gates: Arc<Gates>,
    act: Act,
    worker: String,
    quest: String,
    id: String,
}

impl Answer {
    /// The worker it answers.
    #[must_use]
    pub fn worker(&self) -> &str {
        &self.worker
    }

    /// What it was asked to do.
    #[must_use]
    pub fn act(&self) -> Act {
        self.act
    }

    /// The quest whose scratch holds the gate or lend.
    #[must_use]
    pub fn quest(&self) -> &str {
        &self.quest
    }

    /// The commit gated, or the lend's id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The run: its program by its store path, with its act, the quest
    /// and the commit or id as arguments alone, and a lend the worker's
    /// name as its link is pinned to it, reading nothing and saying
    /// nothing back, since the result crosses as a file and its log
    /// stays here. It leads a process group of its own, so what it
    /// starts (its checks, and nix's own) ends with it ([`ended`]), and
    /// is killed should the node let it go unawaited.
    #[must_use]
    pub fn command(&self) -> tokio::process::Command {
        let mut command = tokio::process::Command::new(&self.gates.program);
        command.arg(self.act.word()).arg(&self.quest).arg(&self.id);
        if self.act == Act::Lend {
            command.arg(&self.worker);
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .kill_on_drop(true);
        command
    }
}

/// Waits for an answer `running` at most `limit`, then asks its whole
/// process group to end and, `grace` on, kills what's left of it, as
/// it kills what it left behind when it ends of itself, saying how it
/// ended: an answer nobody waits for any more would otherwise hold a
/// builder, and its place here, for good. The node gives it [`LIMIT`]
/// and [`GRACE`].
pub async fn ended(mut running: tokio::process::Child, limit: Duration, grace: Duration) -> String {
    let group = running
        .id()
        .and_then(|pid| i32::try_from(pid).ok())
        .and_then(Pid::from_raw);
    if let Ok(ended) = tokio::time::timeout(limit, running.wait()).await {
        // Whatever it started and left behind goes with it.
        if let Some(group) = group {
            let _ = rustix::process::kill_process_group(group, Signal::KILL);
        }
        return ended.map_or_else(|error| error.to_string(), |status| status.to_string());
    }
    if let Some(group) = group {
        let _ = rustix::process::kill_process_group(group, Signal::TERM);
    }
    let asked = tokio::time::timeout(grace, running.wait()).await;
    if let Some(group) = group {
        let _ = rustix::process::kill_process_group(group, Signal::KILL);
    }
    let status = match asked {
        Ok(ended) => ended,
        Err(_) => running.wait().await,
    };
    format!(
        "past its limit of {} seconds, and ended: {}",
        limit.as_secs(),
        status.map_or_else(|error| error.to_string(), |status| status.to_string())
    )
}

impl Drop for Answer {
    fn drop(&mut self) {
        self.gates
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&(self.act, self.worker.clone()));
    }
}

/// The act, quest and commit or id of a start that asks a gate or a lend,
/// exactly `nix-offload answer QUEST COMMIT` or `nix-offload lend QUEST
/// ID`, or why it asks something else.
///
/// # Errors
///
/// When it names another program or act, more or fewer arguments, a
/// quest that isn't a quest's id, or a commit or id that isn't forty
/// lowercase hex digits.
pub fn asked(command: &[String]) -> Result<(Act, &str, &str), Refused> {
    let [program, act, arguments @ ..] = command else {
        return Err(Refused::Program);
    };
    let Some(act) = Act::asked(act).filter(|_| program == PROGRAM) else {
        return Err(Refused::Program);
    };
    let [quest, id] = arguments else {
        return Err(Refused::Arguments);
    };
    if !is_quest(quest) {
        return Err(Refused::Quest);
    }
    if !is_commit(id) {
        return Err(Refused::Commit);
    }
    Ok((act, quest, id))
}

/// Whether `commit` is a full commit's id, as git names one in sha-1.
fn is_commit(commit: &str) -> bool {
    commit.len() == 40
        && commit
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// A file a worker may send, a gate's, a lend's or its outbox's, by its
/// key in a quest's ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateFile {
    /// The folders it goes in, below its quest's scratch: a gate's,
    /// named for its commit, a lend's, named for its id, or the outbox.
    pub folders: Vec<String>,
    /// Its name: a gate's request or bundle, a lend's request, or the
    /// outbox file's own.
    pub name: String,
    /// The act whose list lets a worker send it, or none for the
    /// outbox's, which the node's own list does.
    pub act: Option<Act>,
    /// The most it may hold.
    pub largest: u64,
    /// Whether it is the outbox's, which the node's list lets a worker
    /// send ([`outbox::lists`]), rather than a gate's, which the gates'
    /// list does.
    pub outbox: bool,
}

impl GateFile {
    /// Where it goes in its quest's scratch.
    #[must_use]
    pub fn within(&self) -> PathBuf {
        self.folders.iter().collect::<PathBuf>().join(&self.name)
    }
}

/// The file `key` names, as a quest's ledger keys it, if it is one a
/// worker may send: `scratch/handover/gates/COMMIT/` and the request or
/// the bundle, `scratch/handover/lends/ID/` and the request, or a file
/// of `scratch/handover/outbox/` ([`outbox::sent`]).
///
/// # Errors
///
/// When `key` names any other file.
pub fn sent(key: &str) -> Result<GateFile, Refused> {
    if let Some(name) = key.strip_prefix(outbox::KEYED) {
        return outbox::sent(name);
    }
    let (act, (id, name)) = [Act::Answer, Act::Lend]
        .into_iter()
        .find_map(|act| {
            key.strip_prefix(act.folder())
                .and_then(|rest| rest.split_once('/'))
                .map(|within| (act, within))
        })
        .ok_or(Refused::Name)?;
    if !is_commit(id) {
        return Err(Refused::Name);
    }
    let (name, largest) = match (act, name) {
        (_, REQUEST) => (REQUEST, LARGEST_REQUEST),
        (Act::Answer, BUNDLE) => (BUNDLE, LARGEST_BUNDLE),
        _ => return Err(Refused::Name),
    };
    Ok(GateFile {
        folders: act.folder()["scratch/".len()..]
            .split_terminator('/')
            .chain([id])
            .map(str::to_owned)
            .collect(),
        name: name.to_owned(),
        act: Some(act),
        largest,
        outbox: false,
    })
}

/// The file `key` names, as [`sent`] takes it, from `worker`: an
/// outbox's lands in a folder of the worker's own ([`outbox::landing`]),
/// apart from the quest's handover, so it is never shared on.
///
/// # Errors
///
/// When `key` names any other file, or `worker` is no plain name.
pub fn sent_by(key: &str, worker: &str) -> Result<GateFile, Refused> {
    let mut file = sent(key)?;
    if file.outbox {
        file.folders = vec![outbox::landing(worker)?];
    }
    Ok(file)
}

/// The word a journal's line about the file `key` opens with: `outbox`
/// for one of a worker's outbox, `lend` for a lend's, `gate` for any
/// other.
#[must_use]
pub fn kind(key: &str) -> &'static str {
    if key.starts_with(outbox::KEYED) {
        "outbox"
    } else if key.starts_with(LENDS) {
        "lend"
    } else {
        "gate"
    }
}

/// Whether `key` is one of the gates' or lends' files no worker is
/// served: all of them but a gate's request, its bundle and its result,
/// and a lend's request and result, so the run's log, and anything else
/// a gate or lend leaves, stays here.
#[must_use]
pub fn withheld(key: &str) -> bool {
    if let Some(rest) = key.strip_prefix(GATES) {
        return !matches!(
            rest.split_once('/'),
            Some((commit, REQUEST | BUNDLE | RESULT)) if is_commit(commit)
        );
    }
    if let Some(rest) = key.strip_prefix(LENDS) {
        return !matches!(
            rest.split_once('/'),
            Some((id, REQUEST | RESULT)) if is_commit(id)
        );
    }
    false
}

/// Whether `key` is a gate's or a lend's result, which a worker's ask
/// waits on, so it is sent a worker whatever else of a quest's handover
/// stays home. The request and the bundle are the asking worker's own,
/// which it holds as they are held here.
#[must_use]
pub fn is_result(key: &str) -> bool {
    [GATES, LENDS].iter().any(|under| {
        key.strip_prefix(under)
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(id, name)| is_commit(id) && name == RESULT)
    })
}
