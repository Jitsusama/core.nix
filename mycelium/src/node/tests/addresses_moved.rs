//! The tests of what a node does with the links it keeps as its
//! machine's own addresses move. A link rides a path between two
//! addresses, and a path whose near address left dies unsaid: on 8
//! December 2026 a laptop lifted off its dock reached no room for
//! about seven minutes, each of its links standing until three
//! minutes of silence gave it up. A move is acted on once the
//! addresses have stood four seconds since it was counted. Time
//! stands still in each but for what the test waits on.

use std::sync::{Mutex, OnceLock};

use super::*;
use crate::link::moved::{Moved, Sends, Watching};

mod stayed_down;

/// A way in to wren by a provider's program, at the place named
/// wren, which tells `dialled` each time it is dialled. Wren's end
/// answers what it is asked where `answering`.
struct Placed {
    dialled: mpsc::UnboundedSender<tokio::time::Instant>,
    named: Arc<OnceLock<String>>,
    answering: bool,
}

impl Dial for Placed {
    fn describe(&self) -> String {
        "a provider's way in to wren".to_owned()
    }

    fn machine(&self) -> Option<String> {
        self.named.get().cloned()
    }

    fn lasting(&self) -> Option<String> {
        Some("provider wren".to_owned())
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let _ = self.dialled.send(tokio::time::Instant::now());
        let (near, far) = tokio::io::duplex(1 << 16);
        tokio::spawn(wrens_end(far, self.answering));
        let mut connection = piped(near);
        connection.named = Some(Arc::clone(&self.named));
        connection.way = self.lasting();
        std::future::ready(Ok(connection))
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        let mut there = vec!["into-wren".to_owned()];
        there.extend_from_slice(words);
        there
    }
}

/// Wren's end of a link: its hello, and then, where `answering`, an
/// answer to each ask of how its take went, as an end that stands
/// and keeps no word of a take gives. It takes all else it is sent
/// and says nothing to it, as an end whose path here died does to
/// everything.
async fn wrens_end(far: tokio::io::DuplexStream, answering: bool) {
    let (reading, mut writing) = tokio::io::split(far);
    let wren = Realm {
        name: "work".to_owned(),
        machine: "wren".to_owned(),
    };
    let mut says = vec![link::Frame::Hello(wren.hello())];
    let mut lines = BufReader::new(reading).lines();
    loop {
        for frame in says.drain(..) {
            let mut line = serde_json::to_vec(&frame).expect("a frame is written");
            line.push(b'\n');
            if writing.write_all(&line).await.is_err() {
                return;
            }
        }
        let Ok(Some(line)) = lines.next_line().await else {
            return;
        };
        if let Ok(link::Frame::Stood { ask }) = serde_json::from_str(&line)
            && answering
        {
            says.push(link::Frame::Started {
                ask,
                reply: Err("wren keeps no word of a take here".to_owned()),
            });
        }
    }
}

/// The address a machine sends from, its last part `last`.
fn at(last: u8) -> Sends {
    Sends {
        v4: Some(std::net::IpAddr::from([192, 0, 2, last])),
        v6: None,
    }
}

/// What a link's far end starts sessions through, all of it in `dir`,
/// with the asks its node puts to the machines its links reach.
fn asking_in(dir: &Path) -> (Starting, Asks) {
    let asks = Asks::default();
    let there: link::starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..starting_in(dir)
    };
    (starting, asks)
}

