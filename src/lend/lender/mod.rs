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
//! A machine handed its lend, as a room is, lends it to a room beside
//! it too ([`answer_beside`]), asked over a link that proved that room
//! a sibling. Such a lend is counted in the hand's own day and again
//! under the sibling's name, and refused where it would take the
//! hand's day past one part in [`BESIDE_PART`] of what it may make or
//! spend, so a room keeps the rest of its hand for its own sessions.
//! Only its model calls are lent so, never a forge's budget.

mod drain;
pub mod feeds;
mod health;
mod kept;
mod looked;
mod named;
mod noted;
mod plain_file;
mod spend;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde_json::json;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

use crate::lend::forge::BORROWER;
use crate::lend::serve::{HANDED_ON, MOST_BODY, MOST_HEAD};
use crate::lend::{BACKLOG, Hands, Key, Lend, Lent};

use drain::{CUT, CUT_WHY, InFlight, Lends};
use named::{Named, Vm, Whom};
use spend::{Meter, dollars, millionths, spend_watch_allows, tier_priced, usd};

pub use drain::{LENDS_DRAIN_WITHIN, STOPPING};
pub use looked::{Hand, Handed, Looked};
pub use noted::EndedBy;

/// How much of its day's most a machine lends the rooms beside it, of
/// what it was handed: until its day, its own lends and theirs, has
/// reached one part in this many of its requests or its dollars. Half.
pub const BESIDE_PART: u64 = 2;

/// The most of an answer's body one [`Lent::Body`] carries.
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

/// How long a lend waits for another node's hold on the day's counts,
/// a moment at a time, before refusing, so a node stopped holding them
/// never stops this one.
const COUNTS_WITHIN: Duration = Duration::from_millis(200);

/// The methods a lend may ask with.
const METHODS: [&str; 2] = ["POST", "GET"];

/// How the cuts name every machine at once.
const EVERY: &str = "*";

/// What may be lent, as its file says it, each of its lends held to a
/// prefix or a name ([`Written::of`]).
#[derive(Debug)]
struct Written {
    /// The machines lent to.
    vms: Vec<Vm>,
    /// The budgets they may be lent through, by name.
    budgets: BTreeMap<String, Budget>,
}

/// What a budget's upstream is.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// A model relay, told nothing of who asked.
    #[default]
    Models,
    /// A forge, told which machine asked in [`BORROWER`], since it signs
    /// and pushes for each by name.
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

/// The machines a lend is cut off from.
pub enum Cut {
    /// One, by its name.
    Machine(String),
    /// Every one.
    All,
}

/// What a hand changed of what a lender handed its lend holds
/// ([`Lender::heard`]), which the lender says in the log as it takes
/// the hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// A lend, where none it held stood.
    Lend,
    /// A lend in place of one that stood.
    LendAgain,
    /// A take-back of a lend that stood.
    TakenBack,
    /// A take-back where none stood, the first since the log last said
    /// this machine holds a lend, or since this lender was made.
    NoneAnew,
    /// A take-back where none stood, after the log said it holds none.
    NoneAgain,
    /// No lend, as `why` says, so nothing is held from now, in place
    /// of a lend that `stood` or of none.
    NoLend {
        /// Why it is no lend.
        why: String,
        /// Whether a lend stood that it replaced with nothing.
        stood: bool,
    },
}

/// How many machines' reasons a lender notes ([`Lender::notes_anew`]).
pub const NOTED_MOST: usize = 1024;

/// Why a machine this one lends to isn't handed its budget now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unhanded {
    /// The lend file can't be read, or more than one of its lends
    /// names the machine whole or says the longest prefix that starts
    /// its name, so none is its own,
    /// so it says nothing of whether the machine is handed one: what was
    /// handed stands until it lapses, so a bad edit here never stops every
    /// room's model calls at once.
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

/// A refusal, as it is said to the borrower.
#[derive(Debug)]
struct Refusal {
    status: u16,
    why: String,
    /// Whether another lender may lend what this one refused: a budget
    /// asked that this one wasn't handed, or an upstream this one can't
    /// reach. A lend handed here goes to the machine that handed it
    /// only then ([`answer_handed`]).
    elsewhere: bool,
}

fn refused(status: u16, why: impl Into<String>) -> Refusal {
    Refusal {
        status,
        why: why.into(),
        elsewhere: false,
    }
}

/// A refusal another lender may lend past, as [`Refusal::elsewhere`] says.
fn refused_elsewhere(status: u16, why: impl Into<String>) -> Refusal {
    Refusal {
        elsewhere: true,
        ..refused(status, why)
    }
}

/// How long a lend handed here stands after it was last handed, while a
/// link reaches the machine that handed it: past two of the lender's
/// [`crate::link::hands::EVERY`] and then some, so one a wedged lender
/// can no longer take back still ends.
pub const HANDED_LASTS: Duration = Duration::from_secs(25 * 60);

/// How long a lend handed here stands after it was last handed, while no
/// link reaches the machine that handed it, which can then neither hand
/// it again nor take it back: a day, held meanwhile by its own day's
/// count and cap, so a machine goes on working while its lender is out
/// of reach, and a budget cut there bites once a link is back or the
/// day ends.
pub const HANDED_APART_MOST: Duration = Duration::from_secs(24 * 60 * 60);

/// How often the log says that lends are made past [`HANDED_LASTS`]
/// with no link reaching their lender, however many are made.
const PAST_SAID_EVERY: Duration = Duration::from_secs(15 * 60);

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
    /// The room beside its machine that borrows it of that machine's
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
    /// Its tokens answered at most, as it names them ([`Modelled::most`]).
    answered: u64,
    /// Whether it asks its answer streamed, whose head comes before any
    /// token of it is made.
    streamed: bool,
}

/// How many requests a lend's machine may make a day, and what a model's
/// may spend.
#[derive(Debug, Clone, Copy)]
struct Limits {
    requests: u64,
    spending: Option<Spending>,
}

/// One machine's day, as the lender keeps it.
#[derive(Debug, Default)]
struct Tally {
    /// The requests it made.
    requests: u64,
    /// What it spent and holds reserved, in millionths of a dollar.
    spent: u64,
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

/// What a lender was handed last, and how it has stood since.
struct Held {
    /// What it was handed.
    hands: Hands,
    /// When this lender came to hold it: as it was handed, or as this
    /// lender was made holding what the one before it kept.
    at: Instant,
    /// How long before that it was handed: nothing, but for one kept
    /// through its node's start.
    before: Duration,
    /// When it was handed by the clock, in whole seconds since the
    /// epoch, which goes on while the machine sleeps.
    handed: i64,
    /// When no link was last seen to reach the machine that handed it,
    /// if one ever wasn't.
    apart: Option<Instant>,
    /// Whether it has ended for good, as only being handed again
    /// undoes: at its time while a link reached the machine that handed
    /// it, or a day after it was handed.
    ended: bool,
    /// The lends made of it past the time it stands with a link.
    past: Past,
}

impl Held {
    /// `hands`, handed `before` ago by a clock that reads `clock` now.
    fn of(hands: Hands, before: Duration, clock: i64) -> Self {
        Self {
            hands,
            at: Instant::now(),
            before,
            handed: clock.saturating_sub(i64::try_from(before.as_secs()).unwrap_or(i64::MAX)),
            apart: None,
            ended: false,
            past: Past::default(),
        }
    }

    /// How long ago it was handed, at `now`.
    fn ago(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.at)
            .saturating_add(self.before)
    }

    /// How long ago it was handed at `now`, as its day is weighed: the
    /// longer of that and of what a clock reading `clock` says, so
    /// neither a machine asleep, which only the clock counts, nor a
    /// clock set back carries it past [`HANDED_APART_MOST`].
    fn day_ago(&self, now: Instant, clock: i64) -> Duration {
        let by_clock = u64::try_from(clock.saturating_sub(self.handed)).unwrap_or(0);
        self.ago(now).max(Duration::from_secs(by_clock))
    }

    /// How it stands at `now`, where it stands `lasts` with a link, for
    /// a lender `told` how the machine that handed it is seen, which no
    /// link reaches where `apart`: seen apart, that is noted. It ends
    /// nothing itself ([`Lender::stands_in_turn`]).
    fn weighed(&mut self, now: Instant, lasts: Duration, (told, apart): (bool, bool)) -> Weighed {
        if self.ended {
            return Weighed::Over;
        }
        if apart {
            self.apart = Some(now);
        }
        let ago = self.ago(now);
        let stood = self
            .apart
            .filter(|apart| *apart > self.at)
            .map_or(ago, |apart| now.saturating_duration_since(apart));
        let day_ago = self.day_ago(now, clock());
        let within_day = day_ago < HANDED_APART_MOST;
        if within_day && (apart || stood < lasts) {
            return Weighed::Stands;
        }
        if !told {
            return Weighed::Over;
        }
        let a_day_apart = !within_day && apart;
        Weighed::Ends {
            ago: if a_day_apart { day_ago } else { ago },
            past: a_day_apart.then_some((self.past.lends, self.past.charged)),
        }
    }
}

/// How what a lender was handed stands at one look ([`Held::weighed`]).
enum Weighed {
    /// It stands.
    Stands,
    /// It ended before, or its lender can't tell that it has.
    Over,
    /// It is past its time, and ends at this look.
    Ends {
        /// How long ago it was handed.
        ago: Duration,
        /// How many lends were made of it past the time it stands with
        /// a link and what they were charged, where it ends a day on
        /// with no link.
        past: Option<(u64, u64)>,
    },
}

/// What finds a lend past its time ([`Lender::stands_in_turn`]).
#[derive(Clone, Copy)]
enum Finds {
    /// A look at what is held, as a lend asked makes.
    ALook,
    /// A hand being taken that is a lend, which stands in its place.
    ALend,
    /// A hand being taken that is none, a take-back or what is no
    /// lend: word of it, which leaves the machine holding none.
    NoHand,
}

/// What the lender before this one kept through its node's start, held
/// again by the one a node makes as it starts, where it is still a lend
/// this machine may take, upstream within `runtime`: as old as it was,
/// and as one not yet seen apart from the machine that handed it. One
/// that is no such lend is removed, as one that fails any other check
/// is ([`kept::Keeps::kept`]).
fn held_again(kept: &kept::Keeps, runtime: Option<&Path>) -> Option<Held> {
    let clock = clock();
    let (hands, ago) = kept.kept(clock)?;
    if hands.is_taken_back() || handed_written(&hands, runtime).is_err() {
        kept.removed("it is no lend");
        return None;
    }
    said!(
        "mycelium: this machine holds again what it was handed {} ago, kept through its \
         node's start in {}",
        spelt(ago),
        kept.file().display()
    );
    Some(Held::of(hands, ago, clock))
}

/// The clock now, in whole seconds since the epoch.
fn clock() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// The lends made of what a lender was handed past the time that stands
/// while a link reaches the machine that handed it, which nothing but
/// having no link kept it standing for.
#[derive(Default)]
struct Past {
    /// How many were made.
    lends: u64,
    /// What those that ended were charged, in millionths of a dollar.
    charged: u64,
    /// When the log last said they are made, if it has.
    said: Option<Instant>,
    /// How many were made since.
    unsaid: u64,
}

/// The machine that handed a lender its lend, as the node holding that
/// lender sees it.
struct HandedBy {
    /// Its name, for the log.
    machine: String,
    /// Whether a link reaches it now.
    reached: Box<dyn Fn() -> bool + Send + Sync>,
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
    /// The rooms beside it the log has said it lends no more today,
    /// each with the day, so each is said once a day.
    halved: Mutex<BTreeSet<(String, String)>>,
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
            told_none: std::sync::atomic::AtomicBool::new(false),
            hearing: Mutex::new(()),
            noted: Mutex::default(),
            counting: Mutex::new(()),
            lends: Lends::default(),
            feeds: None,
            halved: Mutex::default(),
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

