//! The rates a node's links share files at as its log says them, and
//! the line a pace says as the rate that applies changes with the
//! person coming or going.
//!
//! A pace said its rates as a file of settings was taken and never
//! again, so the log of a machine whose shares went slowly held
//! nothing of which rate they went at, or when that changed: a move
//! of a session's files took longer than its bytes at the person's
//! rate need, and whether the person was taken as there throughout
//! could only be worked out from how long it took. So the send that
//! finds the person gone or back says so, with the rate from then.
//!
//! A way of asking after the person that answers now one thing and
//! now the other would say a line a second. [`SAID_MOST`] lines are
//! said in any [`SAID_WITHIN`]: a person who steps out and comes
//! back twice in that time is said each way each time, and a change
//! past those goes unsaid and is counted. The next line says the
//! count, so what the log holds is never taken as every change. A
//! change left unsaid is said by the first send after that time has
//! passed where the person is still not as the last line said, and
//! that line counts it, so it reads as one that comes late: the
//! log's last word is wrong for no longer than [`SAID_WITHIN`]
//! while files go. While none goes nothing is said, and nothing is
//! paced either.

use std::collections::VecDeque;
use std::fmt;
use std::time::Duration;

use crate::link::share_pace::Rates;

/// The rates as a node says them of its links' shares, after "go".
impl fmt::Display for Rates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "at most {} bytes a minute while the person is at the machine and ",
            self.here
        )?;
        match self.away {
            Some(away) => write!(f, "{away} bytes a minute while away"),
            None => f.write_str("unpaced while away"),
        }
    }
}

/// How many lines a pace says of the person coming or going within
/// [`SAID_WITHIN`]: out and back, twice over.
const SAID_MOST: usize = 4;

/// The time [`SAID_MOST`] such lines are said in, which is how far
/// apart the pace's other lines that may repeat are held: 384 lines
/// a day at the most, of a way of asking that never settles.
const SAID_WITHIN: Duration = Duration::from_secs(15 * 60);

/// What a pace has said of the person coming and going.
#[derive(Debug)]
pub(in crate::link) struct RateSaid {
    /// Whether the person was there as the last send was counted.
    here: bool,
    /// Whether they were as the last line said, or as a pace takes
    /// them when it begins where none was said.
    said_here: bool,
    /// When each line still inside [`SAID_WITHIN`] was said, since
    /// the pace began, the oldest first.
    said: VecDeque<Duration>,
    /// How many changes went unsaid since the last line.
    unsaid: u64,
}

impl Default for RateSaid {
    /// A pace takes the person as there until first told.
    fn default() -> Self {
        Self {
            here: true,
            said_here: true,
            said: VecDeque::new(),
            unsaid: 0,
        }
    }
}

impl RateSaid {
    /// The line a send counted at `now`, since the pace began, has
    /// said, the person being there as `here` says and shares going
    /// at `rate` bytes a minute from then, unpaced where none: one
    /// where the send found the person other than the send before
    /// did, or other than the last line said with a change unsaid
    /// since, and fewer than [`SAID_MOST`] lines were said in the
    /// last [`SAID_WITHIN`]. None otherwise, which counts a change
    /// it leaves unsaid.
    pub(in crate::link) fn says(
        &mut self,
        here: bool,
        rate: Option<u64>,
        now: Duration,
    ) -> Option<String> {
        let changed = std::mem::replace(&mut self.here, here) != here;
        while (self.said.front()).is_some_and(|said| now.saturating_sub(*said) >= SAID_WITHIN) {
            self.said.pop_front();
        }
        let late = !changed && self.unsaid > 0 && here != self.said_here;
        if self.said.len() >= SAID_MOST || !(changed || late) {
            self.unsaid += u64::from(changed);
            return None;
        }
        let taken_as = if here { "at the machine" } else { "away" };
        let goes = rate.map_or_else(
            || "unpaced".to_owned(),
            |rate| format!("at most {rate} bytes a minute"),
        );
        let unsaid = match std::mem::take(&mut self.unsaid) {
            0 => String::new(),
            1 => "; 1 change went unsaid since this was last said".to_owned(),
            many => format!("; {many} changes went unsaid since this was last said"),
        };
        self.said.push_back(now);
        self.said_here = here;
        Some(format!(
            "the person is taken as {taken_as}, so shares over this node's links now go \
             {goes}{unsaid}"
        ))
    }
}