/// When wren is dialled again after skiff's addresses move under a
/// link its node keeps to wren, whose end answers what it is asked
/// where `answering`, where it is within `within` of the move.
async fn dialled_again_after_a_move(answering: bool, within: Duration) -> Option<Duration> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let sends = Arc::new(Mutex::new(at(9)));
    let moved = Moved::default();
    let said = Arc::clone(&sends);
    let _watching = moved.watch_by(
        move |_| *said.lock().expect("what it sends from"),
        Duration::from_secs(1),
    );
    let refusals = Refusals {
        moved,
        ..Refusals::default()
    };
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let way = Placed {
        dialled,
        named: Arc::default(),
        answering,
    };
    let (starting, asks) = asking_in(dir.path());
    let store = Memory::default();
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store.clone(),
        membership,
        (None, starting, refusals),
        Whose::Given(named),
        || false,
    ));
    dials.recv().await.expect("the link is dialled");
    tokio::time::timeout(PATIENCE, async {
        while store.admitted_at("wren").is_none() || asks.there("wren").is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link comes up, and the node's asks of wren go by it");
    *sends.lock().expect("what it sends from") = at(5);
    let moved_at = tokio::time::Instant::now();
    let again = tokio::time::timeout(within, dials.recv()).await;
    keeping.abort();
    again
        .ok()
        .map(|dialled| dialled.expect("the link is kept") - moved_at)
}

#[tokio::test(start_paused = true)]
async fn a_link_that_answers_stands_as_its_machines_addresses_move() {
    assert_eq!(
        dialled_again_after_a_move(true, Duration::from_secs(120)).await,
        None,
        "a link whose far end still answers isn't ended, so nothing dials wren again"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_whose_path_died_unsaid_is_dialled_again_within_fifteen_seconds_of_a_move() {
    let again = dialled_again_after_a_move(false, Duration::from_secs(120)).await;
    assert!(
        again.is_some_and(|after| after <= Duration::from_secs(15)),
        "wren said nothing once skiff's addresses had moved, so its link is ended and wren \
         dialled again within fifteen seconds of the move, where it was after {again:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_ended_at_a_move_says_in_the_log_that_its_path_is_taken_as_gone() {
    let _ = dialled_again_after_a_move(false, Duration::from_secs(120)).await;
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| {
            line.starts_with("the link over a provider's way in to wren failed: ")
                && line.ends_with(
                    "wren was asked for a word because this machine's own addresses moved, and \
                     said nothing in the 10s after, so the path to it is taken as gone",
                )
        }),
        "the link's end is said with its cause, where the log said {said:?}"
    );
}

/// How a way in to wren that reaches nothing fails.
#[derive(Clone, Copy)]
enum Fails {
    /// At the dial itself, once it has hung this long.
    Dialling(Duration),
    /// As a link that never came up, its far end closed before any
    /// hello.
    Unheard,
}

/// A way in to wren that reaches nothing, as one over a network this
/// machine has left: each dial tells `dialled` as it starts, and
/// fails as `fails` says.
struct Unreachable {
    dialled: mpsc::UnboundedSender<tokio::time::Instant>,
    fails: Fails,
}

impl Dial for Unreachable {
    fn describe(&self) -> String {
        "a provider's way in to wren".to_owned()
    }

    fn machine(&self) -> Option<String> {
        None
    }

    fn lasting(&self) -> Option<String> {
        Some("provider wren".to_owned())
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let _ = self.dialled.send(tokio::time::Instant::now());
        let fails = self.fails;
        async move {
            match fails {
                Fails::Dialling(hangs) => {
                    tokio::time::sleep(hangs).await;
                    Err(io::Error::new(
                        io::ErrorKind::NetworkUnreachable,
                        "no network reaches wren",
                    ))
                }
                Fails::Unheard => Ok(piped(tokio::io::duplex(64).0)),
            }
        }
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        let mut there = vec!["into-wren".to_owned()];
        there.extend_from_slice(words);
        there
    }
}

/// Skiff's node keeping a way in to wren that reaches nothing.
struct Undialled {
    /// What skiff sends from, as its kernel would say.
    sends: Arc<Mutex<Sends>>,
    /// When wren is dialled, each time from here on.
    dials: mpsc::UnboundedReceiver<tokio::time::Instant>,
    keeping: tokio::task::JoinHandle<Linked>,
    _watching: Watching,
    _dir: tempfile::TempDir,
}

impl Drop for Undialled {
    fn drop(&mut self) {
        self.keeping.abort();
    }
}

impl Undialled {
    /// How many dials of wren started since this was last asked.
    fn dialled(&mut self) -> usize {
        let mut dialled = 0;
        while self.dials.try_recv().is_ok() {
            dialled += 1;
        }
        dialled
    }
}

/// Skiff's node keeping a way in to wren whose dials fail at once, 250
/// seconds on: it has dialled nine times, each wait twice the last
/// up to a minute, and has 52 seconds to wait before the tenth.
async fn undialled() -> Undialled {
    let mut way = kept(Fails::Dialling(Duration::ZERO));
    tokio::time::sleep(Duration::from_secs(250)).await;
    assert_eq!(
        way.dialled(),
        9,
        "dialled after waits of 2s doubling to a minute"
    );
    way
}

/// Skiff's node keeping a way in to wren from now, whose dials fail
/// as `fails` says.
fn kept(fails: Fails) -> Undialled {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let sends = Arc::new(Mutex::new(at(9)));
    let moved = Moved::default();
    let said = Arc::clone(&sends);
    let watching = moved.watch_by(
        move |_| *said.lock().expect("what it sends from"),
        Duration::from_secs(1),
    );
    let refusals = Refusals {
        moved,
        ..Refusals::default()
    };
    let (dialled, dials) = mpsc::unbounded_channel();
    let (starting, _asks) = asking_in(dir.path());
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(Unreachable { dialled, fails }),
        Memory::default(),
        membership,
        (None, starting, refusals),
        Whose::Given(named),
        || false,
    ));
    Undialled {
        sends,
        dials,
        keeping,
        _watching: watching,
        _dir: dir,
    }
}

