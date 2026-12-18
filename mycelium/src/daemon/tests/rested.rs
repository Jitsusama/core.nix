//! A watch of a kind whose builds are costly: it is given the kind's
//! resting build, and is sent each change once the rest ends, on a
//! clock the test moves.

use rustix::time::{ClockId, clock_gettime};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::super::rested::RESTS_AT_MOST;
use super::*;

/// The one kind a [`Costly`] daemon holds.
const KIND: &str = "costly";

/// The processor time a [`Costly`] daemon's build takes: 1,500 times
/// it is three seconds, between a window and the longest rest.
const COST: Duration = Duration::from_millis(2);

/// The processor time this thread has taken so far.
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

/// A daemon of one kind, sharing its builds as a node does, each of
/// which takes [`COST`] of processor time.
struct Costly {
    told: watch::Sender<u64>,
    built: Built,
}

impl Costly {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            told: watch::Sender::new(0),
            built: Built::default(),
        })
    }

    /// Moves its record and counts the change.
    fn moves(&self) {
        self.told.send_modify(|told| *told += 1);
    }
}

impl Holds for Costly {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        BTreeMap::from([(KIND.to_owned(), vec!["moved"])])
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        (kind == KIND).then(|| {
            let moved = *self.told.borrow();
            takes(COST);
            let one = record(kind, "skiff", 1, json!({"moved": moved}));
            BTreeMap::from([(key(kind, "skiff"), Record::from(one))])
        })
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        (kind == KIND).then(|| self.told.subscribe())
    }

    fn health(&self) -> Map<String, Value> {
        Map::new()
    }

    fn built(&self) -> Option<&Built> {
        Some(&self.built)
    }
}

/// Starts a watch of `holds`'s kind, answering how far the newest
/// answer read from it says the kind moved, and what keeps its
/// `when` open, since the watch ends once that closes.
fn watched(holds: &Arc<Costly>) -> (watch::Receiver<u64>, watch::Sender<Option<Vec<String>>>) {
    let (answering, mut answers) = mpsc::channel::<String>(4);
    let (when, asked) = watch::channel(None);
    let (seeing, seen) = watch::channel(u64::MAX);
    let watching = (KIND.to_owned(), None, Vec::new(), Cut::default());
    let told = holds.told.subscribe();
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
            let moved = (0..9).find(|moved| answer.contains(&format!("\"moved\":{moved}")));
            seeing.send_replace(moved.expect("an answer says how far the kind moved"));
        }
    });
    (seen, when)
}

/// Waits until the watch read by `seen` was sent the kind moved
/// `moved` times, the longest rest and a window at the most.
async fn sent(seen: &mut watch::Receiver<u64>, moved: u64) {
    let within = RESTS_AT_MOST + BETWEEN_SENDS;
    let came = tokio::time::timeout(within, seen.wait_for(|seen| *seen == moved)).await;
    let came = came.is_ok_and(|came| came.is_ok());
    let newest = *seen.borrow();
    assert!(
        came,
        "the watch is sent change {moved} within the longest rest and a window: \
         {within:?} on, the newest it was sent is {newest}"
    );
}

// The node this is for built its carries, 17 ms a build, for every
// word any of its 334 sessions said, about once a second. A kind so
// costly is built less often and no change of it is dropped: a
// watch told of a change while its kind rests is given the resting
// build, and asks again the moment the rest ends.
#[tokio::test(start_paused = true)]
async fn a_watch_of_a_costly_kind_is_sent_each_change_once_its_kind_has_rested() {
    let holds = Costly::new();
    let (mut seen, _when) = watched(&holds);
    sent(&mut seen, 0).await;
    for change in 1..=2 {
        holds.moves();
        sent(&mut seen, change).await;
    }
    // Three builds say what the kind costs, and the third rests it.
    let third = Instant::now();
    holds.moves();
    tokio::time::sleep(BETWEEN_SENDS * 2).await;
    assert_eq!(
        *seen.borrow(),
        2,
        "two windows after a change made as its kind began a rest of three seconds \
         or more, the watch is not yet sent it"
    );
    holds.moves();
    sent(&mut seen, 4).await;
    let waited = third.elapsed();
    assert!(
        waited <= RESTS_AT_MOST,
        "it is sent both changes made in the rest once that ends, {waited:?} after \
         the build that began it"
    );
    holds.moves();
    sent(&mut seen, 5).await;
}
