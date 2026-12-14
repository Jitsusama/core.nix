//! How a daemon's watch stands, which each page reading it is told as a
//! line of its own: connecting, live, or broken with why and since when.
//! upstream.rs follows the daemon and tells the pages; what is decided
//! here is what a watch that stays broken tells them as each try ends:
//! nothing for the reason they were told, and another reason since the
//! same time, at most so often; and that a watch which breaks again
//! within ten seconds of coming live is still in the outage it came
//! from, however long that outage was.

use std::time::Duration;

use serde_json::{Value, json};

/// How often, at the most, a watch that stays broken tells its pages a
/// reason that changed: five tries, long enough to read a line before it
/// moves and short enough that the reason an outage settles on is told
/// within seconds. The first change is told at once. It is also how long
/// a watch come live from an outage must stay live to have mended: one
/// that breaks sooner is still in that outage.
pub const RESTATED: Duration = Duration::from_secs(10);

/// How a daemon's watch stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Connecting,
    Live {
        /// The outage it came live from, where there was one: since when
        /// it was, and when the watch came live from it. No page is told
        /// either while it is live.
        mended: Option<(u128, u128)>,
    },
    Broken {
        reason: String,
        since: u128,
        /// When its pages were last told it, and whether that was a
        /// change of its reason, which the next change waits
        /// [`RESTATED`] from. No page is told either.
        told: u128,
        restated: bool,
    },
}

impl State {
    /// The line a page is told it in, under its watch's `id`.
    pub fn told(&self, id: &Value) -> Value {
        match self {
            Self::Connecting => json!({"id": id, "state": "connecting"}),
            Self::Live { .. } => json!({"id": id, "state": "live"}),
            Self::Broken { reason, since, .. } => {
                json!({"id": id, "state": "broken", "reason": reason, "since": since})
            }
        }
    }

    /// How a watch standing so stands once a try has ended for `reason` at
    /// `at`, or none where its pages are to be told nothing: broken since
    /// it first broke, whatever the reason has become. A reason is weighed
    /// by its words, which are what a page shows of it, and never with its
    /// time, since each try has its own and every page would be told every
    /// two seconds what it already reads. One that changed within
    /// [`RESTATED`] of the last change is held back, the clock read either
    /// way in case it was set back, so a daemon failing two ways in turn
    /// moves a page's line at most that often; the try after weighs its
    /// own reason afresh, so what an outage settles on is told. A watch
    /// that came live from an outage and breaks within [`RESTATED`] of
    /// coming live is told at once, as any first break is, and since that
    /// outage's first: a daemon that answers and then fails, try after
    /// try, has been failing since then, however long each try takes it
    /// and however long ago its pages were last told. One that stayed
    /// live longer had mended, and its next break is an outage of its own.
    pub fn broken_for(&self, reason: String, at: u128) -> Option<Self> {
        let lately = |then: &u128| at.abs_diff(*then) < RESTATED.as_millis();
        let (since, restated) = match self {
            Self::Broken { reason: told, .. } if *told == reason => return None,
            Self::Broken {
                told,
                restated: true,
                ..
            } if lately(told) => return None,
            Self::Broken { since, .. } => (*since, true),
            Self::Live {
                mended: Some((since, live)),
            } if lately(live) => (*since, false),
            Self::Connecting | Self::Live { .. } => (at, false),
        };
        Some(Self::Broken {
            reason,
            since,
            told: at,
            restated,
        })
    }

    /// How a watch standing so stands once its daemon has answered at
    /// `at`, or none where it was live already and its pages are told
    /// nothing.
    pub fn answered(&self, at: u128) -> Option<Self> {
        let mended = match self {
            Self::Live { .. } => return None,
            Self::Connecting => None,
            Self::Broken { since, .. } => Some((*since, at)),
        };
        Some(Self::Live { mended })
    }

