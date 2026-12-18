//! Links whose way in turned this machine away, as SSH does when the other
//! machine doesn't take this one's key. Such a link isn't dialled again
//! until someone says it may be: dialling it again, however seldom, only
//! fails again, and every failure is a refused login that the other
//! machine, and whoever watches it, sees. Nothing on this machine can tell
//! when the other starts taking its key, so no wait of ours would be right.
//!
//! A refusal is remembered in the node's state by the words that dial the
//! link, so a node started again doesn't dial it either, while a link whose
//! words change, as when its configuration does, is dialled at once.
//! Removing the record, as once the other machine takes the key, withdraws
//! it: the node looks for it every `LOOK_EVERY`, on its own disk alone, and
//! dials once it is gone.
//!
//! Long because its tests, two thirds of it, stand in for each way a far
//! end writes its lines: whole, in pieces, past the most, not in UTF-8,
//! or cut short by a broken pipe.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};

use super::budget::{ALIVE_MOST, Budget, Flight, IN_FLIGHT};

/// The most of a line kept, so a pipe that never ends a line can't grow
/// the node: a longer one is said once, cut there and marked, and the
/// rest of it is read past unkept.
pub const LINE_MOST: usize = 4096;

/// The most read of a line at once: the most kept and its ending.
const LINE_READ: usize = LINE_MOST + "\r\n".len();

/// How often a node looks whether a refusal it keeps was withdrawn.
pub const LOOK_EVERY: Duration = Duration::from_secs(60);

/// What a way in says when the other machine turns this one away, rather
/// than being out of reach. SSH's: a key it doesn't take, a host key that
/// doesn't match what this machine knows, or too many keys tried. A
/// provider's program says it in mycelium's own words.
const TURNED_AWAY: [&str; 4] = [
    DENIED,
    "Host key verification failed",
    "Too many authentication failures",
    "turned this machine away",
];

/// What SSH says of a key the other machine doesn't take, before the
/// ways in it would take, in brackets.
const DENIED: &str = "Permission denied (";

/// Whether `line` says the other machine turned this one away. SSH names
/// the ways in it would take after [`DENIED`], as `(publickey,password)`;
/// anything else in the brackets, as an error's `(os error 13)`, isn't
/// SSH refusing a key.
fn refuses(line: &str) -> bool {
    TURNED_AWAY.iter().any(|away| match line.split_once(away) {
        Some((_, rest)) if *away == DENIED => rest
            .split_once(')')
            .is_some_and(|(ways, _)| !ways.is_empty() && ways.chars().all(names_a_way)),
        Some(_) => true,
        None => false,
    })
}

/// Whether `c` may stand in the name of a way in SSH says it would take,
/// as `publickey`, `keyboard-interactive` or `gssapi-with-mic`, or the
/// commas between them.
fn names_a_way(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | ',' | '@' | '.')
}

/// What a provider's program says, on its error output, when the machine
/// it links to no longer exists, as a cloud machine its provider took
/// back: in mycelium's own words, a line starting `mycelium-gone: WHY`.
/// Nothing else can tell a machine that is gone from one that is only
/// out of reach. Only a line that starts with it counts, so a machine
/// reached can't be let go by quoting it within another line.
const GONE: &str = "mycelium-gone:";

/// What a provider's program says, on its error output, when the machine
/// it links to exists but is stopped, as a cloud machine someone stopped
/// keeps its disks: a line starting `mycelium-stopped: WHY`. Dialling it
/// again only fails again, and it isn't gone, so nothing it holds is let
/// go; it is dialled again once it is named afresh.
const STOPPED: &str = "mycelium-stopped:";

/// What a way in's `line` saying its machine is stopped says without the
/// mark that told it, as its provider's own words read where it is told.
#[must_use]
pub fn stopped_by(line: &str) -> &str {
    line.strip_prefix(STOPPED).unwrap_or(line).trim()
}

/// What SSH says, of the far machine's own words, where the account
/// this machine logs in by has run out there: no key refused and no
/// machine out of reach, and nothing here can tell when it is mended.
/// One home's way to a machine said it at every dial for two days, and
/// sixteen hours on that machine linked; six more said it and never did. So
/// it is no refusal, which is dialled no more: its way is dialled again,
/// seldom ([`Said::RanOut`]).
const RAN_OUT: &str = "Your account has expired";

/// What a way in said of the other machine as it ended, beyond its being
/// out of reach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// It turned this machine away, in the line that said so.
    TurnedAway(String),
    /// Its provider says it no longer exists, in the line that said so.
    Gone(String),
    /// Its provider says it is stopped, in the line that said so.
    Stopped(String),
    /// The account this machine logs in by has run out there, in the
    /// line that said so.
    RanOut(String),
    /// It holds this machine off for a while, in the line that said so.
    HeldOff(String),
}

/// What opens a line the far end's own program says as it ends, as the
/// words it refused a hello by.
const ITS_OWN: &str = "mycelium: ";

/// Whether `line` is the far end's own word that it holds this machine
/// off: one that opens as its program's own and ends as a hold's
/// refusal does. Whose hold it is, and whether its time stands, is for
/// whoever reads it to judge ([`super::membership::held_off_until`]).
fn holds_off(line: &str) -> bool {
    line.strip_prefix(ITS_OWN)
        .is_some_and(|said| said.trim_end().ends_with(super::membership::HOLD_OFF))
}

/// What a way in's `line` saying the far end holds this machine off
/// says without the mark of whose line it is: the words that end
/// refused this machine's hello by.
#[must_use]
pub fn held_off_by(line: &str) -> &str {
    line.strip_prefix(ITS_OWN).unwrap_or(line).trim()
}

/// Which of a node's ways in carries each machine now, so a second way
/// to one machine gives way rather than be dialled. Each link took
/// the other's over as a newer link from its machine, for as long as
/// both were named: a machine named by its node's provider and by a line of
/// the links file was linked afresh some forty times in 22 minutes.
///
/// A way takes its machine before it dials, once it knows which machine
/// it reaches, and lets it go as a dial of its own fails or brings no
/// link up, so the way that gave way is dialled then: a way that no
/// longer works keeps no machine from one that does past one dial.
/// The record is one for the node only as every way in is handed a
/// copy of the one [`Refusals`] it rides in, which the node makes once.
/// Kept while the node runs and no longer.
#[derive(Debug, Clone, Default)]
pub struct Carried(Arc<Ways>);

#[derive(Debug, Default)]
struct Ways {
    /// Each machine carried: the mark of the taking that carries it, and
    /// the way that took it, as a person reads it.
    by: Mutex<BTreeMap<String, (u64, String)>>,
    /// Told each time a machine is let go.
    let_go: tokio::sync::Notify,
    /// The last taking's mark.
    marks: AtomicU64,
}

impl Carried {
    /// Takes `machine` for the way `described`, until what is returned
    /// is dropped.
    ///
    /// # Errors
    ///
    /// With the way that carries it, where another does.
    pub fn take(&self, machine: &str, described: &str) -> Result<Carrying, String> {
        let mut by = self.by();
        if let Some((_, other)) = by.get(machine) {
            return Err(other.clone());
        }
        let mark = self.0.marks.fetch_add(1, Ordering::Relaxed);
        by.insert(machine.to_owned(), (mark, described.to_owned()));
        Ok(Carrying {
            carried: self.clone(),
            machine: machine.to_owned(),
            mark,
        })
    }

