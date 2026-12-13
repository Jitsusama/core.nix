//! A want's ride through its machine's redial: for how long a session on
//! a machine marked out of reach keeps its row's standing, judged as the
//! shell's list judges it (Waiting.js's ridesOut and riddenFrom), whose
//! cases these tests carry.

use std::time::Duration;

use serde_json::Value;

use crate::session::Session;

/// How long a want keeps its row's standing once its machine is marked out
/// of reach, in milliseconds, as the shell's list keeps it (Waiting.js's
/// `REDIAL_MS`, which says why a minute): a link made again marks every
/// session on its machine for the 7 to 12.5 s a redial took on 2026-12-12.
pub const REDIAL_MS: i64 = 60_000;

/// How long before this run of its node first saw a machine gone its mark
/// may be dated for the ride to count from that sight, in milliseconds, as
/// the shell keeps it (Waiting.js's `UNSEEN_MS`, which says why three
/// minutes): a node that starts dates the mark of a machine no link
/// carries from when it was last linked, which a link says each minute.
pub const UNSEEN_MS: i64 = 180_000;

impl Session<'_> {
    /// The instant its ride is counted from, in milliseconds since 1970:
    /// the node's sight of its machine gone, `presence.unreachableSeen`,
    /// where that is later than the node's mark by less than `UNSEEN_MS`,
    /// and otherwise the mark, `presence.unreachableSince`; none where the
    /// node says no mark.
    fn ridden_from(self) -> Option<i64> {
        let presence = self.presence()?;
        let since = presence.get("unreachableSince")?.as_i64()?;
        let seen = presence.get("unreachableSeen").and_then(Value::as_i64);
        let later = |seen: &i64| *seen > since && seen.saturating_sub(since) < UNSEEN_MS;
        Some(seen.filter(later).unwrap_or(since))
    }

    /// Whether its want rides out its machine's redial at `now_ms`, as the
    /// shell judges it (Waiting.js's ridesOut): its machine out of reach
    /// for less than a minute from then (`REDIAL_MS`), counted from the
    /// node's mark or its sight of the machine gone (`ridden_from`). One
    /// counted from no instant, or from a minute or more ahead of the
    /// clock, rides nothing; one ahead by less rides to a minute past it,
    /// so none holds a row for two minutes.
    pub fn rides(self, now_ms: i64) -> bool {
        !self.reachable()
            && self
                .ridden_from()
                .is_some_and(|from| now_ms.saturating_sub(from).abs() < REDIAL_MS)
    }

    /// How long from `now_ms` until its ride ends, so its row is made again
    /// then though nothing else moved; none where it rides nothing.
    pub fn rides_for(self, now_ms: i64) -> Option<Duration> {
        let left = self
            .ridden_from()?
            .saturating_add(REDIAL_MS)
            .saturating_sub(now_ms);
        self.rides(now_ms)
            .then(|| Duration::from_millis(u64::try_from(left).unwrap_or(0)))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    const MARKED: i64 = 1_796_000_000_000;

    /// A session on a machine out of reach, whose presence is `presence`.
    fn lost(presence: &Value) -> Value {
        json!({"state": "unreachable", "here": false, "presence": presence})
    }

    /// Whether one marked `ago` ms before its node saw its machine gone, at
    /// `MARKED`, rides `on` ms after that sight, and for how long more.
    fn ridden(ago: i64, on: i64) -> (bool, Option<Duration>) {
        let record = lost(&json!({"unreachableSince": MARKED - ago, "unreachableSeen": MARKED}));
        let session = Session(&record);
        (session.rides(MARKED + on), session.rides_for(MARKED + on))
    }

    #[test]
    fn a_mark_dated_before_its_nodes_sight_of_the_machine_gone_rides_from_the_sight() {
        let left = |ms: u64| Some(Duration::from_millis(ms));
        // A node that starts dates its mark from when the machine was last
        // linked, here 55 s before: counted from the mark, the ride would
        // be 5 s long, and it is a minute from the node's sight.
        assert_eq!(ridden(55_000, 1_000), (true, left(59_000)));
        assert_eq!(ridden(55_000, 59_999), (true, left(1)));
        assert_eq!(ridden(55_000, 60_000), (false, None), "its minute over");
        assert_eq!(ridden(179_999, 30_000), (true, left(30_000)));
        assert_eq!(ridden(1, 30_000), (true, left(30_000)));
    }

    #[test]
    fn one_unlinked_three_minutes_before_the_sight_rides_from_its_mark() {
        assert_eq!(ridden(180_000, 1_000), (false, None));
        assert_eq!(ridden(86_400_000, 1_000), (false, None));
    }

    #[test]
    fn a_sight_no_later_than_the_mark_or_no_number_leaves_the_mark() {
        let left = |ms: u64| Some(Duration::from_millis(ms));
        assert_eq!(ridden(0, 59_000), (true, left(1_000)), "the two alike");
        assert_eq!(
            ridden(-5_000, 62_000),
            (true, left(3_000)),
            "a mark after the sight is counted from the mark"
        );
        for (presence, why) in [
            (
                json!({"unreachableSince": MARKED - 30_000, "unreachableSeen": "soon"}),
                "a sight that is no number",
            ),
            (
                json!({"unreachableSince": MARKED - 30_000}),
                "no sight said",
            ),
        ] {
            let record = lost(&presence);
            let session = Session(&record);
            assert!(
                session.rides(MARKED + 29_000),
                "{why}: riding from its mark"
            );
            assert!(
                !session.rides(MARKED + 31_000),
                "{why}: a minute from its mark"
            );
        }
        let unmarked = lost(&json!({"unreachableSeen": MARKED}));
        assert_eq!(
            Session(&unmarked).rides_for(MARKED + 1_000),
            None,
            "a sight with no mark rides nothing"
        );
        let mut reached = lost(&json!({"unreachableSince": MARKED, "unreachableSeen": MARKED}));
        reached["state"] = json!("idle");
        assert!(!Session(&reached).rides(MARKED + 1_000), "one in reach");
    }
}
