//! Watches of kinds whose builds are costly: each is given its kind's
//! resting build, and is sent each change once the rest ends, at the
//! moment the other kinds are built at, on a clock the test moves.

use rustix::time::{ClockId, clock_gettime};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::super::building::Building;
use super::super::rested::RESTS_AT_MOST;
use super::*;

/// The processor time a [`Costly`] daemon's build takes: 1,500 times
/// it is three seconds, between a window and the longest rest.
const COST: Duration = Duration::from_millis(2);

/// The processor time this thread has taken so far, read by the
/// test's own hand: a daemon that counted a rest from another clock
/// would not pass by agreeing with itself.
fn spent() -> Duration {
    let spent = clock_gettime(ClockId::ThreadCPUTime);
    let seconds = u64::try_from(spent.tv_sec).expect("a count of seconds");
    let nanoseconds = u32::try_from(spent.tv_nsec).expect("a count of nanoseconds");
    Duration::new(seconds, nanoseconds)
}

/// Takes `cost` of this thread's processor time, as a build of many
/// records does: what a kind's rest is counted from, which no clock
/// a test moves says and no wait takes.
pub(in crate::daemon) fn takes(cost: Duration) {
    let began = spent();
    while spent().saturating_sub(began) < cost {
        std::hint::spin_loop();
    }
}