    /// Waits until no way carries `machine`.
    pub async fn let_go(&self, machine: &str) {
        loop {
            // Listening before it looks, so a letting go between the
            // look and the wait isn't missed.
            let let_go = self.0.let_go.notified();
            tokio::pin!(let_go);
            let_go.as_mut().enable();
            if !self.by().contains_key(machine) {
                return;
            }
            let_go.await;
        }
    }

    fn by(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, (u64, String)>> {
        self.0.by.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A way's hold on the machine it carries among its node's ways in
/// ([`Carried`]), let go as it is dropped.
#[derive(Debug)]
pub struct Carrying {
    carried: Carried,
    machine: String,
    mark: u64,
}

impl Drop for Carrying {
    fn drop(&mut self) {
        let mut by = self.carried.by();
        if by
            .get(&self.machine)
            .is_some_and(|(mark, _)| *mark == self.mark)
        {
            by.remove(&self.machine);
        }
        drop(by);
        self.carried.0.let_go.notify_waiters();
    }
}

/// How long a way's dial is watched for its link's hello at the
/// least, which uncounts it as one that ended before its login and
/// as one out unheard: what an end that answers at once has to say
/// hello ([`super::dial::HELLO_WITHIN`]). A way that keeps the
/// name its machine says ([`super::dial::Dial::names`]), said yet
/// or not, is watched for as long as a machine heard over its way
/// has ([`super::dial::HEARD_HELLO_WITHIN`]), heard yet or not: a
/// way not yet heard over is given up by its link later than that
/// ([`super::dial::UNHEARD_HELLO_WITHIN`]). Until the change after
/// head 2 of 9 December 2026 a way held its turn that long too.
pub const BROUGHT_UP_WITHIN: Duration = super::dial::HELLO_WITHIN;

/// How long a dial that has said nothing holds its turn at the
/// most: its link then goes on waiting for its hello as it did, and
/// is one of the four in flight no longer. A dial that reaches its
/// far end says hello in a second or two (a link at home came up
/// 1.5 seconds after its dial on 9 December 2026), and one that
/// rides a path that is gone says nothing for minutes: that day 27
/// of a home's 56 links hung four minutes each on an SSH master
/// whose path had moved, and held thirty seconds each they would
/// have kept the 29 that answered waiting behind them. Three
/// seconds is twice what a living dial takes and under the five a
/// connect is given. It costs the four their hold over dials that
/// hang: where every dial does, four start each three seconds and
/// each runs until it ends by itself, so what bounds the dials out
/// at once is no count in flight but the count of those out
/// unheard ([`super::budget::ALIVE_MOST`]).
pub const SILENT_WITHIN: Duration = Duration::from_secs(3);

/// How often the log says at the most that a way waits its turn: ways
/// no link reaches are dialled again every minute, and each may wait.
pub const WAIT_SAID_EVERY: Duration = Duration::from_secs(600);

/// The turns a node's ways in take to be dialled, whatever each dial
/// starts, a provider's program or SSH: they are the node's one
/// budget of dials ([`Budget`]), which holds how many are in flight
/// and how far apart they start. A way gives its turn back once its
/// dial is up or over: its link said hello or ended, or
/// [`SILENT_WITHIN`] passed with nothing said, whichever is first,
/// so a turn is held for a dial's start and never for a link's
/// life, nor for a dial that hangs. Until the
/// change after 9 December 2026 only a provider's programs took one,
/// four at a time and as close together as they came, and a way over
/// SSH took none: a room that started dialled every room beside it
/// at once. One for the node, as [`Carried`] is: every way in is
/// handed a copy of the [`Refusals`] it rides in. Kept while the node
/// runs and no longer.
#[derive(Debug, Clone)]
pub struct Bringing(Arc<Turns>);

#[derive(Debug)]
struct Turns {
    /// What the turns are taken from.
    budget: Budget,
    /// How long a dial that has said nothing holds its turn.
    silent: Duration,
    /// How many ways wait for one.
    waiting: AtomicUsize,
    /// When the log last said a way waits.
    said: Mutex<Option<tokio::time::Instant>>,
    /// When the log last said a way waited behind turns asked at
    /// the node's socket.
    said_asked: Mutex<Option<tokio::time::Instant>>,
    /// Each machine a way reaches, by the name the
    /// way keeps or the store keeps for it, and when its first turn
    /// since the node started was over: none while it waits for that
    /// turn or holds it. Those of the node's own ways, which bound
    /// it.
    first: Mutex<BTreeMap<String, Option<tokio::time::Instant>>>,
}

impl Default for Bringing {
    fn default() -> Self {
        Self::of(Budget::default(), SILENT_WITHIN)
    }
}

/// The first turn since the node started of a way to the machines it
/// reaches, from when the way asks for it until this is dropped: as
/// the turn is given back, or as the way is let go while it waits
/// for one.
#[derive(Debug)]
pub struct First {
    turns: Arc<Turns>,
    machines: Vec<String>,
}

impl Drop for First {
    fn drop(&mut self) {
        let mut first = (self.turns.first.lock()).unwrap_or_else(PoisonError::into_inner);
        for machine in &self.machines {
            if let Some(over) = first.get_mut(machine) {
                over.get_or_insert_with(tokio::time::Instant::now);
            }
        }
    }
}

/// A way counted among those waiting for a turn, until it is dropped:
/// as it takes one, or as its link is let go while it waits.
struct Waiting<'a>(&'a AtomicUsize);

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Bringing {
    /// Turns taken from `budget`, a dial that has said nothing
    /// holding its for `silent`.
    fn of(budget: Budget, silent: Duration) -> Self {
        Self(Arc::new(Turns {
            budget,
            silent,
            waiting: AtomicUsize::new(0),
            said: Mutex::new(None),
            said_asked: Mutex::new(None),
            first: Mutex::default(),
        }))
    }

    /// As [`Self::default`], drawing each wait by `part`, for a test
    /// to say it ([`Budget::drawing`]).
    #[cfg(test)]
    pub(crate) fn drawing(part: impl Fn() -> f64 + Send + Sync + 'static) -> Self {
        Self::of(Budget::drawing(part), SILENT_WITHIN)
    }

    /// As [`Self::default`], a dial that has said nothing holding
    /// its turn for `silent`: for a test whose far ends are programs
    /// that take time of their own to start.
    #[cfg(test)]
    pub(crate) fn silent_for(silent: Duration) -> Self {
        Self::of(Budget::default(), silent)
    }

    /// How long a dial that has said nothing holds its turn
    /// ([`SILENT_WITHIN`]).
    #[must_use]
    pub fn silent(&self) -> Duration {
        self.0.silent
    }

    /// The node's budget of dials, which the turns are taken from.
    #[must_use]
    pub fn budget(&self) -> &Budget {
        &self.0.budget
    }

    /// Waits for a turn for the way `described` to dial `machine`,
    /// held until what is returned is dropped ([`Budget::turn`]). The
    /// log says that the first way to find as many in flight as may
    /// be, or as many out unheard, waits, once while any does and
    /// no more than once every [`WAIT_SAID_EVERY`], so ways that are dialled again and again
    /// say it no oftener; a way that waits only for the pace between
    /// two starts says nothing. A wait let go, as its link is, takes
    /// no turn. A way that waited while
    /// [`super::budget::ASKED_SAID_FROM`] starts or more went to
    /// turns asked at the node's socket says so as it is dialled,
    /// no more than once every [`WAIT_SAID_EVERY`] for the node, so
    /// what asks there without end shows in the log.
    pub async fn turn(&self, machine: &str, described: &str) -> Flight {
        let mut waiting = None;
        let held = || {
            let first = self.0.waiting.fetch_add(1, Ordering::Relaxed) == 0;
            if first && Self::says_now(&self.0.said) {
                said!(
                    "{described} waits its turn to be dialled: {IN_FLIGHT} dials are in \
                     flight at a time, each giving its turn on as its link says hello or \
                     ends, or {} seconds on, and no more than {ALIVE_MOST} are out at once \
                     that have said no hello; said once while any way waits, and no more \
                     than once every {} seconds",
                    self.0.silent.as_secs(),
                    WAIT_SAID_EVERY.as_secs()
                );
            }
            waiting = Some(Waiting(&self.0.waiting));
        };
        let flight = self.0.budget.turn(machine, held).await;
        drop(waiting);
        if let Some((waited, asked)) = flight.asked()
            && Self::says_now(&self.0.said_asked)
        {
            said!(
                "{described} waited {} seconds for its turn to be dialled while {asked} \
                 starts went to turns asked at this node's socket, as a window's join asks \
                 one: where a dial of the node's own waits, every other start is kept for \
                 it; said no more than once every {} seconds",
                waited.as_secs(),
                WAIT_SAID_EVERY.as_secs()
            );
        }
        flight
    }

    /// Notes that a way to `machines` asks for a turn, for each of
    /// them that no way asked a turn for since the node started:
    /// what is returned is kept until that turn is over. None where
    /// each was asked for before, as by a way dialled again.
    #[must_use]
    pub fn first_turn(&self, machines: Vec<String>) -> Option<First> {
        let mut first = self.0.first.lock().unwrap_or_else(PoisonError::into_inner);
        let machines: Vec<String> = (machines.into_iter())
            .filter(|machine| !first.contains_key(machine))
            .collect();
        for machine in &machines {
            first.insert(machine.clone(), None);
        }
        (!machines.is_empty()).then(|| First {
            turns: Arc::clone(&self.0),
            machines,
        })
    }

    /// Whether a way of the node's reaches `machine`, as far as any
    /// has asked a turn to dial it since the node started.
    #[must_use]
    pub fn reaches(&self, machine: &str) -> bool {
        let first = self.0.first.lock().unwrap_or_else(PoisonError::into_inner);
        first.contains_key(machine)
    }

    /// Whether a way to `machine` still waits for its first turn
    /// since the node started or holds it, or gave it back less than
    /// `within` ago: until then the node can't say the machine is out
    /// of reach, since it has yet to be dialled or to answer. Never
    /// for a machine no way of the node's reaches, nor once a way
    /// to it is dialled again.
    #[must_use]
    pub fn in_its_first_turn(&self, machine: &str, within: Duration) -> bool {
        let first = self.0.first.lock().unwrap_or_else(PoisonError::into_inner);
        match first.get(machine) {
            None => false,
            Some(None) => true,
            Some(Some(over)) => over.elapsed() < within,
        }
    }

    /// Whether the log may say now that a way waits: where it hasn't
    /// within [`WAIT_SAID_EVERY`], which this marks it as saying.
    fn says_now(said: &Mutex<Option<tokio::time::Instant>>) -> bool {
        let mut said = said.lock().unwrap_or_else(PoisonError::into_inner);
        let now = tokio::time::Instant::now();
        if said.is_some_and(|said| now.duration_since(said) < WAIT_SAID_EVERY) {
            return false;
        }
        *said = Some(now);
        true
    }
}

/// The machines that hold this one off now, each by its own word as
/// this node's last dial of it ended ([`Said::HeldOff`]): one record
/// for the node, as every copy of its [`Refusals`] shares it, kept
/// while the node runs and no longer, since a hold ends in minutes
/// and is said again at the next dial.
#[derive(Debug, Clone, Default)]
pub struct Holds(Arc<Mutex<HoldsKept>>);

#[derive(Debug, Default)]
struct HoldsKept {
    /// Each machine that holds this one off.
    by: BTreeMap<String, Hold>,
    /// What was said once of a hold not taken, so it isn't said at
    /// every dial.
    said: BTreeSet<String>,
}

/// A machine's hold of this one, as kept.
#[derive(Debug)]
struct Hold {
    /// The words it refused this machine's hello by.
    said: String,
    /// When they say the hold ends.
    until: jiff::Timestamp,
    /// When the hold was first kept, in whole seconds since the epoch,
    /// kept while each later dial says a hold that still stands.
    since: i64,
}

/// The most that is remembered as said once of holds not taken.
const HOLDS_SAID_MOST: usize = 256;

impl Holds {
    /// Keeps that `machine` holds this one off until `until`, in the
    /// words `said`, as of `now`. One it held off already, in a hold
    /// that still stood, keeps since when.
    pub fn keep(&self, machine: &str, said: &str, until: jiff::Timestamp, now: jiff::Timestamp) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let standing = kept.by.get(machine).filter(|hold| now < hold.until);
        let since = standing.map_or_else(|| now.as_second(), |hold| hold.since);
        let hold = Hold {
            said: said.to_owned(),
            until,
            since,
        };
        kept.by.insert(machine.to_owned(), hold);
    }

    /// Forgets that `machine` holds this one off, as a dial of it
    /// that ended without its word of a hold does.
    pub fn forget(&self, machine: &str) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.by.remove(machine);
    }

