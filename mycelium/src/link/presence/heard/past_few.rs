//! The few lines of one kind a link's log says whole of the other
//! end's sessions in a while, and the count of those past them.
//!
//! A line said once a session of a link is still a line for every
//! session the other end tells of as its link opens, and a node
//! that starts beside the store it kept hears each of them over
//! each of its links. So the first [`WHOLE_MOST`] of a kind in
//! [`SAID_EVERY`] are said whole, each with its session, and those
//! past them are counted, with the first and the last of them. The
//! time is counted from the first said whole and starts over with
//! the first said after it is up. The count is said by the clock
//! once that time is up ([`PastFew::owed`]), which a link asks at
//! each keep and before the next such line, or as the link ends
//! ([`PastFew::left`]), so none goes uncounted. A few a link is
//! still many where every link of a node hears some, so each line
//! this lets through of a word let go as of a session the node
//! holds is said with the other links of its node
//! ([`crate::link::said_together`]).

use crate::link::id_said;
use std::time::Duration;
use tokio::time::Instant;

/// How long the lines said whole are counted over.
pub(in crate::link) const SAID_EVERY: Duration = Duration::from_secs(600);

/// How many lines of one kind a link says whole in [`SAID_EVERY`]:
/// enough to show what is refused and whose it is, and few enough
/// that a link whose opening names a hundred sessions says five
/// lines of them.
pub(in crate::link) const WHOLE_MOST: u64 = 4;

/// How a count of those unsaid ends: past how many lines in how long.
pub(in crate::link) fn past() -> String {
    format!(
        "kept from the log past {WHOLE_MOST} such lines in {} minutes",
        SAID_EVERY.as_secs() / 60
    )
}

/// The sessions whose line went unsaid: how many, and the first and
/// the last of them as a line of the log says an id.
#[derive(Debug)]
pub(in crate::link) struct Unsaid {
    /// How many went unsaid.
    pub(in crate::link) many: u64,
    /// The first of them and the last, the same where it is one.
    pub(in crate::link) span: String,
}

/// What one link's log said lately of one kind of line, each of a
/// session.
#[derive(Debug, Default)]
pub(in crate::link) struct PastFew {
    /// When the first of the lines said whole lately was said.
    since: Option<Instant>,
    /// How many were said whole since.
    whole: u64,
    /// How many went unsaid and are yet to be counted in the log.
    unsaid: u64,
    /// The first session whose line went unsaid, as a line says it.
    first: String,
    /// The last such session.
    last: String,
}

impl PastFew {
    /// Whether a line of `session` is said whole at `now`: where
    /// fewer than [`WHOLE_MOST`] were within [`SAID_EVERY`], and
    /// otherwise it is counted.
    pub(in crate::link) fn whole(&mut self, session: &str, now: Instant) -> bool {
        if !self.lately(now) {
            (self.since, self.whole) = (Some(now), 0);
        }
        if self.whole < WHOLE_MOST {
            self.whole += 1;
            return true;
        }
        if self.unsaid == 0 {
            self.first = id_said(session);
        }
        self.last = id_said(session);
        self.unsaid += 1;
        false
    }

    /// Those that went unsaid, where [`SAID_EVERY`] is up at `now`
    /// since the first of the lines said whole. Nothing where none
    /// went unsaid or that time isn't up.
    pub(in crate::link) fn owed(&mut self, now: Instant) -> Option<Unsaid> {
        if self.lately(now) {
            return None;
        }
        self.left()
    }

    /// Those that went unsaid and no line counted yet, as a link
    /// that ends asks, and nothing where there is none.
    pub(in crate::link) fn left(&mut self) -> Option<Unsaid> {
        let many = std::mem::take(&mut self.unsaid);
        (many > 0).then(|| Unsaid {
            many,
            span: format!("from {} to {}", self.first, self.last),
        })
    }

    /// Whether the time the lines said whole are counted over still
    /// runs at `now`.
    fn lately(&self, now: Instant) -> bool {
        (self.since).is_some_and(|since| now.saturating_duration_since(since) < SAID_EVERY)
    }
}
