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
    /// Whether a line was said of any before.
    said: bool,
    /// Whether what is owed was asked before: each keep asks.
    asked: bool,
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
    ///
    /// The first line counts from no line before it, and one said
    /// where this was never asked before, as at a link's first keep
    /// or as a link ends before one, counts its frames from no keep:
    /// each says so by leaving the clause out.
    pub(super) fn owed(&mut self, other: &str) -> Option<String> {
        let waited = std::mem::take(&mut self.waited);
        let kept_before = std::mem::replace(&mut self.asked, true);
        let (most, id) = self.latest.take()?;
        let (count, soonest) = (std::mem::take(&mut self.count), self.soonest);
        let since_said = if std::mem::replace(&mut self.said, true) {
            ", since this was last said"
        } else {
            ""
        };
        let since_kept = if kept_before {
            " since the last keep"
        } else {
            ""
        };
        Some(format!(
            "kept here more than a minute after their sending{since_said}: \
             {count} of the messages {other} said, the soonest {} min after and the latest \
             {} min after, {}, with as many as {waited} frames it said waiting here unheard \
             at once{since_kept}",
            soonest / 60_000,
            most / 60_000,
            quoted(&id)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::Late;

    /// A clock a keep reads, in milliseconds: 8 December 2026.
    const NOW: i64 = 1_796_700_000_000;

    /// How each line of the messages kept late begins.
    const KEPT_LATE: &str = "kept here more than a minute after their sending";

    /// The id of a message sent `minutes` before [`NOW`], the `nth`.
    fn sent(minutes: i64, nth: usize) -> String {
        format!("{}-2AF2DH-1-{nth}", NOW - minutes * 60_000)
    }

    // A link's first line of the messages it kept late said they came
    // «since this was last said», of a line never said, and counted
    // the frames that waited «since the last keep» where it was said
    // at the link's first keep, or as the link ended before one.
    #[test]
    fn a_links_first_line_of_late_messages_names_no_line_or_keep_before_it() {
        let mut late = Late::default();
        late.waiting(4);
        late.kept(&sent(5, 0), NOW);
        let first = late.owed("kestrel").unwrap_or_default();
        assert!(
            first.starts_with(&format!("{KEPT_LATE}: 1 of the messages kestrel said")),
            "nothing was said before the first line: {first:?}"
        );
        assert!(
            first.ends_with("as many as 4 frames it said waiting here unheard at once"),
            "and no keep was before it: {first:?}"
        );

        late.waiting(2);
        late.kept(&sent(7, 1), NOW);
        late.kept(&sent(9, 2), NOW);
        let second = late.owed("kestrel").unwrap_or_default();
        assert!(
            second.starts_with(&format!(
                "{KEPT_LATE}, since this was last said: 2 of the messages kestrel said"
            )),
            "a line after the first counts from it: {second:?}"
        );
        assert!(
            second.ends_with(
                "as many as 2 frames it said waiting here unheard at once since the last keep"
            ),
            "and its frames from the keep before: {second:?}"
        );
    }

    // Each keep asks what is owed, whether or not any was kept late,
    // so a first line said at a later keep has a keep before it.
    #[test]
    fn a_first_line_said_at_a_later_keep_counts_its_frames_from_the_keep_before() {
        let mut late = Late::default();
        late.waiting(7);
        assert_eq!(late.owed("kestrel"), None, "none kept late, none said");
        late.waiting(3);
        late.kept(&sent(5, 0), NOW);
        let first = late.owed("kestrel").unwrap_or_default();
        assert!(
            first.starts_with(&format!("{KEPT_LATE}: 1 of the messages kestrel said")),
            "no line was said before the first: {first:?}"
        );
        assert!(
            first.ends_with(
                "as many as 3 frames it said waiting here unheard at once since the last keep"
            ),
            "its frames are those that waited since the keep before: {first:?}"
        );
    }
}
