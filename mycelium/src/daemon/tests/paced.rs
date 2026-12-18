//! Watches of two kinds, each told on its own, paced together: the
//! moment each kind is built and the moment each watch is sent a
//! change, on a clock the test moves.

use std::sync::mpsc::{Receiver, Sender, channel};

use tokio::sync::{mpsc, oneshot};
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
    slow: Mutex<Option<Slow>>,
}

/// A build a [`Paired`] daemon takes its time over, as a node's
/// build of many records does: how many builds it makes first, what
/// says that one is begun, and what it waits on to end it.
type Slow = (usize, oneshot::Sender<()>, Receiver<()>);

impl Paired {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            told: [watch::Sender::new(0), watch::Sender::new(0)],
            built: Built::default(),
            builds: Mutex::new(Vec::new()),
            asked_as_of: Mutex::new(Vec::new()),
            slow: Mutex::new(None),
        })
    }

    /// Has its next build but `first` take its time: what says that
    /// build is begun, and what ends it.
    fn slows_after(&self, first: usize) -> (oneshot::Receiver<()>, Sender<()>) {
        let (begun, begins) = oneshot::channel();
        let (ending, ends) = channel();
        *self.slow.lock().expect("its slow build") = Some((first, begun, ends));
        (begins, ending)
    }

    /// Waits out the build that is its turn to be slow, where this
    /// one is.
    fn takes_its_time(&self) {
        let mut slow = self.slow.lock().expect("its slow build");
        let Some((first, ..)) = slow.as_mut() else {
            return;
        };
        if *first > 0 {
            *first -= 1;
            return;
        }
        let (_, begun, ends) = slow.take().expect("the slow build");
        drop(slow);
        begun.send(()).expect("the test waits on it");
        ends.recv().expect("the test ends it");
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
        drop(builds);
        let moved = *self.told[at].borrow();
        self.takes_its_time();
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
        (PAIR[at].to_owned(), None, Vec::new(), Cut::default()),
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

/// Notes the moment each answer past its first comes to the watch
/// `running`, and moves both of `holds`'s kinds as each does, as on
/// a node whose kinds move again before a watch has sent.
fn moved_at_each_send(holds: &Arc<Paired>, running: &Running) -> Arc<Mutex<Vec<Instant>>> {
    let sends = Arc::new(Mutex::new(Vec::new()));
    let (holds, noted) = (Arc::clone(holds), Arc::clone(&sends));
    let mut seen = running.0.clone();
    tokio::spawn(async move {
        while seen.changed().await.is_ok() {
            let came = seen.borrow_and_update().map(|(_, came)| came);
            noted.lock().expect("its sends").extend(came);
            holds.moves(0);
            holds.moves(1);
        }
    });
    sends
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

// A node whose sessions say a word many times a second, as a
// profile reads it: each of its kinds moves again before its watch
// has sent, so each watch is woken the moment its send ends. The
// kinds built at one moment are built one after another, each
// taking its milliseconds, so each watch's send ends that much
// after the one before's, and a watch that counts its window from
// the end of its own send asks that much after the first: the
// kinds are back at a moment each, however they began.
#[tokio::test(start_paused = true)]
async fn kinds_whose_builds_take_time_stay_at_one_moment_while_both_keep_moving() {
    let holds = Paired::new();
    let _running = watching_both(&holds).await;
    holds.moves(0);
    holds.moves(1);
    let (begun, ending) = holds.slows_after(1);
    begun.await.expect("the second kind built at their moment");
    holds.moves(0);
    holds.moves(1);
    // Ten milliseconds on the first kind's watch has sent and is
    // woken; thirty more, and the second kind's build ends.
    tokio::time::advance(Duration::from_millis(10)).await;
    tokio::time::advance(Duration::from_millis(30)).await;
    ending.send(()).expect("a build that waits on it");
    tokio::time::sleep(BETWEEN_SENDS * 2).await;
    let (sessions, teams) = (holds.built_at(0), holds.built_at(1));
    assert_eq!(
        (sessions.len(), teams.len()),
        (3, 3),
        "each kind is built whole, at their first moment and at their next"
    );
    assert_eq!(
        sessions[2], teams[2],
        "the next moment that builds one builds the other"
    );
}

// The pace a viewer is owed stands, whatever a moment's builds
// took: a watch whose kind is built late at one moment and at once
// at the next is sent no sooner than a window after its last send,
// so no watch is sent more than ten times in any ten windows.
#[tokio::test(start_paused = true)]
async fn a_watch_is_sent_at_most_ten_times_in_any_ten_windows() {
    let holds = Paired::new();
    let running = watching_both(&holds).await;
    let sends = [0, 1].map(|at| moved_at_each_send(&holds, &running[at]));
    holds.moves(0);
    holds.moves(1);
    // The second kind built at their first moment takes forty
    // milliseconds, and every build after it none.
    let (begun, ending) = holds.slows_after(1);
    begun.await.expect("the second kind built at their moment");
    tokio::time::advance(Duration::from_millis(40)).await;
    ending.send(()).expect("a build that waits on it");
    tokio::time::sleep(BETWEEN_SENDS * 13).await;
    for (kind, sends) in PAIR.iter().zip(&sends) {
        let sends = sends.lock().expect("its sends").clone();
        assert!(
            sends.len() > 11,
            "the {kind} watch is sent window after window: {sends:?}"
        );
        let crowded = sends
            .windows(11)
            .find(|span| span[10] - span[0] < BETWEEN_SENDS * 10);
        assert_eq!(
            crowded, None,
            "the {kind} watch is sent eleven times within ten windows"
        );
    }
}

// The same node: the last kind built at a moment is built as long
// after it as the kinds before it took. Dated by when it was built,
// it is found built within the window where it is the first asked
// at the next moment, so its watches are given the build they hold
// and each asks again at a moment of its own.
#[tokio::test(start_paused = true)]
async fn a_kind_built_last_at_one_moment_is_built_anew_first_at_the_next() {
    let holds = Paired::new();
    let moment = Instant::now();
    let late = Duration::from_millis(40);
    tokio::time::advance(late).await;
    let told = holds.moves(0);
    let first = holds.built.records_at(&*holds, PAIR[0], told, Some(moment));
    assert!(
        first.is_some_and(|given| given.until.is_none()),
        "the first moment's build is made for its asker"
    );
    tokio::time::advance(BETWEEN_SENDS.saturating_sub(late)).await;
    let told = holds.moves(0);
    let next = Some(moment + BETWEEN_SENDS);
    let given = holds.built.records_at(&*holds, PAIR[0], told, next);
    assert!(
        given.is_some_and(|given| given.until.is_none()),
        "a window after the moment it was built as of, it is built anew"
    );
    assert_eq!(holds.built_at(0).len(), 2);
}

// The same node: a page opens a watch of a kind between two
// moments, and its first answer builds the kind then. The kind's
// watches woken are found behind that build at their moment, and
// each asks again a window from its own finding, a moment no other
// kind's watch hears of: the kinds woken since are built at
// another.
#[tokio::test(start_paused = true)]
async fn a_kind_found_behind_asks_again_at_the_moment_the_kinds_woken_since_ask_at() {
    let holds = Paired::new();
    let _running = watching_both(&holds).await;
    tokio::time::sleep(BETWEEN_SENDS).await;
    holds.moves(0);
    holds.moves(1);
    tokio::time::sleep(BETWEEN_SENDS / 2).await;
    // A page's watch of the sessions, opened half a window before
    // the moment the two wait for and closed once it is answered.
    let (mut seen, when) = watch_paired(&holds, 0, 2);
    let first = seen.wait_for(Option::is_some).await;
    first.expect("its first answer");
    drop(when);
    let ended = seen.changed().await;
    ended.expect_err("a watch whose page closed it ends");
    holds.moves(0);
    tokio::time::sleep(BETWEEN_SENDS / 2).await;
    // The sessions' watch is behind the page's build now, and the
    // teams move a quarter of a window on.
    tokio::time::sleep(BETWEEN_SENDS / 4).await;
    holds.moves(1);
    tokio::time::sleep(BETWEEN_SENDS * 2).await;
    let (sessions, teams) = (holds.built_at(0), holds.built_at(1));
    assert_eq!(
        sessions.last(),
        teams.last(),
        "the moment the sessions are built anew at builds the teams: \
         {sessions:?} and {teams:?}"
    );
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
