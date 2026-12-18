//! The tests of the one budget of dials a node keeps (RETRIES.md):
//! how many of its ways are dialled at once and how close together,
//! what a wait is drawn by, what the network's return and a clock
//! that jumps do to ways that wait, and the turn a window asks of the
//! node before it dials. On 9 December 2026 a tunnel coming back
//! woke all 55 waiting links of one machine in a single look. Time
//! stands still in each but for what the test waits on.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::net::UnixStream;

use super::*;
use crate::link::moved::{Moved, Sends, Watching};
use crate::link::refused::Bringing;

/// How a way in to an agents' machine that reaches nothing fails.
#[derive(Clone, Copy)]
pub(super) enum Fails {
    /// At the dial itself, once it has hung this long.
    Dialling(Duration),
    /// As a link that never came up, its far end closed before any
    /// hello.
    Unheard,
}

/// One of a node's ways in to the machines it keeps, the one numbered
/// `number`, dialled as SSH is: it starts no provider's program. Each dial
/// tells `dialled` which machine and when, and fails as `fails` says.
struct PlayedWorker {
    number: usize,
    dialled: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    fails: Fails,
}

impl PlayedWorker {
    fn name(&self) -> String {
        format!("rook-{:02}", self.number)
    }
}

impl Dial for PlayedWorker {
    fn describe(&self) -> String {
        format!("a way in to {}", self.name())
    }

    fn machine(&self) -> Option<String> {
        Some(self.name())
    }

    fn lasting(&self) -> Option<String> {
        Some(format!("ssh {}", self.name()))
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let _ = self
            .dialled
            .send((self.number, tokio::time::Instant::now()));
        let (fails, name) = (self.fails, self.name());
        async move {
            match fails {
                Fails::Dialling(hangs) => {
                    tokio::time::sleep(hangs).await;
                    Err(io::Error::new(
                        io::ErrorKind::NetworkUnreachable,
                        format!("no network reaches {name}"),
                    ))
                }
                Fails::Unheard => Ok(piped(tokio::io::duplex(64).0)),
            }
        }
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        let mut there = vec![format!("into-{}", self.name())];
        there.extend_from_slice(words);
        there
    }
}

/// The address a machine sends from, its last part `last`.
fn at(last: u8) -> Sends {
    Sends {
        v4: Some(std::net::IpAddr::from([192, 0, 2, last])),
        v6: None,
    }
}

/// Skiff's node keeping ways in to agents' machines that reach nothing.
pub(super) struct Keeping {
    /// What skiff sends from, as its kernel would say.
    pub(super) sends: Arc<Mutex<Sends>>,
    /// Which machine is dialled and when, each time from here on.
    dials: mpsc::UnboundedReceiver<(usize, tokio::time::Instant)>,
    /// What its ways tell of their dials by, for a way added later.
    pub(super) tells: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    refusals: Refusals,
    pub(super) store: Memory,
    ways: Vec<tokio::task::JoinHandle<Linked>>,
    _watching: Watching,
    dir: tempfile::TempDir,
}

impl Drop for Keeping {
    fn drop(&mut self) {
        for way in &self.ways {
            way.abort();
        }
    }
}

impl Keeping {
    /// Keeps the way `dial` beside those kept already.
    pub(super) fn keep(&mut self, dial: impl Dial) {
        self.keep_named(dial, 1);
    }

    /// Keeps the way `dial` beside those kept already, as a links
    /// file's read numbered `write`, counted from one, names it, and
    /// answers what names it.
    pub(super) fn keep_named(&mut self, dial: impl Dial, write: u64) -> link::discovery::Naming {
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let (naming, named) = link::discovery::naming(write);
        self.ways.push(tokio::spawn(keep_linked(
            Arc::new(dial),
            self.store.clone(),
            membership,
            (None, starting_in(self.dir.path()), self.refusals.clone()),
            Whose::Given(named),
            || false,
        )));
        naming
    }

    /// Keeps the way numbered `number`, which reaches nothing and
    /// fails as `fails` says, as a links file's read numbered `write`
    /// names it, and answers what names it.
    pub(super) fn keep_failing(
        &mut self,
        number: usize,
        fails: Fails,
        write: u64,
    ) -> link::discovery::Naming {
        let dialled = self.tells.clone();
        let worker = PlayedWorker {
            number,
            dialled,
            fails,
        };
        self.keep_named(worker, write)
    }

