//! How far apart the runs of an act are held, where its machine
//! declares that (`apart_s`). A stand-in for the cases below, which
//! are laid before the code they hold to: nothing here counts yet.

use std::num::NonZeroU32;

use jiff::Timestamp;

/// When this node started and when each act it began last ended:
/// what an act held apart is counted from.
#[derive(Debug)]
pub(super) struct Ends;

impl Ends {
    /// Those of a node started at `started`, which has run no act.
    pub(super) fn since(started: Timestamp) -> Self {
        todo!("what a node started at {started} keeps")
    }

    /// Keeps that a run of the act `name` ended at `at`.
    pub(super) fn ended(&mut self, name: &str, at: Timestamp) {
        todo!("the end of {name} at {at}, kept")
    }

    /// What refuses the act `name` on `machine` at `now`, where its
    /// runs are held `apart` seconds apart and fewer have passed.
    pub(super) fn refuses(
        &mut self,
        machine: &str,
        name: &str,
        apart: NonZeroU32,
        now: Timestamp,
    ) -> Option<String> {
        todo!("what refuses {name} on {machine} at {now}, held {apart} s apart")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The instant `written` says, as `2026-12-12T14:00:00Z`.
    fn at(written: &str) -> Timestamp {
        written.parse().expect("a time")
    }

    /// Ten minutes, as an act's row declares them.
    fn ten_minutes() -> NonZeroU32 {
        NonZeroU32::new(600).expect("above none")
    }

    #[test]
    fn an_act_its_node_has_run_none_of_counts_from_the_nodes_start() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T14:03:20Z")
            ),
            Some(
                "kestrel runs wake-watcher no sooner than 600 s after its last run there \
                 ended, and its node, which has run none since it started at 14:00:00Z, \
                 counts from that start: nothing is queued, so ask it again at 14:10:00Z, \
                 as `mycelium act wake-watcher --on kestrel`"
                    .to_owned()
            ),
            "inside its seconds of the node's start it is refused, saying its name, the \
             seconds, that it counts from the start and when that was, the second to \
             ask again at and the ask that works"
        );
        assert!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T14:09:59.999Z")
            )
            .is_some(),
            "it is refused still a moment short of the second said"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T14:10:00Z")
            ),
            None,
            "and at the second said it runs"
        );
    }

    #[test]
    fn an_act_counts_from_the_end_of_its_last_run_and_runs_at_the_second_it_said() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        ends.ended("wake-watcher", at("2026-12-12T15:00:07.25Z"));
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T15:00:30Z")
            ),
            Some(
                "kestrel runs wake-watcher no sooner than 600 s after its last run there \
                 ended, which was at 15:00:08Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 15:10:08Z, as `mycelium act wake-watcher --on \
                 kestrel`"
                    .to_owned()
            ),
            "inside its seconds of its last run's end it is refused, the end said as \
             the first whole second not before it, so the second to ask again at is \
             never sooner than the seconds declared, and told to look again first, \
             since that run may have mended what it met"
        );
        assert!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T15:10:07.999Z")
            )
            .is_some(),
            "it is refused still a moment short of the second said"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T15:10:08Z")
            ),
            None,
            "and an ask at the second said runs"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "mend-clock",
                ten_minutes(),
                at("2026-12-12T15:00:30Z")
            ),
            None,
            "the end of one act holds no other: one the node has run none of counts \
             from the node's start, an hour gone"
        );
    }

    #[test]
    fn a_second_in_another_day_than_the_asks_is_said_with_its_day() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        let hour = NonZeroU32::new(3600).expect("above none");
        ends.ended("wake-watcher", at("2026-12-12T23:59:30Z"));
        assert_eq!(
            ends.refuses("kestrel", "wake-watcher", hour, at("2026-12-12T23:59:40Z")),
            Some(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at 23:59:30Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 00:59:30Z on 13 Dec, as `mycelium act \
                 wake-watcher --on kestrel`"
                    .to_owned()
            ),
            "a second to ask again at that falls past midnight says its day, so it \
             isn't read as a time of the day the ask was made in"
        );
        assert_eq!(
            ends.refuses("kestrel", "wake-watcher", hour, at("2026-12-13T00:10:00Z")),
            Some(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at 23:59:30Z on 12 Dec: nothing is queued, and that run \
                 may have mended what this ask was for, so look again first and, where it \
                 still stands, ask it again at 00:59:30Z, as `mycelium act wake-watcher \
                 --on kestrel`"
                    .to_owned()
            ),
            "and an end in the day before the ask's says its day likewise"
        );
    }

    #[test]
    fn a_second_in_another_year_than_the_asks_is_said_with_its_day_and_year() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        let hour = NonZeroU32::new(3600).expect("above none");
        ends.ended("wake-watcher", at("2026-12-31T23:59:30Z"));
        assert_eq!(
            ends.refuses("kestrel", "wake-watcher", hour, at("2026-12-31T23:59:40Z")),
            Some(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at 23:59:30Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 00:59:30Z on 1 Jan 2027, as `mycelium act \
                 wake-watcher --on kestrel`"
                    .to_owned()
            ),
            "a second to ask again at that falls in another year says its day, in one \
             digit where it has one, and its year, so it isn't read as a day of the \
             ask's own year"
        );
    }

    #[test]
    fn a_clock_set_back_holds_an_act_no_longer_than_its_seconds_from_the_ask_that_met_it() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        ends.ended("wake-watcher", at("2026-12-12T15:00:00Z"));
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T09:00:00.5Z")
            ),
            Some(
                "kestrel runs wake-watcher no sooner than 600 s after its last run there \
                 ended, which was at 09:00:01Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 09:10:01Z, as `mycelium act wake-watcher --on \
                 kestrel`"
                    .to_owned()
            ),
            "an end the clock hasn't reached, as after the clock was set back six \
             hours, is taken as the clock's own, so the act is held ten minutes from \
             this ask and not six hours"
        );
        assert!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T09:05:00Z")
            )
            .is_some_and(|why| why.contains("ask it again at 09:10:01Z")),
            "a later ask inside those ten minutes is told the same second, not one ten \
             minutes on from itself"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T09:10:01Z")
            ),
            None,
            "and at that second it runs"
        );
        let mut started = Ends::since(at("2026-12-12T14:00:00Z"));
        let early = at("2026-12-12T09:00:00Z");
        let told = "since it started at 09:00:00Z, counts from that start: nothing is queued, \
                    so ask it again at 09:10:00Z";
        assert!(
            started
                .refuses("kestrel", "wake-watcher", ten_minutes(), early)
                .is_some_and(|why| why.contains(told)),
            "a node's start the clock hasn't reached is taken as the clock's own too"
        );
    }
}
