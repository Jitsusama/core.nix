//! Each kind's records built once for every watch of it, and at most once
//! for each [`BETWEEN_SENDS`], however its watches' wakings fall, and the
//! one moment the watches woken of any kind ask at. A kind whose builds
//! are costly is built less often than that, in proportion to what they
//! take ([`super::rested`]).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::time::Instant;

use super::building::Building;
use super::records::{Build, shared};
use super::rested::{Took, spent};
use super::{BETWEEN_SENDS, Holds};

/// A kind's records as last built: the count of its `told` they were
/// built at, and when.
struct Last {
    /// The count its `told` had reached when they were built.
    told: u64,
    /// The moment the watch they were built for waited until, or when
    /// they were built where it waited to none.
    at: Instant,
    /// The records.
    build: Arc<Build>,
    /// What the kind's latest builds took, this one the newest, which
    /// says how long it rests before it is built anew.
    took: Took,
}

/// The records a watch is given, and when a newer build may be made
/// where they may lack a change it was told of.
#[derive(Default)]
pub struct Given {
    /// The records.
    pub build: Arc<Build>,
    /// The moment the kind's rest is over, where they were built at
    /// another count than the watch asked at, shared from a build its
    /// kind still rests after, so may lack a change it was told of:
    /// only then may a newer build be made, and the watch asks again
    /// once it is.
    pub until: Option<Instant>,
}

/// Each kind's records as built for the latest change its `told` says,
/// shared by every watch of the kind. A node with a hundred sessions and
/// a dozen watches of them built each session's record a dozen times for
/// every change (12 November); built once, each watch only compares. A
/// record that didn't change is kept as it was, so each watch finds it
/// unchanged by its address alone, and every watch holds one copy of it
/// rather than its own (14 November: 93 watches each held a copy of
/// every record, and compared every field of each on every change).
///
/// A kind is built at most once each [`BETWEEN_SENDS`], counted from
/// the moment its watch waited to where it waited to one. While sessions
/// change steadily, watches of one kind wake at different moments and
/// read different counts, so a build for each count made one for each
/// watch: on 27 November a node's watches spent 54% of its one thread
/// building records, and a watch took 4 to 6 seconds to go live.
///
/// A kind rests longer than that where its builds are costly: as many
/// times the processor time they take as [`Took::rests`] says, so what
/// a kind costs its node is bounded however much the realm holds. A
/// watch told of a change while its kind rests is given the resting
/// build and the moment the rest is over, and asks again once it is,
/// with the watches woken then, so no change is dropped and none
/// waits longer than a window past the rest. A kind its daemon names
/// as never resting is built as it always was ([`Built::unrested`]).
///
/// The watches woken of any kind ask at one moment ([`Built::due`]), so
/// the kinds they watch are built one after another there, each of what
/// the daemon reads the same while nothing moves between them. A watch
/// waiting [`BETWEEN_SENDS`] from its own waking had each kind built at
/// a moment of its own, of its own reading of the daemon: a node of 349
/// sessions made its teams for their own build and again for its cells'
/// and its networks', whose watches said their lines within 50 ms of
/// each other two times in five.
#[derive(Default)]
pub struct Built {
    /// Each kind's records as last built, held while one is built.
    builds: Mutex<HashMap<String, Last>>,
    /// The moment the watches woken since the last such moment ask at,
    /// once one has been woken. Never held while a kind is built, so a
    /// watch reads it without waiting on a build.
    due: Mutex<Option<Instant>>,
    /// The kinds that never rest longer than [`BETWEEN_SENDS`].
    unrested: &'static [&'static str],
}

