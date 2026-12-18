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

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::{Notify, watch};
use tokio::time::Instant;

/// The most dials a node has in flight at once, each from its start
/// until its link says hello or ends, or
/// [`super::refused::SILENT_WITHIN`] on where it has said nothing.
/// On 7 December 2026 a
/// node that started dialled the 69 ways its links file named in the
/// same two milliseconds, and the machine a person works at stood at
/// a load of 102 for a minute while each program started: four is a
/// sixth of the 24 seen running at once then.
pub const IN_FLIGHT: usize = 4;

/// The most dials a node has out at once that it began and has
/// neither heard say hello nor seen end, whether or not each still
/// holds a turn: past it no dial starts until one is heard or ends.
/// A way's second dial, made while its link stands, is counted
/// otherwise: until the link it makes stands as the way's or its
/// making ends another way ([`super::successor`]). So it is counted
/// past its hello where the way is handed on to it, and no longer,
/// though unheard yet, where the older link ends of itself first.
/// Two more are counted otherwise, where the node takes a dial's
/// turn: one of a way that keeps no name for 30 s, heard or not,
/// and one of a way that keeps a name, unheard at five minutes, no
/// longer, though its program lives on.
/// Each is a program alive on the machine, and a tunnel's weighed
/// 62 MiB where a person works on 9 December 2026; with every dial
/// silent and each giving its turn on after three seconds, sixty
/// were out at once, 3.7 GiB. That day 27 ways hung four minutes
/// each while 29 answered: those 27 and four in flight fit, so no
/// way that answers waits behind ways that hang, and the worst is
/// 2 GiB. A dozen would have held 17 of the 29 four minutes.
pub const ALIVE_MOST: usize = 32;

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
/// node that dials it together: half of the ten a machine's sshd lets stand
/// not yet logged in before it drops them at random. No node asks another:
/// each draws its wait after a drop across a window this many of its own
/// ways a second wide ([`Budget::drawn`]).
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
/// its wait, and moves no dial of the node's own further out: a
/// dial of the node's own that starts to wait behind turns asked
/// already waits this long at the most, and is kept the next start
/// by the first turn asked after it ([`Budget::counted`]).
pub const COUNTED_AHEAD_MOST: Duration = Duration::from_secs(30);

/// The most of a machine's [`UNHEARD_MOST`] that turns asked at the
/// node's socket fill by themselves: the last two are kept for the
/// node's own dial of it, so whatever asks there, a loop or twenty
/// windows at once, the machine's link is dialled as its waits say.
pub const ASKED_MOST: usize = 5;

/// The name every machine the node keeps no way to is counted under
/// where a turn to dial it is asked: no machine's, since none is
/// named by nothing. Such asks share one count and one pace, and
/// no name but a kept way's is kept by the budget, however long and
/// however many are asked.
pub const NO_WAY: &str = "";

/// How many starts go to turns asked at the node's socket while a
/// dial of the node's own waits before the log is told
/// ([`Flight::asked`]): five seconds of the node's pace.
pub const ASKED_SAID_FROM: usize = 10;

/// How long a start given to a turn asked is remembered, for a dial
/// of the node's own to count those it waited behind.
const ASKED_KEPT: Duration = Duration::from_secs(120);