    /// The words `machine` holds this one off by and since when, in
    /// whole seconds since the epoch, while the time they name is
    /// ahead of `now`.
    #[must_use]
    pub fn of(&self, machine: &str, now: jiff::Timestamp) -> Option<(String, i64)> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let hold = kept.by.get(machine).filter(|hold| now < hold.until)?;
        Some((hold.said.clone(), hold.since))
    }

    /// Whether `what` is said of a hold not taken for the first time
    /// this run, among the first [`HOLDS_SAID_MOST`] such.
    #[must_use]
    pub fn first(&self, what: &str) -> bool {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.said.len() < HOLDS_SAID_MOST && kept.said.insert(what.to_owned())
    }
}

/// What a way in last said of a machine the node was given that keeps
/// it undialled, kept beside the refusals so a node that starts again
/// needn't dial it to hear the same ([`Refusals::rest`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rests {
    /// Its provider said it is stopped, in these words.
    Stopped(String),
    /// Its provider said it is gone, in these words.
    Gone(String),
}

impl Rests {
    /// The word a record and a log line say it by.
    #[must_use]
    pub fn word(&self) -> &'static str {
        match self {
            Self::Stopped(_) => "stopped",
            Self::Gone(_) => "gone",
        }
    }

    /// What its provider said.
    #[must_use]
    pub fn said(&self) -> &str {
        match self {
            Self::Stopped(said) | Self::Gone(said) => said,
        }
    }
}

/// How long a node that starts leaves undialled, at the least, a way
/// whose machine was said stopped or gone before it stopped
/// ([`Refusals::rested`]): past the minutes its other ways take to
/// come up, four dials in flight at a time.
pub const RESTED_LOOKED_AFTER: Duration = Duration::from_secs(5 * 60);

