//! What building each kind's records for its watches takes: how often
//! a kind is asked for, how often it is built anew, and how long the
//! building took, counted for the one process a node is. Building
//! records for its watches can take a quarter of a node's processor
//! time (1,127 of 4,474 samples of one), and nothing else a node
//! writes says which kinds' watches woke or how often, so without
//! this nobody cutting that cost can count what moves at rest.
//!
//! An ask is counted once it is answered, for a kind the daemon
//! holds; a build only where the daemon is asked to make the records,
//! in one step with the ask it was made for, and with the time from
//! there until they stand ready to share. That time is the clock's,
//! so a build that waited on another reader of what it is made from
//! counts its wait. An ask answered from a build already made counts
//! no build, so the two figures say how well the sharing holds.
//!
//! A node's process holds two daemons over the same kinds: its own
//! socket, which shares a kind's build among its watches, and the
//! worker's socket, which shares none, so that every ask there is a
//! build. The two are counted apart, each in a count of its own, or
//! the builds never shared would set the figure that says how well
//! sharing holds.
//!
//! The node's count of itself reads what each kind rose by each
//! minute ([`crate::itself`]), says it to its log in a line for each
//! count and keeps it beside its socket; none of it is on the wire.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use super::BETWEEN_SENDS;

/// How many kinds one line names, the costliest first: a node holds
/// some thirty, and its log is told a line a minute at the most.
const KINDS_SAID: usize = 6;

/// What building one kind's records has taken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Taken {
    /// How often its records were asked for.
    pub asks: u64,
    /// How often they were built anew for an ask.
    pub made: u64,
    /// How long those builds took in all, in nanoseconds.
    pub nanoseconds: u64,
    /// How long its newest build rests it before it is built anew.
    pub rests: Duration,
}

impl Taken {
    /// How long its newest build rests it, in milliseconds, where
    /// that is longer, to the tenth of a second, than every kind
    /// rests.
    #[must_use]
    pub fn rests_ms(&self) -> Option<u64> {
        let longer = self.tenths() > BETWEEN_SENDS.as_millis() / 100;
        longer.then(|| u64::try_from(self.rests.as_millis()).unwrap_or(u64::MAX))
    }

    /// How long its newest build rests it, in whole tenths of a
    /// second: what a line says it to, and what says whether it rests
    /// longer than every kind does.
    const fn tenths(&self) -> u128 {
        self.rests.as_millis() / 100
    }

    /// What a line says of how long its newest build rests it, or
    /// nothing where it rests as every kind does.
    fn rests_said(&self) -> String {
        let tenths = self.tenths();
        match (self.rests_ms(), tenths / 10, tenths % 10) {
            (None, ..) => String::new(),
            (Some(_), seconds, 0) => format!(" with rests of {seconds} s"),
            (Some(_), seconds, tenth) => format!(" with rests of {seconds}.{tenth} s"),
        }
    }
}

/// What building each kind's records has taken since it began to
/// count, by kind.
#[derive(Debug, Default)]
pub struct Building(Mutex<BTreeMap<String, Taken>>);

impl Building {
    /// This process's count of the builds its watches share, which
    /// the node's count of itself reads.
    #[must_use]
    pub fn of_process() -> Arc<Self> {
        static OF_PROCESS: LazyLock<Arc<Building>> = LazyLock::new(Arc::default);
        Arc::clone(&OF_PROCESS)
    }

    /// This process's count of the builds made for one watch alone,
    /// by a daemon that shares none, apart from those it shares.
    #[must_use]
    pub fn unshared_of_process() -> Arc<Self> {
        static UNSHARED: LazyLock<Arc<Building>> = LazyLock::new(Arc::default);
        Arc::clone(&UNSHARED)
    }

    /// Counts one ask for `kind`'s records that a build already made
    /// answered.
    pub fn asked(&self, kind: &str) {
        self.count(kind, |taken| taken.asks += 1);
    }

    /// Counts one ask for `kind`'s records and the build made for it,
    /// which took `took`, in one step.
    pub fn made(&self, kind: &str, took: Duration) {
        let nanoseconds = u64::try_from(took.as_nanos()).unwrap_or(u64::MAX);
        self.count(kind, |taken| {
            taken.asks += 1;
            taken.made += 1;
            taken.nanoseconds = taken.nanoseconds.saturating_add(nanoseconds);
        });
    }

    /// Notes that `kind`'s newest build rests it for `rests` before
    /// it is built anew.
    pub fn rests(&self, kind: &str, rests: Duration) {
        self.count(kind, |taken| taken.rests = rests);
    }

    /// What each kind has taken so far.
    #[must_use]
    pub fn taken(&self) -> BTreeMap<String, Taken> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Has `counts` count into what `kind` has taken. A kind's name
    /// is copied the once it is first counted, so an ask a watch
    /// makes each time it wakes copies nothing.
    fn count(&self, kind: &str, counts: impl FnOnce(&mut Taken)) {
        let mut taken = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match taken.get_mut(kind) {
            Some(taken) => counts(taken),
            None => counts(taken.entry(kind.to_owned()).or_default()),
        }
    }
}