impl Built {
    /// One whose `kinds` never rest longer than [`BETWEEN_SENDS`],
    /// however costly their builds: the kinds a watcher waits on to
    /// act, where a viewer only looks. A node's link ends send a line
    /// its person typed only once their watch of its marks says the
    /// line may leave, and a rest there is a wait he would feel.
    #[must_use]
    pub fn unrested(kinds: &'static [&'static str]) -> Self {
        Self {
            unrested: kinds,
            ..Self::default()
        }
    }

    /// Whether `kind` rests longer than [`BETWEEN_SENDS`] where its
    /// builds are costly.
    #[must_use]
    pub fn rests(&self, kind: &str) -> bool {
        !self.unrested.contains(&kind)
    }

    /// How long `kind` rests after the newest of the builds that
    /// `took` so.
    fn rest_of(&self, kind: &str, took: Took) -> std::time::Duration {
        if self.rests(kind) {
            took.rests()
        } else {
            BETWEEN_SENDS
        }
    }

    /// The moment a watch woken now asks at: the one the watches woken
    /// before it wait for, of whatever kind, while that is still to come,
    /// else [`BETWEEN_SENDS`] from now. So no watch asks later than
    /// [`BETWEEN_SENDS`] after it was woken, and two such moments are
    /// never nearer than that.
    pub fn due(&self) -> Instant {
        let mut due = self.due.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        match *due {
            Some(waited) if now < waited => waited,
            _ => *due.insert(now + BETWEEN_SENDS),
        }
    }

    /// `kind`'s records as `holds` holds them once its `told` has counted
    /// to `told`. The build made at that count is shared by every watch
    /// asking at it; one the kind still rests after is shared too,
    /// though made at another count, saying so and when the rest is
    /// over, as it may lack the change asked at. A daemon changes what
    /// it holds before it counts, so records built at a count hold at
    /// least that change.
    pub fn records(&self, holds: &impl Holds, kind: &str, told: u64) -> Option<Given> {
        self.records_at(holds, kind, told, None)
    }

    /// [`Self::records`], for a watch that waited until `moment` to
    /// ask, where it waited to one, which `holds` is asked as of
    /// ([`Holds::records_at`]). A build made for such a watch is dated
    /// at its moment, not when its turn among that moment's builds
    /// came: two such moments are never nearer than [`BETWEEN_SENDS`],
    /// so the kind built last at one is built anew though it is asked
    /// first at the next, less than that after its build. The ask is
    /// counted for its process once it is answered, and with it a
    /// build made for it, the time that took, from the lock on the
    /// builds until it stands to be shared, and the rest it sets
    /// ([`Building`]); an ask for a kind `holds` doesn't hold counts
    /// nothing. A build's rest is counted from the processor time its
    /// thread took over the same span.
    pub fn records_at(
        &self,
        holds: &impl Holds,
        kind: &str,
        told: u64,
        moment: Option<Instant>,
    ) -> Option<Given> {
        let count = Building::of_process();
        // Held while building, so watches woken by one change wait for the
        // first's build rather than each making their own.
        let mut builds = self.builds.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        let mut took = Took::default();
        if let Some(last) = builds.get(kind) {
            let build = Arc::clone(&last.build);
            if last.told == told {
                count.asked(kind);
                let until = None;
                return Some(Given { build, until });
            }
            let until = last.at + self.rest_of(kind, last.took);
            if now < until {
                count.asked(kind);
                let until = Some(until);
                return Some(Given { build, until });
            }
            took = last.took;
        }
        let began = spent();
        let fresh = holds.records_at(kind, moment)?;
        let before = builds.get(kind).map(|last| last.build.shared_records());
        let records = shared(before.as_deref(), fresh);
        let build = Arc::new(Build::after(records, before));
        let took = took.with(spent().saturating_sub(began));
        let last = Last {
            told,
            at: moment.unwrap_or(now),
            build: Arc::clone(&build),
            took,
        };
        builds.insert(kind.to_owned(), last);
        count.made(kind, now.elapsed());
        count.rests(kind, self.rest_of(kind, took));
        let until = None;
        Some(Given { build, until })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    use serde_json::{Map, Value, json};
    use tokio::sync::watch;

    use super::super::building::Building;
    use super::super::rested::{RESTS, RESTS_AT_MOST};
    use super::super::tests::rested::takes;
    use super::super::{Record, record};
    use super::*;

    /// A daemon holding one session, which counts how often its records
    /// are built.
    #[derive(Default)]
    struct Counting {
        builds: AtomicU32,
        step: Mutex<String>,
    }

    impl Counting {
        fn builds(&self) -> u32 {
            self.builds.load(Ordering::Relaxed)
        }

        fn step(&self, step: &str) {
            step.clone_into(&mut self.step.lock().expect("its step"));
        }
    }

    impl Holds for Counting {
        fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
            BTreeMap::from([("session".to_owned(), vec!["step"])])
        }

        fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
            (kind == "session").then(|| {
                self.builds.fetch_add(1, Ordering::Relaxed);
                let step = self.step.lock().expect("its step").clone();
                BTreeMap::from([(
                    "session:a".to_owned(),
                    Record::from(record("session", "a", 1, json!({"step": step}))),
                )])
            })
        }

        fn told(&self, _: &str) -> Option<watch::Receiver<u64>> {
            None
        }

        fn health(&self) -> Map<String, Value> {
            Map::new()
        }
    }

    #[tokio::test(start_paused = true)]
    async fn records_are_built_once_for_each_change_however_many_watch() {
        let holds = Counting::default();
        let built = Built::default();
        let first = built.records(&holds, "session", 1).expect("held");
        let again = built.records(&holds, "session", 1).expect("held");
        assert_eq!(
            holds.builds(),
            1,
            "a second watch at the same change shares the build"
        );
        assert!(
            Arc::ptr_eq(&first.build, &again.build),
            "the very same records"
        );
        assert!(again.until.is_none(), "which hold the change asked at");
        holds.step("next");
        tokio::time::advance(BETWEEN_SENDS).await;
        let next = built.records(&holds, "session", 2).expect("held");
        assert_eq!(holds.builds(), 2, "the next change builds them again");
        assert_eq!(
            next.build.records()["session:a"].value()["step"],
            json!("next"),
            "as they stand after it"
        );
        assert!(
            !Arc::ptr_eq(
                &next.build.records()["session:a"],
                &first.build.records()["session:a"]
            ),
            "a record that changed is a new one"
        );
        tokio::time::advance(BETWEEN_SENDS).await;
        let after = built.records(&holds, "session", 3).expect("held");
        assert!(
            Arc::ptr_eq(
                &after.build.records()["session:a"],
                &next.build.records()["session:a"]
            ),
            "a record a change left as it was is the very one every watch holds"
        );
        assert!(
            built.records(&holds, "machine", 2).is_none(),
            "a kind it doesn't hold has none"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_build_is_shared_within_its_window_saying_it_may_be_behind() {
        let holds = Counting::default();
        let built = Built::default();
        built.records(&holds, "session", 1).expect("held");
        holds.step("wrote");
        tokio::time::advance(BETWEEN_SENDS / 2).await;
        let shared = built.records(&holds, "session", 2).expect("held");
        assert_eq!(
            holds.builds(),
            1,
            "a watch told of a change within the window shares the build before it"
        );
        assert_eq!(
            shared.build.records()["session:a"].value()["step"],
            json!(""),
            "which lacks the change"
        );
        assert_eq!(
            shared.until,
            Some(Instant::now() + BETWEEN_SENDS / 2),
            "and says it may be behind, until the window is over"
        );
        tokio::time::advance(BETWEEN_SENDS / 2).await;
        let newer = built.records(&holds, "session", 2).expect("held");
        assert_eq!(holds.builds(), 2, "once it passes, the change is built");
        assert_eq!(
            (
                newer.build.records()["session:a"].value()["step"].clone(),
                newer.until
            ),
            (json!("wrote"), None),
            "and holds the change, owing nothing more"
        );
    }

    /// A daemon holding one record of the kind it is named for, which
    /// it takes the processor time given to make, and is then kept
    /// waiting the time given after it, taking none.
    struct One(&'static str, Duration, Duration);

    impl Holds for One {
        fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
            BTreeMap::from([(self.0.to_owned(), Vec::new())])
        }

        fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
            (kind == self.0).then(|| {
                // What its making takes, which a build is to count.
                takes(self.1);
                // And the wait a busy machine puts in a build's way,
                // which costs its node nothing.
                std::thread::sleep(self.2);
                let one = Record::from(record(kind, "a", 1, json!({})));
                BTreeMap::from([(format!("{kind}:a"), one)])
            })
        }

        fn told(&self, _: &str) -> Option<watch::Receiver<u64>> {
            None
        }

        fn health(&self) -> Map<String, Value> {
            Map::new()
        }
    }

    /// How often `kind`'s records were asked for and built in this
    /// process so far.
    fn asks_and_builds(kind: &str) -> Option<(u64, u64)> {
        let taken = Building::of_process().taken();
        taken.get(kind).map(|taken| (taken.asks, taken.made))
    }

    // A build's time is what the count is for, and it is read on the
    // clock a node runs by, so this daemon takes a moment to make its
    // record and the test is told no time stands still.
    #[tokio::test]
    async fn the_time_a_build_took_is_counted_with_it() {
        let slow = Duration::from_millis(2);
        let holds = One("counted-with-its-time", slow, Duration::ZERO);
        let built = Built::default();
        built
            .records(&holds, "counted-with-its-time", 1)
            .expect("held");
        let taken = Building::of_process().taken()["counted-with-its-time"];
        assert!(
            Duration::from_nanos(taken.nanoseconds) >= slow,
            "the build took the daemon's 2 ms at the least, and {taken:?} is counted"
        );
    }

    // A node of 334 sessions built each of nine kinds about once a
    // second, carries at 17 ms a build and networks at 15 ms, and its
    // watches' builds were a fifth of the processor time it took. A
    // kind built is shared for
    // as many times what its builds take as keeps them to one part in
    // RESTS of a core, so what a kind costs is bounded whatever the
    // realm's size, and a kind cheap to build is as fresh as it was.
    // The builds here take their thread's processor time, which is
    // what a rest is counted from, on a clock the test moves.
    #[tokio::test(start_paused = true)]
    async fn a_kind_whose_builds_are_costly_is_shared_until_it_has_rested() {
        let kind = "rests-by-its-cost";
        let cost = Duration::from_millis(2);
        let holds = One(kind, cost, Duration::ZERO);
        let built = Built::default();
        for told in 1..=3 {
            let given = built.records(&holds, kind, told).expect("held");
            assert!(
                given.until.is_none(),
                "until three builds say what it costs, it is built anew each window"
            );
            tokio::time::advance(BETWEEN_SENDS).await;
        }
        let third = Instant::now() - BETWEEN_SENDS;
        let resting = built.records(&holds, kind, 4).expect("held");
        assert_eq!(
            asks_and_builds(kind),
            Some((4, 3)),
            "a window after its third build of 2 ms it is shared, not built anew"
        );
        let until = resting.until.expect("the moment it may be built anew");
        assert!(
            (third + RESTS * cost..=third + RESTS_AT_MOST).contains(&until),
            "which is 1,500 times 2 ms after that build at the least, and the longest rest \
             at the most: {:?} after it",
            until - third
        );
        tokio::time::advance(RESTS_AT_MOST).await;
        let rested = built.records(&holds, kind, 4).expect("held");
        assert_eq!(
            (asks_and_builds(kind), rested.until),
            (Some((5, 4)), None),
            "and once it has rested, the change it was asked at is built"
        );
        let rests = Building::of_process().taken()[kind].rests;
        assert!(
            (RESTS * cost..=RESTS_AT_MOST).contains(&rests),
            "and the count says the rest its newest build set: {rests:?}"
        );
    }

    // A build a busy machine kept waiting cost its node no more for
    // the wait, so it rests its kind no longer: a rest is counted
    // from the processor time the build's thread took, not from the
    // time that passed. Three milliseconds of waiting would rest the
    // kind four seconds, were the wait counted.
    #[tokio::test(start_paused = true)]
    async fn a_build_kept_waiting_rests_its_kind_no_longer() {
        let holds = One("kept-waiting", Duration::ZERO, Duration::from_millis(3));
        assert_eq!(
            asked_each_window(&Built::default(), &holds).await,
            (Some((4, 4)), BETWEEN_SENDS),
            "four builds for four asks, and the count says it rests a window"
        );
    }

    /// Asks `built` for `holds`'s kind at a new change in each of four
    /// windows, none of which is to find the kind resting: how often
    /// it was asked for and built, and the rest the count says of it.
    async fn asked_each_window(built: &Built, holds: &One) -> (Option<(u64, u64)>, Duration) {
        let kind = holds.0;
        for told in 1..=4 {
            let given = built.records(holds, kind, told).expect("held");
            assert!(
                given.until.is_none(),
                "it is built anew each window, as a kind cheap to build is: build {told}"
            );
            tokio::time::advance(BETWEEN_SENDS).await;
        }
        let rests = Building::of_process().taken()[kind].rests;
        (asks_and_builds(kind), rests)
    }

    // Not every watch is a viewer's. An end of a link that runs apart
    // from its node sends a line its person typed only once a watch
    // of the node's marks says it may leave, and a rest of that kind
    // is a wait he would feel. A daemon names such a kind, and it is
    // built each window however costly its builds.
    #[tokio::test(start_paused = true)]
    async fn a_kind_named_as_never_resting_is_built_each_window_however_costly() {
        let kind = "waited-on-to-act";
        let holds = One(kind, Duration::from_millis(2), Duration::ZERO);
        let built = Built::unrested(&["waited-on-to-act"]);
        assert!(!built.rests(kind), "the kind named is said not to rest");
        assert!(built.rests("another"), "and no other kind");
        assert_eq!(
            asked_each_window(&built, &holds).await,
            (Some((4, 4)), BETWEEN_SENDS),
            "four builds of 2 ms for four asks, where three would rest another kind \
             three seconds, and the count says it rests a window"
        );
    }

    // The process keeps one count, so these kinds are no other test's.
    #[tokio::test(start_paused = true)]
    async fn each_ask_for_a_kind_is_counted_and_a_build_only_where_one_is_made() {
        let holds = One("counted-where-built", Duration::ZERO, Duration::ZERO);
        let built = Built::default();
        for _ in 0..3 {
            built
                .records(&holds, "counted-where-built", 1)
                .expect("held");
        }
        assert_eq!(
            asks_and_builds("counted-where-built"),
            Some((3, 1)),
            "three watches asking at one change share its one build"
        );
        tokio::time::advance(BETWEEN_SENDS).await;
        built
            .records(&holds, "counted-where-built", 2)
            .expect("held");
        assert_eq!(
            asks_and_builds("counted-where-built"),
            Some((4, 2)),
            "and the next change is built once more"
        );
        let unheld = built.records(&holds, "counted-and-not-held", 1);
        assert!(unheld.is_none(), "a kind it doesn't hold has no records");
        assert_eq!(
            asks_and_builds("counted-and-not-held"),
            None,
            "an ask for a kind it doesn't hold counts nothing, and its name is not kept"
        );
    }
}