#[tokio::test(start_paused = true)]
async fn a_way_that_fails_waits_its_time_out_while_the_addresses_stand_or_go() {
    let mut way = undialled().await;
    *way.sends.lock().expect("what it sends from") = Sends::default();
    let again = tokio::time::timeout(Duration::from_secs(40), way.dials.recv()).await;
    assert!(
        again.is_err(),
        "a machine with no address to send from has no network to dial over: {again:?}"
    );
    let again = tokio::time::timeout(Duration::from_secs(13), way.dials.recv()).await;
    assert!(
        matches!(again, Ok(Some(_))),
        "its wait runs out at its own time all the same: {again:?}"
    );
    *way.sends.lock().expect("what it sends from") = at(9);
    let back = tokio::time::timeout(Duration::from_secs(6), way.dials.recv()).await;
    assert!(
        matches!(back, Ok(Some(_))),
        "and the address come back is a move as any other, once it has stood: {back:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_never_reached_is_dialled_as_the_addresses_move() {
    let mut way = kept(Fails::Unheard);
    tokio::time::sleep(Duration::from_secs(1100)).await;
    assert_eq!(
        way.dialled(),
        10,
        "no link to wren ever came up, so its waits doubled past a minute, to ten"
    );
    *way.sends.lock().expect("what it sends from") = at(5);
    let again = tokio::time::timeout(Duration::from_secs(6), way.dials.recv()).await;
    assert!(
        matches!(again, Ok(Some(_))),
        "it is dialled once the addresses have stood, eight minutes of its wait left: {again:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_that_fails_is_dialled_again_as_the_machines_addresses_move() {
    let mut way = undialled().await;
    *way.sends.lock().expect("what it sends from") = at(5);
    let moved_at = tokio::time::Instant::now();
    let again = tokio::time::timeout(Duration::from_secs(60), way.dials.recv()).await;
    let again = again.ok().flatten();
    let after = again.map(|dialled| dialled - moved_at);
    let stood = Duration::from_secs(4)..=Duration::from_secs(5);
    assert!(
        after.is_some_and(|after| stood.contains(&after)),
        "another network may reach wren, so it is dialled once the addresses have stood \
         four seconds since the move was counted, where it was after {after:?}"
    );
    let mut last = again;
    for wait in [2, 4, 8] {
        let next = tokio::time::timeout(Duration::from_secs(wait + 1), way.dials.recv()).await;
        let next = next.ok().flatten();
        assert_eq!(
            last.zip(next).map(|(last, next)| next - last),
            Some(Duration::from_secs(wait)),
            "and its waits start over, what failed on the old network saying nothing of the new"
        );
        last = next;
    }
}

#[tokio::test(start_paused = true)]
async fn a_move_counted_while_a_dial_hangs_hurries_the_wait_after_it() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Dialling(Duration::from_secs(30)));
    // Each dial hangs thirty seconds before it fails: the sixth
    // starts at 212 seconds, and the seventh is due a minute after
    // it fails, at 302.
    tokio::time::sleep(Duration::from_secs(215)).await;
    assert_eq!(way.dialled(), 6, "the sixth dial hangs now");
    *way.sends.lock().expect("what it sends from") = at(5);
    let again = tokio::time::timeout(Duration::from_secs(40), way.dials.recv()).await;
    assert_eq!(
        again.ok().flatten().map(|dialled| dialled - began),
        Some(Duration::from_secs(244)),
        "the dial that hung was over the network skiff has left, so the next comes two \
         seconds after it fails, not a minute"
    );
}