/// A daemon of kinds each told on its own, sharing its builds as a
/// node does, each build taking its kind's processor time, and
/// noting the moment each kind is built.
struct Costly {
    kinds: Vec<(&'static str, Duration, watch::Sender<u64>)>,
    built: Built,
    builds: Mutex<Vec<(&'static str, Instant)>>,
}

impl Costly {
    /// One holding each of `kinds`, a build of which takes the
    /// processor time beside it. The process keeps one count of its
    /// builds by kind, so a test names kinds no other does.
    fn of<const N: usize>(kinds: [(&'static str, Duration); N]) -> Arc<Self> {
        let kinds = kinds.map(|(kind, cost)| (kind, cost, watch::Sender::new(0)));
        Arc::new(Self {
            kinds: kinds.into(),
            built: Built::default(),
            builds: Mutex::new(Vec::new()),
        })
    }

    /// Moves `kind`'s record and counts the change.
    fn moves(&self, kind: &str) {
        let told = self.kinds.iter().find(|(held, ..)| *held == kind);
        let (.., told) = told.expect("a kind it holds");
        told.send_modify(|told| *told += 1);
    }

    /// The moments `kind` was built at, in order.
    fn built_at(&self, kind: &str) -> Vec<Instant> {
        let builds = self.builds.lock().expect("its builds");
        let of_kind = builds.iter().filter(|(built, _)| *built == kind);
        of_kind.map(|(_, at)| *at).collect()
    }
}

impl Holds for Costly {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        let kinds = self.kinds.iter();
        kinds
            .map(|(kind, ..)| ((*kind).to_owned(), vec!["moved"]))
            .collect()
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        let (held, cost, told) = self.kinds.iter().find(|(held, ..)| *held == kind)?;
        let moved = *told.borrow();
        self.builds
            .lock()
            .expect("its builds")
            .push((*held, Instant::now()));
        takes(*cost);
        let one = record(kind, "skiff", 1, json!({"moved": moved}));
        Some(BTreeMap::from([(key(kind, "skiff"), Record::from(one))]))
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        let held = self.kinds.iter().find(|(held, ..)| *held == kind)?;
        Some(held.2.subscribe())
    }

    fn health(&self) -> Map<String, Value> {
        Map::new()
    }

    fn built(&self) -> Option<&Built> {
        Some(&self.built)
    }
}

/// A watch running: how far the newest answer read from it says its
/// kind moved, and what keeps its `when` open, since the watch ends
/// once that closes.
type Watched = (watch::Receiver<u64>, watch::Sender<Option<Vec<String>>>);

/// Starts a watch of `holds`'s `kind`.
fn watched(holds: &Arc<Costly>, kind: &str) -> Watched {
    let (answering, mut answers) = mpsc::channel::<String>(4);
    let (when, asked) = watch::channel(None);
    let (seeing, seen) = watch::channel(u64::MAX);
    let watching = (kind.to_owned(), None, Vec::new(), Cut::default());
    let told = holds.told(kind).expect("a kind it holds");
    let holds = Arc::clone(holds);
    tokio::spawn(keep_watching(
        holds,
        json!(1),
        watching,
        told,
        asked,
        answering,
    ));
    tokio::spawn(async move {
        while let Some(answer) = answers.recv().await {
            let moved = (0..99).rev().find(|moved| {
                let says = format!("\"moved\":{moved}");
                answer.contains(&says)
            });
            seeing.send_replace(moved.expect("an answer says how far the kind moved"));
        }
    });
    (seen, when)
}

/// Waits until the watch read by `seen` was sent its kind moved
/// `moved` times: the longest rest, the window its watch then waits
/// for the moment the kinds are built at, and one more for the send.
async fn sent(seen: &mut watch::Receiver<u64>, moved: u64) {
    let within = RESTS_AT_MOST + BETWEEN_SENDS * 2;
    let came = tokio::time::timeout(within, seen.wait_for(|seen| *seen == moved)).await;
    let came = came.is_ok_and(|came| came.is_ok());
    let newest = *seen.borrow();
    assert!(
        came,
        "the watch is sent change {moved} within the longest rest and two windows: \
         {within:?} on, the newest it was sent is {newest}"
    );
}

// The node this is for built its carries, 17 ms a build, for every
// word any of its 334 sessions said, about once a second. A kind so
// costly is built less often and no change of it is dropped: a
// watch told of a change while its kind rests is given the resting
// build, sleeps out the rest, and asks once more when it is over,
// not window after window meanwhile. So is a watch begun in the
// rest, whose first answer is that build, and one whose client asks
// its `when` again in the rest: no word of a change is still to come
// to wake either, and each is owed the change the build lacks.
#[tokio::test(start_paused = true)]
async fn a_watch_of_a_costly_kind_is_sent_each_change_once_its_kind_has_rested() {
    let kind = "costly-alone";
    let holds = Costly::of([(kind, COST)]);
    let (mut seen, when) = watched(&holds, kind);
    sent(&mut seen, 0).await;
    for change in 1..=2 {
        holds.moves(kind);
        sent(&mut seen, change).await;
    }
    // Three builds say what the kind costs, and the third rests it.
    let third = Instant::now();
    holds.moves(kind);
    // A window and a half on the watch has asked once and found the
    // kind resting; its client then asks its `when` again.
    tokio::time::sleep(BETWEEN_SENDS * 3 / 2).await;
    when.send_replace(None);
    // The rest of two windows, of a rest of three or more.
    tokio::time::sleep(BETWEEN_SENDS / 2).await;
    assert_eq!(
        *seen.borrow(),
        2,
        "two windows after a change made as its kind began a rest of three seconds \
         or more, the watch is not yet sent it"
    );
    holds.moves(kind);
    // A watch begun now is told of nothing more until the rest ends.
    let (mut late, _late_when) = watched(&holds, kind);
    sent(&mut late, 2).await;
    sent(&mut seen, 4).await;
    let waited = third.elapsed();
    // A tick of the timer past the bound, which a rest that ends
    // between two ticks takes.
    assert!(
        waited <= RESTS_AT_MOST + BETWEEN_SENDS + Duration::from_millis(1),
        "it is sent both changes made in the rest a window after that ends at the \
         most, {waited:?} after the build that began it"
    );
    sent(&mut late, 4).await;
    assert_eq!(
        Building::of_process().taken()[kind].asks,
        8,
        "its first answer, two changes, one ask that found the kind resting, its \
         `when` asked again and one once the rest was over; and of the watch begun \
         in the rest its first answer and one once the rest was over: neither \
         asked window after window while the kind rested"
    );
    holds.moves(kind);
    sent(&mut seen, 5).await;
    sent(&mut late, 5).await;
}

// A node makes some things once for the kinds built at one moment:
// its machines are read once for its cells and its networks, and
// its teams made once for both. Two kinds that rest unlike, each
// asked the moment its own rest ended, would never again be built
// at one moment, and each would read and make those for itself. A
// watch whose kind has rested is woken as a change wakes it, so it
// asks at the moment the watches woken beside it wait for.
#[tokio::test(start_paused = true)]
async fn kinds_that_rest_unlike_are_still_built_at_one_moment() {
    let kinds = ["costly-beside", "dearer-beside"];
    let holds = Costly::of([(kinds[0], COST), (kinds[1], COST + COST / 10)]);
    let mut running = kinds.map(|kind| watched(&holds, kind));
    for (seen, _when) in &mut running {
        sent(seen, 0).await;
    }
    // One kind's word falls a third of a window after the other's,
    // over and over, for fifteen seconds.
    for _ in 0..20 {
        holds.moves(kinds[0]);
        tokio::time::sleep(Duration::from_millis(330)).await;
        holds.moves(kinds[1]);
        tokio::time::sleep(Duration::from_millis(440)).await;
    }
    let built = kinds.map(|kind| holds.built_at(kind));
    assert!(
        (5..=6).contains(&built[0].len()),
        "a kind that rests three seconds or more is built a window apart until \
         three builds say what it costs, and then each four or five seconds: {:?}",
        built[0]
    );
    assert_eq!(
        built[0][1..],
        built[1][1..],
        "past each kind's first build, a moment that builds one builds the other"
    );
}
