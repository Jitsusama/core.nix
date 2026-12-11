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

mod allowed;
mod answering;
mod cuts;
mod day;
mod drain;
pub mod feeds;
mod health;
mod kept;
mod looked;
mod named;
mod noted;
mod plain_file;
mod refusal;
mod relay;
mod spend;
#[cfg(test)]
mod tests;
mod written;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::lend::{Hands, Key};

use answering::spelt;
use cuts::{cut_off_in, cuts};
use day::{kept, kept_from_beside, within_its_day};
use drain::Lends;
use named::{Vm, Whom};
use refusal::{
    LENDS_NOTHING_TO, LENT_BY_NONE, Refusal, faulted, name_only_said, refused, refused_elsewhere,
};
use relay::{key, printed};
use spend::{Meter, spend_watch_allows, usd};
use written::{handed_written, lend_of, text_of, unparsed, unparsed_as};

pub use answering::{answer_beside, answer_handed, answer_named};
pub use cuts::{Cut, cut, uncut};
pub use refusal::refuses_its_machine;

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
