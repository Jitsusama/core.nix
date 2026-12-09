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

/// How a way in to a room that reaches nothing fails.
#[derive(Clone, Copy)]
enum Fails {
    /// At the dial itself, once it has hung this long.
    Dialling(Duration),
    /// As a link that never came up, its far end closed before any
    /// hello.
    Unheard,
}

/// One of a node's ways in to the rooms it keeps, the one numbered
/// `number`, dialled as SSH is: it starts no provider's program. Each
/// dial tells `dialled` which room and when, and fails as `fails`
/// says.
struct Room {
    number: usize,
    dialled: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    fails: Fails,
}

impl Room {
    fn name(&self) -> String {
        format!("room-{:02}", self.number)
    }
}

impl Dial for Room {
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

/// Skiff's node keeping ways in to rooms that reach nothing.
struct Keeping {
    /// What skiff sends from, as its kernel would say.
    sends: Arc<Mutex<Sends>>,
    /// Which room is dialled and when, each time from here on.
    dials: mpsc::UnboundedReceiver<(usize, tokio::time::Instant)>,
    /// What its ways tell of their dials by, for a way added later.
    tells: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    refusals: Refusals,
    store: Memory,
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
    fn keep(&mut self, dial: impl Dial) {
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let (_naming, named) = link::discovery::naming(1);
        self.ways.push(tokio::spawn(keep_linked(
            Arc::new(dial),
            self.store.clone(),
            membership,
            (None, starting_in(self.dir.path()), self.refusals.clone()),
            Whose::Given(named),
            || false,
        )));
    }

    /// Each dial since this was last asked: which room, and how long
    /// after `since`.
    fn dialled(&mut self, since: tokio::time::Instant) -> Vec<(usize, Duration)> {
        let mut dialled = Vec::new();
        while let Ok((room, at)) = self.dials.try_recv() {
            dialled.push((room, at - since));
        }
        dialled
    }

