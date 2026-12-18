//! A way a node keeps, as its budget of dials counts it, and the
//! minute one a links file named while the node ran, or one whose
//! machine the node was told is started, waits the least in before
//! each dial (RETRIES.md, rule 2).
//!
//! A machine just started is named to a node that runs before its
//! sshd listens. An attempt that is out as its sshd first listens
//! reaches it, and one that falls in a wait does not: a machine's
//! login came 12.3 seconds after its sshd listened where a drawn
//! wait of 9.3 seconds lay across that moment. So for a minute such
//! a way waits the least every wait keeps and no more, and its waits
//! start doubling only as the minute ends: left to double inside it,
//! the wait of a way whose dials fail at once would stand at ten
//! minutes by then.
//!
//! A machine stopped and started again is named by no change of a
//! links file: its way stood all along, failing, and waits ten
//! minutes between dials by the time the machine is said started.
//! The one dial made at that word fell before the machine's sshd
//! listened, and a home listed the machine ready 252 seconds after
//! it was asked for. So the word begins the minute too
//! ([`Budget::started`]).

use std::collections::BTreeMap;
use std::time::Duration;

use tokio::time::Instant;

use super::Budget;

/// How long a way a links file named while its node ran waits the
/// least before each dial, from when the node began to keep it: the
/// starts read took 27 to 37 seconds from the ask to a listening
/// sshd, and a minute holds one that takes half as long again.
pub const NAMED_FOR: Duration = Duration::from_secs(60);

/// How many ways wait the least at one time. Each is dialled every
/// two seconds where its dials fail at once, so four are the two
/// starts a second a node makes in all ([`super::STARTS_APART`]): a
/// fifth would only take its turn behind them, and every other way
/// of the node with it. The busiest minute of a day at one home
/// named three.
pub const NAMED_MOST: usize = 4;

/// The ways that wait the least now, each by the name the budget
/// counts it by with when its minute began, and when a link to each
/// machine was last seen to stand and when each was last said
/// started, each kept [`NAMED_FOR`].
#[derive(Debug, Default)]
pub(super) struct Lately {
    least: BTreeMap<String, Instant>,
    stood: BTreeMap<String, Instant>,
    started: BTreeMap<String, Instant>,
}

/// What a way that asks whether it waits the least is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Least {
    /// It does, from now.
    Begun,
    /// It does, as it did.
    Kept,
    /// It does not: as many do as may ([`NAMED_MOST`]).
    Full,
    /// It does not, now or after: its minute is over, or a link to
    /// its machine stood in it.
    Over,
}

impl Lately {
    /// Notes that a link to `machine` stands as of `now`, so a way
    /// to it waits the least no longer.
    pub(super) fn stands(&mut self, machine: &str, now: Instant) {
        self.least.remove(machine);
        self.stood.retain(|_, at| now < *at + NAMED_FOR);
        self.stood.insert(machine.to_owned(), now);
    }

    /// Lets go what the way counted as `machine` held, as it is kept
    /// no longer.
    fn leaves(&mut self, machine: &str) {
        self.least.remove(machine);
    }

    /// Notes that `machine` was said started as of `now`.
    fn started(&mut self, machine: &str, now: Instant) {
        self.started.insert(machine.to_owned(), now);
    }

    /// When `machine` was last said started, where that was within
    /// [`NAMED_FOR`] of `now`.
    fn said_started(&mut self, machine: &str, now: Instant) -> Option<Instant> {
        self.started.retain(|_, said| now < *said + NAMED_FOR);
        self.started.get(machine).copied()
    }

    /// Lets go what a way counted as `was` held as its minute begins
    /// anew for `machine`, said started at `said`, but what another
    /// way to the machine holds from that same word: so two ways to
    /// one machine are one of those that wait the least, and the log
    /// is told of the word once.
    fn begins_anew(&mut self, was: Option<&str>, machine: &str, said: Instant) {
        if let Some(was) = was.filter(|was| *was != machine) {
            self.least.remove(was);
        }
        if (self.least.get(machine)).is_some_and(|began| *began < said) {
            self.least.remove(machine);
        }
    }

    /// Whether the way counted as `machine`, whose minute began at
    /// `since`, waits the least as of `now`.
    fn answers(&mut self, machine: &str, since: Instant, now: Instant) -> Least {
        self.least.retain(|_, began| now < *began + NAMED_FOR);
        let stood = (self.stood.get(machine)).is_some_and(|at| *at >= since);
        if stood || now >= since + NAMED_FOR {
            self.least.remove(machine);
            return Least::Over;
        }
        if self.least.contains_key(machine) {
            return Least::Kept;
        }
        if self.least.len() >= NAMED_MOST {
            return Least::Full;
        }
        self.least.insert(machine.to_owned(), since);
        Least::Begun
    }
}

/// The minute a way named while its node ran, or one whose machine
/// was said started, waits the least in.
#[derive(Debug)]
struct Minute {
    /// When the node began to keep the way, or when its machine was
    /// last said started where that was later.
    since: Instant,
    /// Whether it began as the machine was said started.
    started: bool,
    /// The name the budget counted the way by as it first waited,
    /// which a link that stands is told by too: a way that keeps no
    /// machine's name until its link says hello is counted by
    /// another after.
    counted_as: Option<String>,
    /// Whether the log holds that as many waited the least as may.
    said_full: bool,
}

