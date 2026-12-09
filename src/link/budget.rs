//! The one budget of new connections toward far ends that a node
//! keeps, and what it draws its waits by (RETRIES.md). Whatever dials
//! a far end takes its turn here: the ways a node keeps links over,
//! of either kind, and a window's join that asks the node for its
//! turn. On 9 December 2026 a tunnel coming back moved a machine's
//! address, the move woke all 55 of its waiting links in one look,
//! and four windows on the same fixed waits dialled inside twelve
//! seconds of each other; a room's restart drew every room beside it
//! to its sshd two seconds on, in step, where that drops connections
//! not yet logged in past ten at once.

use std::collections::BTreeMap;
use std::fmt;
use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::{Notify, watch};
use tokio::time::Instant;

/// The most dials a node has in flight at once, each from its start
/// until its link says hello or ends, or
/// [`super::refused::BROUGHT_UP_WITHIN`] on. On 7 December 2026 a
/// node that started dialled the 69 ways its links file named in the
/// same two milliseconds, and the machine a person works at stood at
/// a load of 102 for a minute while each program started: four is a
/// sixth of the 24 seen running at once then.
pub const IN_FLIGHT: usize = 4;

/// How far apart a node starts two dials at the least, whichever
/// machines they reach: two a second in all. Fifty-five links whose
/// waits end together are then started across half a minute, which
/// is what four in flight took on 9 December with each start a
/// login.
pub const STARTS_APART: Duration = Duration::from_millis(500);

/// How far apart a node starts two dials of one machine at the
/// least: one a second, so a machine's link and the window that
/// watches it never reach its sshd together.
pub const STARTS_APART_TO_ONE: Duration = Duration::from_secs(1);

/// The most new connections a second a far end should see from every
/// node that dials it together: half of the ten a room's sshd lets
/// stand not yet logged in before it drops them at random. No node
/// asks another: each draws its wait after a drop across a window
/// this many of its own ways a second wide ([`Budget::drawn`]).
pub const FAR_STARTS_A_SECOND: u32 = 5;

/// How long a machine's addresses stand as they are before a move of
/// them is taken as the network's return: a look
/// ([`super::moved::LOOKED_EVERY`]) and a second over, so an address
/// that moves again at the very next look is seen to before any way
/// is dialled for it. A way comes back in pieces.
pub const STOOD_STILL: Duration = Duration::from_secs(4);

/// How long a machine counts as one a window watches after a window
/// last asked its turn there: long enough to outlast a network gone
/// for minutes, with the window asking again at each try.
pub const WATCHED_FOR: Duration = Duration::from_secs(600);

/// How far ahead of now a window's turn is counted against the
/// budget at the most. A turn asked past it is still answered with
/// its wait, and moves no dial of the node's own further out, so
/// nothing that reaches the node's socket can put its links off for
/// longer.
pub const COUNTED_AHEAD_MOST: Duration = Duration::from_secs(30);

/// The most dials of one machine, from this node and every window
/// that asks it its turn together, that may end before their login
/// in any [`UNHEARD_WITHIN`]: half of what shuts a room. A room's
/// sshd (OpenSSH 10.6 as its makers set it, read by the image's seat
/// on 9 December 2026) adds a second for each connection it let in
/// that ended before login onto one sum for the address it came
/// from, and refuses that address while more than fifteen seconds
/// are left of it, for up to ten minutes; every connection a home
/// makes through its tunnel may come from one address, so fifteen
/// dead dials from any program there could shut a room to the
/// person's own window.
pub const UNHEARD_MOST: usize = 7;

/// How long a dial that ended before its login counts against its
/// machine ([`UNHEARD_MOST`]).
pub const UNHEARD_WITHIN: Duration = Duration::from_secs(15);

/// What a node draws the part of a wait by: a number from nothing up
/// to one.
#[derive(Clone)]
struct Part(Arc<dyn Fn() -> f64 + Send + Sync>);

impl fmt::Debug for Part {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Part")
    }
}

