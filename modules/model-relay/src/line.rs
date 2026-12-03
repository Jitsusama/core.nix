//! The uplink beneath the relay, and the agents' sends yielding to it
//! while it's full, so a call from a window the person types to, a video
//! call, or anyone else in the house still gets up the line.
//!
//! The relay can't see the line from its own sends: on 2 December its
//! model calls were 62% of what the house sent, and the rest, copies and
//! tunnels outside the VPN, filled it as often as the agents did. So it
//! reads the card's own count of bytes sent, everything the machine sends
//! the house's router, and only while that's near the line's limit are
//! agents' sends paced to a ceiling. Below it nothing waits, so this is no
//! queue standing in front of every request, and a request the person
//! waits on never waits at all.

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex as Held, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use tokio::sync::watch;

/// How fast the card sends, in bits a second, for the line to count as
/// full. The house's line went up at 11.5 to 12.6 Mbit/s in the router's
/// own fifteen quiet-hour tests, and 10.4 at a busy hour, so this is near
/// all of it.
const FULL_AT: u64 = 9_500_000;
/// How fast agents' sends may go up together while the line is full, in
/// bits a second: about a third of it, which on 2 December was about what
/// they sent on average, so they keep their share and no more.
const HELD_TO: u64 = 4_000_000;
/// How many readings in a row past `FULL_AT` it takes to count the line
/// full, or under it to count it as having room, so one burst isn't a
/// change.
const READINGS_TO_TURN: u32 = 3;
/// What the card is found by: the route every address not named otherwise
/// takes, in the kernel's table of routes.
const ROUTES: &str = "/proc/net/route";
/// Where the kernel keeps each card's counts, in a folder named for it.
const CARDS: &str = "/sys/class/net";
/// A card's count of bytes sent, in its folder.
const SENT: &str = "statistics/tx_bytes";
/// The longest an agent's send waits on its turn: a wait past it goes
/// anyway, so a line full for long holds no turn for minutes, and at the
/// agents' rate of 2 December about a minute's worth of their sends is
/// the most it holds back. It's well inside the prompt cache's hour, so a
/// held send never loses its cached prefix. Past it the agents' sends go
/// up as they come, a minute late, rather than wait on a ceiling a line
/// full for that long would hold them to for ever.
pub const HELD_AT_MOST: Duration = Duration::from_secs(60);

/// Where it reads how much the machine has sent.
#[derive(Clone, Debug)]
pub enum SentCount {
    /// The card the default route leaves by, found again at each reading,
    /// so a move from Wi-Fi to a cable is followed.
    Card,
    /// A file holding a count of bytes, as the card's does, for a test.
    Count(PathBuf),
}

impl fmt::Display for SentCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SentCount::Card => write!(f, "the card the default route leaves by"),
            SentCount::Count(path) => write!(f, "{}", path.display()),
        }
    }
}

/// The line, as last read, and when agents' next send may go up while
/// it's full.
pub struct Line {
    watched: SentCount,
    full: watch::Sender<bool>,
    next: Held<Instant>,
    held_at_most: Duration,
    /// Since when each send still waiting on its turn has waited, by a
    /// number of its own, so the line having room again counts what they
    /// waited before they wake, and none is counted twice.
    waiting: Held<HashMap<u64, Instant>>,
    numbered: AtomicU64,
    held: AtomicU64,
    held_ms: AtomicU64,
    /// Set once the relay leaves, stopped or handed over, after which no
    /// send waits, since the time it has left is for the answers in hand.
    leaving: AtomicBool,
}

impl Line {
    /// The line read where `watched` says, not yet read full, holding no
    /// send past `held_at_most`.
    #[must_use]
    pub fn new(watched: SentCount, held_at_most: Duration) -> Line {
        Line {
            watched,
            full: watch::channel(false).0,
            next: Held::new(Instant::now()),
            held_at_most,
            waiting: Held::new(HashMap::new()),
            numbered: AtomicU64::new(0),
            held: AtomicU64::new(0),
            held_ms: AtomicU64::new(0),
            leaving: AtomicBool::new(false),
        }
    }

