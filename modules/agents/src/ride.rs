//! A want's ride through its machine's redial: for how long a session on
//! a machine marked out of reach keeps its row's standing, judged as the
//! shell's list judges it (Rides.js's ridesOut and riddenFrom), whose
//! cases these tests carry; and when each session elsewhere was last
//! heard in reach, which the ride is judged by.

use std::collections::HashMap;
use std::hash::BuildHasher;
use std::time::Duration;

use serde_json::Value;

use crate::session::Session;

/// How long a want keeps its row's standing once its machine is marked out
/// of reach, in milliseconds, as the shell's list keeps it (Rides.js's
/// `REDIAL_MS`, which says why a minute): a link made again marks every
/// session on its machine for the 7 to 12.5 s a redial took on 2026-12-12.
pub const REDIAL_MS: i64 = 60_000;

/// How long before this run of its node first saw a machine gone its mark
/// may be dated for the ride to count from that sight, in milliseconds, as
/// the shell keeps it (Rides.js's `UNSEEN_MS`, which says why three
/// minutes): a node that starts dates the mark of a machine no link
/// carries from when it was last linked, which a link says each minute.
pub const UNSEEN_MS: i64 = 180_000;

/// When each session elsewhere was last heard in reach, by address, in
/// milliseconds since 1970: `now_ms` for one whose machine is in reach,
/// and what `earlier` held for one marked out of reach. One no longer
/// among `sessions` is held no more. The shell keeps the same (Rides.js's
/// reachedStill), in memory alone as this is, so a daemon just started
/// holds none.
pub fn reached_still<'a, S: BuildHasher>(
    earlier: &HashMap<String, i64, S>,
    sessions: impl IntoIterator<Item = Session<'a>>,
    now_ms: i64,
) -> HashMap<String, i64> {
    sessions
        .into_iter()
        .filter(|one| !one.here() && !one.address().is_empty())
        .filter_map(|one| {
            let at = if one.reachable() {
                Some(now_ms)
            } else {
                earlier.get(one.address()).copied()
            };
            Some((one.address().to_owned(), at?))
        })
        .collect()
}

