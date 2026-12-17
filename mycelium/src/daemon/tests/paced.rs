//! Watches of two kinds, each told on its own, paced together: the
//! moment each kind is built and the moment each watch is sent a
//! change, on a clock the test moves.

use tokio::sync::mpsc;
use tokio::time::Instant;

use super::*;

/// The two kinds a [`Paired`] daemon holds.
const PAIR: [&str; 2] = ["session", "team"];

/// How often a stream moves a kind: never on a multiple of
/// [`BETWEEN_SENDS`], so no change falls due at the very moment a
/// watch asks.
const TICK: Duration = Duration::from_millis(70);

/// A daemon of two kinds, each told on its own, sharing its builds
/// as a node does, and noting the moment each kind is built and the
/// moment each build is asked as of.
struct Paired {
    told: [watch::Sender<u64>; 2],
    built: Built,
    builds: Mutex<Vec<(usize, Instant)>>,
    asked_as_of: Mutex<Vec<(usize, Instant)>>,
}

impl Paired {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            told: [watch::Sender::new(0), watch::Sender::new(0)],
            built: Built::default(),
            builds: Mutex::new(Vec::new()),
            asked_as_of: Mutex::new(Vec::new()),
        })
    }

    /// Moves the record of the kind at `at` of [`PAIR`] and counts
    /// the change, answering how far it has moved.
    fn moves(&self, at: usize) -> u64 {
        let mut moved = 0;
        self.told[at].send_modify(|told| {
            *told += 1;
            moved = *told;
        });
        moved
    }

    /// The moments the kind at `at` of [`PAIR`] was built, in order.
    fn built_at(&self, at: usize) -> Vec<Instant> {
        let builds = self.builds.lock().expect("its builds");
        let of_kind = builds.iter().filter(|(kind, _)| *kind == at);
        of_kind.map(|(_, when)| *when).collect()
    }
}

impl Holds for Paired {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        let kind = |kind: &&str| ((*kind).to_owned(), vec!["moved"]);
        PAIR.iter().map(kind).collect()
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        let at = PAIR.iter().position(|one| *one == kind)?;
        let mut builds = self.builds.lock().expect("its builds");
        builds.push((at, Instant::now()));
        let moved = *self.told[at].borrow();
        let one = record(kind, "skiff", 1, json!({"moved": moved}));
        Some(BTreeMap::from([(key(kind, "skiff"), Record::from(one))]))
    }

    fn records_at(&self, kind: &str, moment: Option<Instant>) -> Option<BTreeMap<String, Record>> {
        let at = PAIR.iter().position(|one| *one == kind)?;
        let mut asked = self.asked_as_of.lock().expect("its asks");
        asked.extend(moment.map(|moment| (at, moment)));
        drop(asked);
        self.records(kind)
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        let at = PAIR.iter().position(|one| *one == kind)?;
        Some(self.told[at].subscribe())
    }

    fn health(&self) -> Map<String, Value> {
        Map::new()
    }

    fn built(&self) -> Option<&Built> {
        Some(&self.built)
    }
}

/// A watch running of one of a [`Paired`] daemon's kinds: how far it
/// was last sent that kind moved and the moment that answer came,
/// and what keeps its `when` open, as its connection would, since
/// the watch ends once that closes.
type Running = (
    watch::Receiver<Option<(u64, Instant)>>,
    watch::Sender<Option<Vec<String>>>,
);

/// Starts watch `id` of the kind at `at` of `holds`'s [`PAIR`], its
/// answers read as they come, as a client keeping up reads them.
fn watch_paired(holds: &Arc<Paired>, at: usize, id: usize) -> Running {
    let (answering, mut answers) = mpsc::channel(4);
    let (when, asked) = watch::channel(None);
    let (seeing, seen) = watch::channel(None);
    tokio::spawn(keep_watching(
        Arc::clone(holds),
        json!(id),
        (PAIR[at].to_owned(), None, Vec::new()),
        holds.told[at].subscribe(),
        asked,
        answering,
    ));
    tokio::spawn(async move {
        while let Some(answer) = answers.recv().await {
            if let Some(came) = read(&answer) {
                seeing.send_replace(Some(came));
            }
        }
    });
    (seen, when)
}

/// How far an answer says its kind moved, from its records whole or
/// from its change, and the moment it is read at.
fn read(answer: &str) -> Option<(u64, Instant)> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let records = ["records", "changed"]
        .iter()
        .find_map(|named| answer.get(named))?;
    let moved = records.get(0)?.get("moved")?.as_u64()?;
    Some((moved, Instant::now()))
}

/// A watch of each of `holds`'s kinds, each sent its kind whole.
async fn watching_both(holds: &Arc<Paired>) -> [Running; 2] {
    let mut running = [watch_paired(holds, 0, 0), watch_paired(holds, 1, 1)];
    for (seen, _when) in &mut running {
        let first = seen.wait_for(Option::is_some).await;
        first.expect("its first answer");
    }
    running
}

