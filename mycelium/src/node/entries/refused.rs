//! The asks for a session's entries a worker socket refused,
//! counted for the node's log by the hold that asked alone.
//!
//! A session names what it likes, so a line for each ask refused
//! would be its asker's to fill the log by, and a line naming the
//! session asked for would write there a name its asker made up.
//! So the log names the hold and counts: one line of a hold, then
//! nothing of it for a minute ([`SAID_AGAIN`]) while its refused
//! asks are counted, and that count beside its next line. A hold
//! that asks no more has its count said once its minute is over,
//! as the next ask of any hold is refused.
//!
//! A session can begin holds, so a pace kept by the hold alone is
//! bounded only by how many holds there are. No more than
//! [`LINES_MOST`] lines are said within a minute over all holds,
//! and no more than [`REMEMBERED_MOST`] holds are remembered. An
//! ask whose line would be one more, and a count let go while no
//! line may be said, are summed, asks and holds, and said in one
//! line as soon as a line may be said again. A hold pushed out of
//! the memory and remembered anew before that line is counted
//! twice among its holds.
//!
//! A hold is remembered by its id, so only one whose id is in an
//! id's shape ([`crate::hold::is_an_id`]) is counted, which holds
//! every line and the whole memory to a length: of an ask in a
//! hold of any other id the log says nothing.
//!
//! Nothing here keeps a clock of its own: a count that stands
//! when no ask is refused after it is said by nothing until one
//! is.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long the log says nothing more of a hold once it has said
/// a line of it, and the time within which [`LINES_MOST`] lines
/// are said.
const SAID_AGAIN: Duration = Duration::from_secs(60);

/// The most holds whose refused asks are remembered at once.
const REMEMBERED_MOST: usize = 64;

/// The most lines said within [`SAID_AGAIN`], over all holds.
const LINES_MOST: usize = 16;

/// The most bytes the id of a hold that is counted runs to
/// ([`crate::hold::is_an_id`]).
const ID_MOST: usize = 64;

/// What is remembered of one hold's refused asks.
struct Hold {
    /// Its id.
    id: String,
    /// When its minute began: as the log last said a line of it,
    /// or as an ask of its was summed while no line could be said.
    since: Instant,
    /// How many of its asks were refused since, of which the log
    /// has said nothing.
    unsaid: u64,
    /// Whether the sum counts it among its holds.
    summed: bool,
}

/// The lines said of late, and what no line could be said of.
#[derive(Default)]
struct Pace {
    /// When each line of the last minute was said, oldest first.
    said: VecDeque<Instant>,
    /// The asks summed, and how many holds they were made in.
    summed: (u64, u64),
}

impl Pace {
    /// Whether one more line may be said at `now`, which is then
    /// counted as said.
    fn says(&mut self, now: Instant) -> bool {
        let may = self.said.len() < LINES_MOST;
        if may {
            self.said.push_back(now);
        }
        may
    }

    /// Sums `asks` more refused in the hold `one`, which the sum
    /// counts among its holds once.
    fn sum(&mut self, one: &mut Hold, asks: u64) {
        self.summed.0 += asks;
        if !one.summed {
            one.summed = true;
            self.summed.1 += 1;
        }
    }

    /// Lets go of what `one` has unsaid: in a line of its own
    /// among `lines` where one may be said at `now`, and in the
    /// sum where none may.
    fn let_go(&mut self, one: &mut Hold, now: Instant, lines: &mut Vec<String>) {
        let unsaid = std::mem::take(&mut one.unsaid);
        if unsaid == 0 {
            return;
        }
        if self.says(now) {
            lines.push(let_go(&one.id, unsaid));
        } else {
            self.sum(one, unsaid);
        }
    }
}

/// What the log says of an ask refused in `hold` as its minute
/// begins, `more` of its having been refused since its last line.
fn refused(hold: &str, more: u64) -> String {
    let asked = format!("an ask for a session's entries made in {hold} was refused");
    if more == 0 {
        asked
    } else {
        format!("{asked}, and {more} more since the log last said so")
    }
}

/// What the log says of the `asks` refused in `hold` since its
/// last line, as a hold that asks no more is let go.
fn let_go(hold: &str, asks: u64) -> String {
    let (asks, were) = if asks == 1 {
        ("1 ask".to_owned(), "was")
    } else {
        (format!("{asks} asks"), "were")
    };
    format!(
        "{asks} for a session's entries made in {hold} {were} refused since the log last said so"
    )
}

