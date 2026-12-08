//! The tests of what a node does with the links it keeps as its
//! machine's own addresses move. A link rides a path between two
//! addresses, and a path whose near address left dies unsaid: on 8
//! December 2026 a laptop lifted off its dock reached no room for
//! about seven minutes, each of its links standing until three
//! minutes of silence gave it up. Time stands still in each but for
//! what the test waits on.

use std::sync::{Mutex, OnceLock};

use super::*;
use crate::link::moved::{Moved, Sends, Watching};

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
        move || *said.lock().expect("what it sends from"),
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
        move || *said.lock().expect("what it sends from"),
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
    let back = tokio::time::timeout(Duration::from_secs(4), way.dials.recv()).await;
    assert!(
        matches!(back, Ok(Some(_))),
        "and the address come back is a move as any other: {back:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_never_reached_is_dialled_as_the_addresses_move_as_any_is() {
    let mut way = kept(Fails::Unheard);
    tokio::time::sleep(Duration::from_secs(1100)).await;
    assert_eq!(
        way.dialled(),
        10,
        "no link to wren ever came up, so its waits doubled past a minute, to ten"
    );
    *way.sends.lock().expect("what it sends from") = at(5);
    let again = tokio::time::timeout(Duration::from_secs(2), way.dials.recv()).await;
    assert!(
        matches!(again, Ok(Some(_))),
        "it is dialled as the move is seen, with eight minutes of its wait left: {again:?}"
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
    assert!(
        after.is_some_and(|after| after <= Duration::from_secs(2)),
        "another network may reach wren, so it is dialled as the move is seen, where it was \
         after {after:?}"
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
    let mut way = kept(Fails::Dialling(Duration::ZERO));
    // The sixth dial comes at 62 seconds, and the address moves in
    // the second before it, to be counted as its wait starts.
    tokio::time::sleep(Duration::from_millis(61_500)).await;
    assert_eq!(way.dialled(), 5, "the sixth dial is half a second off");
    *way.sends.lock().expect("what it sends from") = at(5);
    let sixth = tokio::time::timeout(Duration::from_secs(1), way.dials.recv()).await;
    let sixth = sixth.ok().flatten();
    let seventh = tokio::time::timeout(Duration::from_secs(5), way.dials.recv()).await;
    let seventh = seventh.ok().flatten();
    assert_eq!(
        sixth.zip(seventh).map(|(sixth, seventh)| seventh - sixth),
        Some(Duration::from_secs(2)),
        "what the last dial started is given its two seconds to end, however soon the move"
    );
}

#[tokio::test(start_paused = true)]
async fn an_address_that_flaps_hurries_a_way_once_a_minute() {
    let mut way = undialled().await;
    for flap in 0..19 {
        let last = if flap % 2 == 0 { 5 } else { 9 };
        *way.sends.lock().expect("what it sends from") = at(last);
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
    let dialled = way.dialled();
    assert!(
        (1..=6).contains(&dialled),
        "nineteen moves in a minute start the waits over once, where they dialled {dialled} \
         times"
    );
    tokio::time::sleep(Duration::from_secs(8)).await;
    way.dialled();
    *way.sends.lock().expect("what it sends from") = at(9);
    let again = tokio::time::timeout(Duration::from_secs(2), way.dials.recv()).await;
    assert!(
        matches!(again, Ok(Some(_))),
        "a move more than a minute after the one that hurried it hurries it again: {again:?}"
    );
}
