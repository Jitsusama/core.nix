//! One reading through a gateway: what GitHub says of each change
//! wanted by its own unit, as the lines sense-reader takes.
//!
//! A change still open costs four reads, the change, its reviews, its
//! checks and its review threads, and more only where its reviews or
//! threads run past a page; one that has ended costs the first alone.
//! A gateway has no one read for a repository's open changes with
//! their checks, so a repository's unit is refused here, in this
//! program's words, and is read only where GitHub is asked directly.
//!
//! A few changes are asked after at once, each by its reads in turn,
//! and the reading keeps to the time it is given as the direct asking
//! does (asking.rs): no change is begun with too little of it to go,
//! and no read waits past it. Once the gateway can't be asked, nothing
//! more is asked in the reading and each change still unasked is
//! refused, so a gateway that is down costs one wait a change under
//! way and not one a change. A read beside the change that fails
//! leaves unsaid what it would have said, and the rest is said.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use sense_reader::unit::Unit;
use serde_json::Value;

use super::node::{Beside, Threads, ended, node};
use super::{PAGE, Pull, Read, Refused, THREADS};
use crate::asked::Asked;
use crate::asking::OUT_OF_TIME;
use crate::change::Change;
use crate::query::EACH;
use crate::read::{Reading, UNASKED};

/// How many changes are asked after at once: enough that a few dozen
/// are read inside the reading's time, and few enough that a room is
/// never many callers to the gateway.
pub const AT_ONCE: usize = 4;

/// The longest one read is waited for, where the reading has that long
/// to go: several times what the slowest of the four takes.
pub const LONGEST_READ: Duration = Duration::from_secs(20);

/// The most pages of a change's reviews that are read. A change with
/// more says nothing of its review.
const MOST_REVIEW_PAGES: u64 = 3;

/// How a repository's unit is refused.
pub const NO_REPOSITORY: &str = "a repository's changes aren't read through a tool gateway";

/// How a change GitHub says isn't there is refused, as the direct
/// asking refuses one.
const GONE: &str = "not there, or not readable here";

/// How long a reading has, and the least a change is begun with.
#[derive(Debug, Clone, Copy)]
pub struct Time {
    began: Instant,
    whole: Duration,
    least: Duration,
}

impl Time {
    /// `whole` from now, with no change begun with under `least` of it
    /// to go.
    #[must_use]
    pub fn new(whole: Duration, least: Duration) -> Self {
        Self {
            began: Instant::now(),
            whole,
            least,
        }
    }

    /// How long is left.
    fn left(&self) -> Duration {
        self.whole.saturating_sub(self.began.elapsed())
    }
}

/// What asks the gateway one read of a change, waiting no longer than
/// the time it is given.
pub type Ask<'a> = dyn Fn(&Pull, &Read, Duration) -> Result<Value, Refused> + Sync + 'a;

/// What was learnt of one change.
enum Said {
    Change(Change),
    Refused(String),
    Unasked,
}

/// One reading's asking, shared by the changes asked after at once.
struct Asking<'a> {
    ask: &'a Ask<'a>,
    time: Time,
    /// Why the gateway can't be asked, once it can't.
    stopped: Mutex<Option<String>>,
}