    /// Lets every send waiting on its turn go, and has none wait from now
    /// on, as the relay leaves.
    pub fn lets_go(&self) {
        self.leaving.store(true, Ordering::SeqCst);
        self.full.send_replace(false);
    }

    /// Waits, while the line is full, for `bytes` of an agent's to have
    /// their turn under `HELD_TO`, going at once when it has room again.
    pub async fn yields(&self, bytes: usize) {
        let mut full = self.full.subscribe();
        if !*full.borrow_and_update() || self.leaving.load(Ordering::SeqCst) {
            return;
        }
        let now = Instant::now();
        let takes = Duration::from_nanos(nanos_held_to(bytes));
        // The turn is booked no later than `held_at_most` from now, so the
        // turns after it are counted from where it really goes, and a line
        // full for long holds each send that long at most, not all of them.
        let turn = {
            let mut next = held(&self.next);
            let turn = (*next).max(now).min(now + self.held_at_most);
            *next = turn + takes;
            turn
        };
        if turn <= now {
            return;
        }
        self.held.fetch_add(1, Ordering::Relaxed);
        let _waits = Waits::on(self, now, turn, takes);
        tokio::select! {
            () = tokio::time::sleep_until(turn.into()) => {}
            _ = full.wait_for(|full| !*full) => {}
        }
    }

    /// How many bytes the machine has sent, as last counted.
    fn sent(&self) -> Option<u64> {
        let path = match &self.watched {
            SentCount::Card => card()?,
            SentCount::Count(path) => path.clone(),
        };
        // A count that can't be read is said by the watch, which then
        // takes the line as having room rather than guess it full.
        std::fs::read_to_string(path).ok()?.trim().parse().ok()
    }

    /// Takes a reading of `rate` bits a second, and says when it turns
    /// the line full or gives it room again.
    fn read(&self, rate: u64, over: &mut u32, under: &mut u32) {
        let full = *self.full.borrow();
        if rate >= FULL_AT {
            *over += 1;
            *under = 0;
        } else {
            *under += 1;
            *over = 0;
        }
        if !full && *over >= READINGS_TO_TURN && !self.leaving.load(Ordering::SeqCst) {
            *held(&self.next) = Instant::now();
            self.full.send_replace(true);
            eprintln!(
                "model-relay: the line is full, {} Mbit/s going up, so agents' sends are held to \
                 {} Mbit/s while it is",
                megabits(rate),
                megabits(HELD_TO)
            );
        } else if full && *under >= READINGS_TO_TURN {
            self.full.send_replace(false);
            // Those it lets go are counted as it does, before they wake, so
            // what they waited is said with this spell, not the next.
            let now = Instant::now();
            let waited: u64 = held(&self.waiting)
                .drain()
                .map(|(_, since)| millis(now.duration_since(since)))
                .sum();
            self.held_ms.fetch_add(waited, Ordering::Relaxed);
            eprintln!(
                "model-relay: the line has room again, {} Mbit/s going up; {} of agents' sends \
                 were held, {:.1} s in all",
                megabits(rate),
                self.held.swap(0, Ordering::Relaxed),
                Duration::from_millis(self.held_ms.swap(0, Ordering::Relaxed)).as_secs_f64()
            );
        }
    }
}

/// Reads `line` every `every` for as long as anything holds it, so agents'
/// sends yield while it's full.
pub async fn watch_the_line(line: Weak<Line>, every: Duration) {
    let mut last: Option<(u64, Instant)> = None;
    let (mut over, mut under) = (0, 0);
    let mut said_unread = false;
    loop {
        tokio::time::sleep(every).await;
        let Some(line) = line.upgrade() else { return };
        let Some(sent) = line.sent() else {
            if !said_unread {
                eprintln!(
                    "model-relay: can't read how much the machine sends, so agents' sends don't \
                     yield to the line until it can"
                );
                said_unread = true;
            }
            last = None;
            line.read(0, &mut over, &mut under);
            continue;
        };
        said_unread = false;
        let now = Instant::now();
        if let Some((before, at)) = last {
            let rate = per_second(sent.saturating_sub(before), now.duration_since(at));
            line.read(rate, &mut over, &mut under);
        }
        last = Some((sent, now));
    }
}