    /// A lender of what the machine that made this one hands it, lending
    /// nothing until it hands something, keeping its counts and cuts in
    /// `folder`, cut off by the cuts in `cut_beside` too, and finding an
    /// upstream not named whole within `runtime`.
    ///
    /// What it is handed it keeps within `runtime` too, where that
    /// folder is kept in memory ([`kept`]), and it holds from the first
    /// what a lender before it kept there: so a node that starts again
    /// while no link reaches the machine it borrows from, which can't
    /// hand it again, goes on lending what it was handed.
    #[must_use]
    pub fn handed_in(folder: PathBuf, cut_beside: PathBuf, runtime: Option<PathBuf>) -> Self {
        Self::handed_keeping(folder, cut_beside, runtime, true)
    }

    /// A lender as [`Self::handed_in`] makes, keeping what it is handed
    /// through its node's start only where `keeps` says.
    fn handed_keeping(
        folder: PathBuf,
        cut_beside: PathBuf,
        runtime: Option<PathBuf>,
        keeps: bool,
    ) -> Self {
        let kept = runtime
            .as_deref()
            .filter(|_| keeps)
            .map(kept::Keeps::within);
        let held = kept
            .as_ref()
            .and_then(|kept| held_again(kept, runtime.as_deref()));
        Self {
            source: Source::Handed(Mutex::new(held)),
            folder,
            cut_beside: Some(cut_beside),
            runtime,
            lasts: HANDED_LASTS,
            from: OnceLock::new(),
            kept,
            unkept: OnceLock::new(),
            told_none: std::sync::atomic::AtomicBool::new(false),
            hearing: Mutex::new(()),
            noted: Mutex::default(),
            counting: Mutex::new(()),
            lends: Lends::default(),
            feeds: None,
            halved: Mutex::default(),
        }
    }

    /// Tells it how the machine that handed it its lend is seen:
    /// `machine`, which a link reaches whenever `reached` says so. The
    /// node holding it says so before it lends, and the first telling
    /// stands. Until it is told, a link is taken to reach that machine,
    /// as a lender no node holds has no link to lose, and nothing it
    /// weighs ends what it was handed for good ([`Self::held_at`]).
    pub fn sees(&self, machine: &str, reached: impl Fn() -> bool + Send + Sync + 'static) {
        self.from.get_or_init(|| HandedBy {
            machine: machine.to_owned(),
            reached: Box::new(reached),
        });
    }

    /// Whether a link reaches the machine that handed it its lend now.
    fn reached(&self) -> bool {
        self.from.get().is_none_or(|from| (from.reached)())
    }

    /// The machine that handed it its lend, as a line of the log names
    /// it.
    fn from(&self) -> &str {
        self.from
            .get()
            .map_or("its lender", |from| from.machine.as_str())
    }

    /// This lender, what is handed it standing `lasts` in place of
    /// [`HANDED_LASTS`], so a test sees it end without waiting.
    #[cfg(test)]
    #[must_use]
    pub fn lasting(self, lasts: Duration) -> Self {
        Self { lasts, ..self }
    }

    /// A lender of what the machine that made this one hands it, keeping
    /// its counts and cuts in a folder of their own within this machine's
    /// [`folder`], apart from a lend file's, though cut off by the cuts
    /// kept there, which `mycelium lend cut` writes; and finding an
    /// upstream within the login's runtime folder.
    ///
    /// There it keeps what it is handed through its node's start too,
    /// but only on a machine no person works on (`unattended`) whose
    /// sessions run as another account than its node's (`apart`): what
    /// is kept holds the key and is held again unasked, and only there
    /// can nothing but the node have written it or read it. Anywhere
    /// else a process of the node's own account could put its own
    /// budget and upstream in place by writing one, which a client of
    /// the node's socket is refused, so nothing is kept and what is
    /// found kept is removed unread, the log saying why.
    ///
    /// A test's build keeps nothing there, and neither reads nor removes
    /// what is kept there: that folder is the login's own, where this
    /// machine's node may be keeping its lend.
    #[must_use]
    pub fn handed(unattended: bool, apart: bool) -> Self {
        let runtime = crate::place::login_runtime();
        let unkept = match (unattended, apart) {
            (true, true) => None,
            (false, _) => Some("a person works on this machine"),
            (true, false) => Some("its sessions run as its own account"),
        };
        if !cfg!(test)
            && let (Some(why), Some(runtime)) = (unkept, runtime.as_deref())
        {
            let before = kept::Keeps::within(runtime);
            if fs::symlink_metadata(before.file()).is_ok() {
                before.removed(why);
            }
        }
        Self::handed_keeping(
            folder().join("handed"),
            folder(),
            runtime,
            unkept.is_none() && !cfg!(test),
        )
    }

    /// Takes `hands` as what may be lent from now on, in place of all it
    /// was handed before, so a key and the budget it came with are never
    /// mixed with another's; a lend taken back ([`Hands::taken_back`])
    /// leaves nothing handed, and so does one that is no lend, which
    /// can't stand in for what was handed before but can't leave it
    /// standing either, since it may have been sent to take it back.
    /// Where lends were made of what it replaces past the time that
    /// stands with a link ([`Self::lent_past`]), the log says how many
    /// and what they were charged by now, since only now can the machine
    /// that handed it have its say. Refused by a lender reading a file.
    ///
    /// What it takes it keeps through its node's start, in place of what
    /// it kept before, and what it is left holding nothing it keeps no
    /// more ([`kept`]); where it can't keep it, the log says why, once.
    ///
    /// It answers what the hand changed, and says it in the log before
    /// another hand or a look that ends a lend has its turn: judged
    /// from one look at what stood, so the log's word is of a state
    /// this lender was in and its lines come in the order the changes
    /// did. A take-back is said apart from a lend handed, and once:
    /// the machine it borrows from says one again every ten minutes
    /// while it hands nothing. No lend is one this lender reading its
    /// file is handed, or `hands` that is none, as where a budget runs
    /// a key command or reaches an upstream outside this login's
    /// runtime folder: it replaces what was handed with nothing, so it
    /// fails closed, said once as it goes rather than each time after.
    pub fn heard(&self, hands: Hands) -> Heard {
        self.heard_after(hands, || ())
    }

    /// Takes `hands` as [`Self::heard`] does, doing `first` within the
    /// same turn before it: what else a hand carries, as the tokens
    /// fed with it, is taken so in the order the hands are, and no
    /// hand's lend is kept beside another's feeds. A lender that reads
    /// its own file takes no turn, and does `first` all the same.
    ///
    /// `first` is done whatever the hand turns out to be, with the turn
    /// held: it asks this lender nothing, since a look that finds the
    /// lend past its time waits for the turn it is done in, and it is
    /// kept as short as writing those tokens, since each such look
    /// waits behind it.
    pub fn heard_after(&self, hands: Hands, first: impl FnOnce()) -> Heard {
        use std::sync::atomic::Ordering::Relaxed;

        let Source::Handed(held) = &self.source else {
            first();
            return Heard::NoLend {
                why: "this machine lends as its own file says, and is handed nothing".to_owned(),
                stood: false,
            };
        };
        let _one_at_a_time = self
            .hearing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        first();
        let now = Instant::now();
        let (handed, refused) = if hands.is_taken_back() {
            (None, None)
        } else {
            match handed_written(&hands, self.runtime.as_deref()) {
                Ok(_) => (Some(Held::of(hands, Duration::ZERO, clock())), None),
                Err(why) => (None, Some(why)),
            }
        };
        let lend = handed.is_some();
        // Weighed first, so what is said of a lend past its time is
        // true of the hand that found it.
        let finds = if lend { Finds::ALend } else { Finds::NoHand };
        let stood = self.stands_in_turn(now, finds).is_some();
        let (was, unkept) = {
            // Kept as it is held, so what is kept is never other than
            // what was handed last.
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let unkept = self.keep(handed.as_ref());
            (std::mem::replace(&mut *held, handed), unkept)
        };
        if let Some(why) = unkept
            && self.unkept.set(()).is_ok()
        {
            said!(
                "mycelium: what {} hands this machine isn't kept through its node's start, \
                 so a node started again holds nothing until it is handed again: {why}",
                self.from()
            );
        }
        if let Some(was) = was.filter(|was| was.past.lends > 0) {
            let from = self.from();
            said!(
                "mycelium: this machine heard from {from} again, {} after {from} last handed \
                 it a lend: with no link reaching {from} it lent {} past when that lend \
                 stands with a link, charged ${} by now",
                spelt(was.ago(now)),
                was.past.lends,
                usd(was.past.charged)
            );
        }
        // The flag moves only beside the word it stands for: each arm
        // that leaves it holding none says so, or said so before.
        let from = self.from();
        match (refused, lend, stood) {
            (Some(why), _, stood) => {
                if stood {
                    self.told_none.store(true, Relaxed);
                    said!(
                        "mycelium: what {from} handed this machine isn't a lend, so it \
                         holds none and borrows each from {from}: {why}"
                    );
                }
                Heard::NoLend { why, stood }
            }
            (None, true, true) => Heard::LendAgain,
            (None, true, false) => {
                self.told_none.store(false, Relaxed);
                said!(
                    "mycelium: {from} handed this machine a lend of its own, so its sessions' \
                     calls go straight up"
                );
                Heard::Lend
            }
            (None, false, true) => {
                self.told_none.store(true, Relaxed);
                said!(
                    "mycelium: {from} took back the lend it handed this machine, so it holds \
                     none and borrows each from {from}"
                );
                Heard::TakenBack
            }
            (None, false, false) if self.told_none.swap(true, Relaxed) => Heard::NoneAgain,
            (None, false, false) => {
                said!(
                    "mycelium: {from} hands this machine no lend of its own, so it borrows each \
                     from {from}"
                );
                Heard::NoneAnew
            }
        }
    }

    /// Takes `hands` as [`Self::heard`] does, for a test that asks only
    /// whether it was a lend.
    ///
    /// # Errors
    ///
    /// When it is no lend, saying why.
    #[cfg(test)]
    pub fn hand(&self, hands: Hands) -> Result<(), String> {
        match self.heard(hands) {
            Heard::NoLend { why, .. } => Err(why),
            _ => Ok(()),
        }
    }

    /// Whether `why` is another reason `machine` is handed nothing than
    /// the one last said of it here, which it notes: so the log says a
    /// reason once for this lender, whichever link asks, and not again
    /// at each link-up. Past [`NOTED_MOST`] machines the one asked of
    /// longest ago is forgotten for another, so the reasons kept never
    /// grow without end and a machine that never links again holds no
    /// place among them. One forgotten is said anew when next asked:
    /// its link keeps what its own look last found, said or not, so
    /// that is once a link-up and never once a look. Whoever asks says what the
    /// reason is `ended_by`: a look that finds the budget standing
    /// forgets one a look ends and leaves a key not had
    /// ([`Self::notes_none_a_look_sees`]).
    pub fn notes_anew(&self, machine: &str, why: &str, ended_by: EndedBy) -> bool {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .anew(machine, why, ended_by)
    }

    /// Counts a look at `machine` whose reason stands as its link last
    /// found it, which says nothing and keeps the machine's place among
    /// those noted: so past the most a machine whose link stands is
    /// never forgotten before one no link looks at.
    pub fn notes_still(&self, machine: &str) {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .still(machine);
    }

