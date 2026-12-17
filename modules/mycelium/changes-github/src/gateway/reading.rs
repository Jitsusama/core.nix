//! One reading through a gateway: what GitHub says of each change
//! wanted by its own unit, as the lines sense-reader takes.
//!
//! A change still open costs four reads, the change, its reviews, its
//! checks and its review threads, and more only where its reviews,
//! checks or threads run past a page; one that has ended costs the
//! first alone.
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
//! way and not one a change. A read that fails by itself, as one the
//! gateway answers an error to or answers too slowly, is that change's
//! alone, and the others are still asked after; a few slow ones stop
//! the reading, as a gateway that hangs would cost each change its
//! longest wait. Which change is asked after first turns with each
//! reading, so where there are more than its time reads, each has its
//! turn. A read beside the change that fails, or is answered in no
//! shape read here, leaves unsaid what it would have said, says why
//! on a line of the program's errors, and the rest is said.
//!
//! Nothing is remembered between readings, so each open change costs
//! its four reads every reading: a reading a minute is 240 of the
//! gateway's calls an hour for each, against whatever GitHub allows
//! the one the gateway asks as. A machine with many open changes
//! wanted this way reads them less often, by its reader's own pace.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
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
/// are read inside the reading's time, and few enough that a machine
/// is never many callers to the gateway.
pub const AT_ONCE: usize = 4;

/// The longest one read is waited for, where the reading has that long
/// to go: several times what the slowest of the four takes.
pub const LONGEST_READ: Duration = Duration::from_secs(20);

/// The most pages of a change's reviews that are read. A change with
/// more says nothing of its review.
const MOST_REVIEW_PAGES: u64 = 3;

/// The most pages of a change's checks that are read. A change with
/// more says the sum of them and counts none.
const MOST_CHECK_PAGES: u64 = 3;

/// How many reads may go unanswered in their time before nothing more
/// is asked: one for each change asked after at once, so a gateway that
/// hangs costs the reading one longest wait.
const MOST_SLOW: u64 = 4;

/// How a read the gateway didn't answer in its time is refused.
pub const SLOW: &str = "the tool gateway didn't answer in time";

/// Why nothing more is asked once [`MOST_SLOW`] reads went unanswered.
pub const HANGS: &str = "the tool gateway isn't answering in time";

/// How a read is refused that the reading's own end cut short, or left
/// no time for.
pub const RAN_OUT: &str = "the reading's time ran out before the tool gateway answered";

/// How a repository's unit is refused.
pub const NO_REPOSITORY: &str = "a repository's changes aren't read through a tool gateway";

/// How a change GitHub says isn't there is refused, as the direct
/// asking refuses one.
const GONE: &str = "not there, or not readable here";

/// Why a read beside the change says nothing where it was answered and
/// the answer isn't one this program reads.
pub const NO_SHAPE: &str = "answered in no shape read here";

/// Why a change's reviews say nothing past the pages read of them.
pub const MANY_REVIEWS: &str = "there are more of them than are read";

/// Why what was read beside a change is left out of its line.
pub const LEFT_OUT: &str = "what was answered is not all of them, or is of another head";