/// What each kind took between two readings, `before` and `now`, and
/// the rest it stands at in `now`: a kind nothing asked for between
/// them is left out.
#[must_use]
pub fn rose(
    before: &BTreeMap<String, Taken>,
    now: &BTreeMap<String, Taken>,
) -> BTreeMap<String, Taken> {
    let rose = now.iter().filter_map(|(kind, now)| {
        let before = before.get(kind).copied().unwrap_or_default();
        let rose = Taken {
            asks: now.asks.saturating_sub(before.asks),
            made: now.made.saturating_sub(before.made),
            nanoseconds: now.nanoseconds.saturating_sub(before.nanoseconds),
            rests: Duration::ZERO,
        };
        let rests = now.rests;
        (rose != Taken::default()).then(|| (kind.clone(), Taken { rests, ..rose }))
    });
    rose.collect()
}

/// The one line that says what a minute's shared builds took, `rose`
/// being what each kind rose by in it, or none where nothing was
/// built. The kinds built are named by the time they took, the
/// costliest first and those that took alike by name, [`KINDS_SAID`]
/// of them, and the rest are counted; a kind asked for and never
/// built is not named. A kind its newest build rests for longer than
/// every kind rests says so, so a log shows which of the kinds it
/// names are built less often for what they cost, and which stand at
/// the longest rest; the node's file says it of every kind. A kind
/// that rests so is built that long apart and up to a window more,
/// as its watches then wait for the moment the kinds are built at.
#[must_use]
pub fn said(rose: &BTreeMap<String, Taken>) -> Option<String> {
    line(rose, "watches' records built in the last minute", true)
}

/// [`said`], of the builds made for one watch alone: each is an ask
/// and a build both, so the line counts the builds and no asks.
#[must_use]
pub fn said_unshared(rose: &BTreeMap<String, Taken>) -> Option<String> {
    let opens = "watches' records built unshared in the last minute";
    line(rose, opens, false)
}