    /// What lets a machine's link rest and has it dialled again.
    pub(super) fn at_rest(&self) -> &link::at_rest::AtRest {
        &self.refusals.at_rest
    }

    /// Keeps a way in to `machine` that reaches it, beside those
    /// kept already.
    pub(super) fn keep_reached(&mut self, machine: &str) {
        let reached = Reached::at(machine, &self.tells);
        self.keep(reached);
    }

    /// Each dial since this was last asked: which machine, and how long
    /// after `since`.
    pub(super) fn dialled(&mut self, since: tokio::time::Instant) -> Vec<(usize, Duration)> {
        let mut dialled = Vec::new();
        while let Ok((machine, at)) = self.dials.try_recv() {
            dialled.push((machine, at - since));
        }
        dialled
    }

    /// Moves skiff's addresses once `millis` have passed since
    /// `since`: half a second past a whole one, to be counted at the
    /// look half a second on.
    pub(super) async fn moves_at(&self, since: tokio::time::Instant, millis: u64) {
        tokio::time::sleep_until(since + Duration::from_millis(millis)).await;
        let mut sends = self.sends.lock().expect("what it sends from");
        *sends = if *sends == at(9) { at(5) } else { at(9) };
    }
}

/// Skiff's node keeping `ways` ways in to agents' machines from now, each
/// failing as `fails` says, its turns taken from `bringing`.
pub(super) fn keeping(ways: usize, fails: Fails, bringing: Bringing) -> Keeping {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let sends = Arc::new(Mutex::new(at(9)));
    let moved = Moved::default();
    let said = Arc::clone(&sends);
    let watching = moved.watch_by(
        move |_| *said.lock().expect("what it sends from"),
        Duration::from_secs(1),
    );
    let refusals = Refusals {
        bringing,
        moved,
        ..Refusals::default()
    };
    let (dialled, dials) = mpsc::unbounded_channel();
    let mut node = Keeping {
        sends,
        dials,
        tells: dialled.clone(),
        refusals,
        store: Memory::default(),
        ways: Vec::new(),
        _watching: watching,
        dir,
    };
    for number in 0..ways {
        node.keep(PlayedWorker {
            number,
            dialled: dialled.clone(),
            fails,
        });
    }
    node
}

/// The most of `dialled` that start in any stretch `within` long,
/// counted from each dial to just short of `within` after it.
fn most_within(dialled: &[(usize, Duration)], within: Duration) -> usize {
    let mut at: Vec<Duration> = dialled.iter().map(|(_, at)| *at).collect();
    at.sort_unstable();
    (at.iter())
        .map(|from| {
            (at.iter())
                .filter(|then| *then >= from && **then < *from + within)
                .count()
        })
        .max()
        .unwrap_or(0)
}

/// How often each machine is among `dialled`.
fn times_each(dialled: &[(usize, Duration)]) -> BTreeMap<usize, usize> {
    let mut times = BTreeMap::new();
    for (machine, _) in dialled {
        *times.entry(*machine).or_insert(0) += 1;
    }
    times
}

pub(super) const SECOND: Duration = Duration::from_secs(1);

// A way over SSH took no turn: an agents' machine that started dialled
// every machine beside it in the same instant, and each of those came back
// at it two seconds on, in step.
#[tokio::test(start_paused = true)]
async fn a_node_that_starts_dials_its_ways_two_a_second_whatever_dials_them() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(55, Fails::Dialling(SECOND), Bringing::default());
    tokio::time::sleep(Duration::from_secs(180)).await;
    let dialled = node.dialled(began);
    assert_eq!(
        most_within(&dialled, SECOND),
        2,
        "no second of its first three minutes holds more than two dials begun"
    );
    let mut first = BTreeMap::new();
    for (machine, at) in &dialled {
        first.entry(*machine).or_insert(*at);
    }
    assert_eq!(first.len(), 55, "and every way is dialled");
    assert_eq!(
        first.values().max(),
        Some(&Duration::from_secs(27)),
        "the fifty-fifth for the first time 27 seconds after the first, each in the order \
         it asked"
    );
}