impl Session<'_> {
    /// The instant its ride is counted from, in milliseconds since 1970:
    /// the node's sight of its machine gone, `presence.unreachableSeen`,
    /// where that is later than the node's mark by less than `UNSEEN_MS`
    /// and its machine was gone before that sight for under a minute, so
    /// a ride had under one run isn't had again at the next; otherwise
    /// the mark, `presence.unreachableSince`; none where the node says no
    /// mark. Each is a whole number or is not said, as the shell reads
    /// them (Rides.js's `whole`).
    ///
    /// How long it was gone before is what earlier runs of the node put
    /// away, `unreachableSeenFor`, less what of that this daemon heard it
    /// in reach for itself, `reached` being when it last did
    /// (`reached_still`). A node that stops dates the mark of a machine
    /// whose link stood until then from that link's last keep and puts
    /// away all the time since: at his node's restart of 2026-12-13 two
    /// wants whose links never dropped read as gone for 75 s. With no
    /// `reached` the node's figure is taken whole.
    fn ridden_from(self, reached: Option<i64>) -> Option<i64> {
        let presence = self.presence()?;
        let whole = |field: &str| presence.get(field).and_then(Value::as_i64);
        let since = whole("unreachableSince")?;
        let in_reach = reached.map_or(0, |at| at.saturating_sub(since).max(0));
        let gone = whole("unreachableSeenFor")
            .unwrap_or(0)
            .saturating_sub(in_reach);
        let unspent = gone < REDIAL_MS;
        let later = |seen: &i64| unspent && *seen > since && seen.saturating_sub(since) < UNSEEN_MS;
        Some(whole("unreachableSeen").filter(later).unwrap_or(since))
    }

    /// Whether its want rides out its machine's redial at `now_ms`, as the
    /// shell judges it (Rides.js's ridesOut): its machine out of reach
    /// for less than a minute from then (`REDIAL_MS`), counted from the
    /// node's mark or its sight of the machine gone (`ridden_from`, which
    /// says what `reached` is). One
    /// counted from no instant, or from a minute or more ahead of the
    /// clock, rides nothing; one ahead by less rides to a minute past it,
    /// so none holds a row for two minutes.
    pub fn rides(self, now_ms: i64, reached: Option<i64>) -> bool {
        !self.reachable()
            && self
                .ridden_from(reached)
                .is_some_and(|from| now_ms.saturating_sub(from).abs() < REDIAL_MS)
    }

    /// How long from `now_ms` until its ride ends, so its row is made again
    /// then though nothing else moved; none where it rides nothing.
    pub fn rides_for(self, now_ms: i64, reached: Option<i64>) -> Option<Duration> {
        let left = self
            .ridden_from(reached)?
            .saturating_add(REDIAL_MS)
            .saturating_sub(now_ms);
        self.rides(now_ms, reached)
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
        (
            session.rides(MARKED + on, None),
            session.rides_for(MARKED + on, None),
        )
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
                session.rides(MARKED + 29_000, None),
                "{why}: riding from its mark"
            );
            assert!(
                !session.rides(MARKED + 31_000, None),
                "{why}: a minute from its mark"
            );
        }
        let unmarked = lost(&json!({"unreachableSeen": MARKED}));
        assert_eq!(
            Session(&unmarked).rides_for(MARKED + 1_000, None),
            None,
            "a sight with no mark rides nothing"
        );
        let mut reached = lost(&json!({"unreachableSince": MARKED, "unreachableSeen": MARKED}));
        reached["state"] = json!("idle");
        assert!(
            !Session(&reached).rides(MARKED + 1_000, Some(MARKED)),
            "one in reach"
        );
    }

    #[test]
    fn a_ride_spent_under_an_earlier_run_is_not_had_again_from_a_new_sight() {
        // Its link dropped 95 s before this run of the node began, which an
        // earlier run saw: its minute was had then, whatever this run sees.
        let rides = |spent: Value| {
            let record = lost(&json!({"unreachableSince": MARKED - 95_000,
                "unreachableSeen": MARKED, "unreachableSeenFor": spent}));
            Session(&record).rides(MARKED + 1_000, None)
        };
        assert_eq!(
            [json!(95_000), json!(60_000)].map(&rides),
            [false, false],
            "earlier runs saw it gone a minute or more"
        );
        assert_eq!(
            [json!(59_999), json!(-5), json!("long"), json!(59_999.5)].map(&rides),
            [true; 4],
            "seen gone under a minute, or for no whole number"
        );
    }

    #[test]
    fn a_mark_or_a_sight_that_is_no_whole_number_is_none_as_the_shell_reads_it() {
        for sight in [json!(1_796_000_000_000.5_f64), json!(MARKED.to_string())] {
            let record = lost(&json!({"unreachableSince": MARKED - 55_000,
                "unreachableSeen": sight}));
            let session = Session(&record);
            assert!(
                session.rides(MARKED + 1_000, None),
                "{sight}: from its mark"
            );
            assert!(!session.rides(MARKED + 6_000, None), "{sight}: a minute on");
        }
        for mark in [json!(1_796_000_000_000.5_f64), json!(MARKED.to_string())] {
            let record = lost(&json!({"unreachableSince": mark}));
            assert!(
                !Session(&record).rides(MARKED + 1_000, None),
                "{mark}: no mark"
            );
        }
    }

    #[test]
    fn a_sight_ahead_of_the_clock_rides_as_a_mark_ahead_does() {
        let ridden = |ahead: i64| {
            let record = lost(&json!({"unreachableSince": MARKED - 10_000,
                "unreachableSeen": MARKED + ahead}));
            let session = Session(&record);
            (session.rides(MARKED, None), session.rides_for(MARKED, None))
        };
        let left = |ms: u64| Some(Duration::from_millis(ms));
        assert_eq!(ridden(30_000), (true, left(90_000)));
        assert_eq!(ridden(59_999), (true, left(119_999)));
        assert_eq!(ridden(60_000), (false, None), "a minute ahead");
        assert_eq!(ridden(90_000), (false, None));
    }

    /// His node's restart of 2026-12-13 18:38Z, a session's record as it
    /// read 1.1 s after the new run's sight: its link stood until the
    /// node stopped, and the mark is dated from that link's last keep.
    const SINCE: i64 = 1_797_187_006_049;
    const WEIGHED: i64 = 1_797_187_082_887;

    fn stopped(seen_for: i64) -> Value {
        lost(
            &json!({"unreachableSince": SINCE, "unreachableSeen": 1_797_187_081_770_i64,
            "unreachableSeenFor": seen_for}),
        )
    }

    #[test]
    fn one_heard_in_reach_until_its_node_stopped_rides_from_the_new_runs_sight() {
        let record = stopped(75_092);
        let rides = |reached: Option<i64>| Session(&record).rides(WEIGHED, reached);
        assert_eq!(
            [75_000, 15_093, 15_092, 0, -5_000].map(|on| rides(Some(SINCE + on))),
            [true, true, false, false, false],
            "what the daemon heard it in reach for is taken from what was put away"
        );
        assert!(
            !rides(None),
            "a daemon that never heard it in reach takes the node's figure whole"
        );
        let before = |spent: i64| Session(&stopped(spent)).rides(WEIGHED, Some(SINCE - 5_000));
        assert_eq!(
            [59_999, 60_000].map(before),
            [true, false],
            "one last heard in reach before its mark has nothing taken from or added to it"
        );
        assert_eq!(
            Session(&record).rides_for(WEIGHED, Some(SINCE + 75_000)),
            Some(Duration::from_millis(58_883)),
            "its minute counted from the sight"
        );
    }

    #[test]
    fn what_a_run_saw_it_gone_for_after_it_was_last_heard_counts_against_the_ride() {
        // At a second restart the first run's sight is put away too.
        let rides =
            |spent: i64| Session(&stopped(75_092 + spent)).rides(WEIGHED, Some(SINCE + 75_000));
        assert_eq!(
            [30_000, 59_907, 59_908, 70_000].map(rides),
            [true, true, false, false],
            "a minute of it is a ride had"
        );
        let long = lost(&json!({"unreachableSince": MARKED - 180_000,
            "unreachableSeen": MARKED, "unreachableSeenFor": 0}));
        assert!(
            !Session(&long).rides(MARKED + 1_000, Some(MARKED - 1_000)),
            "and one unlinked three minutes before the sight rides nothing, heard or not"
        );
    }

    #[test]
    fn when_a_session_elsewhere_was_last_in_reach_is_kept_through_its_mark() {
        let far = |address: &str, state: &str| json!({"here": false, "state": state, "presence": {"addresses": [address]}});
        let held = |earlier: &[(&str, i64)], records: &[Value], now: i64| {
            let earlier: HashMap<String, i64> = earlier
                .iter()
                .map(|(address, at)| ((*address).to_owned(), *at))
                .collect();
            let mut still: Vec<(String, i64)> =
                reached_still(&earlier, records.iter().map(Session), now)
                    .into_iter()
                    .collect();
            still.sort();
            still
        };
        let kept = |pairs: &[(&str, i64)]| -> Vec<(String, i64)> {
            pairs
                .iter()
                .map(|(address, at)| ((*address).to_owned(), *at))
                .collect()
        };
        let home = json!({"here": true, "state": "running", "presence": {"addresses": ["HOME"]}});
        assert_eq!(
            held(
                &[("GONE", 5), ("FARA", 7)],
                &[far("FARA", "running"), far("LIST", "idle"), home],
                MARKED
            ),
            kept(&[("FARA", MARKED), ("LIST", MARKED)]),
            "the clock while its machine is in reach, and none for one here or heard no more"
        );
        assert_eq!(
            held(
                &[("FARA", MARKED), ("LIST", MARKED)],
                &[
                    far("FARA", "unreachable"),
                    far("LIST", "running"),
                    far("NEWA", "unreachable")
                ],
                MARKED + 9_000
            ),
            kept(&[("FARA", MARKED), ("LIST", MARKED + 9_000)]),
            "held through its mark, moved on in reach, and none for one never heard in reach"
        );
    }
}