/// A part drawn afresh, evenly from nothing up to one.
fn afresh() -> f64 {
    // Each `RandomState` is seeded afresh, so its hash of nothing is a
    // number nobody chose.
    let draw = RandomState::new().hash_one(()) >> 32;
    let draw = u32::try_from(draw).unwrap_or(u32::MAX);
    f64::from(draw) / (f64::from(u32::MAX) + 1.0)
}

/// A node's budget of dials. One for the node: every copy counts and
/// paces the same. Kept while the node runs and no longer.
#[derive(Debug, Clone)]
pub struct Budget(Arc<Kept>);

#[derive(Debug)]
struct Kept {
    paced: Mutex<Paced>,
    /// Told as a turn is taken, given back or let go, and as what
    /// orders those waiting changes.
    turned: Notify,
    /// What waits are drawn by, or none to draw nothing: each wait
    /// is then its whole and no window widens it.
    part: Option<Part>,
    /// How often a link was seen to stand as it held its turn.
    stood: watch::Sender<u64>,
    /// How often a window asked its turn at a machine.
    watched: watch::Sender<u64>,
}

#[derive(Debug, Default)]
struct Paced {
    /// How many dials are in flight.
    flying: usize,
    /// No dial starts before this.
    next: Option<Instant>,
    /// No dial of a machine starts before this.
    next_to: BTreeMap<String, Instant>,
    /// The dials that wait for a turn, in the order they asked, each
    /// with the machine it reaches and whether a window watched it
    /// as it asked or since.
    waiting: BTreeMap<u64, (String, bool)>,
    /// How many turns were asked for.
    asked: u64,
    /// When a window last asked its turn at each machine, and which
    /// of all such asks that was, counted from one.
    watched: BTreeMap<String, (Instant, u64)>,
    /// When each dial of a machine started that isn't known to have
    /// reached its login: one in flight, one that ended before its
    /// link said hello, and one of a window's, whose end the node
    /// can't see. Each is kept [`UNHEARD_WITHIN`].
    unheard: BTreeMap<String, Vec<Instant>>,
    /// How many ways the node keeps.
    ways: usize,
    /// The last count of this machine's moves any way asked after,
    /// and whether it opened a spread.
    opened: Option<(u64, bool)>,
    /// When the last spread opened, and how many ways it had dialled
    /// early.
    spread: Option<(Instant, u32)>,
}

/// Whether a dial that waits for a turn goes.
enum Goes {
    /// Now: its turn is taken, and its dial counted as started then.
    Now(Instant),
    /// No sooner than then.
    At(Instant),
    /// Once what is ahead of it has gone.
    Behind,
    /// Once a dial in flight is over: as many fly as may.
    Full,
}

impl Default for Budget {
    /// A budget that draws each wait afresh. Under this crate's own
    /// tests it draws nothing, so each wait is its whole and the
    /// times those tests were written by stand, but for a test that
    /// hands it a part ([`Self::drawing`]).
    fn default() -> Self {
        Self::by((!cfg!(test)).then(|| Part(Arc::new(afresh))))
    }
}

impl Budget {
    fn by(part: Option<Part>) -> Self {
        Self(Arc::new(Kept {
            paced: Mutex::default(),
            turned: Notify::new(),
            part,
            stood: watch::channel(0).0,
            watched: watch::channel(0).0,
        }))
    }

    /// A budget that draws each wait by `part`, for a test to say it.
    #[cfg(test)]
    pub(crate) fn drawing(part: impl Fn() -> f64 + Send + Sync + 'static) -> Self {
        Self::by(Some(Part(Arc::new(part))))
    }