#[tokio::test(start_paused = true)]
async fn a_wait_a_move_ends_is_no_shorter_than_the_first() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Dialling(Duration::ZERO));
    // The sixth dial comes at 62 seconds, and the address moves half
    // a second after it, to be counted a second into the wait that
    // dial's failing started and acted on four seconds on.
    tokio::time::sleep(Duration::from_millis(62_500)).await;
    assert_eq!(way.dialled(), 6, "the sixth dial was half a second ago");
    *way.sends.lock().expect("what it sends from") = at(5);
    let seventh = tokio::time::timeout(Duration::from_secs(5), way.dials.recv()).await;
    assert_eq!(
        seventh.ok().flatten().map(|dialled| dialled - began),
        Some(Duration::from_secs(67)),
        "the move ends the wait once the addresses have stood four seconds since it was \
         counted, which is past the two seconds what the last dial started is given to end"
    );
}

/// When wren is dialled from `since` until now, in whole seconds.
fn dialled_at(way: &mut Undialled, since: tokio::time::Instant) -> Vec<u64> {
    let mut dialled = Vec::new();
    while let Ok(at) = way.dials.try_recv() {
        dialled.push((at - since).as_secs());
    }
    dialled
}

/// Moves skiff's addresses once `millis` have passed since `since`.
/// Each test moves them half a second past a whole one, to be
/// counted at the look half a second on, so none is made at an
/// instant a dial falls. Where in a wait a move is counted is each
/// test's own to choose, and to say where it turns on it.
async fn moves_at(way: &Undialled, since: tokio::time::Instant, millis: u64) {
    tokio::time::sleep_until(since + Duration::from_millis(millis)).await;
    let mut sends = way.sends.lock().expect("what it sends from");
    *sends = if *sends == at(9) { at(5) } else { at(9) };
}

fn said_out_of_hurries() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| {
            line.starts_with("the link over a provider's way in to wren was dialled early ")
        })
        .collect()
}

// The move that ended a link that stood is seen as the two seconds
// after it start, where there is nothing to shorten. It spent the
// way's one hurry all the same, so the next move, as the new network
// came through, was dropped.
#[tokio::test(start_paused = true)]
async fn a_move_that_shortens_no_wait_spends_no_hurry() {
    let began = tokio::time::Instant::now();
    // Each dial hangs six seconds, so the first move has stood its
    // four by the time the first dial fails, in a wait of two.
    let mut way = kept(Fails::Dialling(Duration::from_secs(6)));
    for millis in [500, 39_500, 69_500, 99_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_millis(104_500)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [0, 8, 18, 32, 44, 52, 62, 74, 82, 92, 104],
        "the move acted on in the first wait of two seconds changes no wait, and each of the \
         three after has the way dialled four seconds after it is counted, its waits over"
    );
}

// A move hurried a way once a minute, and each hurry started its
// waits over: a move twenty seconds after another was dropped, and
// an address that flapped on had the way dialled five or six times
// a minute for good.
#[tokio::test(start_paused = true)]
async fn a_move_hurries_a_way_three_times_in_ten_minutes_and_no_more() {
    let began = tokio::time::Instant::now();
    let mut way = undialled().await;
    for millis in [250_500, 267_500, 284_500, 301_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(852)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [
            255, 257, 261, 269, 272, 274, 278, 286, 289, 291, 295, 303, 319, 351, 411, 471, 531,
            591, 651, 711, 771, 831
        ],
        "three moves each have it dialled four seconds after they are counted, and the \
         fourth hurries nothing, then or after: its waits go on doubling to a minute"
    );
    moves_at(&way, began, 852_500).await;
    let again = tokio::time::timeout(Duration::from_secs(6), way.dials.recv()).await;
    assert_eq!(
        again
            .ok()
            .flatten()
            .map(|dialled| (dialled - began).as_secs()),
        Some(857),
        "the first of the three is ten minutes past, so a move hurries the way again"
    );
}

// Nothing in the log told a way dialled as a move was seen from one
// left to its wait, so the limit could not be seen working.
#[tokio::test(start_paused = true)]
async fn a_way_out_of_hurries_says_so_once() {
    let began = tokio::time::Instant::now();
    let way = undialled().await;
    for millis in [250_500, 267_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(284)).await;
    assert!(said_out_of_hurries().is_empty(), "it has one left");
    for millis in [284_500, 301_500, 318_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(320)).await;
    assert_eq!(
        said_out_of_hurries(),
        [
            "the link over a provider's way in to wren was dialled early 3 times in 600s as \
             this machine's own addresses moved, and is dialled early at no move more until \
             one of those is that long past"
        ],
        "said as the last is spent, and not at each move dropped after"
    );
}