// A node of 349 sessions, as a profile reads it: its watches of
// the sessions, the teams, the cells and the networks each say a
// line 1.28 s after its last, each at a moment of its own, and meet
// within 50 ms two times in five. A watch that waits its own window
// from its own waking has its kind built at its own moment, of its
// own reading of the node: the teams are made for their own build
// and again for the cells' and the networks', and the model of the
// cells and the networks for each of those two.
#[tokio::test(start_paused = true)]
async fn kinds_whose_words_fall_apart_are_built_at_one_moment() {
    let holds = Paired::new();
    let _running = watching_both(&holds).await;
    // A team's word falls a third of a window after a session's, and
    // the session's next well under a window after that, over and over.
    for _ in 0..12 {
        holds.moves(0);
        tokio::time::sleep(Duration::from_millis(330)).await;
        holds.moves(1);
        tokio::time::sleep(Duration::from_millis(440)).await;
    }
    let (sessions, teams) = (holds.built_at(0), holds.built_at(1));
    assert!(
        sessions.len() > 5,
        "the sessions are built window after window: {sessions:?}"
    );
    assert_eq!(
        sessions[1..],
        teams[1..],
        "past each kind's first build, a moment that builds one builds the other"
    );
}

// The same node reads its machines for its cells' build, again for
// its networks' and again for the machines' own, a moment apart:
// a daemon asked for a kind is told nothing of the moment its
// watch waited to, so it can't know two kinds are built at one.
#[tokio::test(start_paused = true)]
async fn the_kinds_built_at_one_moment_are_each_asked_as_of_it() {
    let holds = Paired::new();
    let _running = watching_both(&holds).await;
    holds.moves(0);
    tokio::time::sleep(BETWEEN_SENDS / 3).await;
    holds.moves(1);
    tokio::time::sleep(BETWEEN_SENDS * 2).await;
    let built = [holds.built_at(0)[1], holds.built_at(1)[1]];
    let mut asked = holds.asked_as_of.lock().expect("its asks").clone();
    asked.sort_unstable();
    assert_eq!(
        asked,
        [(0, built[0]), (1, built[1])],
        "each kind's build past its first is asked as of the moment it is built at"
    );
    assert_eq!(built[0], built[1], "which is one moment for the two");
}

// The same node: a watch woken while another kind's already waits
// out its window waits a whole window of its own, so its change is
// sent as much later as its word came.
#[tokio::test(start_paused = true)]
async fn a_kind_woken_while_another_waits_is_sent_its_change_at_the_others_moment() {
    let holds = Paired::new();
    let mut running = watching_both(&holds).await;
    let began = Instant::now();
    holds.moves(0);
    tokio::time::sleep(BETWEEN_SENDS / 2).await;
    let moved = holds.moves(1);
    let (seen, _when) = &mut running[1];
    let sent = seen.wait_for(|now| now.is_some_and(|(far, _)| far == moved));
    let (_, came) = (*sent.await.expect("its change")).expect("an answer");
    assert_eq!(
        came - began,
        BETWEEN_SENDS,
        "the team's word, said half a window into the session's, is sent at that \
         window's end, not half a window past it"
    );
}

#[tokio::test(start_paused = true)]
async fn no_kind_is_built_twice_in_a_window_however_two_kinds_words_fall() {
    let holds = Paired::new();
    // Two watches of each kind, each begun at a change of its own, so
    // they wake at different moments.
    let mut running = Vec::new();
    for id in 0..4 {
        running.push(watch_paired(&holds, id % 2, id));
        holds.moves(id % 2);
        tokio::time::sleep(TICK).await;
    }
    for turn in 0..60 {
        holds.moves(turn % 2);
        tokio::time::sleep(TICK).await;
    }
    for (at, kind) in PAIR.iter().enumerate() {
        let built = holds.built_at(at);
        let close = built
            .windows(2)
            .find(|pair| pair[1] - pair[0] < BETWEEN_SENDS);
        assert_eq!(
            close, None,
            "the {kind} kind is built at most once each BETWEEN_SENDS: {built:?}"
        );
    }
    let last = [holds.moves(0), holds.moves(1)];
    let by = Instant::now() + 2 * BETWEEN_SENDS + TICK;
    for (id, (seen, _when)) in running.iter_mut().enumerate() {
        let caught_up =
            |now: &Option<(u64, Instant)>| now.is_some_and(|(far, _)| far == last[id % 2]);
        let sent = tokio::time::timeout_at(by, seen.wait_for(caught_up));
        assert!(
            matches!(sent.await, Ok(Ok(_))),
            "watch {id} is sent its kind's last change within twice BETWEEN_SENDS"
        );
    }
}