#[tokio::test(start_paused = true)]
async fn no_more_than_four_dials_are_in_flight_whatever_dials_them() {
    let began = tokio::time::Instant::now();
    let hangs = Duration::from_secs(3);
    let mut node = keeping(55, Fails::Dialling(hangs), Bringing::default());
    tokio::time::sleep(Duration::from_secs(180)).await;
    let dialled = node.dialled(began);
    assert!(
        dialled.len() > 55,
        "every way is dialled in three minutes, and some again: {}",
        dialled.len()
    );
    assert_eq!(
        most_within(&dialled, hangs),
        4,
        "each dial hangs the three seconds a silent one holds its turn, and no three \
         seconds hold more than four begun"
    );
}

// The move woke every waiting way in the look that counted it.
#[tokio::test(start_paused = true)]
async fn the_networks_return_has_each_waiting_way_dialled_once_and_two_a_second() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(55, Fails::Unheard, Bringing::default());
    // No link ever came up, so by now each way waits ten minutes and
    // none is due for eight more.
    tokio::time::sleep(Duration::from_secs(1130)).await;
    node.dialled(began);
    let moved = tokio::time::Instant::now();
    node.moves_at(moved, 500).await;
    tokio::time::sleep_until(moved + Duration::from_secs(50)).await;
    let dialled = node.dialled(moved);
    assert_eq!(
        times_each(&dialled).values().copied().collect::<Vec<_>>(),
        vec![1; 55],
        "each way is dialled once for the move: {dialled:?}"
    );
    assert_eq!(
        most_within(&dialled, SECOND),
        2,
        "and no second holds more than two of those dials"
    );
    let soonest = dialled.iter().map(|(_, at)| *at).min();
    assert_eq!(
        soonest,
        Some(Duration::from_secs(5)),
        "the first once the address counted at one second has stood four"
    );
}

// Each move hurried each way again, three times in ten minutes, and
// started over the waits of one that had come up.
#[tokio::test(start_paused = true)]
async fn a_network_that_returns_in_pieces_has_each_waiting_way_dialled_once() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(55, Fails::Unheard, Bringing::default());
    tokio::time::sleep(Duration::from_secs(1130)).await;
    node.dialled(began);
    let moved = tokio::time::Instant::now();
    // Three moves two seconds apart, counted at one, three and five
    // seconds, and a fourth while the ways the return woke are still
    // being dialled.
    for millis in [500, 2_500, 4_500, 15_500] {
        node.moves_at(moved, millis).await;
    }
    tokio::time::sleep_until(moved + Duration::from_secs(55)).await;
    let dialled = node.dialled(moved);
    assert_eq!(
        times_each(&dialled).values().copied().collect::<Vec<_>>(),
        vec![1; 55],
        "each way is dialled once for the whole of it: {dialled:?}"
    );
    let soonest = dialled.iter().map(|(_, at)| *at).min();
    assert_eq!(
        soonest,
        Some(Duration::from_secs(9)),
        "and none before the address last counted at five seconds has stood four"
    );
}

// A machine that wakes from sleep finds every wait of its node run
// out in the same instant.
#[tokio::test(start_paused = true)]
async fn a_clock_that_jumps_has_the_ways_whose_waits_ran_out_dialled_two_a_second() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(55, Fails::Dialling(Duration::ZERO), Bringing::default());
    tokio::time::sleep(Duration::from_secs(280)).await;
    node.dialled(began);
    // Each way waits a minute now. Three minutes pass in one step,
    // as they do for a machine that slept through them.
    tokio::time::advance(Duration::from_secs(180)).await;
    let woke = tokio::time::Instant::now();
    tokio::time::sleep(Duration::from_secs(40)).await;
    let dialled = node.dialled(woke);
    assert_eq!(
        times_each(&dialled).len(),
        55,
        "every way is dialled in the forty seconds after: {dialled:?}"
    );
    assert_eq!(
        most_within(&dialled, SECOND),
        2,
        "and no second of them holds more than two dials begun"
    );
}