    fn paced(&self) -> MutexGuard<'_, Paced> {
        self.0.paced.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for a turn to dial `machine`, held until what is
    /// returned is dropped. No more than [`IN_FLIGHT`] are held, no
    /// two are taken within [`STARTS_APART`] of each other, and no
    /// two of one machine within [`STARTS_APART_TO_ONE`]. Of those
    /// that wait, a machine a window watches goes first
    /// ([`Self::watch`]), and the rest in the order they asked. A
    /// wait let go, as its link is, takes no turn. `held` is told
    /// once, where the dial finds as many in flight as may be: one
    /// that waits only for the pace between two starts tells it
    /// nothing.
    pub async fn turn(&self, machine: &str, held: impl FnOnce()) -> Flight {
        let mut held = Some(held);
        let asked = {
            let mut paced = self.paced();
            paced.asked += 1;
            let now = Instant::now();
            let watched = (paced.watched.get(machine))
                .is_some_and(|(since, _)| now.duration_since(*since) < WATCHED_FOR);
            let asked = paced.asked;
            paced.waiting.insert(asked, (machine.to_owned(), watched));
            asked
        };
        let _queued = Queued(self, asked);
        loop {
            let turned = self.0.turned.notified();
            tokio::pin!(turned);
            // Listened for from before the look, so a turn given back
            // between the look and the wait isn't missed.
            turned.as_mut().enable();
            let goes = self.paced().goes(asked, Instant::now());
            match goes {
                Goes::Now(at) => {
                    return Flight {
                        budget: self.clone(),
                        machine: machine.to_owned(),
                        at,
                        stood: false,
                    };
                }
                Goes::At(then) => {
                    tokio::select! {
                        () = tokio::time::sleep_until(then) => {}
                        () = turned => {}
                    }
                }
                Goes::Behind => turned.await,
                Goes::Full => {
                    if let Some(held) = held.take() {
                        held();
                    }
                    turned.await;
                }
            }
        }
    }

    /// Counts a dial of `machine` that something other than the node
    /// starts, as a window's join, and answers how long from now it
    /// starts: at the first moment the paces let one
    /// ([`STARTS_APART`], [`STARTS_APART_TO_ONE`]) and its machine's
    /// count of dials that ended unheard does ([`UNHEARD_MOST`]),
    /// ahead of every dial of the node's own that waits. It holds no
    /// turn, since the node can't see it end, and is counted as one
    /// that ended before its login for the same reason. Counted no
    /// further ahead than [`COUNTED_AHEAD_MOST`].
    #[must_use]
    pub fn counted(&self, machine: &str) -> Duration {
        let now = Instant::now();
        let mut paced = self.paced();
        let held = paced.held(now);
        let at = [paced.next, held.get(machine).copied()]
            .into_iter()
            .flatten()
            .fold(now, Instant::max);
        if at.duration_since(now) <= COUNTED_AHEAD_MOST {
            paced.next = Some(at + STARTS_APART);
            paced
                .next_to
                .insert(machine.to_owned(), at + STARTS_APART_TO_ONE);
            paced
                .unheard
                .entry(machine.to_owned())
                .or_default()
                .push(at);
        }
        drop(paced);
        self.0.turned.notify_waiters();
        at.duration_since(now)
    }

    /// How long until `machine` may be dialled again, where as many
    /// dials of it as may ended before their login in the last
    /// [`UNHEARD_WITHIN`] ([`UNHEARD_MOST`]): none where it may be
    /// dialled now.
    #[must_use]
    pub fn spent(&self, machine: &str) -> Option<Duration> {
        let now = Instant::now();
        let mut paced = self.paced();
        let until = paced.spent(now).get(machine).copied()?;
        Some(until.duration_since(now))
    }

    /// Notes that a window watches `machine` from now, for
    /// [`WATCHED_FOR`]: a dial of it that waits for a turn goes ahead
    /// of the rest, and a way to it waiting out a drawn wait is told
    /// ([`Self::watches`]).
    pub fn watch(&self, machine: &str) {
        let now = Instant::now();
        let mut paced = self.paced();
        paced
            .watched
            .retain(|_, (since, _)| now.duration_since(*since) < WATCHED_FOR);
        // Counted while the paces are held, so no two asks are
        // counted as the same.
        self.0.watched.send_modify(|asked| *asked += 1);
        let asked = *self.0.watched.borrow();
        paced.watched.insert(machine.to_owned(), (now, asked));
        for (to, watched) in paced.waiting.values_mut() {
            *watched |= to == machine;
        }
        drop(paced);
        self.0.turned.notify_waiters();
    }

