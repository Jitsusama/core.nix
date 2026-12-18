//! The lend's end on the machine lending: each model call a machine it
//! made asks of it, carried to this machine's model relay with the key
//! added here, and its answer streamed back as it comes.
//!
//! What may be lent is a sealed file (`--lend`), read again at every
//! request: each machine lent to, by the start of its name, with the
//! budget its requests go through and how many it may make a day, and
//! each budget's one socket, host, paths and key. A machine the file
//! names none for, or two, a path or a budget it doesn't list, and a
//! machine cut off are refused 403; one past its day's count 429. Only
//! the headers a model's answer turns on are carried on, so whatever
//! credentials the borrower sent stay with it, and the key, which the
//! borrower never sees, is added here. Each use is written as one line,
//! with no prompt, answer, header or key in it. The node's stop waits
//! for the lends in flight, as [`drain`] says.
//!
//! A machine handed its lend, as a worker is, lends it to a worker beside
//! it too ([`answer_beside`]), asked over a link that proved that worker
//! a sibling. Such a lend is counted in the hand's own day and again
//! under the sibling's name, and refused where it would take the
//! hand's day past one part in [`BESIDE_PART`] of what it may make or
//! spend, so a worker keeps the rest of its hand for its own sessions.
//! Only its model calls are lent so, never a forge's budget.

mod allowed;
mod answering;
mod cuts;
mod day;
mod drain;
mod fed;
pub mod feeds;
mod handed;
mod health;
mod held;
mod kept;
mod looked;
mod named;
mod noted;
mod passes_on;
mod past;
mod refusal;
mod relay;
mod spend;
#[cfg(test)]
mod tests;
mod written;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde::Deserialize;

use crate::lend::{Hands, Key};

use cuts::cuts;
use day::Limits;
use drain::Lends;
use handed::HandedBy;
use held::Held;
use named::Whom;
use refusal::{LENDS_NOTHING_TO, LENT_BY_NONE, Refusal, name_only_said, refused};
use relay::{key, printed};
use spend::{Meter, spend_watch_allows};
use written::{Written, lend_of, text_of, unparsed, unparsed_as};

pub use answering::{answer_beside, answer_handed, answer_named};
pub use cuts::{Cut, cut, uncut};
pub use refusal::refuses_its_machine;

pub use drain::{LENDS_DRAIN_WITHIN, STOPPING};
pub use handed::Heard;
pub use held::{HANDED_APART_MOST, HANDED_LASTS};
pub use looked::{Hand, Handed, Looked};
pub use noted::{EndedBy, NOTED_MOST};
pub use passes_on::{PASSES_ON_WITHIN, WouldFeed};

/// How much of its day's most a machine lends the workers beside it, of
/// what it was handed: until its day, its own lends and theirs, has
/// reached one part in this many of its requests or its dollars. Half.
pub const BESIDE_PART: u64 = 2;

/// The most of an answer's body one [`crate::lend::Lent::Body`] carries.
const PIECE: usize = 16 * 1024;

/// What a relay answers when the one connection it was asked on was
/// misdirected: pi's own relay says so to send pi straight to its proxy,
/// which a borrower can't reach, so a lend asks it once more instead.
const MISDIRECTED: u16 = 421;

/// How often a lend streaming looks again at whether its machine was cut
/// off, so a cut ends it within this.
const CUTS_LOOKED_AT: Duration = Duration::from_secs(1);

/// How long a budget's key command has to say the key.
const KEY_WITHIN: Duration = Duration::from_secs(30);

/// How long the model has to begin its answer once it was asked: as
/// long as a whole answer not streamed may take, so a relay that takes
/// a lend and never answers ends the turn rather than hanging it.
const HEAD_WITHIN: Duration = Duration::from_secs(10 * 60);

/// How long the relay has to take a request whole, so one wedged with
/// its socket still bound, whose backlog lets a lend connect and whose
/// full buffer then stops the write, ends the turn rather than hanging
/// it.
const SENT_WITHIN: Duration = Duration::from_secs(2 * 60);

/// How long an answer begun may go without a byte, far past the pings a
/// model's stream sends a few seconds apart, so one that goes quiet
/// partway ends the turn rather than hanging it.
const QUIET_WITHIN: Duration = Duration::from_secs(5 * 60);