/// The turn a reading begun `since` the epoch has: the minute, the
/// least there is between two readings, so each reading begins a
/// change on from the last one's.
#[must_use]
pub fn turn(since: Duration) -> usize {
    usize::try_from(since.as_secs() / 60).unwrap_or_default()
}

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
    /// How many reads went unanswered in their time.
    slow: AtomicU64,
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

    /// The answer to `read` of `pull`, or why there is none, which is
    /// never that it was slow: a read the reading's end cut short is
    /// refused as that, and one given its longest wait as slow. A
    /// gateway that can't be asked is asked nothing more.
    fn read(&self, pull: &Pull, read: &Read) -> Result<Value, Refused> {
        if self.stopped() {
            return Err(Refused::Unasked(String::new()));
        }
        let left = self.time.left();
        if left.is_zero() {
            return Err(Refused::Unread(RAN_OUT.to_owned()));
        }
        let within = left.min(LONGEST_READ);
        match (self.ask)(pull, read, within) {
            Err(Refused::Unasked(why)) => {
                self.stop(&why);
                Err(Refused::Unasked(why))
            }
            Err(Refused::Slow) if within < LONGEST_READ => Err(Refused::Unread(RAN_OUT.to_owned())),
            Err(Refused::Slow) => {
                if self.slow.fetch_add(1, Ordering::SeqCst) + 1 >= MOST_SLOW {
                    self.stop(HANGS);
                }
                Err(Refused::Unread(SLOW.to_owned()))
            }
            answer => answer,
        }
    }

    /// The answer to `read` of `pull`, one of those beside the change
    /// itself, saying `what` it reads, or none. Why one read failed is
    /// said on a line of the program's errors, since the change's own
    /// line then only leaves it out; a gateway that can't be asked is
    /// said once, by how the reading ends.
    fn beside(&self, pull: &Pull, read: &Read, what: &str) -> Option<Value> {
        let why = match self.read(pull, read) {
            Ok(answer) => return Some(answer),
            Err(Refused::Unasked(_) | Refused::Slow) => return None,
            Err(Refused::Gone) => GONE.to_owned(),
            Err(Refused::Unread(why)) => why,
        };
        unread(pull, what, &why)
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
            Err(Refused::Unasked(_) | Refused::Slow) => return Said::Unasked,
        };
        let beside = if ended(&change) {
            Beside::default()
        } else {
            Beside {
                reviews: self.reviews(pull),
                checks: self.checks(pull),
                threads: self.threads(pull),
            }
        };
        let Some(said) =
            Change::read(&node(&change, &beside)).filter(|change| change.number == pull.number)
        else {
            return Said::Refused("GitHub said nothing of it".to_owned());
        };
        // What was read and is on no line is said too, or a field that
        // stops moving would look like one that stands.
        for (read, field, what) in [
            (beside.reviews.is_some(), "review", "reviews"),
            (beside.checks.is_some(), "checks", "checks"),
            (beside.threads.is_some(), "threads", "review threads"),
        ] {
            if read && !said.fields.contains_key(field) {
                unread::<()>(pull, what, LEFT_OUT);
            }
        }
        Said::Change(said)
    }

    /// Every review of `pull`, oldest first, or none where a page
    /// wasn't answered or there are more pages than are read.
    fn reviews(&self, pull: &Pull) -> Option<Vec<Value>> {
        let mut all = Vec::new();
        for page in 1..=MOST_REVIEW_PAGES {
            let Value::Array(reviews) = self.beside(pull, &Read::Reviews(page), "reviews")? else {
                return unread(pull, "reviews", NO_SHAPE);
            };
            let full = u64::try_from(reviews.len()).is_ok_and(|read| read >= PAGE);
            all.extend(reviews);
            if !full {
                return Some(all);
            }
        }
        unread(pull, "reviews", MANY_REVIEWS)
    }

    /// The checks of the head of `pull` as the gateway's tool answers
    /// its first page, holding the checks of each page read and the
    /// last one's word of whether there are more, or none where a page
    /// wasn't answered or the pages are of two heads.
    fn checks(&self, pull: &Pull) -> Option<Value> {
        let mut all = self.beside(pull, &Read::Checks(1), "checks")?;
        for page in 2..=MOST_CHECK_PAGES {
            if all["pagination"]["has_more"] != true {
                break;
            }
            let more = self.beside(pull, &Read::Checks(page), "checks")?;
            if more["head_sha"] != all["head_sha"] {
                return unread(pull, "checks", LEFT_OUT);
            }
            let (Some(read), Some(kept)) =
                (more["checks"].as_array(), all["checks"].as_array_mut())
            else {
                return unread(pull, "checks", NO_SHAPE);
            };
            kept.extend(read.iter().cloned());
            all["pagination"] = more["pagination"].clone();
        }
        Some(all)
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
            let page = self.beside(pull, &Read::Threads(after.take()), "review threads")?;
            let resolved = page["threads"].as_array().and_then(|threads| {
                threads
                    .iter()
                    .map(|thread| thread["is_resolved"].as_bool())
                    .collect::<Option<Vec<bool>>>()
            });
            let (Some(all), Some(resolved)) = (page["api_total_count"].as_u64(), resolved) else {
                return unread(pull, "review threads", NO_SHAPE);
            };
            threads.all = all;
            threads.resolved.extend(resolved);
            if page["page_info"]["has_next_page"] != true {
                break;
            }
            let Some(mark) = page["page_info"]["next_after"].as_str() else {
                return unread(pull, "review threads", NO_SHAPE);
            };
            after = Some(mark.to_owned());
        }
        Some(threads)
    }
}

/// Says on a line of the program's errors that `what` of `pull` went
/// unread and `why`, and gives the nothing that was read of it.
fn unread<Of>(pull: &Pull, what: &str, why: &str) -> Option<Of> {
    let Pull {
        owner,
        name,
        number,
    } = pull;
    eprintln!("changes-github: {owner}/{name}#{number}: its {what} went unread: {why}");
    None
}

/// Reads `wanted` by asking a gateway with `ask`, inside `time`. The
/// changes are asked after in their units' order from the one `turn`
/// counts to, so a caller that counts its readings gives each change
/// its turn at being first; their lines keep their units' order.
pub fn read(wanted: Vec<Unit>, ask: &Ask<'_>, time: Time, turn: usize) -> Reading {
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
        slow: AtomicU64::new(0),
    };
    let next = AtomicUsize::new(0);
    let said: Vec<Mutex<Option<Said>>> = asking.iter().map(|_| Mutex::new(None)).collect();
    thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(asking.len()) {
            scope.spawn(|| {
                loop {
                    let asked = next.fetch_add(1, Ordering::SeqCst);
                    if asked >= asking.len() {
                        break;
                    }
                    let at = asked.wrapping_add(turn % asking.len()) % asking.len();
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