/// A send waiting on its turn, counted as it stops waiting, however it
/// does: its turn come, the line with room, or pi giving up on it.
struct Waits<'a> {
    line: &'a Line,
    number: u64,
    turn: Instant,
    takes: Duration,
}

impl<'a> Waits<'a> {
    /// A send on `line` waiting from `since` for its `turn`, booked as
    /// taking `takes` of the ceiling.
    fn on(line: &'a Line, since: Instant, turn: Instant, takes: Duration) -> Waits<'a> {
        let number = line.numbered.fetch_add(1, Ordering::Relaxed);
        held(&line.waiting).insert(number, since);
        Waits {
            line,
            number,
            turn,
            takes,
        }
    }
}

impl Drop for Waits<'_> {
    fn drop(&mut self) {
        let now = Instant::now();
        // Gone already when the line having room counted it.
        if let Some(since) = held(&self.line.waiting).remove(&self.number) {
            let waited = millis(now.duration_since(since));
            self.line.held_ms.fetch_add(waited, Ordering::Relaxed);
        }
        // A send that stops waiting before its turn, pi having given up on
        // it, gives its share of the ceiling back, so a send booked after
        // this doesn't wait on bytes that never go. Those booked already
        // keep their turns, which only come sooner by the line having room.
        if now < self.turn {
            let mut next = held(&self.line.next);
            *next = next.checked_sub(self.takes).unwrap_or(now).max(now);
        }
    }
}