/// The methods a lend may ask with.
const METHODS: [&str; 2] = ["POST", "GET"];

/// How the cuts name every machine at once.
const EVERY: &str = "*";

/// What a budget's upstream is.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// A model relay, told nothing of who asked.
    #[default]
    Models,
    /// A forge, told which machine asked in [`BORROWER`], since it signs
    /// and pushes for each by name.
    ///
    /// [`BORROWER`]: crate::lend::forge::BORROWER
    Forge,
}

/// Where a budget's requests go, and with what key.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Budget {
    /// The socket each goes on to, whole or within the runtime folder.
    upstream: PathBuf,
    /// The host they are for.
    host: String,
    /// The paths they may ask for, each with all below it.
    paths: Vec<String>,
    /// The header the key goes in.
    auth_header: String,
    /// The command, by its program's whole path, printing the header's
    /// value; none where the upstream adds its own.
    #[serde(default)]
    key: Option<Vec<String>>,
    /// The header's value, where the machine that made this one handed
    /// the budget over with it; never read from a file.
    #[serde(skip)]
    handed: Option<Key>,
    /// What answers at its upstream.
    #[serde(default)]
    kind: Kind,
    /// What each model it may be asked costs, by name; a model not
    /// named is refused.
    #[serde(default)]
    prices: BTreeMap<String, Price>,
    /// The budget in spend-watch whose money a model's requests spend,
    /// refused while spend-watch is silent, says it never declared it,
    /// or says it is past an allowance.
    #[serde(default)]
    spend_watch: Option<String>,
}

/// What a model's tokens cost, in dollars a million, and the most it
/// answers with.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Price {
    /// A million tokens asked.
    input: f64,
    /// A million tokens answered.
    output: f64,
    /// A million tokens written to its cache, else a quarter more than
    /// `input`.
    #[serde(default)]
    cache_write: Option<f64>,
    /// A million tokens read from its cache, else `input`.
    #[serde(default)]
    cache_read: Option<f64>,
    /// The most tokens it answers with, past which a request is refused.
    most_output: u64,
}

/// Why a machine this one lends to isn't handed its budget now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unhanded {
    /// The lend file can't be read, or more than one of its lends
    /// names the machine whole or says the longest prefix that starts
    /// its name, so none is its own,
    /// so it says nothing of whether the machine is handed one: what was
    /// handed stands until it lapses, so a bad edit here never stops every
    /// machine's model calls at once.
    Unread(String),
    /// The lend reads and hands the machine nothing it can spend, so what
    /// was handed is taken back.
    Refused(String),
}

impl Unhanded {
    /// Why, as the node's log says it.
    #[must_use]
    pub fn into_why(self) -> String {
        match self {
            Self::Unread(why) | Self::Refused(why) => why,
        }
    }
}

/// How one lend ended.
enum Ended {
    /// Its answer was sent whole.
    Whole,
    /// It was refused, before its answer or partway through it.
    Refused(Refusal),
    /// Its borrower stopped reading.
    Gone,
    /// The node's stop cut it, still going at the drain's bound.
    Cut,
}

/// What one lend's line says of it, as it goes.
#[derive(Default)]
struct Used {
    service: Kind,
    budget: Option<String>,
    model: Option<String>,
    upstream: Option<String>,
    request_bytes: usize,
    response_bytes: usize,
    status: Option<u16>,
    /// How many times it was asked whole of its relay: twice where the
    /// first answered 421.
    asked: u8,
    /// What its answer says it used, read as it streams, for a model's.
    meter: Option<Meter>,
    /// What it was charged, in millionths of a dollar, once settled.
    charged: Option<u64>,
    /// What its machine has spent today, this lend's charge in it.
    spent_today: Option<u64>,
    /// The worker beside its machine that borrows it of that machine's
    /// hand, where one does ([`answer_beside`]).
    beside: Option<String>,
}