/// How long a node that starts leaves the way dialled by `words`
/// undialled where it rested before: [`RESTED_LOOKED_AFTER`] and up to
/// as long again, by the words, so the ways that rested are dialled
/// one after another and not together. On 8 December 2026 a node that
/// started dialled 36 such at once with its living rooms.
#[must_use]
pub fn looked_after(words: &[String]) -> Duration {
    let key = blake3::hash(words.join("\0").as_bytes());
    let [first, second, ..] = *key.as_bytes();
    let spread = u64::from(u16::from_be_bytes([first, second])) % RESTED_LOOKED_AFTER.as_secs();
    RESTED_LOOKED_AFTER + Duration::from_secs(spread)
}

/// How a node keeps the refusals of its links, and which of its ways in
/// carries each machine.
#[derive(Debug, Clone)]
pub struct Refusals {
    /// The folder they are remembered in, or none to keep them only while
    /// the node runs, standing until it ends.
    pub folder: Option<PathBuf>,
    /// How often a refusal kept there is looked for.
    pub look_every: Duration,
    /// How long a refusal stands before its link is dialled once more,
    /// if it lapses at all. A machine whose links go only to machines
    /// like it, whose keys are let in as they are made, as a machine's go
    /// to other machines, sets it: there a refusal may only say a key not
    /// let in yet, and no person watches the failed login another try is.
    pub again_after: Option<Duration>,
    /// Which of the node's ways in carries each machine, one for the
    /// node, as every copy of these refusals shares it.
    pub carried: Carried,
    /// The turns its ways in take to be dialled, one for the node as
    /// what is carried is.
    pub bringing: Bringing,
    /// The machines that hold this one off now, one for the node as
    /// what is carried is.
    pub holds: Holds,
    /// How often this machine's own addresses have moved, one for the
    /// node as what is carried is.
    pub moved: super::moved::Moved,
    /// The machines whose link the node lets rest, one for the node
    /// as what is carried is.
    pub at_rest: super::at_rest::AtRest,
}

impl Default for Refusals {
    fn default() -> Self {
        Self {
            folder: None,
            look_every: LOOK_EVERY,
            again_after: None,
            carried: Carried::default(),
            bringing: Bringing::default(),
            holds: Holds::default(),
            moved: super::moved::Moved::default(),
            at_rest: super::at_rest::AtRest::default(),
        }
    }
}

impl Refusals {
    /// Refusals remembered in `folder`, looked for every `LOOK_EVERY`.
    #[must_use]
    pub fn kept_in(folder: PathBuf) -> Self {
        Self {
            folder: Some(folder),
            ..Self::default()
        }
    }

    /// These refusals, each lapsing once it has stood `secs` seconds, or
    /// standing until withdrawn where none are named
    /// ([`Self::again_after`]).
    #[must_use]
    pub fn lapsing(self, secs: Option<u64>) -> Self {
        Self {
            again_after: secs.map(Duration::from_secs),
            ..self
        }
    }

    /// Whether a refusal of the link dialled by `words` is remembered, and
    /// not yet withdrawn.
    #[must_use]
    pub fn stands(&self, words: &[String]) -> bool {
        self.record(words).is_some_and(|record| record.exists())
    }

    /// Waits until the refusal of the link dialled by `words` is withdrawn,
    /// which a refusal kept nowhere never is while the node runs, or has
    /// stood [`Self::again_after`], answering whether it lapsed so rather
    /// than was withdrawn. A refusal kept is timed from when it was
    /// written, so one older than that when the node starts lapses at
    /// once, and one written again as the next try is refused waits
    /// again.
    pub async fn withdrawn(&self, words: &[String]) -> bool {
        let Some(record) = self.record(words) else {
            return match self.again_after {
                Some(after) => {
                    tokio::time::sleep(after).await;
                    true
                }
                None => std::future::pending().await,
            };
        };
        loop {
            let Ok(written) = fs::metadata(&record).and_then(|kept| kept.modified()) else {
                // Gone, or unreadable as a record no longer standing.
                return false;
            };
            let stood = written.elapsed().unwrap_or_default();
            match self.again_after {
                Some(after) => match after.checked_sub(stood) {
                    Some(left) if !left.is_zero() => {
                        tokio::time::sleep(self.look_every.min(left)).await;
                    }
                    _ => return true,
                },
                None => tokio::time::sleep(self.look_every).await,
            }
        }
    }

    /// Remembers that the link dialled by `words` was turned away, and why.
    ///
    /// # Errors
    ///
    /// When the record can't be written.
    pub fn remember(&self, words: &[String], why: &str) -> io::Result<()> {
        let Some(record) = self.record(words) else {
            return Ok(());
        };
        if let Some(folder) = record.parent() {
            fs::create_dir_all(folder)?;
        }
        // A machine that turns this one away answered, so nothing
        // says it rests.
        self.unrest(words)?;
        fs::write(record, format!("{}\n{why}\n", words.join(" ")))
    }

    /// Remembers that the way in dialled by `words` said its machine
    /// `rests`, so a node that starts again knows it undialled.
    ///
    /// # Errors
    ///
    /// When the record can't be written.
    pub fn rest(&self, words: &[String], rests: &Rests) -> io::Result<()> {
        let Some(record) = self.resting(words) else {
            return Ok(());
        };
        if let Some(folder) = record.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(record, format!("{}\n{}\n", rests.word(), rests.said()))
    }

    /// What the way in dialled by `words` last said its machine rests
    /// by, where that is remembered: before this node started, or
    /// since. A record that can't be read, or says neither word, is
    /// none, and its way is dialled.
    #[must_use]
    pub fn rested(&self, words: &[String]) -> Option<Rests> {
        let kept = fs::read_to_string(self.resting(words)?).ok()?;
        let (word, said) = kept.split_once('\n')?;
        let said = said.trim_end_matches('\n').to_owned();
        match word {
            "stopped" => Some(Rests::Stopped(said)),
            "gone" => Some(Rests::Gone(said)),
            _ => None,
        }
    }

