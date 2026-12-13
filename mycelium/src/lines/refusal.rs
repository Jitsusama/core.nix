//! The bound on the lines a node's log says of asks it refuses. Such
//! a line is said as its asker is answered, and an asker may ask as
//! often as it likes, so without a bound one asker fills the journal.
//! A kind of line is said sixty times in the hour from its first. The
//! sixtieth is followed by a line that says at most one a minute is
//! said until that hour ends: past sixty, a line of the kind is still
//! said whole once sixty seconds have passed since the last one said,
//! and the others go unsaid, so one asker's sixty leave another's
//! refusal its reason in the log. The first said once the hour has
//! ended follows one that says how many went unsaid. Each kind counts
//! apart, so a kind asked without end takes no line from another.
//! The count is the process's, so a node started anew says sixty
//! more; the hour is of the time its machine ran, so one that slept
//! slows them for longer than the minute it said; and how many went
//! unsaid is said only when a line of that kind is next said. An ask
//! is answered its refusal whether or not a line says so.

use std::io::{self, Write};
use std::time::{Duration, SystemTime};

use tokio::time::Instant;

/// How long a kind's count runs from its first line.
const HOUR: Duration = Duration::from_secs(3600);

/// A kind of line the log says of an ask refused, each counted apart
/// from the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalLine {
    /// Of a run refused.
    Run,
    /// Of a sprout a session in a hold asked, which started nothing.
    SproutedNothing,
    /// Of a sprout refused at a worker socket before its asker's hold
    /// is read.
    AtWorker,
    /// Of a sprout refused at the node's own socket before any start
    /// of it is asked.
    AtNode,
}

impl RefusalLine {
    /// How many lines of one kind are said in the hour from its first
    /// before a line waits on the one said before it.
    pub const MOST_AN_HOUR: u32 = 60;

    /// How long after the last line said of a kind its next is said,
    /// once [`Self::MOST_AN_HOUR`] were said in the hour.
    pub const THEN_ONE_EVERY: Duration = Duration::from_secs(60);

    /// The words that name this kind: what the two lines of its count
    /// open with, and each line of it but a sprout's that started
    /// nothing, which holds them after its asker's address.
    #[must_use]
    pub const fn opening(self) -> &'static str {
        match self {
            Self::Run => "a run is refused",
            Self::SproutedNothing => "sprouted nothing",
            Self::AtWorker => "a sprout is refused at a worker socket",
            Self::AtNode => "a sprout is refused at the node's socket",
        }
    }

    /// Which of the counts is this kind's.
    const fn nth(self) -> usize {
        match self {
            Self::Run => 0,
            Self::SproutedNothing => 1,
            Self::AtWorker => 2,
            Self::AtNode => 3,
        }
    }

    /// Says `line`, a line of this kind, in the node's log, where
    /// fewer than [`Self::MOST_AN_HOUR`] of its kind were said in the hour
    /// from the first or [`Self::THEN_ONE_EVERY`] has passed since the
    /// last, and with it what is said of the count.
    pub fn say(self, line: &str) {
        // The log's own writer loses a line rather than fail.
        let _ = self.bounded(line, |line| {
            super::say(line);
            Ok(())
        });
    }

    /// Says as [`Self::say`] does a line that opens as this kind does
    /// and goes on with `why`.
    pub fn say_why(self, why: &str) {
        self.say(&format!("{}: {why}", self.opening()));
    }

    /// Writes `line` to `log` as [`Self::say`] says it, each line
    /// escaped as the log's lines are.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell(self, line: &str, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
        self.bounded(line, |line| {
            writeln!(log, "{}", crate::declared::controls_escaped(line))
        })
    }

    /// Has `write` write each line the log is told as `line` asks to
    /// be said now, in order. The counts are held until the last is
    /// written, so no other thread's line of this kind lands between
    /// a line and what is said of its count.
    fn bounded(self, line: &str, mut write: impl FnMut(&str) -> io::Result<()>) -> io::Result<()> {
        let now = (Instant::now(), SystemTime::now());
        counted(|counts| {
            let lines = counts[self.nth()].lines(self.opening(), line, now);
            lines.iter().try_for_each(|line| write(line))
        })
    }
}