    /// Whether it stands broken for `reason`.
    pub fn says(&self, reason: &str) -> bool {
        matches!(self, Self::Broken { reason: told, .. } if told == reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_state_says_why_and_since_when() {
        let broken = State::Broken {
            reason: "gone".to_owned(),
            since: 5,
            told: 9,
            restated: true,
        };
        assert_eq!(
            broken.told(&json!(3)),
            json!({"id": 3, "state": "broken", "reason": "gone", "since": 5})
        );
    }

    /// Each time a watch's pages are told it is broken through `tries`, as
    /// when, why and since when: each try ends at a time for a reason, or
    /// with an answer, which brings the watch live.
    fn said(tries: &[(u128, Option<&str>)]) -> Vec<String> {
        let mut state = State::Connecting;
        let mut said = Vec::new();
        for (at, reason) in tries {
            let Some(reason) = reason else {
                state = state.answered(*at).unwrap_or(state);
                continue;
            };
            if let Some(broken) = state.broken_for((*reason).to_owned(), *at) {
                state = broken;
                said.push(format!(
                    "{at}: {reason} since {}",
                    state.told(&json!(1))["since"]
                ));
            }
        }
        said
    }

    #[test]
    fn a_try_ending_for_the_reason_told_tells_nobody() {
        let hung_up = Some("hung up");
        assert_eq!(
            said(&[(5, hung_up), (2005, hung_up), (60_005, hung_up)]),
            ["5: hung up since 5"]
        );
    }

    #[test]
    fn a_try_ending_for_another_reason_says_it_since_the_first_break() {
        assert_eq!(
            said(&[(5, Some("hung up")), (2005, Some("refused"))]),
            ["5: hung up since 5", "2005: refused since 5"]
        );
    }

    #[test]
    fn a_reason_that_comes_back_is_told_only_once_the_last_change_has_stood() {
        let turned = [(0, Some("hung up")), (2000, Some("refused"))];
        let told = ["0: hung up since 0", "2000: refused since 0"];
        assert_eq!(
            said(&[turned[0], turned[1], (4000, Some("hung up"))]),
            told,
            "a reason back two seconds after the last change moved the line again"
        );
        assert_eq!(
            said(&[turned[0], turned[1], (11_999, Some("hung up"))]),
            told,
            "a reason back inside ten seconds of the last change moved the line again"
        );
        assert_eq!(
            said(&[turned[0], turned[1], (12_000, Some("hung up"))]),
            [told[0], told[1], "12000: hung up since 0"],
            "a reason back ten seconds after the last change was never told"
        );
    }

    #[test]
    fn two_reasons_in_turn_move_the_line_once_in_ten_seconds() {
        // A daemon failing over and over: hung up on, then refused, every
        // two seconds for twenty-four.
        let ways = ["hung up", "refused"];
        let tries: Vec<(u128, Option<&str>)> = (0_u8..=12)
            .map(|tried| (u128::from(tried) * 2000, Some(ways[usize::from(tried % 2)])))
            .collect();
        assert_eq!(
            said(&tries),
            [
                "0: hung up since 0",
                "2000: refused since 0",
                "12000: hung up since 0",
                "22000: refused since 0"
            ],
            "the first change is told at once, and each after it ten seconds on"
        );
    }

    #[test]
    fn a_reason_changed_is_weighed_by_the_clock_read_either_way() {
        // The clock set back an hour between two tries: read one way
        // alone, no time would have passed since the last change for the
        // hour to come, and what the outage settled on held back as long.
        let hour = 3_600_000;
        let turned = [(hour, Some("hung up")), (hour + 2000, Some("refused"))];
        let told = [
            "3600000: hung up since 3600000",
            "3602000: refused since 3600000",
        ];
        assert_eq!(
            said(&[turned[0], turned[1], (4000, Some("hung up"))]),
            [told[0], told[1], "4000: hung up since 3600000"],
            "a reason that changed once the clock was set back an hour was held back"
        );
        assert_eq!(
            said(&[turned[0], turned[1], (hour + 1000, Some("hung up"))]),
            told,
            "a reason back a second before the last change, by the clock, moved the line"
        );
        assert_eq!(
            said(&[turned[0], (hour + 1000, None), (4000, Some("refused"))]),
            [told[0], "4000: refused since 4000"],
            "a break once the clock was set back an hour was said since the outage before"
        );
    }

    #[test]
    fn a_break_soon_after_a_moment_live_is_told_at_once_since_the_outages_first() {
        // A daemon that answers each try and then fails it: each break is
        // told as it comes, whatever its reason, and since the first, for
        // as long as it comes inside ten seconds of the watch coming live.
        // A reason that then changes with no answer between is the first
        // change since that break, so it is told at once too.
        let (live, hung_up, refused) = (None, Some("hung up"), Some("refused"));
        let tries = [
            (0, hung_up),
            (1000, live),
            (2000, hung_up),
            (3000, live),
            (4000, refused),
            (5000, live),
            (13_999, hung_up),
            (14_500, refused),
        ];
        assert_eq!(
            said(&tries),
            [
                "0: hung up since 0",
                "2000: hung up since 0",
                "4000: refused since 0",
                "13999: hung up since 0",
                "14500: refused since 0"
            ],
            "a break inside ten seconds of the watch coming live wasn't told since the first"
        );
    }

    #[test]
    fn a_long_outage_a_moment_live_and_a_relapse_are_one_outage() {
        // Away half a minute for one reason, which its pages are told
        // once, at the first break: the relapse comes long after that
        // telling, and two seconds after the watch came live.
        let (live, hung_up) = (None, Some("hung up"));
        let mut tries: Vec<(u128, Option<&str>)> = (0_u8..15)
            .map(|tried| (u128::from(tried) * 2000, hung_up))
            .collect();
        tries.extend([(30_000, live), (32_000, hung_up)]);
        assert_eq!(
            said(&tries),
            ["0: hung up since 0", "32000: hung up since 0"],
            "a relapse two seconds after a long outage mended was an outage of its own"
        );
    }

    #[test]
    fn a_daemon_slower_than_ten_seconds_a_cycle_stays_in_its_outage() {
        // A daemon that takes thirteen seconds to come back, answers, and
        // dies a second on, over and over: hung up on, refused while it
        // is down, live, hung up on. Each break comes more than ten
        // seconds after its pages were last told anything, and one second
        // after the watch came live.
        let (live, hung_up, refused) = (None, Some("hung up"), Some("refused"));
        let mut tries = vec![(0, hung_up)];
        for cycle in [0, 14_000, 28_000] {
            let down = (2000..=10_000).step_by(2000);
            tries.extend(down.map(|at| (cycle + at, refused)));
            tries.extend([(cycle + 13_000, live), (cycle + 14_000, hung_up)]);
        }
        assert_eq!(
            said(&tries),
            [
                "0: hung up since 0",
                "2000: refused since 0",
                "14000: hung up since 0",
                "16000: refused since 0",
                "28000: hung up since 0",
                "30000: refused since 0",
                "42000: hung up since 0"
            ],
            "a daemon failing on a cycle longer than ten seconds was said broken since each"
        );
    }

    #[test]
    fn a_second_outage_is_since_its_own_break_and_its_first_change_told_at_once() {
        // Its break comes ten seconds after the watch came live from the
        // first outage, no sooner, so it is no part of that one; a
        // millisecond sooner and it would be.
        let first = [(5, Some("hung up")), (2005, Some("refused")), (3000, None)];
        let second = [(13_000, Some("refused")), (13_500, Some("hung up"))];
        assert_eq!(
            said(&[first[0], first[1], first[2], second[0], second[1]]),
            [
                "5: hung up since 5",
                "2005: refused since 5",
                "13000: refused since 13000",
                "13500: hung up since 13000"
            ],
            "an outage after ten seconds live kept the last one's time or its last change"
        );
        assert_eq!(
            said(&[first[0], first[1], first[2], (12_999, Some("refused"))]),
            [
                "5: hung up since 5",
                "2005: refused since 5",
                "12999: refused since 5"
            ],
            "a break a millisecond inside ten seconds of coming live was an outage of its own"
        );
    }
}