// What a flap that went on did was held by nothing: the one flap
// test stopped short of its first minute, and took six dials in it
// as fine.
#[tokio::test(start_paused = true)]
async fn an_address_that_flaps_on_has_a_way_dialled_little_more_than_its_waits_let() {
    let mut way = undialled().await;
    let began = tokio::time::Instant::now();
    for flap in 0..197 {
        moves_at(&way, began, 500 + flap * 3000).await;
    }
    tokio::time::sleep_until(began + Duration::from_millis(591_500)).await;
    assert_eq!(
        way.dialled(),
        9,
        "a move each three seconds for ten minutes never lets the addresses stand four, \
         so none is taken as the network's return and the way is dialled as its waits \
         alone dial it, once a minute"
    );
}

// The twenty-two the protocol gives for moves seventeen seconds
// apart was counted by no test of a flap that goes on: the one
// test that lists dials at that pace makes four moves and stops.
#[tokio::test(start_paused = true)]
async fn an_address_that_flaps_each_seventeen_seconds_has_a_way_dialled_twenty_two_times() {
    let began = tokio::time::Instant::now();
    let mut way = undialled().await;
    for flap in 0..36 {
        moves_at(&way, began, 250_500 + flap * 17_000).await;
    }
    tokio::time::sleep_until(began + Duration::from_millis(850_500)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [
            255, 257, 261, 269, 272, 274, 278, 286, 289, 291, 295, 303, 319, 351, 411, 471, 531,
            591, 651, 711, 771, 831
        ],
        "twenty-two in the ten minutes from its first hurry, each hurry four seconds \
         after its move is counted: the thirty-three moves after the third change no wait"
    );
}

// A hurry started the waits of a way never reached over too, so each
// move had an agents' machine that was gone dialled nine times in the
// quarter of an hour after it, where its waits alone dial it once in ten
// minutes.
#[tokio::test(start_paused = true)]
async fn a_way_never_reached_is_dialled_once_at_a_move_and_keeps_a_wait_under_a_minute() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Unheard);
    moves_at(&way, began, 40_500).await;
    tokio::time::sleep_until(began + Duration::from_secs(142)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [0, 2, 6, 14, 30, 45, 77, 141],
        "its wait had grown to 32 seconds: the move has it dialled once, four seconds after it \
         is counted, and waits the 32 from that dial, neither started over nor doubled, then 64"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_never_reached_is_hurried_thrice_in_ten_minutes_however_its_addresses_flap() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Unheard);
    // A move each eleven seconds, so none is counted at an instant
    // a dial is due.
    for flap in 0..55 {
        moves_at(&way, began, 1_100_500 + flap * 11_000).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(1700)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [
            0, 2, 6, 14, 30, 62, 126, 254, 510, 1022, 1105, 1116, 1127, 1187, 1307, 1547
        ],
        "a move each eleven seconds for ten minutes has it dialled three times, each once, \
         and then a minute, three and seven after the last"
    );
}

// A way never reached kept its whole wait after a hurry: a node
// started off the network, its waits grown to ten minutes, dialled
// each such way once as its network came and then left it ten
// minutes more.
#[tokio::test(start_paused = true)]
async fn a_way_never_reached_waits_a_minute_after_a_hurry_and_doubles_from_there() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Unheard);
    moves_at(&way, began, 1_100_500).await;
    tokio::time::sleep_until(began + Duration::from_secs(1530)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [
            0, 2, 6, 14, 30, 62, 126, 254, 510, 1022, 1105, 1165, 1285, 1525
        ],
        "its wait had grown to ten minutes: the move has it dialled four seconds after it \
         is counted, and again a minute, three and seven after"
    );
}

// A way never reached was held hurried in a wait of 32 seconds and
// in one of ten minutes, and in none between: a rule that cut only
// the grown wait to a minute passed every test.
#[tokio::test(start_paused = true)]
async fn a_way_never_reached_hurried_in_a_wait_of_four_minutes_waits_a_minute_after() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Unheard);
    moves_at(&way, began, 300_500).await;
    tokio::time::sleep_until(began + Duration::from_secs(490)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [0, 2, 6, 14, 30, 62, 126, 254, 305, 365, 485],
        "its wait had grown to 256 seconds: the move has it dialled four seconds after it \
         is counted, and again a minute and three after, not left the 256"
    );
}