/// One kind's count through the hour from its first line.
#[derive(Clone, Copy)]
struct Count {
    /// When its first line was said.
    began: Instant,
    /// How many lines of it were said since.
    said: u32,
    /// When its last line was said.
    last: Instant,
    /// Once the most were said, the time the last of them was said at
    /// and the time its hour ends at, each as the machine's clock
    /// read then.
    stopped: Option<(SystemTime, SystemTime)>,
    /// How many went unsaid since.
    unsaid: u64,
}

/// A kind's count, where a line of it was said within the hour.
#[derive(Clone, Copy)]
struct Counted(Option<Count>);

impl Counted {
    /// What the log is told as `line`, of the kind named by `opening`,
    /// asks to be said at `now`, read on the clock an hour is counted
    /// by and on the machine's: how many went unsaid in an hour that
    /// has ended, then the line where fewer than the most were said
    /// in this one or the last was said long enough before, then
    /// that at most one a minute is said where it is the last of the
    /// most.
    fn lines(
        &mut self,
        opening: &str,
        line: &str,
        (now, at): (Instant, SystemTime),
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let ended = |count: &mut Count| now.duration_since(count.began) >= HOUR;
        if let Some(count) = self.0.take_if(ended) {
            lines.extend(count.unsaid_said(opening));
        }
        let count = self.0.get_or_insert(Count {
            began: now,
            said: 0,
            last: now,
            stopped: None,
            unsaid: 0,
        });
        let slowed = count.said >= RefusalLine::MOST_AN_HOUR;
        if slowed && now.duration_since(count.last) < RefusalLine::THEN_ONE_EVERY {
            count.unsaid += 1;
            return lines;
        }
        count.said += 1;
        count.last = now;
        lines.push(line.to_owned());
        if count.said == RefusalLine::MOST_AN_HOUR {
            let until = at + HOUR.saturating_sub(now.duration_since(count.began));
            count.stopped = Some((at, until));
            lines.push(format!(
                "{opening}: at most one such line a minute is said until {}, {} having been \
                 said in the hour from the first; each ask is still answered its refusal",
                minute(until),
                RefusalLine::MOST_AN_HOUR
            ));
        }
        lines
    }
}

impl Count {
    /// The line that says how many lines went unsaid in this hour,
    /// from when to when, where any did.
    fn unsaid_said(self, opening: &str) -> Option<String> {
        let (from, until) = self.stopped.filter(|_| self.unsaid > 0)?;
        let lines = if self.unsaid == 1 { "line" } else { "lines" };
        Some(format!(
            "{opening}: {} such {lines} went unsaid from {} to {}; each was answered to its asker \
             and is in no log",
            self.unsaid,
            minute(from),
            minute(until)
        ))
    }
}

/// `at` as a line says a time: its hour and minute in UTC, the whole
/// minute at or after it.
fn minute(at: SystemTime) -> String {
    let since = at.duration_since(SystemTime::UNIX_EPOCH);
    let minutes = since
        .unwrap_or_default()
        .as_nanos()
        .div_ceil(60_000_000_000);
    format!("{:02}:{:02}Z", minutes / 60 % 24, minutes % 60)
}

/// How many kinds there are, each with a count.
const KINDS: usize = 4;

/// Each kind's count, none said yet.
const NONE_SAID: [Counted; KINDS] = [Counted(None); KINDS];

/// Has `read` read and change each kind's count, the process's own.
#[cfg(not(test))]
fn counted<T>(read: impl FnOnce(&mut [Counted; KINDS]) -> T) -> T {
    static COUNTS: std::sync::Mutex<[Counted; KINDS]> = std::sync::Mutex::new(NONE_SAID);
    read(
        &mut COUNTS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

/// As a process's, kept by a test's thread for itself, as it keeps
/// its lines, so no test spends what another counts on.
#[cfg(test)]
fn counted<T>(read: impl FnOnce(&mut [Counted; KINDS]) -> T) -> T {
    thread_local! {
        static COUNTS: std::cell::RefCell<[Counted; KINDS]> =
            const { std::cell::RefCell::new(NONE_SAID) };
    }
    COUNTS.with_borrow_mut(read)
}