/// What one model request may spend: its machine's most a day, and
/// what it reserves of that before it is sent, in millionths of a
/// dollar.
#[derive(Debug, Clone, Copy)]
struct Spending {
    most: u64,
    reserved: u64,
    price: Price,
    /// Its tokens asked at most, as its body's bytes.
    asked: u64,
    /// Its tokens answered at most, as it names them (`Modelled::most`,
    /// in `allowed.rs`).
    answered: u64,
    /// Whether it asks its answer streamed, whose head comes before any
    /// token of it is made.
    streamed: bool,
}

/// Where a lender reads what may be lent.
enum Source {
    /// A sealed file, read again at every lend, and the accounts that
    /// may seal it.
    File(PathBuf, Vec<u32>),
    /// What the machine that made this one handed it last, if it handed
    /// anything yet, which it hands again as it changes.
    Handed(Mutex<Option<Held>>),
}

/// This machine's lend: what may be lent, and where it keeps its counts
/// and cuts.
pub struct Lender {
    /// Where it reads what may be lent.
    source: Source,
    /// Where the day's counts and the cuts are kept.
    folder: PathBuf,
    /// Where this machine's own lend keeps its cuts, which cut off a lend
    /// handed here too, so `mycelium lend cut` reaches it; none for a
    /// lend file's, whose cuts are its folder's.
    cut_beside: Option<PathBuf>,
    /// The folder an upstream named within it is found in, if there is
    /// one.
    runtime: Option<PathBuf>,
    /// How long what is handed it stands, unless handed again, while a
    /// link reaches the machine that handed it.
    lasts: Duration,
    /// The machine that handed it its lend, once the node holding it has
    /// said how it is seen ([`Self::sees`]).
    from: OnceLock<HandedBy>,
    /// Where what it is handed is kept through its node's start, for
    /// one handed its lend that has a runtime folder to keep it in.
    kept: Option<kept::Keeps>,
    /// Set once the log has said that what it is handed isn't kept.
    unkept: OnceLock<()>,
    /// The realm of the node that holds it, once told
    /// ([`Self::counted_for`]).
    counted_for: OnceLock<String>,
    /// Whether the log's last word of what it is handed is that it
    /// holds none: set as each such line is said and cleared as a lend
    /// is said to be handed, so a take-back said again adds no line
    /// ([`Self::heard`]).
    told_none: std::sync::atomic::AtomicBool,
    /// Held while a hand is taken, and while a look ends what was
    /// handed, so of two that come together each says what the other
    /// left and not what both found, and the log's lines come in the
    /// order the changes did. Taken before the lock on what is held,
    /// never after.
    hearing: Mutex<()>,
    /// Why each machine was last said to be handed nothing here
    /// ([`Self::notes_anew`]).
    noted: Mutex<noted::Reasons>,
    /// Held while a count is read and written, so two never count as one.
    counting: Mutex<()>,
    /// The lends being answered, which the node's stop waits on.
    lends: Lends,
    /// The tokens fed beside what is handed, if a feeds file is named.
    feeds: Option<feeds::Feeds>,
    /// The workers beside it the log has said it lends no more today,
    /// each with the day, so each is said once a day.
    halved: Mutex<BTreeSet<(String, String)>>,
    /// What it keeps of passing on the tokens its lender fed it.
    passes_on: passes_on::Kept,
}

impl Lender {
    /// A lender reading `file`, sealed by `declarers`, keeping its counts
    /// and cuts in `folder`, and finding an upstream not named whole
    /// within `runtime`. Nothing is read until a lend is asked.
    #[must_use]
    pub fn new(
        file: PathBuf,
        declarers: Vec<u32>,
        folder: PathBuf,
        runtime: Option<PathBuf>,
    ) -> Self {
        Self {
            source: Source::File(file, declarers),
            folder,
            cut_beside: None,
            runtime,
            lasts: HANDED_LASTS,
            from: OnceLock::new(),
            kept: None,
            unkept: OnceLock::new(),
            counted_for: OnceLock::new(),
            told_none: std::sync::atomic::AtomicBool::new(false),
            hearing: Mutex::new(()),
            noted: Mutex::default(),
            counting: Mutex::new(()),
            lends: Lends::default(),
            feeds: None,
            halved: Mutex::default(),
            passes_on: passes_on::Kept::default(),
        }
    }