    /// Forgets why `machine` was last handed nothing where a look that
    /// finds its budget standing sees that reason over, whichever link
    /// noted it: each noted as one a look ends ([`EndedBy::ALook`]),
    /// which is that it is cut off, its lend not read, more than one
    /// lend naming it or none, a lend naming no budget to hand it, or
    /// a budget refused it. A key not had is kept, since such a look
    /// asks no key.
    pub fn notes_none_a_look_sees(&self, machine: &str) {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .none_a_look_sees(machine);
    }

    /// Forgets why `machine` was last handed nothing, as it is handed a
    /// budget or nothing is to be said of it, so a reason that comes
    /// back is said again.
    pub fn notes_none(&self, machine: &str) {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .none(machine);
    }

    /// Keeps `held` through its node's start in place of what was kept,
    /// or nothing where it holds nothing; why it isn't kept, where it
    /// should be and can't.
    fn keep(&self, held: Option<&Held>) -> Option<String> {
        let kept = self.kept.as_ref()?;
        let Some(held) = held else {
            kept.forget();
            return None;
        };
        kept.keep(&held.hands, held.handed).err()
    }

    /// What it was handed last, while that stands: none once it is taken
    /// back or its time has passed, as [`Self::held_at`] weighs it.
    fn held(&self) -> Option<Hands> {
        self.held_at(Instant::now())
    }

    /// What it was handed last, as it stands at `now`. While a link
    /// reaches the machine that handed it, it stands [`Self::lasts`]:
    /// from when it was handed, or from when no link was last seen to
    /// reach that machine, if later, so an answer under way as a link
    /// comes back isn't ended before that machine's word, sent as the
    /// link comes up, arrives. While no link reaches it, it stands on,
    /// until [`HANDED_APART_MOST`] after it was handed whichever way.
    ///
    /// Once it is seen not to stand it has ended for good, and a link
    /// that falls after doesn't bring it back: only being handed again
    /// does. So a lender that stopped handing with its link up, as one
    /// whose lend file was taken away does, isn't lent from again when
    /// that link blinks. A lender not yet told how that machine is seen
    /// ([`Self::sees`]) ends nothing for good, since it can't tell a
    /// link from none. What has ended for good is kept through its
    /// node's start no more, so no node started after holds it again.
    ///
    /// The look that finds it past its time ends it in its turn among
    /// the hands ([`Self::stands_in_turn`]), where the log says so: at
    /// that look, which may come long after the time itself.
    fn held_at(&self, now: Instant) -> Option<Hands> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        let (told, apart) = (self.from.get().is_some(), !self.reached());
        {
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held.as_mut()?;
            match held.weighed(now, self.lasts, (told, apart)) {
                Weighed::Stands => return Some(held.hands.clone()),
                Weighed::Over => return None,
                Weighed::Ends { .. } => {}
            }
        }
        let _in_turn = self
            .hearing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.stands_in_turn(now, Finds::ALook)
    }

    /// What it was handed last, as [`Self::held_at`] weighs it at `now`,
    /// asked in its turn: by a hand being taken or by a look that found
    /// it past its time, either holding [`Self::hearing`]. Where it is
    /// past its time it is ended here, for good, and the log says so
    /// before the turn is over, so the flag and the line move with the
    /// change and no hand is taken between them. It is weighed afresh,
    /// since a hand taken while a look waited its turn stands.
    ///
    /// One that ended with a link reaching the machine that handed it,
    /// which sent no word, is said once: by a look as lapsed with no
    /// word since, and by the hand that `finds` it as past its time as
    /// that hand, the next word, comes. A hand says no more of the time
    /// before it than that, since a lend a link came back to stood, and
    /// was lent of, until the hand found it. One that ended a
    /// day on with no link says what was lent of it past its time.
    /// Either leaves the log's last word that it holds none, so a
    /// take-back after adds no line.
    fn stands_in_turn(&self, now: Instant, finds: Finds) -> Option<Hands> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        let (told, apart) = (self.from.get().is_some(), !self.reached());
        let (ago, past) = {
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held.as_mut()?;
            match held.weighed(now, self.lasts, (told, apart)) {
                Weighed::Stands => return Some(held.hands.clone()),
                Weighed::Over => return None,
                Weighed::Ends { ago, past } => {
                    held.ended = true;
                    if let Some(kept) = &self.kept {
                        kept.forget();
                    }
                    (ago, past)
                }
            }
        };
        let from = self.from();
        let told_none = self
            .told_none
            .swap(true, std::sync::atomic::Ordering::Relaxed);
        match (past, finds) {
            (Some((lends, charged)), _) => said!(
                "mycelium: what {from} handed this machine {} ago has ended, a day on with \
                 no link reaching {from}: it lent {lends} past when that stands with a link, \
                 charged ${} by now",
                spelt(ago),
                usd(charged)
            ),
            // It ended with a link reaching the machine that handed it,
            // which sent no word: said, or the log's last word of it
            // stays that a lend was handed.
            (None, _) if told_none => {}
            (None, Finds::ALook) => said!(
                "mycelium: what {from} handed this machine {} ago has lapsed, with no word \
                 of it from {from} since, so it holds none and borrows each from {from}",
                spelt(ago)
            ),
            // A hand that is a lend takes its place in the same turn,
            // and a node takes its hands and its looks on one thread,
            // with no wait between this end and that lend being held:
            // so no look finds the machine holding none, and the line
            // says none. The turn alone wouldn't keep a look made on
            // another thread out of that gap, which weighs what is
            // held before it waits for the turn.
            (None, Finds::ALend) => said!(
                "mycelium: what {from} handed this machine {} ago is past its time as \
                 {from}'s next word comes",
                spelt(ago)
            ),
            (None, Finds::NoHand) => said!(
                "mycelium: what {from} handed this machine {} ago is past its time as \
                 {from}'s next word comes, so it holds none and borrows each from {from}",
                spelt(ago)
            ),
        }
        None
    }

    /// Notes a lend made now of what it was handed, where that is past
    /// the time it stands with a link, and answers which hand it was
    /// made of, for [`Self::charged_past`]. While no link reaches the
    /// machine that handed it, the log says so at the first such lend
    /// and each [`PAST_SAID_EVERY`] after, with how long ago it was
    /// handed and, after the first, how many were made since: never a
    /// line a lend. One made while a link reaches that machine again,
    /// in the time [`Self::held_at`] leaves for its word, is noted and
    /// not said.
    fn lent_past(&self, now: Instant) -> Option<Instant> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        let apart = !self.reached();
        let (at, ago, since) = {
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held.as_mut()?;
            let ago = held.ago(now);
            if ago < self.lasts {
                return None;
            }
            held.past.lends += 1;
            held.past.unsaid += 1;
            let due = held
                .past
                .said
                .is_none_or(|said| now.saturating_duration_since(said) >= PAST_SAID_EVERY);
            if !(apart && due) {
                return Some(held.at);
            }
            let unsaid = std::mem::take(&mut held.past.unsaid);
            let since = held
                .past
                .said
                .replace(now)
                .map(|_| format!(": {unsaid} such since this was last said"));
            (held.at, ago, since.unwrap_or_default())
        };
        let from = self.from();
        said!(
            "mycelium: no link reaches {from}, so this machine lends on what {from} handed \
             it {} ago, past when that stands with a link and until a day after it was \
             handed{since}",
            spelt(ago)
        );
        Some(at)
    }

    /// Takes back out of what [`Self::lent_past`] noted a lend made of
    /// the hand of `at` that was given back before it was asked whole,
    /// as one whose relay can't be reached is: it was counted in no
    /// day's count, so the log's count leaves it out too.
    fn given_back_past(&self, at: Instant) {
        let Source::Handed(held) = &self.source else {
            return;
        };
        if let Some(held) = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
            .filter(|held| held.at == at)
        {
            held.past.lends = held.past.lends.saturating_sub(1);
            held.past.unsaid = held.past.unsaid.saturating_sub(1);
        }
    }

    /// Adds what a lend [`Self::lent_past`] noted, made of the hand of
    /// `at`, was `charged`, where that hand is still the one held.
    fn charged_past(&self, at: Instant, charged: u64) {
        let Source::Handed(held) = &self.source else {
            return;
        };
        if let Some(held) = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
            .filter(|held| held.at == at)
        {
            held.past.charged = held.past.charged.saturating_add(charged);
        }
    }

    /// When what it holds was last handed it, if it holds anything, so a
    /// test can weigh when it ends without waiting for it to.
    #[cfg(test)]
    fn handed_at(&self) -> Option<Instant> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        held.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|held| held.at)
    }

    /// Has the clock say what it holds was handed `seconds` earlier, as
    /// it would had the machine slept that long since, so a test can
    /// weigh its day by the clock without the clock being set.
    #[cfg(test)]
    fn handed_earlier_by_clock(&self, seconds: i64) {
        let Source::Handed(held) = &self.source else {
            return;
        };
        if let Some(held) = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
        {
            held.handed -= seconds;
        }
    }

    /// Whether what it lends is what it was handed, which alone is
    /// lent a room beside its machine, and never a file's.
    #[must_use]
    pub const fn lends_a_hand(&self) -> bool {
        matches!(self.source, Source::Handed(_))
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

    /// What may be lent, as the file says now. Why it isn't taken goes to
    /// this machine's log alone, since the asker is another machine's
    /// agent, and says where it doesn't parse but never what it found.
    fn written(&self) -> Result<Written, Refusal> {
        let Source::File(file, _) = &self.source else {
            let Some(hands) = self.held() else {
                return Err(refused_elsewhere(
                    503,
                    "this machine holds no lend handed it now",
                ));
            };
            // Checked as it was handed, so this fails only as no lend.
            return handed_written(&hands, self.runtime.as_deref())
                .map_err(|why| refused(503, why));
        };
        self.read().map_err(|why| {
            said!(
                "mycelium: this machine's lend, {}, isn't taken: {why}",
                file.display()
            );
            refused(
                503,
                "this machine's lend isn't taken; its node's log says why".to_owned(),
            )
        })
    }

    /// What may be lent, as the file says now, or why it isn't taken: where
    /// it doesn't parse, only what kind of fault and where, never what it
    /// found, so it may be said beyond the log. Only a plain file is
    /// read, so a pipe put in its place can't hold the node's health. A
    /// lender handed its lend reads no file, and says so.
    fn read(&self) -> Result<Written, String> {
        let Source::File(file, declarers) = &self.source else {
            return Err("this machine lends what it is handed, and reads no file".to_owned());
        };
        lend_of(file, declarers).map(|(_, written)| written)
    }

    /// Why `machine` is cut off, as the cuts say now, where it is: cuts
    /// that can't be read say so, and cut every machine off, since a
    /// lend can't be told apart from one meant to have ended; why goes
    /// to this machine's log.
    fn cut_off_why(&self, machine: &str) -> Option<String> {
        std::iter::once(&self.folder)
            .chain(&self.cut_beside)
            .find_map(|folder| cut_off_in(folder, machine))
    }

    /// Counts a request of `machine`'s against its `limits`, refusing it
    /// once the day's requests are made or where what it may spend would
    /// pass what is left of the day's, and answering the day it counted
    /// in. A model's reserves the most it may spend, so requests asked at
    /// once can't pass the cap together. Where the counts themselves can't
    /// be kept, as where the state folder faults, another lender may lend
    /// it, since this one can't count it, though nothing refused it.
    fn count(&self, machine: &str, limits: Limits) -> Result<String, Refusal> {
        let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
        self.counted(machine, &day, |tally| {
            within_its_day(machine, limits, tally)
        })
        .map_err(faulted)?;
        Ok(day)
    }

    /// Counts a request a room beside `machine`, `sibling`, borrows of
    /// what `machine` was handed: in `machine`'s own day against its
    /// `limits`, as [`Self::count`] does, and again under `sibling`'s
    /// name, which has no limits of its own, so the day's files say who
    /// used the hand. Refused where it would take `machine`'s day,
    /// every sibling's lends in it, past one part in [`BESIDE_PART`]
    /// of either, which the log says the first time a day it refuses
    /// `sibling` so, and no more that day: what a day holds falls as
    /// its lends settle, so one refused may be lent again.
    fn count_beside(
        &self,
        machine: &str,
        sibling: &str,
        limits: Limits,
    ) -> Result<String, Refusal> {
        let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
        let mut kept_back = None;
        let counted = self.counted(machine, &day, |tally| {
            if let Some(why) = kept_from_beside(machine, sibling, limits, tally) {
                kept_back = Some(why.clone());
                return Err(refused(429, why));
            }
            within_its_day(machine, limits, tally)
        });
        if let Some(why) = kept_back {
            let said = (day.clone(), sibling.to_owned());
            let mut halved = self
                .halved
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            halved.retain(|(on, _)| *on == day);
            if halved.insert(said) {
                said!(
                    "mycelium: {why}; the log says so once a day for {sibling}, however often \
                     it is refused so"
                );
            }
        }
        counted.map_err(faulted)?;
        let reserved = limits.spending.map_or(0, |spending| spending.reserved);
        let under_its_name = self.counted(sibling, &day, |tally| {
            tally.requests += 1;
            tally.spent += reserved;
            Ok(())
        });
        if let Err(refusal) = under_its_name {
            self.uncount(machine, &day, reserved);
            return Err(faulted(refusal));
        }
        Ok(day)
    }

    /// Settles a model request of `machine`'s counted on `day` to what it
    /// was `charged` in place of what it `reserved`, answering what the
    /// machine has spent that day.
    fn settle(&self, machine: &str, day: &str, reserved: u64, charged: u64) -> Option<u64> {
        let mut spent = None;
        match self.counted(machine, day, |tally| {
            tally.spent = tally.spent.saturating_sub(reserved).saturating_add(charged);
            spent = Some(tally.spent);
            Ok(())
        }) {
            Ok(()) => spent,
            Err(refusal) => {
                said!(
                    "mycelium: a request of {machine}'s can't be settled, so it stays charged \
                     its most: {}",
                    refusal.why
                );
                None
            }
        }
    }

    /// Gives back a request of `machine`'s counted on `day`, and what it
    /// `reserved`, which the lender couldn't carry for a fault of its
    /// own; to that day, though another has begun since.
    fn uncount(&self, machine: &str, day: &str, reserved: u64) {
        if let Err(refusal) = self.counted(machine, day, |tally| {
            tally.requests = tally.requests.saturating_sub(1);
            tally.spent = tally.spent.saturating_sub(reserved);
            Ok(())
        }) {
            said!(
                "mycelium: a request of {machine}'s can't be given back: {}",
                refusal.why
            );
        }
    }

    /// Changes `machine`'s tally of `day` as `changing` says, keeping it
    /// whole: within this node by its lock, and across every node on the
    /// machine by a lock on the folder's `counts.lock`, so two lending
    /// nodes, which only one should be, lose no count. Its requests are
    /// kept in `counts-DAY.json` and what it spent in `spent-DAY.json`.
    fn counted(
        &self,
        machine: &str,
        day: &str,
        changing: impl FnOnce(&mut Tally) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let _held = self
            .counting
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _locked = self
            .locked()
            .map_err(|error| refused(503, format!("the day's counts can't be locked: {error}")))?;
        let counts_file = self.folder.join(format!("counts-{day}.json"));
        let spent_file = self.folder.join(format!("spent-{day}.json"));
        let mut counts = kept(&counts_file)?;
        let mut spent = kept(&spent_file)?;
        let mut tally = Tally {
            requests: counts.get(machine).copied().unwrap_or_default(),
            spent: spent.get(machine).copied().unwrap_or_default(),
        };
        changing(&mut tally)?;
        let was_spent = spent.get(machine).copied().unwrap_or_default();
        counts.insert(machine.to_owned(), tally.requests);
        spent.insert(machine.to_owned(), tally.spent);
        // What it spent first, so a count kept with no spend beside it
        // never lets a request through uncharged.
        if tally.spent != was_spent {
            write_whole(&self.folder, &spent_file, &spent)
                .map_err(|error| refused(503, format!("the day's spend can't be kept: {error}")))?;
        }
        write_whole(&self.folder, &counts_file, &counts)
            .map_err(|error| refused(503, format!("the day's count can't be kept: {error}")))
    }

    /// The folder's `counts.lock`, held for as long as what it answers
    /// lives, waiting at most [`COUNTS_WITHIN`] for another node holding
    /// it, since this runs on the node's only thread.
    fn locked(&self) -> io::Result<fs::File> {
        let lock = lock_file(&self.folder, "counts.lock")?;
        let began = Instant::now();
        loop {
            match rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(lock),
                Err(rustix::io::Errno::WOULDBLOCK) if began.elapsed() < COUNTS_WITHIN => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(rustix::io::Errno::WOULDBLOCK) => {
                    return Err(io::Error::other("another node holds them"));
                }
                Err(error) => return Err(error.into()),
            }
        }
    }
}