// The one flap held came every eleven seconds. Moves far enough
// apart give each hurry its waits of a minute and two in full.
#[tokio::test(start_paused = true)]
async fn a_way_never_reached_is_dialled_nine_times_in_ten_minutes_by_moves_minutes_apart() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Unheard);
    // A move each 201 seconds, so none is counted at the instant
    // a hurry ten minutes before it is that long past.
    for flap in 0..6 {
        moves_at(&way, began, 1_100_500 + flap * 201_000).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(2300)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [
            0, 2, 6, 14, 30, 62, 126, 254, 510, 1022, 1105, 1165, 1285, 1306, 1366, 1486, 1507,
            1567, 1687, 1708, 1768, 1888, 1909, 1969, 2089, 2110, 2170, 2290
        ],
        "each move is a hurry, three in any ten minutes, and has it dialled four seconds after \
         it is counted and a minute and three after: nine dials in each ten minutes"
    );
}

// The line was said as each third hurry was spent, and under a flap
// that goes on a hurry comes back and is spent every few minutes: a
// failed way said it three times in each ten minutes.
#[tokio::test(start_paused = true)]
async fn a_way_out_of_hurries_says_so_once_in_ten_minutes() {
    let began = tokio::time::Instant::now();
    let way = undialled().await;
    for millis in [250_500, 267_500, 284_500, 852_500, 870_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(876)).await;
    assert_eq!(
        said_out_of_hurries().len(),
        1,
        "the first two of its three came back and were spent, with the line said 586 seconds ago"
    );
    moves_at(&way, began, 888_500).await;
    tokio::time::sleep_until(began + Duration::from_secs(894)).await;
    assert_eq!(
        said_out_of_hurries().len(),
        2,
        "and it is said again as the third is, ten minutes past its first saying"
    );
}

// The one line that makes a node watch its machine's addresses was
// held by no test: gone, or its watch dropped at once, all passed.
#[tokio::test(start_paused = true)]
async fn a_node_says_what_its_machine_sends_from_as_it_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let given = given_beside(&socket, None, None);
    let bound = bind(&socket).expect("the socket binds");
    let skiff = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let found = Listed(Vec::<Played>::new());
    let stopped = std::future::pending();
    let _node = tokio::spawn(run(Memory::default(), skiff, found, given, bound, stopped));
    let watched = || {
        (crate::lines::said().iter()).any(|line| {
            line.starts_with("this machine's own addresses are watched: it sends from ")
        })
    };
    let said = tokio::time::timeout(PATIENCE, async {
        while !watched() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await;
    assert!(
        said.is_ok(),
        "a node that starts watches its addresses, and says so"
    );
}

// Pins of what stands. The twenty-four dials in ten minutes of a
// way that came up before, its moves some two hundred seconds
// apart, were true by arithmetic and held by no test; and the nine
// of a way never reached were taken for the most, where ten
// minutes that open on a dial just before the first hurry hold ten.
#[tokio::test(start_paused = true)]
async fn a_way_that_fails_is_dialled_twenty_four_times_in_ten_minutes_by_moves_minutes_apart() {
    let began = tokio::time::Instant::now();
    let mut way = undialled().await;
    for millis in [250_500, 451_500, 652_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(852)).await;
    assert_eq!(
        dialled_at(&mut way, began),
        [
            255, 257, 261, 269, 285, 317, 377, 437, 456, 458, 462, 470, 486, 518, 578, 638, 657,
            659, 663, 671, 687, 719, 779, 839
        ],
        "three moves 201 seconds apart each have its waits start over and run in full: \
         eight dials each in the ten minutes from the first"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_never_reached_is_dialled_ten_times_in_ten_minutes_that_open_on_a_dial_before() {
    let began = tokio::time::Instant::now();
    let mut way = kept(Fails::Unheard);
    for millis in [1_100_500, 1_521_500, 1_703_500, 1_885_500] {
        moves_at(&way, began, millis).await;
    }
    tokio::time::sleep_until(began + Duration::from_secs(2120)).await;
    let dialled = dialled_at(&mut way, began);
    assert_eq!(
        dialled.get(10..),
        Some(
            &[
                1105, 1165, 1285, 1525, 1527, 1587, 1707, 1709, 1769, 1889, 1891, 1951, 2071
            ][..]
        ),
        "each of the last three moves is counted three seconds before a dial of its waits, \
         and has it dialled two seconds after that dial"
    );
    let within = |from: u64| {
        let dials = dialled.iter();
        dials.filter(|at| (from..from + 600).contains(*at)).count()
    };
    assert_eq!(
        (within(1525), within(1527)),
        (10, 9),
        "nine in the ten minutes from the first of three hurries, and ten in those \
         that open on the dial two seconds before it"
    );
}