/// What `lock` holds, poisoned or not, since nothing it holds is left half
/// changed by a panic.
fn held<T>(lock: &Held<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `over` in whole milliseconds.
fn millis(over: Duration) -> u64 {
    u64::try_from(over.as_millis()).unwrap_or(u64::MAX)
}

/// The bits a second `bytes` sent over `over` make.
fn per_second(bytes: u64, over: Duration) -> u64 {
    let micros = over.as_micros().max(1);
    u64::try_from(u128::from(bytes) * 8 * 1_000_000 / micros).unwrap_or(u64::MAX)
}

/// How many nanoseconds `bytes` take at `HELD_TO`.
fn nanos_held_to(bytes: usize) -> u64 {
    let bits = u128::try_from(bytes).unwrap_or(u128::MAX).saturating_mul(8);
    u64::try_from(bits.saturating_mul(1_000_000_000) / u128::from(HELD_TO)).unwrap_or(u64::MAX)
}

/// `rate` bits a second, said in megabits to a tenth.
fn megabits(rate: u64) -> String {
    format!("{}.{}", rate / 1_000_000, (rate / 100_000) % 10)
}

/// Where the count of bytes sent by the card the default route leaves by
/// is, the one with the lowest metric where there are several.
fn card() -> Option<PathBuf> {
    // No table of routes is no card to read, which the watch says.
    let routes = std::fs::read_to_string(ROUTES).ok()?;
    let card = routes
        .lines()
        .skip(1)
        .filter_map(|route| {
            let fields: Vec<&str> = route.split_whitespace().collect();
            let default = fields.get(1) == Some(&"00000000") && fields.get(7) == Some(&"00000000");
            let metric: u64 = fields.get(6)?.parse().ok()?;
            default.then(|| (metric, fields[0]))
        })
        .min()?
        .1;
    // A name from the kernel's table names a card, never a path.
    (!card.contains('/')).then(|| Path::new(CARDS).join(card).join(SENT))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    use super::{FULL_AT, Line, READINGS_TO_TURN, SentCount, held};

    /// The most a send waits in these tests, far past anything they wait
    /// on, so a send still waiting is one nothing let go.
    const HELD_AT_MOST: Duration = Duration::from_secs(10);
    /// What takes a second of the ceiling's turn.
    const A_SECONDS_WORTH: usize = 500_000;
    /// How often a test lets what it spawned run, at most, before taking
    /// it as waiting: each turn a waiter gets moves it one await on.
    const TURNS: usize = 10;

    /// A line read full, its count never read, as the watch isn't started.
    fn full_line() -> Arc<Line> {
        let line = Arc::new(Line::new(
            SentCount::Count(PathBuf::from("unread")),
            HELD_AT_MOST,
        ));
        let (mut over, mut under) = (0, 0);
        for _ in 0..READINGS_TO_TURN {
            line.read(FULL_AT, &mut over, &mut under);
        }
        line
    }

    /// Reads `line` as having room again.
    fn read_with_room(line: &Line) {
        let (mut over, mut under) = (0, 0);
        for _ in 0..READINGS_TO_TURN {
            line.read(0, &mut over, &mut under);
        }
    }

    /// Lets what was spawned run until `done` or `TURNS` pass.
    async fn let_run(done: impl Fn() -> bool) {
        for _ in 0..TURNS {
            if done() {
                return;
            }
            tokio::task::yield_now().await;
        }
    }

    /// A send pi gave up on while it waited gives its share of the ceiling
    /// back, so the next send's turn isn't booked behind bytes that never
    /// went up.
    #[tokio::test(flavor = "current_thread")]
    async fn a_send_given_up_on_gives_its_turn_back() {
        let line = full_line();
        let began = Instant::now();
        line.yields(A_SECONDS_WORTH).await;
        let waiting = Arc::clone(&line);
        let given_up = tokio::spawn(async move { waiting.yields(10 * A_SECONDS_WORTH).await });
        let_run(|| held(&line.waiting).len() == 1).await;
        let booked = *held(&line.next);

        given_up.abort();
        let_run(|| held(&line.waiting).is_empty()).await;

        let next = *held(&line.next);
        assert!(
            booked >= began + HELD_AT_MOST,
            "the send given up on was never booked: the next turn was {:?} on",
            booked.duration_since(began)
        );
        assert!(
            next < began + Duration::from_secs(2),
            "a send given up on kept its turn: the next was {:?} on, not a second",
            next.duration_since(began)
        );
    }

    /// The relay leaving lets every send waiting on the line go at once,
    /// and holds none after, so a stop's drain is spent on answers.
    #[tokio::test(flavor = "current_thread")]
    async fn leaving_lets_the_waiting_go_and_holds_none_after() {
        let line = full_line();
        line.yields(A_SECONDS_WORTH).await;
        let waiting = Arc::clone(&line);
        let behind = tokio::spawn(async move { waiting.yields(A_SECONDS_WORTH).await });
        let_run(|| held(&line.waiting).len() == 1).await;
        let held_back = !behind.is_finished();

        line.lets_go();
        let_run(|| behind.is_finished()).await;
        let let_go = behind.is_finished();
        let (mut over, mut under) = (0, 0);
        for _ in 0..READINGS_TO_TURN {
            line.read(FULL_AT, &mut over, &mut under);
        }
        let after = Arc::clone(&line);
        let later = tokio::spawn(async move { after.yields(A_SECONDS_WORTH).await });
        let_run(|| later.is_finished()).await;

        assert!(held_back, "the send behind the first didn't wait its turn");
        assert!(
            let_go,
            "a send waiting on the line wasn't let go as the relay left"
        );
        assert!(
            later.is_finished() && !*line.full.borrow(),
            "a send asked as the relay left was held, or the line read full again"
        );
    }

    /// What the sends a line having room lets go waited is counted as it
    /// does, with the spell they waited in, and not again as they wake.
    #[tokio::test(flavor = "current_thread")]
    async fn sends_let_go_are_counted_with_their_spell() {
        let line = full_line();
        line.yields(A_SECONDS_WORTH).await;
        let waiting = Arc::clone(&line);
        let waiter = tokio::spawn(async move { waiting.yields(A_SECONDS_WORTH).await });
        let_run(|| held(&line.waiting).len() == 1).await;

        read_with_room(&line);
        let counted_as_it_had_room = held(&line.waiting).is_empty();
        let_run(|| waiter.is_finished()).await;

        assert!(
            counted_as_it_had_room,
            "a send let go wasn't counted as the line had room, so its wait lands in the next \
             spell"
        );
        assert!(
            waiter.is_finished(),
            "a send wasn't let go as the line had room"
        );
        assert_eq!(
            line.held.load(Ordering::Relaxed),
            0,
            "the spell's held sends weren't said as it ended"
        );
    }
}