/// A count's refusal, which another lender may lend past where the
/// counts themselves couldn't be kept.
fn faulted(refusal: Refusal) -> Refusal {
    Refusal {
        elsewhere: refusal.status == 503,
        ..refusal
    }
}

/// Counts one more request in `machine`'s `tally` of the day, and what
/// it reserves, or refuses it where that would pass its `limits`.
fn within_its_day(machine: &str, limits: Limits, tally: &mut Tally) -> Result<(), Refusal> {
    if tally.requests >= limits.requests {
        return Err(refused(
            429,
            format!("{machine} has made its {} requests today", limits.requests),
        ));
    }
    if let Some(spending) = limits.spending {
        if tally.spent.saturating_add(spending.reserved) > spending.most {
            return Err(refused(
                429,
                format!(
                    "{machine} has spent ${} of its ${} today, too little left for \
                     this request's most, ${}",
                    dollars(tally.spent),
                    dollars(spending.most),
                    dollars(spending.reserved)
                ),
            ));
        }
        tally.spent += spending.reserved;
    }
    tally.requests += 1;
    Ok(())
}

/// Why `machine` lends `sibling`, a room beside it, no more of its
/// hand for now, where one more request, or what this one reserves,
/// would take its day's `tally` past one part in [`BESIDE_PART`] of
/// what its `limits` let it make or spend: the request is weighed
/// with what the day holds, so the rest stays whole for `machine`'s
/// own sessions. For now and not for the day, since what a day holds
/// falls as its lends settle or are given back.
fn kept_from_beside(machine: &str, sibling: &str, limits: Limits, tally: &Tally) -> Option<String> {
    let passes = |used: u64, most: u64| used.saturating_mul(BESIDE_PART) > most;
    let lends = format!("would pass the one part in {BESIDE_PART} it lends the rooms beside it");
    if passes(tally.requests.saturating_add(1), limits.requests) {
        return Some(format!(
            "{machine} lends {sibling}, a room beside it, no more for now: {} of its {} \
             requests a day are made, and one more {lends}",
            tally.requests, limits.requests
        ));
    }
    let spending = limits.spending?;
    passes(tally.spent.saturating_add(spending.reserved), spending.most).then(|| {
        format!(
            "{machine} lends {sibling}, a room beside it, no more for now: ${} of its ${} a \
             day is spent or held, and this request at its most {lends}",
            dollars(tally.spent),
            dollars(spending.most)
        )
    })
}

/// Why `machine` lends `sibling`, a room beside it, nothing of what
/// `lender` holds, before the lend is weighed at all: it reads a lend
/// file, which names no room beside it; it holds nothing handed it
/// now, said in `machine`'s own name, since the words it tells its
/// own sessions, "this machine", would read to `sibling`'s agent as
/// its own machine's; or `sibling` is cut off.
fn not_lent_beside(lender: &Lender, machine: &str, sibling: &str) -> Option<Refusal> {
    if !lender.lends_a_hand() {
        let why = format!(
            "{machine} lends {sibling}, a room beside it, only what it was handed, and this \
             is its lend file's"
        );
        return Some(refused(403, why));
    }
    if !lender.lends() {
        let why = format!(
            "{machine} holds nothing handed it to lend now, so it lends {sibling}, a room \
             beside it, nothing"
        );
        return Some(refused(403, why));
    }
    lender.cut_off_why(sibling).map(|why| refused(403, why))
}