// Every wait was the whole of the last doubled, so two nodes that
// lost a machine together came back at it together each time.
#[tokio::test(start_paused = true)]
async fn a_way_that_fails_waits_the_part_of_each_wait_its_node_draws() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(
        1,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(|| 0.5),
    );
    tokio::time::sleep(Duration::from_secs(100)).await;
    let dialled: Vec<u64> = (node.dialled(began).iter())
        .map(|(_, at)| at.as_secs())
        .collect();
    assert_eq!(
        dialled,
        [0, 2, 5, 11, 23, 47, 92],
        "half of what each wait of 2, 4, 8, 16, 32 and 60 seconds holds past its own \
         half, or past the two seconds every wait keeps where that is more: 2, 3, 6, \
         12, 24 and 45, the wait after it doubled from the whole and never from the part"
    );
}

/// The end of a link at `machine`: its hello, and then nothing,
/// taking all it is sent.
async fn far_end(far: tokio::io::DuplexStream, machine: String) {
    let (reading, mut writing) = tokio::io::split(far);
    let there = Realm {
        name: "work".to_owned(),
        machine,
    };
    let mut line = serde_json::to_vec(&link::Frame::Hello(there.hello())).expect("a hello");
    line.push(b'\n');
    if writing.write_all(&line).await.is_err() {
        return;
    }
    let mut lines = BufReader::new(reading).lines();
    while let Ok(Some(_)) = lines.next_line().await {}
}

/// A way in to `machine` that reaches it while `up`, and fails at
/// once otherwise. Each dial tells `dialled` when, as wren's or as
/// another's, and each link's far end is kept in `ends` for a test
/// to end.
#[derive(Clone)]
pub(super) struct Reached {
    machine: String,
    pub(super) up: Arc<AtomicBool>,
    dialled: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    ends: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,
}

/// What a dial of wren tells of itself as, among the machines, and what a
/// dial of any other machine reached does.
pub(super) const WREN: usize = 99;
pub(super) const ANOTHER: usize = 98;

impl Reached {
    pub(super) fn at(
        machine: &str,
        dialled: &mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    ) -> Self {
        Self {
            machine: machine.to_owned(),
            up: Arc::new(AtomicBool::new(true)),
            dialled: dialled.clone(),
            ends: Arc::default(),
        }
    }

    /// Ends each link over this way from its far end.
    pub(super) fn drops(&self) {
        for end in self.ends.lock().expect("its far ends").drain(..) {
            end.abort();
        }
    }
}

impl Dial for Reached {
    fn describe(&self) -> String {
        format!("a way in to {}", self.machine)
    }

    fn machine(&self) -> Option<String> {
        Some(self.machine.clone())
    }

    fn lasting(&self) -> Option<String> {
        Some(format!("ssh {}", self.machine))
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let which = if self.machine == "wren" {
            WREN
        } else {
            ANOTHER
        };
        let _ = self.dialled.send((which, tokio::time::Instant::now()));
        let dialled = if self.up.load(Ordering::Relaxed) {
            let (near, far) = tokio::io::duplex(1 << 16);
            let end = tokio::spawn(far_end(far, self.machine.clone()));
            self.ends.lock().expect("its far ends").push(end);
            Ok(piped(near))
        } else {
            Err(io::Error::new(
                io::ErrorKind::NetworkUnreachable,
                "no network reaches it",
            ))
        };
        std::future::ready(dialled)
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        let mut there = vec![format!("into-{}", self.machine)];
        there.extend_from_slice(words);
        there
    }
}