/// A way the node keeps, counted until it is dropped.
#[derive(Debug)]
pub struct Way {
    budget: Budget,
    /// None for a way no links file named while the node ran, and
    /// once the minute is over.
    minute: Option<Minute>,
}

impl Way {
    /// A way `budget` counts from now, which a links file's read
    /// numbered `write` named, counted from one: none for a way no
    /// file names, as one the node made itself.
    pub(super) fn kept(budget: Budget, write: u64) -> Self {
        let minute = (write > 1).then(|| Minute {
            since: Instant::now(),
            started: false,
            counted_as: None,
            said_full: false,
        });
        Self { budget, minute }
    }

    /// The wait this way to `machine` has before it is dialled
    /// again, where it would wait `wait` undrawn, and the wait after
    /// that one, `next`: as the budget draws it ([`Budget::drawn`]),
    /// and `next`. A way a links file named at a read after that
    /// file's first, as a machine just started is named to a node
    /// that runs, waits `least` instead, or `wait` where that is
    /// less, and `wait` over again after, for [`NAMED_FOR`] from
    /// when the node began to keep it or until a link to its machine
    /// stands where that is sooner: [`NAMED_MOST`] ways at one time,
    /// one more waiting as any way does. A way the node keeps anew
    /// as its machine's rest ends is such a way wherever its file's
    /// text changed since the node started, and no other is. Any
    /// way to a machine said started ([`Budget::started`]) waits so
    /// too, for [`NAMED_FOR`] from that word, among the same
    /// [`NAMED_MOST`].
    #[must_use]
    pub fn drawn(
        &mut self,
        machine: &str,
        least: Duration,
        (wait, next): (Duration, Duration),
    ) -> (Duration, Duration) {
        if self.waits_the_least(machine, least) {
            (least.min(wait), wait)
        } else {
            (self.budget.drawn(machine, least, wait), next)
        }
    }

    /// Whether this way to `machine` waits `least` and no more now,
    /// said in the log as it first does and as it first finds as
    /// many doing so as may. Its minute begins anew where the
    /// machine was said started since it began, or since it ended.
    fn waits_the_least(&mut self, machine: &str, least: Duration) -> bool {
        let now = Instant::now();
        let mut paced = self.budget.paced();
        let said = paced.lately.said_started(machine, now);
        let since = self.minute.as_ref().map(|minute| minute.since);
        if let Some(said) = said.filter(|said| since.is_none_or(|since| since < *said)) {
            let was = self.minute.take().and_then(|minute| minute.counted_as);
            paced.lately.begins_anew(was.as_deref(), machine, said);
            self.minute = Some(Minute {
                since: said,
                started: true,
                counted_as: None,
                said_full: false,
            });
        }
        let Some(minute) = &mut self.minute else {
            return false;
        };
        let counted_as = (minute.counted_as).get_or_insert_with(|| machine.to_owned());
        let found = paced.lately.answers(counted_as, minute.since, now);
        drop(paced);
        let full = found == Least::Full && !std::mem::replace(&mut minute.said_full, true);
        let (within, least) = (NAMED_FOR.as_secs(), least.as_secs());
        let started = minute.started;
        if found == Least::Begun && started {
            said!(
                "{machine} was said started, so until its link stands or {within} s have \
                 passed it is dialled again {least} s after each dial that fails, and no \
                 wait longer than that is drawn"
            );
        } else if found == Least::Begun {
            said!(
                "{machine} was named while this node runs, so until its link stands or \
                 {within} s have passed it is dialled again {least} s after each dial that \
                 fails, and no wait longer than that is drawn"
            );
        } else if full && started {
            said!(
                "{machine} was said started, but {NAMED_MOST} ways are dialled again \
                 {least} s after each dial that fails already, so it waits as any way does"
            );
        } else if full {
            said!(
                "{machine} was named while this node runs, but {NAMED_MOST} ways so named \
                 are dialled again {least} s after each dial that fails already, so it \
                 waits as any way does"
            );
        } else if found == Least::Over {
            self.minute = None;
        }
        matches!(found, Least::Begun | Least::Kept)
    }
}

impl Budget {
    /// Notes that `machine` was said started as of now, by the name
    /// its ways are dialled as: each way to it waits the least from
    /// now as a way named while the node runs does
    /// ([`Way::drawn`]), and one waiting out a drawn wait is told
    /// as an ask of its turn at a window tells it ([`Self::watch`]),
    /// whatever was dialled early for such an ask before: a way
    /// that failed for hours waits ten minutes between dials, and
    /// the word may come inside the ten an ask's early dial holds
    /// the next off. A way at rest or standing aside waits on
    /// neither, so whoever says the word dials those itself.
    pub fn started(&self, machine: &str) {
        let mut paced = self.paced();
        paced.lately.started(machine, Instant::now());
        paced.watched.remove(machine);
        drop(paced);
        self.watch(machine);
    }
}

impl Drop for Way {
    fn drop(&mut self) {
        let mut paced = self.budget.paced();
        paced.ways = paced.ways.saturating_sub(1);
        let minute = self.minute.as_ref();
        if let Some(counted_as) = minute.and_then(|minute| minute.counted_as.as_ref()) {
            paced.lately.leaves(counted_as);
        }
    }
}