    /// Moves skiff's addresses once `millis` have passed since
    /// `since`: half a second past a whole one, to be counted at the
    /// look half a second on.
    async fn moves_at(&self, since: tokio::time::Instant, millis: u64) {
        tokio::time::sleep_until(since + Duration::from_millis(millis)).await;
        let mut sends = self.sends.lock().expect("what it sends from");
        *sends = if *sends == at(9) { at(5) } else { at(9) };
    }
}

/// Skiff's node keeping `ways` ways in to rooms from now, each
/// failing as `fails` says, its turns taken from `bringing`.
fn keeping(ways: usize, fails: Fails, bringing: Bringing) -> Keeping {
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
        node.keep(Room {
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

/// How often each room is among `dialled`.
fn times_each(dialled: &[(usize, Duration)]) -> BTreeMap<usize, usize> {
    let mut times = BTreeMap::new();
    for (room, _) in dialled {
        *times.entry(*room).or_insert(0) += 1;
    }
    times
}

const SECOND: Duration = Duration::from_secs(1);

// A way over SSH took no turn: a room that started dialled every
// room beside it in the same instant, and each of those came back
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
    for (room, at) in &dialled {
        first.entry(*room).or_insert(*at);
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
    let hangs = Duration::from_secs(5);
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
        "each dial hangs five seconds, and no five seconds hold more than four begun"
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
        [0, 2, 5, 10, 19, 36, 67, 98],
        "half of what each wait of 2, 4, 8, 16, 32 and 60 seconds holds past the two \
         seconds every wait keeps: 2, 3, 5, 9, 17 and 31, the wait after it doubled from \
         the whole and never from the part"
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
struct Reached {
    machine: String,
    up: Arc<AtomicBool>,
    dialled: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
    ends: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,
}

/// What a dial of wren tells of itself as, among the rooms, and
/// what a dial of any other machine reached does.
const WREN: usize = 99;
const ANOTHER: usize = 98;

impl Reached {
    fn at(machine: &str, dialled: &mpsc::UnboundedSender<(usize, tokio::time::Instant)>) -> Self {
        Self {
            machine: machine.to_owned(),
            up: Arc::new(AtomicBool::new(true)),
            dialled: dialled.clone(),
            ends: Arc::default(),
        }
    }

    /// Ends each link over this way from its far end.
    fn drops(&self) {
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
/// keeps 54 ways more, each to a room its link stands at, and draws
/// `part` of each wait.
async fn dialled_again_after_a_drop(part: f64) -> Duration {
    let mut node = keeping(
        0,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(move || part),
    );
    let wren = Reached::at("wren", &node.tells);
    node.keep(wren.clone());
    for room in 0..54 {
        node.keep(Reached::at(&format!("room-{room:02}"), &node.tells));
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
        let (room, at) = tokio::time::timeout(Duration::from_secs(60), node.dials.recv())
            .await
            .expect("wren is dialled again")
            .expect("its ways are kept");
        if room == WREN {
            return at - dropped;
        }
    }
}

// Every node that kept a link to a room dialled it again two seconds
// after it restarted: 55 rooms, their maker and the windows on it,
// at an sshd that drops what isn't logged in yet past ten at once.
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

fn socket_in(dir: &Path) -> PathBuf {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(dir.join("skiff"))
        .expect("the machine's folder, its owner's alone");
    dir.join("skiff").join("work.sock")
}

/// What the node at `socket` answers `asked`, a line each way, as
/// JSON.
async fn answered(socket: &Path, asked: Value) -> Value {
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
    let _node = alone(&Memory::default(), "skiff", &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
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
    wren.up.store(true, Ordering::Relaxed);
    while dials.try_recv().is_ok() {}
    let asked = tokio::time::Instant::now();
    let held = answered(
        &socket,
        json!({"DialTurn": {"machine": "wren", "within": 30}}),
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
        asked.elapsed() < Duration::from_secs(10),
        "and it is the link standing that answers it, not its thirty seconds: {:?}",
        asked.elapsed()
    );
}

/// What the node at `socket` answers each of `asks` asks, one behind
/// another, of its turn to dial `machine`: the wait of each turn it
/// gives, and none where it says not yet.
async fn turns_asked(socket: &Path, machine: &str, asks: usize) -> Vec<Option<u64>> {
    let mut turns = Vec::new();
    for _ in 0..asks {
        let turn = answered(socket, json!({"DialTurn": {"machine": machine}})).await;
        turns.push(turn["Ok"]["DialTurn"]["In"]["millis"].as_u64());
    }
    turns
}

// A room's sshd adds a second for each connection that ended before
// its login onto one sum for the address it came from, and refuses
// that address once fifteen are summed: about twenty connects that
// died so shut one room to the person's own window on 9 December
// 2026, and every dial a home makes through its tunnel may come from
// one address.
#[tokio::test(start_paused = true)]
async fn twenty_windows_and_a_link_dial_one_room_seven_times_in_fifteen_seconds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let wren = Reached::at("wren", &dialled);
    let store = Memory::default();
    let _node = node(&store, "skiff", vec![wren.clone()], None, &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    tokio::time::timeout(PATIENCE, async {
        while !store.claimed_here().contains("wren") {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link to wren comes up");
    tokio::time::sleep(Duration::from_secs(20)).await;
    while dials.try_recv().is_ok() {}
    let began = tokio::time::Instant::now();
    let turns = turns_asked(&socket, "wren", 20).await;
    let given: Vec<u64> = turns.iter().flatten().copied().collect();
    assert_eq!(
        (given, turns.iter().filter(|turn| turn.is_none()).count()),
        (vec![0, 1_000, 2_000, 3_000, 4_000, 5_000, 6_000], 13),
        "the node can't see a window's dial end, so each turn it gives counts as a dial \
         that died before its login: seven are given, a second apart, and the thirteen \
         after are told not yet, though the link to wren stands"
    );
    // Wren's link ends, and its way would be dialled two seconds on.
    wren.up.store(false, Ordering::Relaxed);
    wren.drops();
    let again = tokio::time::timeout(Duration::from_secs(60), dials.recv()).await;
    let again = again.ok().flatten().map(|(_, at)| at - began);
    assert_eq!(
        again,
        Some(Duration::from_secs(15)),
        "the link's own dial is counted with the windows': it waits until the first of \
         the seven is fifteen seconds past"
    );
}

#[tokio::test(start_paused = true)]
async fn a_turn_held_for_a_room_whose_count_is_spent_is_given_as_its_fifteen_seconds_clear() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let _node = alone(&Memory::default(), "skiff", &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    let began = tokio::time::Instant::now();
    let turns = turns_asked(&socket, "tern", 8).await;
    assert_eq!(
        turns.iter().flatten().count(),
        7,
        "seven turns are given and the eighth is told not yet: {turns:?}"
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
        "an ask held is answered with its turn as the first of the seven is fifteen \
         seconds past, and not at its thirty"
    );
}
