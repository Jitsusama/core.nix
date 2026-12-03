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

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex as Held, PoisonError, Weak};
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
/// the most it holds back.
const HELD_AT_MOST: Duration = Duration::from_secs(60);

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
    held: AtomicU64,
    held_ms: AtomicU64,
}

impl Line {
    /// The line read where `watched` says, not yet read full.
    #[must_use]
    pub fn new(watched: SentCount) -> Line {
        Line {
            watched,
            full: watch::channel(false).0,
            next: Held::new(Instant::now()),
            held: AtomicU64::new(0),
            held_ms: AtomicU64::new(0),
        }
    }

    /// Waits, while the line is full, for `bytes` of an agent's to have
    /// their turn under `HELD_TO`, going at once when it has room again.
    pub async fn yields(&self, bytes: usize) {
        let mut full = self.full.subscribe();
        if !*full.borrow_and_update() {
            return;
        }
        let now = Instant::now();
        // The turn is booked no later than `HELD_AT_MOST` from now, so the
        // turns after it are counted from where it really goes, and a line
        // full for long holds each send that long at most, not all of them.
        let turn = {
            let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
            let turn = (*next).max(now).min(now + HELD_AT_MOST);
            *next = turn + Duration::from_nanos(nanos_held_to(bytes));
            turn
        };
        if turn <= now {
            return;
        }
        self.held.fetch_add(1, Ordering::Relaxed);
        tokio::select! {
            () = tokio::time::sleep_until(turn.into()) => {}
            _ = full.wait_for(|full| !*full) => {}
        }
        let waited = u64::try_from(now.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.held_ms.fetch_add(waited, Ordering::Relaxed);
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
        if !full && *over >= READINGS_TO_TURN {
            *self.next.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
            self.full.send_replace(true);
            eprintln!(
                "model-relay: the line is full, {} Mbit/s going up, so agents' sends are held to \
                 {} Mbit/s while it is",
                megabits(rate),
                megabits(HELD_TO)
            );
        } else if full && *under >= READINGS_TO_TURN {
            self.full.send_replace(false);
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