/// What the log says of the `asks` refused in `holds` holds that
/// no line of their own could be said of.
fn summed((asks, holds): (u64, u64)) -> String {
    let (asks, were) = if asks == 1 {
        ("1 more ask".to_owned(), "was")
    } else {
        (format!("{asks} more asks"), "were")
    };
    let holds = if holds == 1 {
        "1 hold".to_owned()
    } else {
        format!("{holds} holds")
    };
    format!(
        "{asks} for a session's entries, made in {holds}, {were} refused since the log last \
         said so"
    )
}

/// The holds remembered, and the pace their lines are said at.
#[derive(Default)]
struct Counted {
    /// Each hold remembered, [`REMEMBERED_MOST`] at the most.
    holds: Vec<Hold>,
    /// What was said of late and what waits in the sum.
    pace: Pace,
}

impl Counted {
    /// Counts an ask refused in `hold` at `now`, and answers the
    /// lines the log is due: the sum, where one waits and a line
    /// may be said; the count of each other hold whose minute is
    /// over, the one said longest ago first; and this ask's own
    /// line where its hold's minute is over or it has none yet,
    /// its count said beside it. A hold remembered past
    /// [`REMEMBERED_MOST`] pushes out the one whose minute began first,
    /// whose count is let go as one whose minute is over is.
    fn refused(&mut self, hold: &str, now: Instant) -> Vec<String> {
        let over = |since: Instant| now.saturating_duration_since(since) >= SAID_AGAIN;
        let pace = &mut self.pace;
        pace.said.retain(|at| !over(*at));
        let mut lines = Vec::new();
        if pace.summed.0 > 0 && pace.says(now) {
            lines.push(summed(std::mem::take(&mut pace.summed)));
            self.holds.iter_mut().for_each(|one| one.summed = false);
        }
        self.holds.sort_by_key(|one| one.since);
        self.holds.retain_mut(|one| {
            if one.id == hold || !over(one.since) {
                return true;
            }
            pace.let_go(one, now, &mut lines);
            // One the sum counts stays until the sum is said, so
            // it is counted among its holds once.
            one.summed
        });
        let at = self.holds.iter().position(|one| one.id == hold);
        let mut one = match at.map(|at| self.holds.remove(at)) {
            Some(mut one) if !over(one.since) => {
                one.unsaid += 1;
                self.holds.push(one);
                return lines;
            }
            Some(one) => one,
            None => Hold {
                id: hold.to_owned(),
                since: now,
                unsaid: 0,
                summed: false,
            },
        };
        one.since = now;
        if pace.says(now) {
            lines.push(refused(hold, std::mem::take(&mut one.unsaid)));
        } else {
            pace.sum(&mut one, 1);
        }
        if self.holds.len() == REMEMBERED_MOST {
            let mut out = self.holds.remove(0);
            pace.let_go(&mut out, now, &mut lines);
        }
        self.holds.push(one);
        lines
    }
}

// What RETRIES.md says the whole memory costs at the most: each
// hold and its id, each line's instant, and what holds them.
const _: () = assert!(
    REMEMBERED_MOST * (size_of::<Hold>() + ID_MOST)
        + LINES_MOST * size_of::<Instant>()
        + size_of::<Refused>()
        + size_of::<Mutex<Counted>>()
        + 2 * size_of::<usize>()
        <= 8192,
    "wanted the memory of refused asks within 8,192 bytes in all"
);

/// The refused asks for a session's entries one node counts for
/// its log. A copy counts into the same memory: each connection's
/// copy of the node's state shares the one.
#[derive(Clone, Default)]
pub(in crate::node) struct Refused(Arc<Mutex<Counted>>);

impl Refused {
    /// Counts an ask refused in `hold` now and says on the node's
    /// log each line that is due ([`Self::counted`]).
    pub(in crate::node) fn count(&self, hold: &str) {
        for line in self.counted(hold, Instant::now()) {
            said!("{line}");
        }
    }

    /// Counts an ask refused in `hold` at `now` and answers the
    /// lines the log is due, in the order they are said: none,
    /// and nothing counted, of a hold whose id is in no id's shape.
    pub(in crate::node) fn counted(&self, hold: &str, now: Instant) -> Vec<String> {
        if !crate::hold::is_an_id(hold) {
            return Vec::new();
        }
        let mut counted = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        counted.refused(hold, now)
    }
}