    /// Which of all the asks of a turn the last at `machine` was,
    /// counted from one, where a window watches it now: none where
    /// none asked there within [`WATCHED_FOR`]. A way tells by it
    /// an ask at its own machine from one at another.
    #[must_use]
    pub fn watched(&self, machine: &str) -> Option<u64> {
        let now = Instant::now();
        let (since, asked) = *self.paced().watched.get(machine)?;
        (now.duration_since(since) < WATCHED_FOR).then_some(asked)
    }

    /// How often a window asked its turn, which whoever holds it is
    /// woken by.
    #[must_use]
    pub fn watches(&self) -> watch::Receiver<u64> {
        self.0.watched.subscribe()
    }

    /// How often a link was seen to stand, which whoever holds it is
    /// woken by.
    #[must_use]
    pub fn stood(&self) -> watch::Receiver<u64> {
        self.0.stood.subscribe()
    }

    /// Counts a way the node keeps, until what is returned is
    /// dropped.
    #[must_use]
    pub fn way(&self) -> Way {
        self.paced().ways += 1;
        Way(self.clone())
    }

    /// The wait a way to `machine` has before it is dialled again,
    /// where it would wait `wait` undrawn: drawn evenly from `least`,
    /// or `wait` where that is less, up to `wait`. Where the node
    /// keeps more ways than one, the most it draws up to is no less
    /// than `least` and a window as wide as it takes every node that
    /// dials the machine to reach it [`FAR_STARTS_A_SECOND`] a second
    /// together: the node counts those as its own ways and one more,
    /// since each of the machines it dials is dialled by the others
    /// and by what made them. A machine a window watches is drawn no
    /// such window, the person's own seat going ahead of the sum.
    /// The whole of `wait` where the budget draws nothing.
    #[must_use]
    pub fn drawn(&self, machine: &str, least: Duration, wait: Duration) -> Duration {
        let Some(part) = &self.0.part else {
            return wait;
        };
        let least = least.min(wait);
        let ways = self.paced().ways;
        let window = if ways < 2 || self.watched(machine).is_some() {
            Duration::ZERO
        } else {
            let diallers = u32::try_from(ways).map_or(u32::MAX, |ways| ways.saturating_add(1));
            Duration::from_secs(1) * diallers / FAR_STARTS_A_SECOND
        };
        let most = wait.max(least + window);
        least
            + most
                .saturating_sub(least)
                .mul_f64((part.0)().clamp(0.0, 1.0))
    }

    /// Whether the move of this machine's addresses counted as
    /// `moves`, which has stood [`STOOD_STILL`], opens a spread: the
    /// ways that wait are each dialled early for it, through their
    /// turns. One counted while the last spread still runs opens
    /// none, so no way is dialled again for it and no wait starts
    /// over: a spread runs from the first way that asks to
    /// [`STARTS_APART`] a way it dials early ([`Self::spreads`]).
    /// Every way that asks of the same count is answered the same.
    #[must_use]
    pub fn opens(&self, moves: u64) -> bool {
        let now = Instant::now();
        let mut paced = self.paced();
        if let Some((_, opened)) = paced.opened.filter(|(counted, _)| *counted == moves) {
            return opened;
        }
        let running = (paced.spread).is_some_and(|(since, ways)| now < since + STARTS_APART * ways);
        paced.opened = Some((moves, !running));
        if !running {
            paced.spread = Some((now, 0));
        }
        !running
    }

    /// Counts a way the open spread dials early.
    pub fn spreads(&self) {
        if let Some((_, ways)) = &mut self.paced().spread {
            *ways = ways.saturating_add(1);
        }
    }
}