/// The line that `opens` so and names what each kind built in `rose`
/// took, with the asks it was built of where `of_asks`.
fn line(rose: &BTreeMap<String, Taken>, opens: &str, of_asks: bool) -> Option<String> {
    let mut built: Vec<_> = rose.iter().filter(|(_, taken)| taken.made > 0).collect();
    built.sort_by(|(kind, taken), (other_kind, other)| {
        (other.nanoseconds.cmp(&taken.nanoseconds)).then_with(|| kind.cmp(other_kind))
    });
    let named = built.iter().take(KINDS_SAID).enumerate();
    let named = named.map(|(place, (kind, taken))| {
        let (made, asks) = (taken.made, taken.asks);
        let of = match (of_asks, place) {
            (false, _) => String::new(),
            (true, 0) => format!(" of {asks} asks"),
            (true, _) => format!(" of {asks}"),
        };
        let (milliseconds, rests) = (taken.nanoseconds / 1_000_000, taken.rests_said());
        format!("{kind} {made}{of} in {milliseconds} ms{rests}")
    });
    let named = named.collect::<Vec<_>>().join(", ");
    let more = match built.len().saturating_sub(KINDS_SAID) {
        0 => String::new(),
        more => format!("; and {more} more"),
    };
    (!built.is_empty()).then(|| format!("{opens}: {named}{more}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a kind took: `asks` asks, `made` builds and `milliseconds`.
    const fn took(asks: u64, made: u64, milliseconds: u64) -> Taken {
        Taken {
            asks,
            made,
            nanoseconds: milliseconds * 1_000_000,
            rests: Duration::ZERO,
        }
    }

    /// `taken`, of a kind its newest build rests for `milliseconds`.
    const fn resting(taken: Taken, milliseconds: u64) -> Taken {
        let rests = Duration::from_millis(milliseconds);
        Taken { rests, ..taken }
    }

    /// What each of `kinds` took, by its name.
    fn by_kind<const N: usize>(kinds: [(&str, Taken); N]) -> BTreeMap<String, Taken> {
        kinds.map(|(kind, taken)| (kind.to_owned(), taken)).into()
    }

    // The sharing is what the two figures are for: three watches asking
    // at one change are three asks and one build. A build is counted
    // with the ask it was made for in one step, so no reading between
    // the two finds a build with no ask.
    #[test]
    fn a_build_counts_its_ask_too_and_an_answer_from_one_already_made_an_ask_alone() {
        let building = Building::default();
        building.made("session", Duration::from_millis(5));
        building.asked("session");
        building.asked("session");
        building.asked("machine");
        assert_eq!(
            building.taken(),
            by_kind([("machine", took(1, 0, 0)), ("session", took(3, 1, 5))]),
            "each kind's asks, its builds and their time, apart"
        );
    }

    #[test]
    fn what_a_kind_took_between_two_readings_is_what_it_rose_by() {
        let before = by_kind([("machine", took(9, 3, 20)), ("session", took(40, 12, 340))]);
        let now = by_kind([
            ("cell", took(2, 1, 7)),
            ("machine", took(9, 3, 20)),
            ("session", took(45, 13, 400)),
        ]);
        assert_eq!(
            rose(&before, &now),
            by_kind([("cell", took(2, 1, 7)), ("session", took(5, 1, 60))]),
            "a kind first asked for since is whole, and one nothing asked for is left out"
        );
    }

    #[test]
    fn a_minute_s_builds_are_said_in_one_line_costliest_first() {
        let rose = by_kind([
            ("hypha", took(4, 0, 0)),
            ("machine", took(9, 3, 20)),
            ("session", took(40, 12, 340)),
        ]);
        assert_eq!(
            said(&rose).as_deref(),
            Some(
                "watches' records built in the last minute: session 12 of 40 asks in 340 ms, \
                 machine 3 of 9 in 20 ms"
            ),
            "by the time each took, and a kind only asked for is not named"
        );
    }

    // A node holds some thirty kinds, and its log stays a line a minute.
    #[test]
    fn a_line_names_six_kinds_and_counts_the_rest() {
        let kinds = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let rose = (kinds.into_iter().zip(1..))
            .map(|(kind, milliseconds)| (kind.to_owned(), took(2, 1, milliseconds)))
            .collect();
        assert_eq!(
            said(&rose).as_deref(),
            Some(
                "watches' records built in the last minute: h 1 of 2 asks in 8 ms, \
                 g 1 of 2 in 7 ms, f 1 of 2 in 6 ms, e 1 of 2 in 5 ms, d 1 of 2 in 4 ms, \
                 c 1 of 2 in 3 ms; and 2 more"
            ),
        );
    }

    #[test]
    fn a_minute_in_which_nothing_was_built_says_no_line() {
        assert_eq!(said(&by_kind([("session", took(3, 0, 0))])), None);
        assert_eq!(said(&BTreeMap::new()), None);
    }

    // A kind's rest is what its newest build set, not a sum: a minute's
    // reading says the rest it stands at, and of a kind nothing asked
    // for in the minute it says nothing.
    #[test]
    fn a_kinds_rest_is_the_one_its_newest_build_set_whatever_it_rose_by() {
        let building = Building::default();
        building.made("network", Duration::from_millis(7));
        building.rests("network", Duration::from_secs(3));
        building.rests("network", Duration::from_secs(4));
        let now = building.taken();
        assert_eq!(
            now,
            by_kind([("network", resting(took(1, 1, 7), 4_000))]),
            "the newest rest stands beside what the kind took"
        );
        let before = by_kind([("cell", resting(took(4, 2, 9), 2_000))]);
        let later = by_kind([
            ("cell", resting(took(4, 2, 9), 2_000)),
            ("network", resting(took(3, 2, 15), 4_000)),
        ]);
        assert_eq!(
            rose(&before, &later),
            by_kind([("network", resting(took(3, 2, 15), 4_000))]),
            "a kind that rose is said with its rest, and one nothing asked for is left out"
        );
    }

    // A kind built once a window is as every kind was, and its rest is
    // not said; one that rests longer is what the line is read for. A
    // rest is said to a tenth of a second, and one that is a window to
    // the tenth is said nowhere, in the line or the file.
    #[test]
    fn a_line_says_the_rest_of_each_kind_that_rests_longer_than_a_window() {
        let rose = by_kind([
            ("network", resting(took(96, 12, 172), 4_000)),
            ("said", resting(took(45, 45, 43), 1_000)),
            ("team", resting(took(45, 45, 31), 1_090)),
            ("session", resting(took(222, 37, 52), 1_640)),
        ]);
        assert_eq!(
            said(&rose).as_deref(),
            Some(
                "watches' records built in the last minute: network 12 of 96 asks in 172 ms \
                 with rests of 4 s, session 37 of 222 in 52 ms with rests of 1.6 s, \
                 said 45 of 45 in 43 ms, team 45 of 45 in 31 ms"
            ),
        );
        assert_eq!(
            ["network", "session", "said", "team"].map(|kind| rose[kind].rests_ms()),
            [Some(4_000), Some(1_640), None, None],
            "and its file is told the same, in milliseconds"
        );
    }

    // A build made for one watch alone is an ask and a build both, so
    // its line counts the builds and says no asks beside them.
    #[test]
    fn a_minute_s_unshared_builds_are_said_in_a_line_of_their_own() {
        let rose = by_kind([("machine", took(2, 2, 3)), ("session", took(5, 5, 80))]);
        assert_eq!(
            said_unshared(&rose).as_deref(),
            Some(
                "watches' records built unshared in the last minute: session 5 in 80 ms, \
                 machine 2 in 3 ms"
            ),
        );
        assert_eq!(said_unshared(&BTreeMap::new()), None);
    }
}