    /// This lender, feeding `feeds` beside what it hands.
    #[must_use]
    pub fn feeding(self, feeds: Option<feeds::Feeds>) -> Self {
        Self { feeds, ..self }
    }

    /// The tokens it feeds beside what it hands, if it feeds any.
    #[must_use]
    pub fn feeds(&self) -> Option<&feeds::Feeds> {
        self.feeds.as_ref()
    }

    /// Whether it lends anything now: one reading a file always may, and
    /// one handed its lend while what it was handed last stands, which
    /// it does past its time while no link reaches the machine that
    /// handed it ([`Self::held_at`]).
    #[must_use]
    pub fn lends(&self) -> bool {
        match &self.source {
            Source::File(..) => true,
            Source::Handed(_) => self.held().is_some(),
        }
    }

    /// Takes no lend from now, each asked refused 503, and waits for
    /// those in flight to end: at most `within`, past which those left
    /// are cut, or until `again`, a second stop, which cuts them and ends
    /// the wait at once. With none in flight it ends at once.
    pub async fn drain(&self, within: Duration, again: impl Future<Output = ()>) {
        self.lends.drain(within, again).await;
    }

    /// A lender reading `file`, sealed by `declarers`, keeping its counts
    /// and cuts in this machine's [`folder`], whatever the node's `--state`
    /// says, since `mycelium lend cut` asks no node and reads that folder
    /// too, which it says in the node's log, beside what `lend cut`
    /// says it wrote; and finding an upstream within the login's runtime
    /// folder.
    #[must_use]
    pub fn from_file(file: PathBuf, declarers: Vec<u32>) -> Self {
        let folder = folder();
        said!(
            "mycelium: this machine lends as {} says, its cuts in {}",
            file.display(),
            folder.join("cuts.json").display()
        );
        let lender = Self::new(file, declarers, folder, crate::place::login_runtime());
        lender.says_how_it_starts();
        lender
    }

    /// The lender `file` says, if one is named, as [`Lender::from_file`]
    /// reads it, feeding what the feeds file `fed` names: one, shared by
    /// the node's links and its stop. Feeds ride what is handed, so with
    /// no lend named none is fed, and the log says so.
    #[must_use]
    pub fn named(
        file: Option<PathBuf>,
        fed: Option<PathBuf>,
        declarers: &[u32],
    ) -> Option<Arc<Self>> {
        let feeds = fed.map(|fed| feeds::Feeds::new(fed, declarers.to_vec()));
        if file.is_none()
            && let Some(feeds) = &feeds
        {
            said!(
                "mycelium: {} feeds nothing, as feeds ride a lend and none is named",
                feeds.file().display()
            );
        }
        file.map(|file| Arc::new(Self::from_file(file, declarers.to_vec()).feeding(feeds)))
    }
}

/// `name` in `folder`, opened to be locked, the folder made for this
/// account alone.
fn lock_file(folder: &Path, name: &str) -> io::Result<fs::File> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(folder.join(name))
}

/// One of the folder's lock files, its lock taken through this and
/// let go as this drops.
///
/// A lock on a file is the open file's, so a process started while
/// one is held holds a copy of it until it runs its own program, and
/// under load that is longer than the next to want the lock waits.
/// Unlocking as this drops lets go through every copy at once, where
/// closing the file would leave it held until the last copy closed.
struct Locked(fs::File);

impl Drop for Locked {
    fn drop(&mut self) {
        // Closing the file lets go anyway once every copy is closed.
        let _ = rustix::fs::flock(&self.0, rustix::fs::FlockOperation::Unlock);
    }
}

impl AsFd for Locked {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

/// Where this machine keeps its lend's counts and cuts.
#[must_use]
pub fn folder() -> PathBuf {
    crate::place::state().join("lend")
}

/// Writes `value` to `file` in `folder` whole, by a rename, so nothing
/// reads it half written; the folder is made for this account alone.
fn write_whole(folder: &Path, file: &Path, value: &impl serde::Serialize) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let writing = folder.join(format!(
        ".{}.{}",
        file.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let mut opened = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&writing)?;
    io::Write::write_all(&mut opened, &serde_json::to_vec(value)?)?;
    opened.sync_all()?;
    fs::rename(&writing, file)
}