/// How long after a link to wren that stood a minute and a half is
/// ended from wren's side a node dials wren again, where the node
/// keeps 54 ways more, each to an agents' machine its link stands at, and
/// draws `part` of each wait.
async fn dialled_again_after_a_drop(part: f64) -> Duration {
    let mut node = keeping(
        0,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(move || part),
    );
    let wren = Reached::at("wren", &node.tells);
    node.keep(wren.clone());
    for machine in 0..54 {
        node.keep(Reached::at(&format!("rook-{machine:02}"), &node.tells));
    }
    tokio::time::timeout(PATIENCE, async {
        while node.store.admitted_at("wren").is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link to wren comes up");
    tokio::time::sleep(Duration::from_secs(90)).await;
    let began = tokio::time::Instant::now();
    node.dialled(began);
    wren.drops();
    let dropped = tokio::time::Instant::now();
    loop {
        let (machine, at) = tokio::time::timeout(Duration::from_secs(60), node.dials.recv())
            .await
            .expect("wren is dialled again")
            .expect("its ways are kept");
        if machine == WREN {
            return at - dropped;
        }
    }
}

// Every node that kept a link to an agents' machine dialled it again two
// seconds after it restarted: 55 machines, their maker and the windows on
// it, at an sshd that drops what isn't logged in yet past ten at once.
#[tokio::test(start_paused = true)]
async fn a_node_of_many_ways_draws_its_wait_after_a_drop_across_what_all_its_like_take() {
    let mut waited = Vec::new();
    for part in [0.0, 0.5, 1.0] {
        waited.push(dialled_again_after_a_drop(part).await.as_millis());
    }
    assert_eq!(
        waited,
        [2_000, 7_600, 13_200],
        "a node keeping 55 ways takes each machine to be dialled by 56 nodes, and draws \
         its wait from the two seconds every wait keeps across the 11.2 seconds it takes \
         56 to come five a second: none, half and all of it"
    );
}

pub(super) fn socket_in(dir: &Path) -> PathBuf {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(dir.join("skiff"))
        .expect("the machine's folder, its owner's alone");
    dir.join("skiff").join("work.sock")
}

/// What the node at `socket` answers `asked`, a line each way, as
/// JSON.
pub(super) async fn answered(socket: &Path, asked: Value) -> Value {
    let stream = UnixStream::connect(socket)
        .await
        .expect("the node is reached");
    let (reading, mut writing) = stream.into_split();
    writing
        .write_all(format!("{asked}\n").as_bytes())
        .await
        .expect("it asks");
    let line = BufReader::new(reading).lines().next_line().await;
    let line = line.expect("the node is read").expect("the node answers");
    serde_json::from_str(&line).expect("an answer")
}

// A window's join dialled on its own waits, whatever its node was
// dialling then: four windows dialled inside twelve seconds of each
// other in the half minute their links came back.
#[tokio::test(start_paused = true)]
async fn a_turn_to_dial_is_answered_by_the_paces_of_the_nodes_budget() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let (dialled, _dials) = mpsc::unbounded_channel();
    let ways = vec![Reached::at("wren", &dialled), Reached::at("tern", &dialled)];
    let store = Memory::default();
    let _node = node(&store, "skiff", ways, None, &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    // The node keeps a way to each and its link there stands, its
    // own dials of them long past.
    tokio::time::timeout(PATIENCE, async {
        while !["wren", "tern"]
            .iter()
            .all(|machine| store.claimed_here().contains(*machine))
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the links to wren and tern come up");
    tokio::time::sleep(Duration::from_secs(20)).await;
    // When each turn falls, as near as its asker can tell: no sooner
    // than its answer's wait after the ask, and no later than that
    // after the answer.
    let mut turns = Vec::new();
    for machine in ["wren", "wren", "tern", "wren"] {
        let asked = tokio::time::Instant::now();
        let turn = answered(&socket, json!({"DialTurn": {"machine": machine}})).await;
        let millis = turn["Ok"]["DialTurn"]["In"]["millis"].as_u64();
        let wait = Duration::from_millis(millis.expect("a turn is answered with its wait"));
        turns.push((wait, asked + wait, tokio::time::Instant::now() + wait));
    }
    let waits: Vec<Duration> = turns.iter().map(|(wait, ..)| *wait).collect();
    assert_eq!(waits[0], Duration::ZERO, "the first is dialled at once");
    assert!(
        waits[1] <= SECOND && waits[2] <= SECOND * 3 / 2 && waits[3] <= SECOND * 2,
        "and none waits longer than the paces ask: {waits:?}"
    );
    let apart = |later: usize, sooner: usize| turns[later].2 - turns[sooner].1;
    assert!(
        apart(1, 0) >= SECOND && apart(3, 1) >= SECOND,
        "a machine's turns fall a second apart or more: {turns:?}"
    );
    assert!(
        apart(2, 1) >= SECOND / 2 && apart(3, 2) >= SECOND / 2,
        "and any two turns half a second apart or more: {turns:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_turn_to_dial_a_machine_whose_link_is_down_waits_on_the_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let wren = Reached::at("wren", &dialled);
    wren.up.store(false, Ordering::Relaxed);
    let store = Memory::default();
    let _node = node(&store, "skiff", vec![wren.clone()], None, &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    // Wren is dialled at once and two, six and fourteen seconds on;
    // at twenty its way waits sixteen seconds, ten of them still to
    // run.
    tokio::time::sleep(Duration::from_secs(20)).await;
    while dials.try_recv().is_ok() {}
    let turn = answered(&socket, json!({"DialTurn": {"machine": "wren"}})).await;
    assert_eq!(
        turn,
        json!({"Ok": {"DialTurn": "NotYet"}}),
        "the node keeps a way to wren and no link of its own there stands"
    );
    let asked = tokio::time::Instant::now();
    let held = answered(
        &socket,
        json!({"DialTurn": {"machine": "wren", "within": 3}}),
    )
    .await;
    assert_eq!(
        (held, asked.elapsed()),
        (
            json!({"Ok": {"DialTurn": "NotYet"}}),
            Duration::from_secs(3)
        ),
        "an ask held three seconds is answered the same once they pass"
    );
    let again = tokio::time::timeout(Duration::from_secs(1), dials.recv()).await;
    let again = again.ok().flatten().map(|(_, at)| at);
    assert!(
        again.is_some_and(|at| at <= asked),
        "and a window that asks has its machine's way dialled without waiting its ten \
         seconds out: {again:?}"
    );
    // The first ask had wren's way dialled early, and none inside
    // ten minutes of it does again: the way waits its thirty-two
    // seconds from that dial, and an ask held a minute waits on it.
    wren.up.store(true, Ordering::Relaxed);
    while dials.try_recv().is_ok() {}
    let asked = tokio::time::Instant::now();
    let held = answered(
        &socket,
        json!({"DialTurn": {"machine": "wren", "within": 60}}),
    )
    .await;
    let linked = dials.recv().await.map(|(_, at)| at);
    assert_eq!(
        held["Ok"]["DialTurn"]["In"]["millis"].as_u64().map(|_| ()),
        Some(()),
        "an ask held while the link comes up is answered with its turn: {held}"
    );
    let turn = tokio::time::Instant::now()
        + Duration::from_millis(held["Ok"]["DialTurn"]["In"]["millis"].as_u64().unwrap_or(0));
    assert!(
        linked.is_some_and(|linked| linked >= asked && turn >= linked + SECOND),
        "which comes after the link's own dial, and a second after it or more: the link \
         was dialled at {linked:?} and the turn is at {turn:?}"
    );
    assert!(
        asked.elapsed() < Duration::from_secs(45),
        "and it is the link standing that answers it, not its sixty seconds: {:?}",
        asked.elapsed()
    );
}

/// What the node at `socket` answers each of `asks` asks, one behind
/// another, of its turn to dial `machine`: the wait of each turn it
/// gives, and none where it says not yet.
pub(super) async fn turns_asked(socket: &Path, machine: &str, asks: usize) -> Vec<Option<u64>> {
    let mut turns = Vec::new();
    for _ in 0..asks {
        let turn = answered(socket, json!({"DialTurn": {"machine": machine}})).await;
        turns.push(turn["Ok"]["DialTurn"]["In"]["millis"].as_u64());
    }
    turns
}

#[tokio::test(start_paused = true)]
async fn a_turn_held_for_a_machine_whose_count_is_spent_is_given_as_its_fifteen_seconds_clear() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let _node = alone(&Memory::default(), "skiff", &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    let began = tokio::time::Instant::now();
    let turns = turns_asked(&socket, "tern", 8).await;
    assert_eq!(
        turns.iter().flatten().count(),
        5,
        "five turns are given, as many as asks may fill of a machine's seven, and the \
         three after are told not yet: {turns:?}"
    );
    let held = answered(
        &socket,
        json!({"DialTurn": {"machine": "tern", "within": 30}}),
    )
    .await;
    assert_eq!(
        (held, began.elapsed()),
        (
            json!({"Ok": {"DialTurn": {"In": {"millis": 0}}}}),
            Duration::from_secs(15)
        ),
        "an ask held is answered with its turn as the first of the five is fifteen \
         seconds past, and not at its thirty"
    );
}