/// The most dials of one machine, from this node and every window
/// that asks it its turn together, that may end before their login
/// in any [`UNHEARD_WITHIN`]: half of what shuts a room. A room's
/// sshd (an OpenSSH that sums a source's penalties, as its makers set
/// it, read by the image's seat on 9 December 2026) adds a second
/// for each connection it let in that ended before login onto one
/// sum for the address it came from, and refuses that address while
/// more than fifteen seconds are left of it, for up to ten minutes;
/// every connection a home makes through its tunnel may come from
/// one address, so fifteen dead dials from any program there could
/// shut a room to the person's own window.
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
#[must_use]
pub fn afresh() -> f64 {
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
    /// How many dials were begun and neither heard to say hello nor
    /// ended, those in flight among them ([`ALIVE_MOST`]).
    alive: usize,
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
    /// Of each machine a window watches: when a way to it was last
    /// dialled early for an ask of its turn there
    /// ([`Budget::hurried`]), when the last ask came, and which of
    /// all the asks that may have a way dialled early the newest
    /// such at it was, counted from one.
    watched: BTreeMap<String, (Option<Instant>, Instant, u64)>,
    /// When each dial of a machine started that isn't known to have
    /// reached its login, and whether it was a turn asked at the
    /// socket: one in flight, one that ended before its link said
    /// hello, and one of a window's, whose end the node can't see.
    /// Each is kept [`UNHEARD_WITHIN`].
    unheard: BTreeMap<String, Vec<(Instant, bool)>>,
    /// The starts kept for dials of the node's own, the soonest
    /// first: one for each that waited on the pace alone as a turn
    /// was asked at the socket ([`Self::keeps_a_start`]).
    owed: VecDeque<Instant>,
    /// The starts given to turns asked at the socket, the soonest
    /// first, each remembered [`ASKED_KEPT`].
    asked_starts: VecDeque<Instant>,
    /// How many ways the node keeps.
    ways: usize,
    /// Which of them wait the least for their first minute.
    lately: way::Lately,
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
    /// Once a dial in flight is over, or one out is heard or ends:
    /// as many fly as may, or as many are out unheard.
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
    /// returned is dropped. No more than [`IN_FLIGHT`] are held,
    /// none is taken while [`ALIVE_MOST`] dials are out unheard, no
    /// two are taken within [`STARTS_APART`] of each other, and no
    /// two of one machine within [`STARTS_APART_TO_ONE`]. Of those
    /// that wait, a machine a window watches goes first
    /// ([`Self::watch`]), and the rest in the order they asked. A
    /// wait let go, as its link is, takes no turn. `held` is told
    /// once, where the dial finds as many in flight as may be or
    /// as many out unheard: one that waits only for the pace
    /// between two starts tells it nothing.
    pub async fn turn(&self, machine: &str, held: impl FnOnce()) -> Flight {
        let mut held = Some(held);
        let asked = {
            let mut paced = self.paced();
            paced.asked += 1;
            let now = Instant::now();
            let watched = (paced.watched.get(machine))
                .is_some_and(|(_, last, _)| now.duration_since(*last) < WATCHED_FOR);
            let asked = paced.asked;
            paced.waiting.insert(asked, (machine.to_owned(), watched));
            asked
        };
        let _queued = Queued(self, asked);
        let began = Instant::now();
        loop {
            let turned = self.0.turned.notified();
            tokio::pin!(turned);
            // Listened for from before the look, so a turn given back
            // between the look and the wait isn't missed.
            turned.as_mut().enable();
            let goes = self.paced().goes(asked, Instant::now());
            match goes {
                Goes::Now(at) => {
                    let asked = (self.paced().asked_starts.iter())
                        .filter(|start| (began..=at).contains(*start))
                        .count();
                    return Flight {
                        budget: self.clone(),
                        machine: machine.to_owned(),
                        at,
                        stood: false,
                        given: false,
                        waited: (at.duration_since(began), asked),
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
    ///
    /// Where a dial of the node's own waits on the pace alone, the
    /// start before this turn's is kept for it
    /// ([`Paced::keeps_a_start`]): no two starts running go to turns
    /// asked, so asks that never end halve the pace of the node's
    /// own dials and never stop them. Until the change after head 2
    /// of 9 December 2026 each ask moved every dial of the node's
    /// own half a second on, and two asks a second held them all
    /// for as long as they came.
    ///
    /// # Errors
    ///
    /// Where no turn may be given now, with how long until one may
    /// and nothing counted: as many dials of the machine as may
    /// ended before their login in the last [`UNHEARD_WITHIN`]
    /// ([`UNHEARD_MOST`]), or as many of them as asks may fill were
    /// turns asked ([`ASKED_MOST`]). Looked at and counted in one
    /// take of the paces, so asks that come together are never each
    /// told there is room and all counted, past what asks may fill:
    /// until the second change after 9 December 2026 the look and
    /// the count each took them.
    pub fn counted(&self, machine: &str) -> Result<Duration, Duration> {
        let now = Instant::now();
        let mut paced = self.paced();
        if let Some(until) = paced.spent(now, true).get(machine) {
            return Err(until.duration_since(now));
        }
        paced.keeps_a_start(now);
        let held = paced.held(now, true);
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
                .push((at, true));
            while (paced.asked_starts.front()).is_some_and(|start| *start + ASKED_KEPT < now) {
                paced.asked_starts.pop_front();
            }
            paced.asked_starts.push_back(at);
        }
        drop(paced);
        self.0.turned.notify_waiters();
        Ok(at.duration_since(now))
    }

    /// Notes that a window watches `machine` from now, for
    /// [`WATCHED_FOR`]: a dial of it that waits for a turn goes ahead
    /// of the rest, and a way to it waiting out a drawn wait is told
    /// ([`Self::watches`]) unless one was dialled early for an ask
    /// there in the last [`WATCHED_FOR`] ([`Self::hurried`]): an ask
    /// after that keeps the machine watched and tells no way, so
    /// asks that never end have a way dialled early once in that
    /// long and no oftener. Until the second change after 9
    /// December 2026 it was a machine's first ask in that long that
    /// told its ways, whether or not one waited: a window that asked
    /// while its link stood had none dialled early after the drop.
    pub fn watch(&self, machine: &str) {
        let now = Instant::now();
        let mut paced = self.paced();
        paced
            .watched
            .retain(|_, (_, last, _)| now.duration_since(*last) < WATCHED_FOR);
        let kept = paced.watched.get(machine).copied();
        let hurried = kept
            .and_then(|(hurried, ..)| hurried)
            .filter(|hurried| now.duration_since(*hurried) < WATCHED_FOR);
        let asked = kept.filter(|_| hurried.is_some()).map_or_else(
            || {
                // Counted while the paces are held, so no two asks
                // are counted as the same.
                self.0.watched.send_modify(|asked| *asked += 1);
                *self.0.watched.borrow()
            },
            |(.., asked)| asked,
        );
        paced
            .watched
            .insert(machine.to_owned(), (hurried, now, asked));
        for (to, watched) in paced.waiting.values_mut() {
            *watched |= to == machine;
        }
        drop(paced);
        self.0.turned.notify_waiters();
    }

    /// Notes that a way to `machine` was dialled early for an ask of
    /// its turn there, so no ask has one dialled early again for
    /// [`WATCHED_FOR`] ([`Self::watch`]).
    pub fn hurried(&self, machine: &str) {
        let now = Instant::now();
        if let Some((hurried, ..)) = self.paced().watched.get_mut(machine) {
            *hurried = Some(now);
        }
    }

    /// Which of all the asks that may have a way dialled early the
    /// newest such at `machine` was, counted from one, where a
    /// window watches it now: none where none asked there within
    /// [`WATCHED_FOR`]. A way tells by it an ask at its own machine
    /// from one at another, and one that may hurry it from one
    /// after a way was dialled early.
    #[must_use]
    pub fn watched(&self, machine: &str) -> Option<u64> {
        let now = Instant::now();
        let (_, last, asked) = *self.paced().watched.get(machine)?;
        (now.duration_since(last) < WATCHED_FOR).then_some(asked)
    }

    /// How often a window's ask of its turn was one that may have a
    /// way dialled early ([`Self::watch`]), which whoever holds it
    /// is woken by.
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
    /// dropped: one a links file's read numbered `write` named,
    /// counted from one, or none.
    #[must_use]
    pub fn way(&self, write: u64) -> Way {
        self.paced().ways += 1;
        Way::kept(self.clone(), write)
    }

    /// The wait a way to `machine` has before it is dialled again,
    /// where it would wait `wait` undrawn: drawn evenly from half of
    /// `wait`, or from `least`, which every wait keeps, where that
    /// is more, up to `wait`. Where the node keeps more ways than
    /// one, the most it draws up to is no less than `least` and a
    /// window as wide as it takes every node that dials the machine
    /// to reach it [`FAR_STARTS_A_SECOND`] a second together: the
    /// node counts those as its own ways and one more, since each
    /// of the machines it dials is dialled by the others and by what
    /// made them. The window is laid on `least` and never on the
    /// half: laid there, as it was for one change of 9 December
    /// 2026, a node of 55 ways drew a wait of eight seconds up to
    /// 15.2 where it now draws it to 13.2, and one of sixteen to
    /// 19.2 where it now stops at sixteen. A machine a window watches is
    /// drawn no such window, the person's own seat going ahead of
    /// the sum. The whole of `wait` where the budget draws nothing.
    #[must_use]
    pub fn drawn(&self, machine: &str, least: Duration, wait: Duration) -> Duration {
        let Some(part) = &self.0.part else {
            return wait;
        };
        let kept = least.min(wait);
        let from = (wait / 2).max(kept);
        let ways = self.paced().ways;
        let window = if ways < 2 || self.watched(machine).is_some() {
            Duration::ZERO
        } else {
            let diallers = u32::try_from(ways).map_or(u32::MAX, |ways| ways.saturating_add(1));
            Duration::from_secs(1) * diallers / FAR_STARTS_A_SECOND
        };
        let most = wait.max(kept + window);
        from + most
            .saturating_sub(from)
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
    /// Whether no dial may start: as many are in flight as may be
    /// ([`IN_FLIGHT`]), or as many are out unheard ([`ALIVE_MOST`]).
    fn full(&self) -> bool {
        self.flying >= IN_FLIGHT || self.alive >= ALIVE_MOST
    }

    /// Whether the dial that asked as `asked` goes at `now`, which
    /// takes its turn where it does.
    fn goes(&mut self, asked: u64, now: Instant) -> Goes {
        let held = self.held(now, false);
        let Some((machine, watched)) = self.waiting.get(&asked) else {
            return Goes::Behind;
        };
        if self.full() {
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
        // A start kept for the node's own is taken ahead of the
        // pace turns asked moved on, by whichever of its dials is
        // first.
        self.owed.retain(|kept| *kept + STARTS_APART > now);
        let then = self.owed.front().copied().or(self.next);
        if let Some(then) = then.filter(|then| *then > now) {
            return Goes::At(then);
        }
        let Some((machine, _)) = self.waiting.remove(&asked) else {
            return Goes::Behind;
        };
        self.flying += 1;
        self.alive += 1;
        let kept = self.owed.pop_front().is_some();
        let next = now + STARTS_APART;
        self.next = Some(
            self.next
                .filter(|ahead| kept && *ahead > next)
                .unwrap_or(next),
        );
        (self.unheard.entry(machine.clone()).or_default()).push((now, false));
        self.next_to.insert(machine, now + STARTS_APART_TO_ONE);
        Goes::Now(now)
    }

    /// Keeps the next start for a dial of the node's own, where more
    /// of them wait on the pace alone as of `now` than have one kept
    /// and a dial may fly: asked ahead of each turn counted at the
    /// socket ([`Budget::counted`]), so every other start is the
    /// node's while its dials wait. A dial that starts to wait
    /// behind turns given already waits those out first
    /// ([`COUNTED_AHEAD_MOST`]). One kept and not taken half a
    /// second on is let go.
    fn keeps_a_start(&mut self, now: Instant) {
        self.owed.retain(|kept| *kept + STARTS_APART > now);
        if self.full() {
            return;
        }
        let held = self.held(now, false);
        let wait = (self.waiting.values())
            .filter(|(to, _)| !held.contains_key(to))
            .count();
        if self.owed.len() < wait {
            let kept = self.next.map_or(now, |next| next.max(now));
            self.owed.push_back(kept);
            self.next = Some(kept + STARTS_APART);
        }
    }

    /// The machines no dial may start at as of `now` for the dials
    /// of them that ended before their login ([`UNHEARD_MOST`]), each
    /// with when one may: as the oldest of them that are too many
    /// is [`UNHEARD_WITHIN`] past. For a turn `asked` at the socket,
    /// those too where as many turns asked as asks may fill are
    /// among them ([`ASKED_MOST`]).
    fn spent(&mut self, now: Instant, asked: bool) -> BTreeMap<String, Instant> {
        self.unheard.retain(|_, started| {
            started.retain(|(at, _)| now.saturating_duration_since(*at) < UNHEARD_WITHIN);
            !started.is_empty()
        });
        // When the oldest of `started` past `most` clears.
        let clears = |started: Vec<Instant>, most: usize| {
            let over = started.len().checked_sub(most);
            let oldest = over.and_then(|over| started.get(over));
            oldest.map(|oldest| *oldest + UNHEARD_WITHIN)
        };
        let mut spent = BTreeMap::new();
        for (machine, started) in &mut self.unheard {
            started.sort_unstable();
            let every = started.iter().map(|(at, _)| *at).collect();
            let turns = started.iter().filter(|(_, turn)| *turn && asked);
            let turns = turns.map(|(at, _)| *at).collect();
            let until = clears(every, UNHEARD_MOST).max(clears(turns, ASKED_MOST));
            if let Some(until) = until {
                spent.insert(machine.clone(), until);
            }
        }
        spent
    }

    /// The machines no dial may start at as of `now`, each with when
    /// one may: by the pace between two dials of one machine and by
    /// its dials that ended unheard ([`Self::spent`]), whichever is
    /// later; for a turn `asked` at the socket where that says.
    fn held(&mut self, now: Instant, asked: bool) -> BTreeMap<String, Instant> {
        self.next_to.retain(|_, next| *next > now);
        let mut held = self.spent(now, asked);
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

/// A dial begun, until it is dropped, as its link ends or it is
/// watched for its hello no longer: of which machine, when it
/// started, whether it reached its login, as a link seen to stand
/// or a stream answered, whether it gave its turn on already, and
/// how long it waited for its turn with how many starts in that
/// time given to turns asked at the socket.
#[derive(Debug)]
pub struct Flight {
    budget: Budget,
    machine: String,
    at: Instant,
    stood: bool,
    given: bool,
    waited: (Duration, usize),
}

impl Flight {
    /// How long the dial waited for its turn and how many starts in
    /// that time went to turns asked at the node's socket, where
    /// those were [`ASKED_SAID_FROM`] or more: none where fewer
    /// were, as where nothing asks or a window or two do.
    #[must_use]
    pub fn asked(&self) -> Option<(Duration, usize)> {
        Some(self.waited).filter(|(_, asked)| *asked >= ASKED_SAID_FROM)
    }

    /// Gives this dial's turn on to whichever waits, while the dial
    /// itself goes on: it is one in flight no longer
    /// ([`IN_FLIGHT`]), and still counts against its machine, and
    /// as one out unheard ([`ALIVE_MOST`]), until its link is seen
    /// to stand ([`Self::stands`]) or this is dropped. For a dial
    /// that has said nothing ([`super::refused::SILENT_WITHIN`]).
    pub fn gives_on(&mut self) {
        if std::mem::replace(&mut self.given, true) {
            return;
        }
        let mut paced = self.budget.paced();
        paced.flying = paced.flying.saturating_sub(1);
        drop(paced);
        self.budget.0.turned.notify_waiters();
    }

    /// Notes that what this dial reached answered and is no link,
    /// as a stream of bytes a node sends beside its links: its turn
    /// is given on ([`Self::gives_on`]), and it reached its login,
    /// so it counts against its machine no longer
    /// ([`UNHEARD_MOST`]), nor as one out unheard ([`ALIVE_MOST`]).
    /// Nobody that waits on a link to stand is told
    /// ([`Budget::stood`]), nor is one where this is said to stand
    /// after.
    pub fn answered(&mut self) {
        self.gives_on();
        self.heard();
    }

    /// Notes that the link this dial started was seen to stand, for
    /// whoever waits on one ([`Budget::stood`]): it reached its
    /// login, so it counts against its machine no longer
    /// ([`UNHEARD_MOST`]), nor as one out unheard ([`ALIVE_MOST`]).
    pub fn stands(&mut self) {
        if self.heard() {
            let now = Instant::now();
            self.budget.paced().lately.stands(&self.machine, now);
            self.budget.0.stood.send_modify(|stood| *stood += 1);
        }
    }

    /// Counts this dial as one that reached its login, where it
    /// wasn't yet, and says whether it wasn't.
    fn heard(&mut self) -> bool {
        if std::mem::replace(&mut self.stood, true) {
            return false;
        }
        let mut paced = self.budget.paced();
        paced.alive = paced.alive.saturating_sub(1);
        let own = (self.at, false);
        if let Some(started) = paced.unheard.get_mut(&self.machine)
            && let Some(this) = started.iter().position(|started| *started == own)
        {
            started.swap_remove(this);
        }
        drop(paced);
        self.budget.0.turned.notify_waiters();
        true
    }
}

impl Drop for Flight {
    fn drop(&mut self) {
        self.gives_on();
        if !self.stood {
            // Ended unheard: one out no longer.
            let mut paced = self.budget.paced();
            paced.alive = paced.alive.saturating_sub(1);
            drop(paced);
            self.budget.0.turned.notify_waiters();
        }
    }
}

#[cfg(test)]
mod answered;
#[cfg(test)]
mod started;
mod way;

pub use way::{NAMED_FOR, NAMED_MOST, Way};
