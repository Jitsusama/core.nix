//! What a link's log says of the messages it kept long after they
//! were sent.
//!
//! A message's id says when it was sent. An end that keeps one over
//! [`LATE_PAST`] after that counts it, and the count is said with the
//! link's next keep and as the link ends, with the soonest and the
//! latest of them and the most frames the other end said that waited
//! here unheard at once. On 7 December 2026 words one machine wrote to another
//! went unseen there for 45 minutes while their link stood, and no
//! log at the hearing end said a word of it.
//!
//! The line says a message came late, never why. One held back at
//! the other end until a session here could use it comes late by
//! design, as does each a new link catches this end up with, and
//! each a worker's link says again behind its sayer's presence
//! ([`super::ahead`]), which this end let go the first time. The
//! time in an id is its writer's, by its machine's clock: a clock
//! behind this one's reads as lateness, one ahead hides it, and a
//! writer may say any time, so the line is evidence of ends that
//! tell the time and no more. Frames waiting here unheard are this
//! end's own doing.

use std::time::Duration;

use crate::declared::quoted;
use crate::store::folders::sent_at;

/// How long after a message was sent an end that keeps it counts it
/// as kept late.
pub(super) const LATE_PAST: Duration = Duration::from_secs(60);

/// The messages one link kept late since its log last said so.
#[derive(Debug, Default)]
pub(super) struct Late {
    /// How many.
    count: u64,
    /// The least any was late by, in milliseconds.
    soonest: i64,
    /// The most any was late by, in milliseconds, and which that was.
    latest: Option<(i64, String)>,
    /// The most frames the other end said that waited here unheard at
    /// once, since the link's last keep.
    waited: usize,
}

impl Late {
    /// Notes that `frames` the other end said wait here unheard now,
    /// as the link's loop turns.
    pub(super) fn waiting(&mut self, frames: usize) {
        self.waited = self.waited.max(frames);
    }

    /// Counts the message `id`, which this end kept at `now`, where
    /// its id says it was sent over [`LATE_PAST`] before; one whose id
    /// says no time, or a time to come, is not counted, nor one it
    /// says was sent further back than a link reaches
    /// ([`super::REACH`]). An end that tells the time sends such a
    /// line seldom, as one whose file changed again once its link
    /// forgot the id; none is counted here.
    pub(super) fn kept(&mut self, id: &str, now: i64) {
        let Some(late) = sent_at(id).map(|at| now.saturating_sub(at)) else {
            return;
        };
        let past = |span: Duration| i64::try_from(span.as_millis()).unwrap_or(i64::MAX);
        if late <= past(LATE_PAST) || late > past(super::REACH) {
            return;
        }
        self.soonest = if self.count == 0 {
            late
        } else {
            self.soonest.min(late)
        };
        self.count += 1;
        if self.latest.as_ref().is_none_or(|(most, _)| late > *most) {
            self.latest = Some((late, id.to_owned()));
        }
    }

    /// What the log says of those counted since it last said so, of
    /// the link with `other`, and then none is counted: nothing where
    /// none was. The most frames that waited here unheard is counted
    /// anew from here, whether or not a line is said: a backlog that
    /// drained before a late message came is none of that message's.
    pub(super) fn owed(&mut self, other: &str) -> Option<String> {
        let waited = std::mem::take(&mut self.waited);
        let (most, id) = self.latest.take()?;
        let (count, soonest) = (std::mem::take(&mut self.count), self.soonest);
        Some(format!(
            "kept here more than a minute after their sending, since this was last said: \
             {count} of the messages {other} said, the soonest {} min after and the latest \
             {} min after, {}, with as many as {waited} frames it said waiting here unheard \
             at once since the last keep",
            soonest / 60_000,
            most / 60_000,
            quoted(&id)
        ))
    }
}