    /// Forgets what the way in dialled by `words` said its machine
    /// rests by, as its rest ends: it is dialled then, and what it
    /// says next is kept anew where that rests it again. So the word
    /// stands only while its way rests, and a node that starts again
    /// never reads by it a machine whose link came up since.
    ///
    /// # Errors
    ///
    /// When the record can't be removed.
    pub fn unrest(&self, words: &[String]) -> io::Result<()> {
        match self.resting(words).map(fs::remove_file) {
            Some(Err(error)) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Where what the way in dialled by `words` said its machine rests
    /// by is remembered, if anywhere: beside its refusal's record.
    fn resting(&self, words: &[String]) -> Option<PathBuf> {
        let mut record = self.record(words)?.into_os_string();
        record.push(".rests");
        Some(PathBuf::from(record))
    }

    /// Forgets any refusal of the link dialled by `words`, as once it has
    /// been let in, or failed only to reach the other machine, and with
    /// it what its way in said its machine rests by, which the way's
    /// next word that it rests keeps again.
    ///
    /// # Errors
    ///
    /// When a record there can't be removed.
    pub fn forget(&self, words: &[String]) -> io::Result<()> {
        self.unrest(words)?;
        match self.record(words).map(fs::remove_file) {
            Some(Err(error)) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Where the refusal of the link dialled by `words` is remembered, if
    /// anywhere.
    #[must_use]
    pub fn record(&self, words: &[String]) -> Option<PathBuf> {
        let key = blake3::hash(words.join("\0").as_bytes()).to_hex();
        Some(self.folder.as_ref()?.join(&key.as_str()[..16]))
    }
}

/// Passes on each line `said` holds, as SSH's own error output, answering
/// the first that says the other machine turned this one away, or else
/// the first that says it is gone, or else the first that says it is
/// stopped, or else the first in which it says it holds this machine
/// off, or else the first that says this machine's account there has
/// run out, once all of it has been said. A refusal wins, since it
/// is the one a person must act on, and a machine gone can't be started
/// again; a hold ends by itself, and is said by the far end's own
/// program, so where one is said the login went through and a line
/// beside it that says the account ran out is no word of the login's
/// (council 000020: F3).
/// Each line is said behind `from`, the source the node names, such as
/// `link to kestrel` or `release of kestrel`, so none reads as a line
/// of the node's own; it is matched as it came. What the node itself
/// says of the reading, that the line before was cut short or that no
/// more could be read, is a line of its own that names `from` within
/// it, behind a `the`, and never starts with it, so nothing said
/// there can pass for it (council 000107), and every word of the far
/// machine's stays behind `from` (council 000111).
pub async fn turned_away(said: impl AsyncRead + Unpin, from: String) -> Option<Said> {
    let mut said = BufReader::new(said);
    let (mut refused, mut gone, mut stopped, mut held) = (None, None, None, None);
    let mut ran_out = None;
    let mut bytes = Vec::new();
    // Read as bytes, since a line that isn't UTF-8 would end a reading of
    // text, leaving every line after it unread and SSH's pipe closed.
    loop {
        let read = (&mut said)
            .take(LINE_READ as u64)
            .read_until(b'\n', &mut bytes)
            .await;
        // What was read before an error is still a line, since SSH may have
        // written a refusal whole just before its pipe broke.
        if bytes.is_empty() {
            if let Err(error) = read {
                unread(&from, &error);
            }
            break;
        }
        let unended = read.is_ok() && bytes.len() == LINE_READ && !bytes.ends_with(b"\n");
        let (line, cut) = kept(&bytes);
        bytes.clear();
        // The far end's words, its node's last line among them, are said
        // and kept escaped, so they can't turn into lines of this node's
        // own; the line is matched as it came.
        said!("{from}: {line}");
        if cut {
            said!(
                "the line before this from the {from} is cut short: it ran past {LINE_MOST} bytes"
            );
        }
        let escaped = crate::declared::controls_escaped(&line);
        if refused.is_none() && refuses(&line) {
            refused = Some(escaped);
        } else if gone.is_none() && line.starts_with(GONE) {
            gone = Some(escaped);
        } else if stopped.is_none() && line.starts_with(STOPPED) {
            stopped = Some(escaped);
        } else if ran_out.is_none() && line.starts_with(RAN_OUT) {
            ran_out = Some(escaped);
        } else if held.is_none() && holds_off(&line) {
            held = Some(escaped);
        }
        // A line longer than is read at once is read past to its end, once
        // what was kept of it is said, so what follows its cut is never
        // taken for a line of its own.
        let passed = if unended {
            read_past_line(&mut said).await
        } else {
            Ok(())
        };
        if let Err(error) = read.and(passed) {
            unread(&from, &error);
            break;
        }
    }
    refused
        .map(Said::TurnedAway)
        .or(gone.map(Said::Gone))
        .or(stopped.map(Said::Stopped))
        .or(held.map(Said::HeldOff))
        .or(ran_out.map(Said::RanOut))
}

/// Says that no more could be read from `from`, and why: a pipe that
/// breaks ends the reading, so a log that stops says so rather than
/// reading as a far end gone quiet.
fn unread(from: &str, error: &io::Error) {
    said!("no more of what the {from} says could be read: {error}");
}

/// The line `bytes` holds without its ending, kept to `LINE_MOST` on a
/// whole character, and whether it was cut.
fn kept(bytes: &[u8]) -> (String, bool) {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
    let cut = bytes.len() > LINE_MOST;
    let mut bytes = &bytes[..bytes.len().min(LINE_MOST)];
    if cut && let Err(split) = std::str::from_utf8(bytes) {
        // Only a character the cut split is left out; any other bytes
        // that aren't UTF-8 are replaced, as in a line kept whole.
        if split.error_len().is_none() {
            bytes = &bytes[..split.valid_up_to()];
        }
    }
    (String::from_utf8_lossy(bytes).into_owned(), cut)
}

/// Reads past the rest of a line, to its newline or the pipe's end.
async fn read_past_line(said: &mut BufReader<impl AsyncRead + Unpin>) -> io::Result<()> {
    loop {
        let unread = said.fill_buf().await?;
        if unread.is_empty() {
            return Ok(());
        }
        if let Some(end) = unread.iter().position(|&byte| byte == b'\n') {
            said.consume(end + 1);
            return Ok(());
        }
        let passed = unread.len();
        said.consume(passed);
    }
}

#[cfg(test)]
mod lapses;
#[cfg(test)]
mod ran_out;

#[cfg(test)]
mod tests {
    use super::*;

    fn words(destination: &str) -> Vec<String> {
        ["ssh", "-t", "--", destination].map(str::to_owned).to_vec()
    }

    /// The source the lines read in these tests come from.
    const FROM: &str = "link to tern@kestrel";

    fn from() -> String {
        FROM.to_owned()
    }

    /// `line` as the node says it, relayed from [`FROM`].
    fn relayed(line: &str) -> String {
        format!("{FROM}: {line}")
    }

    /// What the node says behind a line from [`FROM`] too long to
    /// keep whole, of which it relayed the start. The words are its
    /// own, so they are a line of their own that never starts with
    /// the source, where the far machine's words are relayed and
    /// could say the same (council 000107, F23, F27, F30 and F35);
    /// and what was kept of the line stays behind the source, as
    /// every word of the far machine's does (council 000111).
    fn was_cut() -> String {
        format!("the line before this from the {FROM} is cut short: it ran past {LINE_MOST} bytes")
    }

    /// What the node says where no more of what [`FROM`] says could
    /// be read, for `why`: its own words too.
    fn unread_for(why: &str) -> String {
        format!("no more of what the {FROM} says could be read: {why}")
    }

    // Our council on a link's node going and coming (000060: F13)
    // and the security desk (f8d60bd7): what a far end says of its
    // node (`carried::from_node`) are the first lines one says as a
    // matter of course on a link that stands, and each line it says
    // is read here for a refusal for the link's whole life. «went
    // away» sits a word from «turned this machine away», and each
    // opens as a line held off does, so a rewording on either side
    // could end a link as refused for a node that started again.
    #[tokio::test]
    async fn what_a_far_end_says_of_its_node_going_and_coming_is_no_refusal() {
        for of_its_node in [
            "its node went away",
            "its node answers again, after 2000 ms",
            "no node answers it yet",
            "a node answers it, after 2000 ms",
        ] {
            let line =
                format!("mycelium: this link carries its node's asks of tern, and {of_its_node}\n");
            assert_eq!(
                turned_away(line.as_bytes(), from()).await,
                None,
                "read as a refusal: {line}"
            );
        }
    }

    #[tokio::test]
    async fn a_line_is_said_behind_its_source_and_matched_as_it_came() {
        assert_eq!(
            turned_away(
                &b"mycelium-gone: wren-1 no longer exists\n"[..],
                "link to kes\u{202e}trel".to_owned(),
            )
            .await,
            Some(Said::Gone(
                "mycelium-gone: wren-1 no longer exists".to_owned()
            )),
            "the words are matched as they came, never behind their source"
        );
        assert_eq!(
            crate::lines::said(),
            ["link to kes\\u{202e}trel: mycelium-gone: wren-1 no longer exists"],
            "and said behind their source, escaped, so none reads as the node's own"
        );
    }

    #[tokio::test]
    async fn a_source_named_as_a_refusal_turns_no_line_into_one() {
        assert_eq!(
            turned_away(
                &b"all is well\n"[..],
                "link to turned this machine away".to_owned(),
            )
            .await,
            None,
            "only the line as it came is matched, never its source"
        );
        assert_eq!(
            crate::lines::said(),
            ["link to turned this machine away: all is well"],
            "though it is said behind that source"
        );
    }

    #[tokio::test]
    async fn a_refused_key_is_told_from_a_machine_out_of_reach() {
        let refused = turned_away(
            &b"Warning: added a host key\n\
               joel@kestrel.local: Permission denied (publickey,password).\n"[..],
            from(),
        )
        .await;
        assert_eq!(
            refused,
            Some(Said::TurnedAway(
                "joel@kestrel.local: Permission denied (publickey,password).".to_owned()
            )),
            "a key the other machine doesn't take turns this one away"
        );
        for out_of_reach in [
            "mycelium: the store can't be read: Permission denied (os error 13)\n",
            "ssh: connect to host kestrel.local port 22: Connection refused\n",
            "ssh: Could not resolve hostname kestrel.local: Name or service not known\n",
            "ssh: connect to host kestrel.local port 22: Operation timed out\n",
        ] {
            assert_eq!(
                turned_away(out_of_reach.as_bytes(), from()).await,
                None,
                "a machine out of reach hasn't turned this one away: {out_of_reach}"
            );
        }
    }

    #[test]
    fn each_way_in_ssh_names_refuses() {
        for ways in [
            "publickey",
            "publickey,password",
            "publickey,keyboard-interactive",
            "gssapi-keyex,gssapi-with-mic,hostbased",
            "publickey-hostbound-v00@openssh.com",
        ] {
            let line = format!("joel@kestrel.local: Permission denied ({ways}).");
            assert!(refuses(&line), "SSH refusing its ways in: {line}");
        }
        for not_ssh in [
            "Permission denied (os error 13)",
            "Permission denied ()",
            "Permission denied (publickey",
        ] {
            assert!(!refuses(not_ssh), "not SSH refusing a key: {not_ssh}");
        }
    }

    #[tokio::test]
    async fn what_was_said_comes_back_escaped() {
        assert_eq!(
            turned_away(
                "joel@kes\u{202e}trel\r: Permission denied (publickey).\n".as_bytes(),
                from(),
            )
            .await,
            Some(Said::TurnedAway(
                "joel@kes\\u{202e}trel\\r: Permission denied (publickey).".to_owned()
            )),
            "a refusal, which the node says and keeps, can't turn a line"
        );
        assert_eq!(
            turned_away("mycelium-gone: wren\u{202e}\n".as_bytes(), from()).await,
            Some(Said::Gone("mycelium-gone: wren\\u{202e}".to_owned())),
            "nor can a machine said gone"
        );
        assert_eq!(
            turned_away("warning: tern\u{202e} was\tadded\n".as_bytes(), from()).await,
            None,
            "nor can a line that is neither"
        );
        assert_eq!(
            crate::lines::said(),
            [
                relayed("joel@kes\\u{202e}trel\\r: Permission denied (publickey)."),
                relayed("mycelium-gone: wren\\u{202e}"),
                relayed("warning: tern\\u{202e} was\\tadded"),
            ],
            "each is said in one line, escaped as it is kept"
        );
    }

    #[tokio::test]
    async fn a_line_not_in_utf_8_stops_no_line_after_it() {
        assert_eq!(
            turned_away(
                &b"banner \xff\xfe\ntern@kestrel: Permission denied (publickey).\n"[..],
                from(),
            )
            .await,
            Some(Said::TurnedAway(
                "tern@kestrel: Permission denied (publickey).".to_owned()
            )),
            "a refusal after bytes that aren't text is still told"
        );
        assert_eq!(
            crate::lines::said(),
            [
                relayed("banner \u{fffd}\u{fffd}"),
                relayed("tern@kestrel: Permission denied (publickey)."),
            ],
            "and both lines are said"
        );
    }

    #[tokio::test]
    async fn a_line_is_read_whichever_way_ssh_ends_it() {
        assert_eq!(
            turned_away(
                &b"banner\r\ntern@kestrel: Permission denied (publickey).\r\n"[..],
                from(),
            )
            .await,
            Some(Said::TurnedAway(
                "tern@kestrel: Permission denied (publickey).".to_owned()
            )),
            "a line ended by a carriage return and a newline keeps neither"
        );
        assert_eq!(
            turned_away(&b"mycelium-gone: wren-1 no longer exists"[..], from()).await,
            Some(Said::Gone(
                "mycelium-gone: wren-1 no longer exists".to_owned()
            )),
            "a last line with no newline is still read"
        );
        assert_eq!(
            crate::lines::said(),
            [
                relayed("banner"),
                relayed("tern@kestrel: Permission denied (publickey)."),
                relayed("mycelium-gone: wren-1 no longer exists"),
            ],
            "and each is said"
        );
    }

    #[tokio::test]
    async fn a_line_past_the_most_is_said_once_cut() {
        let mut endless = vec![b'a'; LINE_MOST * 2 + 1];
        endless.extend_from_slice(b"\nnext\n");

        assert_eq!(
            turned_away(&endless[..], from()).await,
            None,
            "nothing refused"
        );

        assert_eq!(
            crate::lines::said(),
            [relayed(&"a".repeat(LINE_MOST)), was_cut(), relayed("next"),],
            "a line past the most is said once, cut and marked, and the next whole"
        );
    }

    #[tokio::test]
    async fn a_cut_line_is_said_before_its_end_comes() {
        // A pipe holding twice the most of a line, its end never written,
        // as a writer that never ends one leaves it.
        let (mut writer, reader) = tokio::io::duplex(LINE_MOST * 4);
        tokio::io::AsyncWriteExt::write_all(&mut writer, &[b'a'; LINE_MOST * 2])
            .await
            .expect("the pipe takes the line");
        let reading = tokio::spawn(turned_away(reader, from()));

        // Only a reading that keeps no more than the most of a line says it
        // before its end: one keeping it whole waits on an end never sent.
        let cut = was_cut();
        let said = async {
            while !crate::lines::said().contains(&cut) {
                tokio::task::yield_now().await;
            }
        };
        let in_time = tokio::time::timeout(Duration::from_secs(60), said).await;
        reading.abort();
        drop(writer);
        assert!(
            in_time.is_ok(),
            "the cut line was said before its end: {:?}",
            crate::lines::said()
        );
    }

    #[tokio::test]
    async fn a_line_of_the_most_is_said_whole_however_it_ends() {
        let mut most = vec![b'a'; LINE_MOST];
        most.extend_from_slice(b"\r\n");
        most.extend_from_slice(&[b'a'; LINE_MOST]);
        most.push(b'\n');

        assert_eq!(
            turned_away(&most[..], from()).await,
            None,
            "nothing refused"
        );

        assert_eq!(
            crate::lines::said(),
            [
                relayed(&"a".repeat(LINE_MOST)),
                relayed(&"a".repeat(LINE_MOST))
            ],
            "a line of the most is said whole, with no ending kept"
        );
    }

    #[tokio::test]
    async fn a_cut_keeps_whole_characters() {
        let mut cut = vec![b'a'; LINE_MOST - 1];
        cut.extend_from_slice("\u{e9}\n".as_bytes());

        assert_eq!(turned_away(&cut[..], from()).await, None, "nothing refused");

        assert_eq!(
            crate::lines::said(),
            [relayed(&"a".repeat(LINE_MOST - 1)), was_cut()],
            "a character the cut would split is left out whole"
        );
    }

    #[tokio::test]
    async fn a_gone_past_the_most_of_a_line_is_cut_away() {
        // Padded to the most kept, and to the most read at once, so the
        // words start where a piece of the line would.
        let mut padded = Vec::new();
        for pad in [LINE_MOST, LINE_READ] {
            padded.extend_from_slice(&vec![b'x'; pad]);
            padded.extend_from_slice(b"mycelium-gone: wren-1 no longer exists\n");
        }

        assert_eq!(
            turned_away(&padded[..], from()).await,
            None,
            "words past the most of a line aren't the start of one"
        );
        let cut = relayed(&"x".repeat(LINE_MOST));
        assert_eq!(
            crate::lines::said(),
            [cut.clone(), was_cut(), cut, was_cut()],
            "and each line is said once, cut"
        );
    }

    #[tokio::test]
    async fn a_cut_keeps_bytes_before_it_that_were_never_a_character() {
        let mut cut = b"banner \xff".to_vec();
        cut.extend_from_slice(&[b'a'; LINE_MOST]);
        cut.push(b'\n');

        assert_eq!(turned_away(&cut[..], from()).await, None, "nothing refused");

        assert_eq!(
            crate::lines::said(),
            [
                relayed(&format!("banner \u{fffd}{}", "a".repeat(LINE_MOST - 8))),
                was_cut(),
            ],
            "a byte that was never a character is replaced, not cut at"
        );
    }

    /// A pipe that breaks when read.
    struct Broken;

    impl AsyncRead for Broken {
        fn poll_read(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
            _: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            std::task::Poll::Ready(Err(io::Error::other("the pipe broke")))
        }
    }

    /// A pipe that breaks once, then reads as ended, so an error the
    /// reader swallows is never said again by a later read.
    struct BrokenOnce(bool);

    impl AsyncRead for BrokenOnce {
        fn poll_read(
            mut self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
            _: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            if std::mem::replace(&mut self.0, true) {
                return std::task::Poll::Ready(Ok(()));
            }
            std::task::Poll::Ready(Err(io::Error::other("the pipe broke")))
        }
    }

    /// A pipe that gives one byte at each read, as a writer that writes
    /// its lines in pieces leaves it.
    struct Trickle(Vec<u8>);

    impl AsyncRead for Trickle {
        fn poll_read(
            mut self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
            read: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            if !self.0.is_empty() {
                let byte = self.0.remove(0);
                read.put_slice(&[byte]);
            }
            std::task::Poll::Ready(Ok(()))
        }
    }

    #[tokio::test]
    async fn a_line_written_in_pieces_is_read_as_one() {
        assert_eq!(
            turned_away(
                Trickle(b"banner\ntern@kestrel: Permission denied (publickey).\n".to_vec()),
                from(),
            )
            .await,
            Some(Said::TurnedAway(
                "tern@kestrel: Permission denied (publickey).".to_owned()
            )),
            "a refusal written a byte at a time is still told"
        );
        let mut long = vec![b'a'; LINE_MOST * 2 + 1];
        long.extend_from_slice(b"\nnext\n");
        assert_eq!(
            turned_away(Trickle(long), from()).await,
            None,
            "nothing refused"
        );
        assert_eq!(
            crate::lines::said(),
            [
                relayed("banner"),
                relayed("tern@kestrel: Permission denied (publickey)."),
                relayed(&"a".repeat(LINE_MOST)),
                was_cut(),
                relayed("next"),
            ],
            "each line is said once, whole or cut, however its pieces came"
        );
    }

    #[tokio::test]
    async fn a_line_a_broken_pipe_cuts_short_is_still_told() {
        let said = AsyncReadExt::chain(
            &b"banner\ntern@kestrel: Permission denied (publickey)."[..],
            Broken,
        );
        assert_eq!(
            turned_away(said, from()).await,
            Some(Said::TurnedAway(
                "tern@kestrel: Permission denied (publickey).".to_owned()
            )),
            "a refusal said whole before SSH's pipe broke is still told"
        );
        assert_eq!(
            crate::lines::said(),
            [
                relayed("banner"),
                relayed("tern@kestrel: Permission denied (publickey)."),
                unread_for("the pipe broke"),
            ],
            "and said, and then why nothing more is"
        );
    }

    #[tokio::test]
    async fn a_pipe_broken_between_lines_says_so() {
        assert_eq!(
            turned_away(AsyncReadExt::chain(&b"banner\n"[..], Broken), from()).await,
            None,
            "nothing refused"
        );
        assert_eq!(turned_away(Broken, from()).await, None, "nothing refused");
        assert_eq!(
            crate::lines::said(),
            [
                relayed("banner"),
                unread_for("the pipe broke"),
                unread_for("the pipe broke"),
            ],
            "a pipe breaking after a whole line, or before any, says why nothing more is"
        );
    }

    #[tokio::test]
    async fn a_pipe_broken_past_a_cut_says_so() {
        let past = AsyncReadExt::chain(&[b'a'; LINE_MOST * 2][..], BrokenOnce(false));
        assert_eq!(turned_away(past, from()).await, None, "nothing refused");
        assert_eq!(
            crate::lines::said(),
            [
                relayed(&"a".repeat(LINE_MOST)),
                was_cut(),
                unread_for("the pipe broke"),
            ],
            "a pipe breaking while a cut line is read past says why nothing more is"
        );
    }

    #[tokio::test]
    async fn a_provider_says_its_machine_is_gone_apart_from_out_of_reach() {
        assert_eq!(
            turned_away(
                &b"making wren\nmycelium-gone: wren-1 no longer exists\n"[..],
                from(),
            )
            .await,
            Some(Said::Gone(
                "mycelium-gone: wren-1 no longer exists".to_owned()
            )),
            "a provider says a machine it took back is gone"
        );
        assert_eq!(
            turned_away(
                &b"mycelium-gone: wren-1 no longer exists\n\
                   the gateway turned this machine away: no login\n"[..],
                from(),
            )
            .await,
            Some(Said::TurnedAway(
                "the gateway turned this machine away: no login".to_owned()
            )),
            "a refusal, which a person must act on, is said over a machine gone"
        );
        assert_eq!(
            turned_away(&b"wren-1 doesn't answer yet\n"[..], from()).await,
            None,
            "a machine only out of reach isn't gone"
        );
        assert_eq!(
            turned_away(
                &b"a session said: mycelium-gone: wren-1 no longer exists\n"[..],
                from(),
            )
            .await,
            None,
            "a line that only quotes the words isn't a provider saying them"
        );
    }

    #[tokio::test]
    async fn a_provider_says_its_machine_is_stopped_apart_from_gone() {
        assert_eq!(
            turned_away(
                &b"linking wren\nmycelium-stopped: wren-1 is TERMINATED\n"[..],
                from(),
            )
            .await,
            Some(Said::Stopped(
                "mycelium-stopped: wren-1 is TERMINATED".to_owned()
            )),
            "a provider says a machine someone stopped is stopped"
        );
        assert_eq!(
            turned_away(
                &b"mycelium-stopped: wren-1 is TERMINATED\n\
                   mycelium-gone: wren-1 no longer exists\n"[..],
                from(),
            )
            .await,
            Some(Said::Gone(
                "mycelium-gone: wren-1 no longer exists".to_owned()
            )),
            "a machine gone, which can't be started again, is said over one stopped"
        );
        assert_eq!(
            turned_away(&b"a session said: mycelium-stopped: wren-1\n"[..], from()).await,
            None,
            "a line that only quotes the words isn't a provider saying them"
        );
    }

    // The council on the first mend, 7 December 2026 (000042): every
    // test wrote the far end's line by hand, so nothing joined the
    // words a hold refuses by to what reads them here.
    #[tokio::test]
    async fn the_words_a_hold_refuses_by_are_read_as_a_hold_behind_the_programs_mark() {
        use super::super::membership::{HeldOff, Holding, Membership, Realm, held_off_until};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let holds = || HeldOff(dir.path().to_owned());
        let realm = |machine: &str| Realm {
            name: "work".to_owned(),
            machine: machine.to_owned(),
        };
        let now = jiff::Timestamp::now();
        holds().hold("skiff", 10, now).expect("skiff is held off");
        let said = Holding::new(realm("wren"), holds())
            .admit(&realm("skiff").hello())
            .expect_err("skiff is refused while it is held off");
        let output = format!("{ITS_OWN}{said}\n");
        let Some(Said::HeldOff(line)) = turned_away(output.as_bytes(), from()).await else {
            panic!("the words a hold refuses by, behind the program's mark, say a hold: {said}");
        };
        assert_eq!(
            held_off_by(&line),
            said,
            "without the mark they are the words refused by"
        );
        assert!(
            held_off_until(held_off_by(&line), "skiff", "wren", now).is_some(),
            "and they read as wren's hold of skiff standing now"
        );
    }

    // A machine that held its home off for a proof read out of reach there
    // for the whole hold: nothing took the far end's own word of it from
    // its way in's output, where it was said at every dial.
    #[tokio::test]
    async fn a_far_end_says_it_holds_this_machine_off_apart_from_the_rest() {
        let held = "mycelium: skiff is held off until 2026-12-05T20:25:03Z by a word said on \
                    wren (mycelium hold-off)";
        let alone = format!("linking wren\n{held}\n");
        assert_eq!(
            turned_away(alone.as_bytes(), from()).await,
            Some(Said::HeldOff(held.to_owned())),
            "a far end's own word that it holds this machine off is taken as that"
        );
        let stopped = format!("{held}\nmycelium-stopped: wren-1 is TERMINATED\n");
        assert_eq!(
            turned_away(stopped.as_bytes(), from()).await,
            Some(Said::Stopped(
                "mycelium-stopped: wren-1 is TERMINATED".to_owned()
            )),
            "a provider's word that its machine is stopped is said over a hold"
        );
        let quoted = format!("a session said: {held}\n");
        assert_eq!(
            turned_away(quoted.as_bytes(), from()).await,
            None,
            "a line that only quotes the words isn't the far end saying them"
        );
    }

    #[test]
    fn a_refusal_is_remembered_for_the_words_that_dialled_it_until_forgotten() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let refusals = Refusals::kept_in(dir.path().join("refused"));
        let kestrel = words("kestrel");
        assert!(!refusals.stands(&kestrel), "nothing refused yet");

        refusals
            .remember(&kestrel, "Permission denied (publickey).")
            .expect("the refusal is remembered");
        assert!(refusals.stands(&kestrel), "the link waits");
        assert!(
            Refusals::kept_in(dir.path().join("refused")).stands(&kestrel),
            "a node started again reads the same refusal"
        );
        assert!(
            !refusals.stands(&words("kestrel.local")),
            "a link whose words changed is dialled at once"
        );

        refusals.forget(&kestrel).expect("the refusal is forgotten");
        assert!(!refusals.stands(&kestrel), "and dialled again");
        refusals
            .forget(&kestrel)
            .expect("forgetting what isn't remembered is no error");
    }

    #[test]
    fn a_refusal_kept_nowhere_is_never_waited_out_from_a_record() {
        let refusals = Refusals::default();
        let kestrel = words("kestrel");
        refusals
            .remember(&kestrel, "Permission denied (publickey).")
            .expect("nothing is written");
        assert_eq!(refusals.record(&kestrel), None, "no record is kept");
        assert!(!refusals.stands(&kestrel), "so none is read back");
    }

    #[tokio::test]
    async fn a_refusal_stands_until_its_record_is_removed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let refusals = Refusals {
            folder: Some(dir.path().join("refused")),
            look_every: Duration::from_millis(10),
            ..Refusals::default()
        };
        let kestrel = words("kestrel");
        refusals
            .remember(&kestrel, "Permission denied (publickey).")
            .expect("the refusal is remembered");
        let waiting = {
            let (refusals, kestrel) = (refusals.clone(), kestrel.clone());
            tokio::spawn(async move { refusals.withdrawn(&kestrel).await })
        };
        // That nothing withdraws it can only be shown over a span, here ten
        // looks' worth, rather than waited on as an event.
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(!waiting.is_finished(), "no time withdraws a refusal");

        let record = refusals.record(&kestrel).expect("a record is kept");
        fs::remove_file(record).expect("the record is removed");
        let lapsed = tokio::time::timeout(Duration::from_secs(5), waiting)
            .await
            .expect("removing the record withdraws the refusal")
            .expect("the wait ends");
        assert!(!lapsed, "it was withdrawn, not lapsed");
    }

    #[tokio::test]
    async fn a_refusal_that_lapses_stands_only_as_long_as_it_is_let() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lapsing = |after: Duration| Refusals {
            folder: Some(dir.path().join("refused")),
            look_every: Duration::from_millis(10),
            again_after: Some(after),
            ..Refusals::default()
        };
        let kestrel = words("kestrel");
        let refusals = lapsing(Duration::from_millis(200));
        refusals
            .remember(&kestrel, "Permission denied (publickey).")
            .expect("the refusal is remembered");
        let written = std::time::Instant::now();
        let lapsed = tokio::time::timeout(Duration::from_secs(5), refusals.withdrawn(&kestrel))
            .await
            .expect("a refusal let stand a while lapses");
        assert!(lapsed, "it lapsed rather than was withdrawn");
        assert!(
            written.elapsed() >= Duration::from_millis(150),
            "not before it stood about as long as it is let"
        );
        assert!(
            refusals.stands(&kestrel),
            "its record stays, for the next try to keep or forget"
        );
        // A node started later, past that span, dials it at once, as the
        // record's age is what is weighed.
        let lapsed = tokio::time::timeout(
            Duration::from_millis(50),
            lapsing(Duration::ZERO).withdrawn(&kestrel),
        )
        .await
        .expect("a refusal older than it is let stand lapses at once");
        assert!(lapsed, "and is said to have lapsed");
    }

    #[tokio::test]
    async fn a_refusal_kept_nowhere_lapses_too_when_it_is_let() {
        let refusals = Refusals {
            again_after: Some(Duration::from_millis(20)),
            ..Refusals::default()
        };
        let lapsed = tokio::time::timeout(
            Duration::from_secs(5),
            refusals.withdrawn(&words("kestrel")),
        )
        .await
        .expect("a refusal kept only while the node runs lapses as well");
        assert!(lapsed, "it lapsed");
    }
}