impl Paced {
    /// Whether the dial that asked as `asked` goes at `now`, which
    /// takes its turn where it does.
    fn goes(&mut self, asked: u64, now: Instant) -> Goes {
        let held = self.held(now);
        let Some((machine, watched)) = self.waiting.get(&asked) else {
            return Goes::Behind;
        };
        if self.flying >= IN_FLIGHT {
            return Goes::Full;
        }
        if let Some(then) = held.get(machine) {
            return Goes::At(*then);
        }
        let ahead = (self.waiting.iter()).any(|(other, (to, others))| {
            !held.contains_key(to) && (!others, other) < (!watched, &asked)
        });
        if ahead {
            return Goes::Behind;
        }
        if let Some(then) = self.next.filter(|then| *then > now) {
            return Goes::At(then);
        }
        let Some((machine, _)) = self.waiting.remove(&asked) else {
            return Goes::Behind;
        };
        self.flying += 1;
        self.next = Some(now + STARTS_APART);
        self.unheard.entry(machine.clone()).or_default().push(now);
        self.next_to.insert(machine, now + STARTS_APART_TO_ONE);
        Goes::Now(now)
    }

    /// The machines no dial may start at as of `now` for the dials
    /// of them that ended before their login ([`UNHEARD_MOST`]), each
    /// with when one may: as the oldest of them that are too many
    /// is [`UNHEARD_WITHIN`] past.
    fn spent(&mut self, now: Instant) -> BTreeMap<String, Instant> {
        self.unheard.retain(|_, started| {
            started.retain(|at| now.saturating_duration_since(*at) < UNHEARD_WITHIN);
            !started.is_empty()
        });
        let mut spent = BTreeMap::new();
        for (machine, started) in &mut self.unheard {
            started.sort_unstable();
            let over = started.len().checked_sub(UNHEARD_MOST);
            if let Some(oldest) = over.and_then(|over| started.get(over)) {
                spent.insert(machine.clone(), *oldest + UNHEARD_WITHIN);
            }
        }
        spent
    }

    /// The machines no dial may start at as of `now`, each with when
    /// one may: by the pace between two dials of one machine and by
    /// its dials that ended unheard ([`Self::spent`]), whichever is
    /// later.
    fn held(&mut self, now: Instant) -> BTreeMap<String, Instant> {
        self.next_to.retain(|_, next| *next > now);
        let mut held = self.spent(now);
        for (machine, next) in &self.next_to {
            let until = held.entry(machine.clone()).or_insert(*next);
            *until = (*until).max(*next);
        }
        held
    }
}

/// A dial that waits for a turn, until it is dropped: as it takes
/// one, or as its link is let go while it waits.
struct Queued<'a>(&'a Budget, u64);

impl Drop for Queued<'_> {
    fn drop(&mut self) {
        self.0.paced().waiting.remove(&self.1);
        self.0.0.turned.notify_waiters();
    }
}

/// A dial in flight, until it is dropped: of which machine, when it
/// started, and whether its link was seen to stand.
#[derive(Debug)]
pub struct Flight {
    budget: Budget,
    machine: String,
    at: Instant,
    stood: bool,
}

impl Flight {
    /// Notes that the link this dial started was seen to stand, for
    /// whoever waits on one ([`Budget::stood`]): it reached its
    /// login, so it counts against its machine no longer
    /// ([`UNHEARD_MOST`]).
    pub fn stands(&mut self) {
        if std::mem::replace(&mut self.stood, true) {
            return;
        }
        let mut paced = self.budget.paced();
        if let Some(started) = paced.unheard.get_mut(&self.machine)
            && let Some(this) = started.iter().position(|at| *at == self.at)
        {
            started.swap_remove(this);
        }
        drop(paced);
        self.budget.0.stood.send_modify(|stood| *stood += 1);
        self.budget.0.turned.notify_waiters();
    }
}

impl Drop for Flight {
    fn drop(&mut self) {
        let mut paced = self.budget.paced();
        paced.flying = paced.flying.saturating_sub(1);
        drop(paced);
        self.budget.0.turned.notify_waiters();
    }
}

/// A way the node keeps, counted until it is dropped.
#[derive(Debug)]
pub struct Way(Budget);

impl Drop for Way {
    fn drop(&mut self) {
        let mut paced = self.0.paced();
        paced.ways = paced.ways.saturating_sub(1);
    }
}