impl Asking<'_> {
    fn stopped(&self) -> bool {
        self.stopped.lock().is_ok_and(|why| why.is_some())
    }

    /// Keeps `why` as why nothing more is asked, where nothing has
    /// said why yet.
    fn stop(&self, why: &str) {
        if let Ok(mut stopped) = self.stopped.lock() {
            stopped.get_or_insert_with(|| why.to_owned());
        }
    }

    /// The answer to `read` of `pull`, or why there is none. A gateway
    /// that can't be asked is asked nothing more.
    fn read(&self, pull: &Pull, read: &Read) -> Result<Value, Refused> {
        let left = self.time.left();
        if self.stopped() || left.is_zero() {
            return Err(Refused::Unasked(OUT_OF_TIME.to_owned()));
        }
        let answer = (self.ask)(pull, read, left.min(LONGEST_READ));
        if let Err(Refused::Unasked(why)) = &answer {
            self.stop(why);
        }
        answer
    }

    /// What GitHub says of `pull`.
    fn change(&self, pull: &Pull) -> Said {
        if self.stopped() {
            return Said::Unasked;
        }
        if self.time.left() < self.time.least {
            self.stop(OUT_OF_TIME);
            return Said::Unasked;
        }
        let change = match self.read(pull, &Read::Change) {
            Ok(change) => change,
            Err(Refused::Gone) => return Said::Refused(GONE.to_owned()),
            Err(Refused::Unread(why)) => return Said::Refused(why),
            Err(Refused::Unasked(_)) => return Said::Unasked,
        };
        let beside = if ended(&change) {
            Beside::default()
        } else {
            Beside {
                reviews: self.reviews(pull),
                checks: self.read(pull, &Read::Checks).ok(),
                threads: self.threads(pull),
            }
        };
        Change::read(&node(&change, &beside))
            .filter(|change| change.number == pull.number)
            .map_or_else(
                || Said::Refused("GitHub said nothing of it".to_owned()),
                Said::Change,
            )
    }

    /// Every review of `pull`, oldest first, or none where a page
    /// wasn't answered or there are more pages than are read.
    fn reviews(&self, pull: &Pull) -> Option<Vec<Value>> {
        let mut all = Vec::new();
        for page in 1..=MOST_REVIEW_PAGES {
            let Value::Array(reviews) = self.read(pull, &Read::Reviews(page)).ok()? else {
                return None;
            };
            let full = u64::try_from(reviews.len()).is_ok_and(|read| read >= PAGE);
            all.extend(reviews);
            if !full {
                return Some(all);
            }
        }
        None
    }

    /// The review threads of `pull`, or none where a page wasn't
    /// answered. Where there are more than a direct asking reads, the
    /// rest are left unread, and the reading of the change says
    /// nothing of them, as it does there.
    fn threads(&self, pull: &Pull) -> Option<Threads> {
        let mut threads = Threads::default();
        let mut after = None;
        let pages = u64::try_from(EACH).ok()?.div_ceil(THREADS);
        for _ in 0..pages {
            let page = self.read(pull, &Read::Threads(after.take())).ok()?;
            threads.all = page["api_total_count"].as_u64()?;
            for thread in page["threads"].as_array()? {
                threads.resolved.push(thread["is_resolved"].as_bool()?);
            }
            if page["page_info"]["has_next_page"] != true {
                break;
            }
            after = Some(page["page_info"]["next_after"].as_str()?.to_owned());
        }
        Some(threads)
    }
}

/// Reads `wanted` by asking a gateway with `ask`, inside `time`.
pub fn read(wanted: Vec<Unit>, ask: &Ask<'_>, time: Time) -> Reading {
    let mut reading = Reading::default();
    let mut asking = Vec::new();
    let wanted: BTreeSet<Unit> = wanted.into_iter().collect();
    for unit in wanted {
        match Asked::of(&unit) {
            Ok(Asked::Change(repository, number)) => asking.push((
                unit,
                Pull {
                    owner: repository.owner,
                    name: repository.name,
                    number,
                },
            )),
            Ok(Asked::Open(_)) => reading.refuses(&unit, NO_REPOSITORY),
            Err(why) => reading.refuses(&unit, why),
        }
    }
    let shared = Asking {
        ask,
        time,
        stopped: Mutex::new(None),
    };
    let next = AtomicUsize::new(0);
    let said: Vec<Mutex<Option<Said>>> = asking.iter().map(|_| Mutex::new(None)).collect();
    thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(asking.len()) {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::SeqCst);
                    let (Some((_, pull)), Some(kept)) = (asking.get(at), said.get(at)) else {
                        break;
                    };
                    let learnt = shared.change(pull);
                    if let Ok(mut kept) = kept.lock() {
                        *kept = Some(learnt);
                    }
                }
            });
        }
    });
    for ((unit, _), said) in asking.iter().zip(said) {
        match said.into_inner().ok().flatten() {
            Some(Said::Change(change)) => {
                reading.answered += 1;
                reading.holds(unit, &change);
            }
            Some(Said::Refused(why)) => reading.refuses(unit, &why),
            Some(Said::Unasked) | None => reading.refuses(unit, UNASKED),
        }
    }
    reading.unasked = shared.stopped.into_inner().ok().flatten();
    reading
}