/// A day's tally by machine, as `file` keeps it; none where there is no
/// file yet.
fn kept(file: &Path) -> Result<BTreeMap<String, u64>, Refusal> {
    let unread = |why: String| refused(503, format!("the day's tally can't be read: {why}"));
    match plain_file::read(file) {
        Ok(text) => serde_json::from_slice(&text).map_err(|error| unread(error.to_string())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(unread(error.to_string())),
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

/// The folder's `cuts.lock`, held while the cuts are changed, so two
/// cuts made at once both hold.
fn cutting(folder: &Path) -> io::Result<fs::File> {
    let lock = lock_file(folder, "cuts.lock")?;
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive)?;
    Ok(lock)
}

/// Where this machine keeps its lend's counts and cuts.
#[must_use]
pub fn folder() -> PathBuf {
    crate::place::state().join("lend")
}

/// How the words a machine cut off is refused with end, after its name.
const CUT_OFF: &str = "is cut off from this machine's lend";

/// What every machine is refused with where the cuts can't be read.
const CUTS_UNREAD: &str = "this machine's lend cuts can't be read, so it lends nothing";

/// How the words a machine no lend names is refused with begin, before
/// its name.
const LENDS_NOTHING_TO: &str = "this machine lends nothing to ";

/// Why `machine` is lent and handed nothing by the lend that names it
/// whole, where no make booked its name: its link's word alone doesn't
/// say which machine asks. The lend's refusal and the hand's say it
/// alike, and it begins as the refusal of a machine no lend names
/// does, so a borrower on any build knows it for a refusal of its
/// machine ([`refuses_its_machine`]).
fn name_only_said(machine: &str) -> String {
    format!(
        "{LENDS_NOTHING_TO}{machine} by the lend that names it whole, as its link only said \
         that name: no make of this machine's booked it for the way its link came by"
    )
}

/// How the words a machine more than one lend names whole, or whose
/// longest prefix more than one says ([`Written::names`]), is refused
/// with end.
const LENT_BY_NONE: &str = ", so it is lent by none";

/// Whether a lender's refusal, by its `status` and its words `why`, is
/// one it makes of the machine that asked, whatever that asks: it cut
/// the machine off ([`Lender::cut_off_why`]), lends it nothing
/// ([`allowed`]), or the machine has had its day, the only 429 a
/// lender says itself. So a machine refused so tells that refusal from
/// one of a single request's shape, or a failure, and asks no other
/// machine to lend past it.
#[must_use]
pub fn refuses_its_machine(status: u16, why: &str) -> bool {
    match status {
        429 => true,
        403 => {
            why.ends_with(CUT_OFF)
                || why == CUTS_UNREAD
                || why.starts_with(LENDS_NOTHING_TO)
                || why.ends_with(LENT_BY_NONE)
        }
        _ => false,
    }
}

/// Why `machine` is cut off by the cuts `folder` keeps, where it is, as
/// [`Lender::cut_off_why`] says it.
fn cut_off_in(folder: &Path, machine: &str) -> Option<String> {
    match cuts(folder) {
        Ok(cuts) => cuts
            .iter()
            .any(|cut| cut == machine || cut == EVERY)
            .then(|| format!("{machine} {CUT_OFF}")),
        Err(error) => {
            said!(
                "mycelium: this machine's lend cuts, in {}, can't be read, so it lends \
                 nothing: {error}",
                folder.display()
            );
            Some(CUTS_UNREAD.to_owned())
        }
    }
}

/// The machines cut off, as `folder` keeps them; none where nothing was
/// ever cut. Where they don't parse, the error says only what kind of
/// fault and where, as [`unparsed`] does, never what was found. Only a
/// plain file is read, so a pipe put in its place can't hold a lend or
/// the node's health.
fn cuts(folder: &Path) -> io::Result<Vec<String>> {
    match plain_file::read(&folder.join("cuts.json")) {
        Ok(text) => serde_json::from_slice(&text)
            .map_err(|error| io::Error::other(unparsed_as(&error, "a list of machines"))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Cuts `cut` off from the lend kept in `folder`, at once: each lend it
/// asks from now is refused, and each it is answered ends within a
/// second. Cutting every machine off overwrites cuts that can't be read.
/// Answers the machines cut off now.
///
/// # Errors
///
/// When the cuts can't be read, but for cutting every machine, or can't
/// be written.
pub fn cut(folder: &Path, cut: &Cut) -> io::Result<Vec<String>> {
    let _held = cutting(folder)?;
    let mut cuts = match (cuts(folder), cut) {
        (Err(_), Cut::All) => Vec::new(),
        (cuts, _) => cuts?,
    };
    let name = match cut {
        Cut::Machine(machine) => machine.as_str(),
        Cut::All => EVERY,
    };
    if !cuts.iter().any(|one| one == name) {
        cuts.push(name.to_owned());
    }
    write_whole(folder, &folder.join("cuts.json"), &cuts)?;
    Ok(cuts)
}

/// Lets `cut` borrow again from the lend kept in `folder`; [`Cut::All`]
/// lets every machine, each cut by name too, and overwrites cuts that
/// can't be read. Answers the machines still cut off.
///
/// # Errors
///
/// When the cuts can't be read, but for letting every machine back, or
/// can't be written; and when one machine is let back while every
/// machine is cut off, which would leave it cut off.
pub fn uncut(folder: &Path, cut: &Cut) -> io::Result<Vec<String>> {
    let _held = cutting(folder)?;
    let mut cuts = match (cuts(folder), cut) {
        (Err(_), Cut::All) => Vec::new(),
        (cuts, _) => cuts?,
    };
    match cut {
        Cut::Machine(machine) => {
            if cuts.iter().any(|one| one == EVERY) {
                return Err(io::Error::other(format!(
                    "every machine is cut off, so {machine} stays cut off; let every machine \
                     back first"
                )));
            }
            cuts.retain(|one| one != machine);
        }
        Cut::All => cuts.clear(),
    }
    write_whole(folder, &folder.join("cuts.json"), &cuts)?;
    Ok(cuts)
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

/// Answers `lend`, asked by `machine`, in a task of its own: each piece
/// of its answer comes on the receiver as the relay sends it. Dropping
/// the receiver lets the lend go. The machine is taken to be the one
/// its name says, which only a test may: a link answers by
/// [`answer_named`], saying whether a make booked the name.
#[cfg(test)]
#[must_use]
pub fn answer(lender: &Arc<Lender>, machine: &str, lend: Lend) -> mpsc::Receiver<Lent> {
    answering(lender, machine, lend, (false, None, true))
}

/// Answers `lend`, asked by `machine`, in a task of its own: each
/// piece of its answer comes on the receiver as the relay sends it,
/// and dropping the receiver lets the lend go. The machine's name is
/// one a make of this machine's `booked`, or one its link only said,
/// be it the first name said over a way that holds its far end to it
/// after. A name only said is lent by no lend that names it whole,
/// and by no prefix in its place: a lend for one machine is that
/// machine's, and its link's word alone doesn't say which machine
/// asks. So a lend that names a machine whole caps only a machine a
/// make booked: a prefix beside it still lends to whatever other
/// name the far end of a way chooses to say.
#[must_use]
pub fn answer_named(
    lender: &Arc<Lender>,
    (machine, booked): (&str, bool),
    lend: Lend,
) -> mpsc::Receiver<Lent> {
    answering(lender, machine, lend, (false, None, booked))
}

/// Answers `lend`, asked by `sibling`, a room beside `machine`, of what
/// `machine` was handed to lend itself, as [`answer_named`] does: every
/// refusal is said, since `sibling` asks the next room where this one
/// refuses, and this one borrows it of nobody for it. It is lent as
/// `machine`'s own are, within that hand's limits and through its
/// budget, counted in `machine`'s day and again under `sibling`'s
/// name, and refused where `sibling` is cut off, where this lender
/// reads a file rather than a hand or holds none now, where the
/// budget is a forge's, or where it would take `machine`'s day past
/// one part in [`BESIDE_PART`] of what it may make or spend.
#[must_use]
pub fn answer_beside(
    lender: &Arc<Lender>,
    machine: &str,
    sibling: &str,
    lend: Lend,
) -> mpsc::Receiver<Lent> {
    answering(
        lender,
        machine,
        lend,
        (false, Some(sibling.to_owned()), true),
    )
}

/// Answers `lend` as [`answer_named`] does, for this machine's own sessions
/// from what its lender handed it; but where another lender may lend what
/// this one refused, a budget it wasn't handed or an upstream it can't
/// reach, the answers end with nothing said, so the lend is borrowed from
/// the machine that handed it instead. Every other refusal, a cut's
/// among them, is said and stands.
#[must_use]
pub fn answer_handed(lender: &Arc<Lender>, machine: &str, lend: Lend) -> mpsc::Receiver<Lent> {
    answering(lender, machine, lend, (true, None, true))
}

/// Answers `lend` as [`answer_named`] says, leaving a refusal another lender may
/// lend past unsaid where `unsaid_elsewhere` says to, as one a room
/// `beside` its machine borrows where one is named, and of a machine
/// whose name a make `booked` or its link only said.
fn answering(
    lender: &Arc<Lender>,
    machine: &str,
    lend: Lend,
    (unsaid_elsewhere, beside, booked): (bool, Option<String>, bool),
) -> mpsc::Receiver<Lent> {
    let (sending, answers) = mpsc::channel(BACKLOG);
    // Taken as it is asked, before its task first runs, so a stop begun
    // meanwhile waits for it.
    let in_flight = lender.lends.begun();
    let lender = lender.clone();
    let machine = machine.to_owned();
    tokio::spawn(async move {
        carry(
            &lender,
            &machine,
            lend,
            &sending,
            in_flight,
            (unsaid_elsewhere, beside, booked),
        )
        .await;
    });
    answers
}

/// Carries `lend` for `machine`, `in_flight` as the node's stop counts
/// it, or refuses it 503 where none is, the stop having begun; then
/// writes its line, answering the line's outcome and what it used. A
/// refusal another lender may lend past is left unsaid where
/// `unsaid_elsewhere` says to, so the lend is borrowed from there. It
/// is carried as one a room `beside` borrows where one is named, for
/// a machine whose name a make `booked` or its link only said.
async fn carry(
    lender: &Lender,
    machine: &str,
    lend: Lend,
    sending: &mpsc::Sender<Lent>,
    in_flight: Option<InFlight>,
    (unsaid_elsewhere, beside, booked): (bool, Option<String>, bool),
) -> (String, Used) {
    let began = Instant::now();
    let mut used = Used {
        beside,
        ..Used::default()
    };
    let ended = match &in_flight {
        Some(_) => lent(lender, (machine, booked), lend, sending, &mut used).await,
        None => Ended::Refused(refused(503, STOPPING)),
    };
    let (outcome, told) = match ended {
        Ended::Whole => {
            // Said once the link has written it, so a whole answer the
            // stop cut while still queued is in the log as cut rather
            // than sent; its borrower hears its link end partway through.
            let outcome = if delivered(lender, sending).await {
                "sent"
            } else {
                CUT
            };
            say(machine, &used, began.elapsed(), outcome);
            drop(in_flight);
            return (outcome.to_owned(), used);
        }
        Ended::Refused(refusal) => (format!("refused: {}", refusal.why), Some(refusal)),
        Ended::Gone => ("let go: its borrower stopped reading".to_owned(), None),
        Ended::Cut => (CUT.to_owned(), Some(refused(503, CUT_WHY))),
    };
    if let Some(Refusal { status, .. }) = &told {
        used.status.get_or_insert(*status);
    }
    // Said before the refusal is sent, which waits on a borrower that
    // may have stopped taking what it is sent, so a cut lend is in the
    // log however its borrower behaves.
    say(machine, &used, began.elapsed(), &outcome);
    // A refusal left unsaid ends the answers by letting them go, which is
    // all its borrower waits for, so nothing is left to be delivered.
    if told
        .as_ref()
        .is_some_and(|refusal| refusal.elsewhere && unsaid_elsewhere)
    {
        drop(in_flight);
        return (outcome, used);
    }
    if let Some(Refusal { status, why, .. }) = told {
        // A borrower gone meanwhile has nothing to be told, and one that
        // stopped taking what it is sent holds the stop no longer than
        // its cut.
        tokio::select! {
            biased;
            _ = sending.send(Lent::Refused { status, why }) => {}
            () = lender.lends.cut() => {}
        }
    }
    delivered(lender, sending).await;
    drop(in_flight);
    (outcome, used)
}

/// Whether the link wrote the last piece of a lend's answer to the other
/// end, which it shows by letting the answer go, before the node's stop
/// cut what is left. The stop counts a lend in flight until then, so it
/// never ends with a whole answer, already charged, still queued for a
/// link it then closes.
async fn delivered(lender: &Lender, sending: &mpsc::Sender<Lent>) -> bool {
    tokio::select! {
        biased;
        () = sending.closed() => true,
        () = lender.lends.cut() => false,
    }
}

/// How long `long` is, as a line of the log says it: its whole hours
/// and minutes, or under a minute its seconds.
fn spelt(long: Duration) -> String {
    let seconds = long.as_secs();
    match (seconds / 3600, seconds % 3600 / 60) {
        (0, 0) => format!("{seconds}s"),
        (0, minutes) => format!("{minutes}m"),
        (hours, minutes) => format!("{hours}h{minutes:02}m"),
    }
}

/// Writes one line of what a lend was, as the node's own output, so the
/// lending machine keeps every use: never its prompt, answer, headers or
/// key.
fn say(machine: &str, used: &Used, took: Duration, outcome: &str) {
    let lender = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let line = json!({
        "time": format!("{:.3}", jiff::Timestamp::now()),
        "lender": lender,
        // A room beside is named as the borrower it is, and the machine
        // whose hand it borrowed of beside it.
        "vm": used.beside.as_deref().unwrap_or(machine),
        "hand_of": used.beside.as_ref().map(|_| machine),
        "service": match used.service {
            Kind::Models => "models",
            Kind::Forge => "forge",
        },
        "budget": used.budget,
        "model": used.model,
        "upstream": used.upstream,
        "request_bytes": used.request_bytes,
        "response_bytes": used.response_bytes,
        "status": used.status,
        "asked": used.asked,
        "charged_usd": used.charged.map(usd),
        "spent_usd_today": used.spent_today.map(usd),
        "duration_ms": u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
        "outcome": outcome,
    });
    crate::lines::say_json("mycelium-lend: ", &line);
}

/// Carries `lend` for `machine`, as far as it goes, sending its answer
/// on `sending`; for the room beside `machine` that `used` names, where
/// it names one, of what `machine` was handed alone. Its name is
/// one a make `booked` or only said ([`allowed`]).
async fn lent(
    lender: &Lender,
    (machine, booked): (&str, bool),
    lend: Lend,
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
) -> Ended {
    let beside = used.beside.clone();
    if let Some(sibling) = &beside
        && let Some(refusal) = not_lent_beside(lender, machine, sibling)
    {
        return Ended::Refused(refusal);
    }
    let (asking, budget, limits) = match allowed(lender, (machine, booked), &lend, used) {
        Ok(allowed) => allowed,
        Err(refusal) => return Ended::Refused(refusal),
    };
    if let Some(sibling) = &beside
        && budget.kind == Kind::Forge
    {
        // A forge's key pushes as the room: only its model calls are
        // lent a room beside it.
        let named = used.budget.clone().unwrap_or_default();
        let why = format!(
            "{machine} lends {sibling}, a room beside it, its model calls alone, and {named} \
             is a forge's budget"
        );
        return Ended::Refused(refused(403, why));
    }
    let counted = match &beside {
        None => lender.count(machine, limits),
        Some(sibling) => lender.count_beside(machine, sibling, limits),
    };
    let day = match counted {
        Ok(day) => day,
        Err(refusal) => return Ended::Refused(refusal),
    };
    let past = lender.lent_past(Instant::now());
    let reserved = limits.spending.map_or(0, |spending| spending.reserved);
    let (ended, asked_whole) = carried(
        lender,
        machine,
        (&asking, &budget),
        sending,
        used,
        (&day, reserved),
    )
    .await;
    if let Some(at) = past
        && !asked_whole
    {
        lender.given_back_past(at);
    }
    // One given back before it was asked whole was given back its
    // reservation too.
    if let Some(spending) = limits.spending
        && asked_whole
    {
        let charged = charged(&ended, used, spending);
        used.charged = Some(charged);
        if let Some(at) = past {
            lender.charged_past(at, charged);
        }
        used.spent_today = lender.settle(machine, &day, spending.reserved, charged);
        if let Some(sibling) = &beside {
            lender.settle(sibling, &day, spending.reserved, charged);
        }
    }
    ended
}

/// What a model request that `spending` limits is charged, as it `ended`:
/// what its answer said it used, once whole and done; nothing where the
/// upstream refused it whole, saying it used nothing; for an answer not
/// whole whose upstream stated its tokens asked, as a stream's
/// `message_start` does, those at their own prices and the most it may
/// be answered with, since it may have been made whole upstream but
/// never runs past its most; for a streamed one whose upstream never
/// answered, as one its borrower let go or the node's stop cut while it
/// waited, its asking alone ([`Price::unanswered`]); and otherwise all it
/// reserved, as an answer cut short before it stated them or whole but
/// never saying what it used. An answer that says it was made at a
/// service tier the lend holds no price for cost more than its tokens
/// at the lend's prices, by how much the lend can't tell: it is charged
/// all it reserved however it ended, or what it says it used at those
/// prices where that is more.
///
/// An unanswered call charged all it reserved was charged every byte
/// as a token at the dearest rate and its `max_tokens` besides: on 29
/// November, 15,455 calls let go so came to $81,554 of a day's $106,832
/// tallied, against $14,363 for 64,720 answered, and nodes met a cap
/// they hadn't spent.
fn charged(ended: &Ended, used: &Used, spending: Spending) -> u64 {
    let said = used.meter.as_ref().and_then(Meter::usage);
    if used.meter.as_ref().is_some_and(Meter::unpriced) {
        let said = said.map_or(0, |usage| spending.price.charged(usage, spending.asked));
        return spending.reserved.max(said);
    }
    let Ended::Whole = ended else {
        return match used.meter.as_ref().and_then(Meter::asked) {
            Some(asked) => spending.price.cut_short(asked, spending.answered),
            None if spending.streamed && used.status.is_none() => {
                spending.price.unanswered(spending.asked)
            }
            None => spending.reserved,
        };
    };
    let refused_whole = used.status.is_some_and(|status| status >= 400);
    match said {
        Some(usage) => spending.price.charged(usage, spending.asked),
        None if refused_whole => 0,
        None => spending.reserved,
    }
}

/// Carries `asking` through `budget` for `machine`, counted on `day` with
/// what it `reserved`, as far as it goes, sending its answer on
/// `sending`: how it ended, and whether it was asked whole, never where
/// it was given back.
async fn carried(
    lender: &Lender,
    machine: &str,
    (asking, budget): (&Asking, &Budget),
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
    (day, reserved): (&str, u64),
) -> (Ended, bool) {
    let beside = used.beside.clone();
    let give_back = |ended: Ended| {
        lender.uncount(machine, day, reserved);
        if let Some(sibling) = &beside {
            lender.uncount(sibling, day, reserved);
        }
        (ended, false)
    };
    // Given back where its key can't be had or its relay can't be
    // reached or asked, so a lender's own outage spends nobody's day,
    // and where it was cut off or let go meanwhile: each before the whole
    // ask went upstream. Never after, since an answer that fails may
    // still have been made. The node's stop cuts it here too, so a key
    // slow to be had never holds the stop past its bound.
    let reaching = tokio::select! {
        reaching = reached(lender, budget) => reaching,
        () = lender.lends.cut() => return give_back(Ended::Cut),
    };
    let (stream, key) = match reaching {
        Ok(reached) => reached,
        Err(refusal) => return give_back(Ended::Refused(refusal)),
    };
    let lent_to = [Some(machine), beside.as_deref()];
    let cut_off = lent_to
        .into_iter()
        .flatten()
        .find_map(|one| lender.cut_off_why(one));
    if let Some(why) = cut_off {
        return give_back(Ended::Refused(refused(403, why)));
    }
    if sending.is_closed() {
        return give_back(Ended::Gone);
    }
    if lender.lends.is_cut() {
        return give_back(Ended::Cut);
    }
    // Named on the line only as it is sent, so a line refused before
    // then, by its count, a cut or anything else, names no upstream it
    // never asked.
    used.upstream = Some(budget.host.clone());
    // Watched while it is sent too, so a relay that stops taking it
    // can't hold the lend past a cut or its borrower letting go.
    let sent = tokio::select! {
        sent = tokio::time::timeout(
            SENT_WITHIN,
            asked(stream, key.as_deref(), asking, budget, machine),
        ) => sent,
        ended = watched(lender, lent_to, sending) => return give_back(ended),
    };
    let reading = match sent {
        Ok(Ok(reading)) => reading,
        Ok(Err(refusal)) => return give_back(Ended::Refused(refusal)),
        Err(_) => {
            return give_back(Ended::Refused(refused(
                504,
                format!(
                    "the model relay didn't take the request within {} minutes",
                    SENT_WITHIN.as_secs() / 60
                ),
            )));
        }
    };
    used.asked = 1;
    // Asked again with the same key on a fresh connection, and with the
    // same bound on taking the request whole. None where the relay can't
    // be reached or asked again, so the first answer is handed on.
    let again = async || {
        let stream = connected(lender, budget).await.ok()?;
        let sent = asked(stream, key.as_deref(), asking, budget, machine);
        tokio::time::timeout(SENT_WITHIN, sent).await.ok()?.ok()
    };
    let ended = tokio::select! {
        ended = answered(reading, again, sending, used) => ended,
        ended = watched(lender, lent_to, sending) => ended,
    };
    (ended, true)
}

/// How a lend being answered ends without its answer: its borrower
/// stopped reading, the node's stop cut it, one of `lent_to`, the
/// machine it is lent as and the room beside it that borrows it where
/// one does, was cut off meanwhile, or the lend handed this machine was
/// taken back or ran out, which a lend finds within [`CUTS_LOOKED_AT`].
/// Never, while none is so; a lend handed again while one is answered
/// leaves it be.
async fn watched(
    lender: &Lender,
    lent_to: [Option<&str>; 2],
    sending: &mpsc::Sender<Lent>,
) -> Ended {
    loop {
        tokio::select! {
            () = sending.closed() => return Ended::Gone,
            () = lender.lends.cut() => return Ended::Cut,
            () = tokio::time::sleep(CUTS_LOOKED_AT) => {
                let cut_off = lent_to.into_iter().flatten().find_map(|one| lender.cut_off_why(one));
                if let Some(why) = cut_off {
                    return Ended::Refused(refused(403, why));
                }
                if !lender.lends() {
                    return Ended::Refused(refused(
                        503,
                        "the lend handed this machine was taken back or ran out, so its \
                         answer ends",
                    ));
                }
            }
        }
    }
}

/// Streams the relay's answer to `sending` as it comes: its head, its
/// body's pieces, then that it is done. A head of 421 is asked `again`
/// once, before anything of it is sent on, and the second answer is
/// streamed whatever it is; where it can't be asked again, the first is.
async fn answered(
    reading: BufReader<UnixStream>,
    again: impl AsyncFnOnce() -> Option<BufReader<UnixStream>>,
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
) -> Ended {
    let mut answer = match headed(reading).await {
        Ok(answer) => answer,
        Err(ended) => return ended,
    };
    // Only before the head is sent on, so the borrower never hears two
    // answers to one request.
    if answer.status == MISDIRECTED
        && let Some(reading) = again().await
    {
        used.asked += 1;
        answer = match headed(reading).await {
            Ok(answer) => answer,
            Err(ended) => return ended,
        };
    }
    let Headed {
        status,
        headers,
        framing,
        mut reading,
    } = answer;
    used.status = Some(status);
    if let Some(meter) = used.meter.as_mut() {
        meter.headed(&headers);
    }
    if sending.send(Lent::Head { status, headers }).await.is_err() {
        return Ended::Gone;
    }
    streamed(&mut reading, framing, sending, used).await
}

/// An answer whose head was read: its status, headers and framing, and
/// its body still to read.
struct Headed {
    status: u16,
    headers: Vec<(String, String)>,
    framing: Framing,
    reading: BufReader<UnixStream>,
}

/// The relay's answer on `reading`, its head read within
/// [`HEAD_WITHIN`]; else how the lend ends.
async fn headed(mut reading: BufReader<UnixStream>) -> Result<Headed, Ended> {
    match tokio::time::timeout(HEAD_WITHIN, head(&mut reading)).await {
        Ok(Ok((status, headers, framing))) => Ok(Headed {
            status,
            headers,
            framing,
            reading,
        }),
        Ok(Err(why)) => Err(Ended::Refused(refused(
            502,
            format!("the model's answer {why}"),
        ))),
        Err(_) => Err(Ended::Refused(refused(
            504,
            format!(
                "the model's answer didn't begin within {} minutes",
                HEAD_WITHIN.as_secs() / 60
            ),
        ))),
    }
}

/// A lend as it is carried on: its method, path, headers and body.
struct Asking {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

/// Whether `machine` may ask `lend`: what is carried on, through which
/// budget, and how many requests a day it may make and what a model's
/// may spend. A machine whose name no make `booked` is known by its
/// link's word alone, which any machine that link lets in may say, so
/// the lend that names it whole is not its own, and no prefix stands
/// in for that lend: it may hold less than the prefix's does.
fn allowed(
    lender: &Lender,
    (machine, booked): (&str, bool),
    lend: &Lend,
    used: &mut Used,
) -> Result<(Asking, Budget, Limits), Refusal> {
    let mut written = lender.written()?;
    if let Some(why) = lender.cut_off_why(machine) {
        return Err(refused(403, why));
    }
    let vm = match written.names(machine) {
        Named::By(vm) => vm,
        Named::ByNone => return Err(refused(403, format!("{LENDS_NOTHING_TO}{machine}"))),
        Named::BySeveral(doubled) => return Err(refused(403, doubled.why(machine))),
    };
    if !booked && matches!(vm.whom, Whom::Name(_)) {
        return Err(refused(403, name_only_said(machine)));
    }
    let named = match lend.budget.as_deref() {
        None => vm.budget.clone(),
        Some(asked) if asked == vm.budget || vm.also.iter().any(|also| also == asked) => {
            asked.to_owned()
        }
        Some(asked) => {
            used.budget = Some(vm.budget.clone());
            return Err(refused_elsewhere(
                403,
                format!("{machine} may not borrow through the budget {asked}"),
            ));
        }
    };
    used.budget = Some(named.clone());
    let (most, usd_a_day) = (vm.requests_a_day, vm.usd_a_day);
    let budget = written.budgets.remove(&named).ok_or_else(|| {
        refused(
            403,
            format!("the budget {named} isn't in this machine's lend"),
        )
    })?;
    used.service = budget.kind;
    if !METHODS.contains(&lend.method.as_str()) {
        return Err(refused(403, format!("a lend may not ask {}", lend.method)));
    }
    if !(spoken(&lend.path) && budget.paths.iter().any(|path| within(&lend.path, path))) {
        return Err(refused(
            403,
            format!("{machine} may not ask for {}", lend.path.escape_debug()),
        ));
    }
    let mut headers = Vec::new();
    for (name, value) in &lend.headers {
        let name = name.to_ascii_lowercase();
        if !HANDED_ON.contains(&name.as_str()) {
            continue;
        }
        if !spoken(value) {
            return Err(refused(400, format!("the header {name} isn't one")));
        }
        headers.push((name, value.clone()));
    }
    let body = STANDARD
        .decode(&lend.body)
        .map_err(|_| refused(400, "a lend's body isn't base64"))?;
    if body.len() > MOST_BODY {
        return Err(refused(
            413,
            format!("a lend's body is at most {MOST_BODY} bytes"),
        ));
    }
    used.request_bytes = body.len();
    let spending = match budget.kind {
        Kind::Models => Some(spending(
            lender,
            machine,
            (&named, &budget),
            usd_a_day,
            &body,
            used,
        )?),
        Kind::Forge => None,
    };
    Ok((
        Asking {
            method: lend.method.clone(),
            path: lend.path.clone(),
            headers,
            body,
        },
        budget,
        Limits {
            requests: most,
            spending,
        },
    ))
}

/// What a model's request `body` through `budget`, `named`, may spend of
/// `machine`'s `usd_a_day`; refused where its machine has no cap, its
/// budget no spend-watch budget or spend-watch says no, or where it names
/// no model priced, no most tokens to be answered with within the
/// model's most ([`Modelled::most`]), a service tier the lend holds no
/// price for or more answers than one, since what it may cost can't
/// then be bounded by the model's prices.
fn spending(
    lender: &Lender,
    machine: &str,
    (named, budget): (&str, &Budget),
    usd_a_day: Option<f64>,
    body: &[u8],
    used: &mut Used,
) -> Result<Spending, Refusal> {
    // A body that can't be read as a model's request names nothing.
    let modelled = serde_json::from_slice::<Modelled>(body).unwrap_or_default();
    used.model.clone_from(&modelled.model);
    let most_a_day = usd_a_day.and_then(millionths).ok_or_else(|| {
        refused(
            403,
            format!("this machine's lend caps no spend of {machine}'s, so it lends it no model"),
        )
    })?;
    // A budget handed here spends the money of the machine that handed
    // it, whose spend-watch is its own and not this machine's, so the
    // day's cap and count alone hold it here.
    let watched = match (&budget.handed, budget.spend_watch.as_deref()) {
        (Some(_), _) => None,
        (None, Some(watched)) => Some(watched),
        (None, None) => {
            return Err(refused(
                403,
                format!("the budget {named} names none in spend-watch, so it lends no model"),
            ));
        }
    };
    let model = used
        .model
        .as_deref()
        .ok_or_else(|| refused(400, "a model's request names no model"))?;
    let price = budget
        .prices
        .get(model)
        .copied()
        .filter(|price| price.is_one())
        .ok_or_else(|| {
            refused(
                403,
                format!(
                    "the model {} has no price in this machine's lend",
                    model.escape_debug()
                ),
            )
        })?;
    let most = modelled.most()?;
    if most > price.most_output() {
        return Err(refused(
            400,
            format!(
                "a request of {model} may ask at most {} tokens, not {most}",
                price.most_output()
            ),
        ));
    }
    modelled.at_the_models_prices()?;
    if let Some(watched) = watched {
        spend_watch_allows(lender.runtime.as_deref(), watched)?;
    }
    let asked = u64::try_from(body.len()).unwrap_or(u64::MAX);
    used.meter = Some(Meter::default());
    Ok(Spending {
        most: most_a_day,
        reserved: price.reserved(asked, most),
        price,
        asked,
        answered: most,
        streamed: modelled.stream == Some(true),
    })
}

/// The model a request's body asks for, and the most tokens it may
/// answer with, where it names them, with what else of it bears on what
/// it may cost.
#[derive(Default, Deserialize)]
struct Modelled {
    model: Option<String>,
    /// The most tokens answered, as a messages request names them, and
    /// a chat completion's once did.
    max_tokens: Option<u64>,
    /// The same, as a chat completion's request names them now.
    max_completion_tokens: Option<u64>,
    /// The same, as a responses request names them.
    max_output_tokens: Option<u64>,
    stream: Option<bool>,
    /// The service tier it asks to be made at, which sets its price.
    service_tier: Option<serde_json::Value>,
    /// How many answers a chat completion's request asks, each of which
    /// may run to its most tokens.
    n: Option<serde_json::Value>,
    /// The earlier answer a responses request goes on from, whose whole
    /// conversation its upstream asks with.
    previous_response_id: Option<serde_json::Value>,
    /// The conversation its upstream keeps that a responses request
    /// goes on.
    conversation: Option<serde_json::Value>,
    /// The prompt a responses request asks with: one its upstream
    /// keeps, named by its id, where it is no string.
    prompt: Option<serde_json::Value>,
}

impl Modelled {
    /// The most tokens it may be answered with, its reasoning's among
    /// them: what it names as `max_tokens`, `max_completion_tokens` or
    /// `max_output_tokens`, whichever its upstream reads. Refused 400
    /// where it names none, and where two it names differ, since the
    /// lend can't tell which its upstream holds it to.
    fn most(&self) -> Result<u64, Refusal> {
        let named = [
            ("max_tokens", self.max_tokens),
            ("max_completion_tokens", self.max_completion_tokens),
            ("max_output_tokens", self.max_output_tokens),
        ];
        let mut named = named
            .into_iter()
            .filter_map(|(name, most)| most.map(|most| (name, most)));
        let (first, most) = named.next().ok_or_else(|| {
            refused(
                400,
                "a model's request names no max_tokens, max_completion_tokens or \
                 max_output_tokens",
            )
        })?;
        match named.find(|(_, other)| *other != most) {
            None => Ok(most),
            Some((other, differs)) => Err(refused(
                400,
                format!(
                    "a model's request names {first} {most} and {other} {differs}, which differ"
                ),
            )),
        }
    }

    /// Whether its model's prices, its body's bytes and its most tokens
    /// bound what it may cost. Refused 400 where it names a service
    /// tier the lend holds no price for ([`tier_priced`]), where it
    /// asks with what its upstream keeps, an earlier answer's
    /// conversation or a prompt stored there, none of it in its body,
    /// and where it asks more answers than one, each of which may run
    /// to its most tokens.
    fn at_the_models_prices(&self) -> Result<(), Refusal> {
        if let Some(tier) = self.service_tier.as_ref().filter(|tier| !tier_priced(tier)) {
            return Err(refused(
                400,
                format!(
                    "a model's request names the service tier {tier}, which this machine's \
                     lend has no price for"
                ),
            ));
        }
        let kept = [
            ("previous_response_id", self.previous_response_id.is_some()),
            ("conversation", self.conversation.is_some()),
            (
                "prompt",
                self.prompt
                    .as_ref()
                    .is_some_and(|prompt| !prompt.is_string()),
            ),
        ];
        if let Some((name, _)) = kept.into_iter().find(|(_, named)| *named) {
            return Err(refused(
                400,
                format!(
                    "a model's request names {name}, asking with what its upstream keeps, \
                     which its body can't bound"
                ),
            ));
        }
        match self.n.as_ref().filter(|n| n.as_u64() != Some(1)) {
            None => Ok(()),
            Some(n) => Err(refused(
                400,
                format!("a model's request may ask one answer, not {n}"),
            )),
        }
    }
}

/// Whether `said` can stand in a request's head as it is: printable,
/// with no space or line end in it but a header's inner spaces.
fn spoken(said: &str) -> bool {
    said.bytes()
        .all(|byte| byte == b' ' || byte.is_ascii_graphic())
        && !said.starts_with(' ')
        && !said.ends_with(' ')
}

/// Whether `path` is `allowed`, or below it where `allowed` ends `/*`,
/// and climbs out of nowhere: its path only letters, digits, `/`, `_`,
/// `-` and `.`, its query only those but `/` and with `=` and `&`, and
/// nothing else, so no relay can read it as climbing by a separator or
/// an escape of its own. Only exactly, unless asked, since below a
/// path a model serves can lie another that spends far more, as a batch
/// of thousands does below `/v1/messages`.
fn within(path: &str, allowed: &str) -> bool {
    let (bare, query) = path.split_once('?').unwrap_or((path, ""));
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte);
    let lent = match allowed.strip_suffix("/*") {
        Some(above) => bare
            .strip_prefix(above)
            .is_some_and(|rest| rest.len() > 1 && rest.starts_with('/')),
        None => bare == allowed,
    };
    lent && bare.starts_with('/')
        && bare.bytes().all(|byte| plain(byte) || byte == b'/')
        && query
            .bytes()
            .all(|byte| plain(byte) || byte == b'=' || byte == b'&')
        && !bare.split('/').any(|part| part == ".." || part == ".")
}

/// `budget`'s key, had, and its upstream, reached; else why not.
async fn reached(
    lender: &Lender,
    budget: &Budget,
) -> Result<(UnixStream, Option<String>), Refusal> {
    let key = match (&budget.handed, &budget.key) {
        (Some(Key(handed)), _) => Some(handed.clone()),
        (None, Some(command)) => Some(key(command).await?),
        (None, None) => None,
    };
    Ok((connected(lender, budget).await?, key))
}

/// `budget`'s upstream, reached on a connection of its own; else why not.
async fn connected(lender: &Lender, budget: &Budget) -> Result<UnixStream, Refusal> {
    let upstream = if budget.upstream.is_absolute() {
        budget.upstream.clone()
    } else {
        lender
            .runtime
            .as_ref()
            .ok_or_else(|| {
                refused_elsewhere(
                    503,
                    "this machine has no runtime folder to find its relay in",
                )
            })?
            .join(&budget.upstream)
    };
    // A key handed here goes to a relay under the room login's own
    // runtime folder, which an agent a worker runs can't write, so none
    // can stand a socket there to read the key: a hand naming an
    // upstream anywhere else was refused when it was taken.
    UnixStream::connect(&upstream).await.map_err(|error| {
        refused_elsewhere(
            503,
            format!("this machine's model relay isn't answering: {error}"),
        )
    })
}

/// Asks `asking` of `budget`'s upstream over `stream`, with its `key`
/// added, and for a forge the `machine` that asked: the upstream's
/// answer, to be read.
async fn asked(
    mut stream: UnixStream,
    key: Option<&str>,
    asking: &Asking,
    budget: &Budget,
    machine: &str,
) -> Result<BufReader<UnixStream>, Refusal> {
    let mut said = format!(
        "{} {} HTTP/1.1\r\nhost: {}\r\n",
        asking.method, asking.path, budget.host
    );
    if let Some(key) = key {
        let _ = write!(said, "{}: {key}\r\n", budget.auth_header);
    }
    // Named by the link, never by what the borrower said, which hands on
    // no header of this name.
    if budget.kind == Kind::Forge && spoken(machine) {
        let _ = write!(said, "{BORROWER}: {machine}\r\n");
    }
    for (name, value) in &asking.headers {
        let _ = write!(said, "{name}: {value}\r\n");
    }
    let _ = write!(
        said,
        "content-length: {}\r\naccept-encoding: identity\r\nconnection: close\r\n\r\n",
        asking.body.len()
    );
    let sent = async {
        stream.write_all(said.as_bytes()).await?;
        stream.write_all(&asking.body).await?;
        stream.flush().await
    };
    sent.await.map_err(|error| {
        refused(
            502,
            format!("the request couldn't be sent to the model relay: {error}"),
        )
    })?;
    Ok(BufReader::new(stream))
}

/// The header's value a budget's key command prints, which is never
/// said, logged or handed to the borrower.
async fn key(command: &[String]) -> Result<String, Refusal> {
    printed(command)
        .await
        .map_err(|_| refused(502, "this machine's key for the budget couldn't be had"))
}

/// What `command` prints, run from its program named whole within
/// [`KEY_WITHIN`], where it succeeds and prints one line that can stand
/// in a request's head; why not otherwise, saying nothing of what it
/// printed, which may be a secret.
async fn printed(command: &[String]) -> Result<String, String> {
    let Some((program, words)) = command
        .split_first()
        .filter(|(program, _)| Path::new(program).is_absolute())
    else {
        return Err("its command names no program whole".to_owned());
    };
    let run = tokio::process::Command::new(program)
        .args(words)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(KEY_WITHIN, run)
        .await
        .map_err(|_| format!("its command ran past {} s", KEY_WITHIN.as_secs()))?
        .map_err(|error| format!("its command couldn't be run: {error}"))?;
    if !output.status.success() {
        return Err(format!("its command ended {}", output.status));
    }
    let printed = String::from_utf8(output.stdout).unwrap_or_default();
    let key = printed.trim_end_matches(['\r', '\n']);
    if key.is_empty() || !spoken(key) {
        return Err("its command printed nothing that can stand as one line".to_owned());
    }
    Ok(key.to_owned())
}

/// How an answer's body is told apart from what follows it.
enum Framing {
    /// In chunks, each saying its size.
    Chunked,
    /// Of a length.
    Length(usize),
    /// Until the relay hangs up.
    Closed,
}

/// An answer's status and headers, read whole, and how its body is
/// framed; else why it isn't one. An interim head, 1xx but 101, is
/// passed over for the one that follows it, and a 204 or 304 has no
/// body whatever its headers say.
async fn head<R: AsyncBufRead + Unpin>(
    reading: &mut R,
) -> Result<(u16, Vec<(String, String)>, Framing), &'static str> {
    let mut spent = 0;
    loop {
        let (status, headers, framing) = one_head(reading, &mut spent).await?;
        match status {
            100 | 102..=199 => {}
            204 | 304 => return Ok((status, headers, Framing::Length(0))),
            _ => return Ok((status, headers, framing)),
        }
    }
}

/// One head of an answer, counting what it took in `spent`.
async fn one_head<R: AsyncBufRead + Unpin>(
    reading: &mut R,
    spent: &mut usize,
) -> Result<(u16, Vec<(String, String)>, Framing), &'static str> {
    let status_line = line(reading, spent).await?;
    let mut words = status_line.splitn(3, ' ');
    let status = match (words.next(), words.next()) {
        (Some(version), Some(status)) if version.starts_with("HTTP/1.") => status
            .parse::<u16>()
            .ok()
            .filter(|status| (100..=599).contains(status)),
        _ => None,
    }
    .ok_or("isn't HTTP")?;
    let mut headers = Vec::new();
    let mut framing = Framing::Closed;
    loop {
        let said = line(reading, spent).await?;
        if said.is_empty() {
            return Ok((status, headers, framing));
        }
        let (name, value) = said.split_once(':').ok_or("has a header that isn't one")?;
        let (name, value) = (name.trim().to_ascii_lowercase(), value.trim().to_owned());
        match name.as_str() {
            "transfer-encoding" if value.to_ascii_lowercase().contains("chunked") => {
                framing = Framing::Chunked;
            }
            "content-length" if !matches!(framing, Framing::Chunked) => {
                framing =
                    Framing::Length(value.parse().map_err(|_| "has a length that isn't one")?);
            }
            _ => {}
        }
        headers.push((name, value));
    }
}

/// The next line of an answer's head, without its line end, counting
/// what it took against [`MOST_HEAD`].
async fn line<R: AsyncBufRead + Unpin>(
    reading: &mut R,
    spent: &mut usize,
) -> Result<String, &'static str> {
    let mut said = Vec::new();
    let room = u64::try_from(MOST_HEAD.saturating_sub(*spent)).unwrap_or(u64::MAX);
    let read = (&mut *reading)
        .take(room)
        .read_until(b'\n', &mut said)
        .await
        .map_err(|_| "couldn't be read")?;
    *spent += read;
    let said = said.strip_suffix(b"\n").ok_or(if *spent >= MOST_HEAD {
        "has a head too long"
    } else {
        "ended within its head"
    })?;
    let said = said.strip_suffix(b"\r").unwrap_or(said);
    String::from_utf8(said.to_vec()).map_err(|_| "has a head that isn't text")
}

/// Streams an answer's body to `sending` as it comes, then that it is
/// done.
async fn streamed(
    reading: &mut BufReader<UnixStream>,
    framing: Framing,
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
) -> Ended {
    let mut left = match framing {
        Framing::Length(length) => Some(length),
        Framing::Chunked | Framing::Closed => None,
    };
    let chunked = matches!(framing, Framing::Chunked);
    let mut piece = vec![0; PIECE];
    loop {
        if chunked && left.is_none_or(|left| left == 0) {
            if left == Some(0) {
                // The line end after the chunk just read.
                match unquiet(line(reading, &mut 0)).await {
                    Ok(Ok(end)) if end.is_empty() => {}
                    Ok(_) => return short(),
                    Err(ended) => return ended,
                }
            }
            let size = match unquiet(line(reading, &mut 0)).await {
                Ok(Ok(size)) => size,
                Ok(Err(_)) => return short(),
                Err(ended) => return ended,
            };
            let size = size.split(';').next().unwrap_or_default().trim();
            let Ok(size) = usize::from_str_radix(size, 16) else {
                return short();
            };
            if size == 0 {
                break;
            }
            left = Some(size);
        }
        let room = left.map_or(PIECE, |left| left.min(PIECE));
        if room == 0 {
            break;
        }
        let read = match unquiet(reading.read(&mut piece[..room])).await {
            Err(ended) => return ended,
            Ok(Ok(0)) if left.is_none() => break,
            Ok(Ok(0) | Err(_)) => return short(),
            Ok(Ok(read)) => read,
        };
        left = left.map(|left| left - read);
        used.response_bytes += read;
        if let Some(meter) = used.meter.as_mut() {
            meter.read(&piece[..read]);
        }
        let body = Lent::Body(STANDARD.encode(&piece[..read]));
        if sending.send(body).await.is_err() {
            return Ended::Gone;
        }
    }
    if let Some(meter) = used.meter.as_mut() {
        meter.ended();
    }
    if sending.send(Lent::Done).await.is_err() {
        return Ended::Gone;
    }
    Ended::Whole
}

/// An answer the relay ended before its last byte.
fn short() -> Ended {
    Ended::Refused(refused(502, "the model's answer ended short"))
}

/// What `reading` gives within [`QUIET_WITHIN`]; else the lend ends, as
/// an answer gone quiet.
async fn unquiet<T>(reading: impl Future<Output = T>) -> Result<T, Ended> {
    tokio::time::timeout(QUIET_WITHIN, reading)
        .await
        .map_err(|_| {
            Ended::Refused(refused(
                504,
                format!(
                    "the model's answer went quiet for {} minutes",
                    QUIET_WITHIN.as_secs() / 60
                ),
            ))
        })
}

/// What the sealed `file` lends, beside the JSON it says it as.
fn lend_of(file: &Path, declarers: &[u32]) -> Result<(serde_json::Value, Written), String> {
    text_of(file, declarers).and_then(|text| Written::of_text(&text))
}

/// The sealed `file`'s text. Only a plain file is read, so a pipe put
/// in its place can't hold the node.
fn text_of(file: &Path, declarers: &[u32]) -> Result<Vec<u8>, String> {
    crate::declared::sealed(file, declarers)
        .and_then(|()| plain_file::read(file).map_err(|error| error.to_string()))
}

/// What `hands` lends, its key in each budget, where it is a lend whose
/// budgets run no command of their own for a key, each reaching an
/// upstream within `runtime`, this login's runtime folder, and whose key
/// can stand in a request's head.
fn handed_written(hands: &Hands, runtime: Option<&Path>) -> Result<Written, String> {
    let mut written = Written::of(&hands.lend).map_err(|why| {
        format!(
            "what was handed {}",
            why.strip_prefix("it ").unwrap_or(&why)
        )
    })?;
    if hands.key.0.is_empty() || !spoken(&hands.key.0) {
        return Err("the key handed can't stand in a request".to_owned());
    }
    for (name, budget) in &mut written.budgets {
        if budget.key.is_some() {
            return Err(format!("the budget {name} handed runs a key command"));
        }
        if !within_runtime(&budget.upstream, runtime) {
            return Err(format!(
                "the budget {name} handed reaches an upstream outside this login's runtime \
                 folder, where another account's process could read its key"
            ));
        }
        budget.handed = Some(hands.key.clone());
    }
    Ok(written)
}

/// Whether `upstream` lies within `runtime`: named within it by plain
/// names alone, or whole below it, but never by `.` or `..`, which could
/// reach past it, and never whole where there is no runtime folder.
fn within_runtime(upstream: &Path, runtime: Option<&Path>) -> bool {
    use std::path::Component;

    let below = if upstream.is_absolute() {
        let Some(rest) = runtime.and_then(|runtime| upstream.strip_prefix(runtime).ok()) else {
            return false;
        };
        rest
    } else {
        upstream
    };
    below.components().next().is_some()
        && below
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

/// Why a lend file doesn't parse, as the log may keep it: what kind of
/// fault and where, never the words found there, which may be a key
/// pasted in the wrong place.
fn unparsed(error: &serde_json::Error) -> String {
    unparsed_as(error, "a lend")
}

/// Why a file meant to hold `what` doesn't parse, as [`unparsed`] says it.
/// What is read of JSON parsed already has no place in any text, and is
/// said with none rather than at a line 0 that no file has.
fn unparsed_as(error: &serde_json::Error, what: &str) -> String {
    let kind = match error.classify() {
        serde_json::error::Category::Io => "couldn't be read".to_owned(),
        serde_json::error::Category::Syntax => "isn't JSON".to_owned(),
        serde_json::error::Category::Data => format!("isn't {what}"),
        serde_json::error::Category::Eof => "ends early".to_owned(),
    };
    if error.line() == 0 {
        return format!("it {kind}");
    }
    format!(
        "it {kind} at line {}, column {}",
        error.line(),
        error.column()
    )
}
