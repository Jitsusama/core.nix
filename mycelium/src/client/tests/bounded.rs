//! Cases of an asker whose connect is bounded: a listener that takes
//! no connection is given up on, a connect long in being taken
//! leaves the ask only what it didn't spend, and the answer of a far
//! end that took it is still given up on.

use std::io::{self, BufRead, BufReader};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use rustix::net::{AddressFamily, SocketAddrUnix, SocketType};

use crate::client::{Bounds, Client};
use crate::wire::Request;

/// How long a case waits on what must end.
const ENDS_WITHIN: Duration = Duration::from_secs(10);

/// How long a connect bounded by 200 ms may take to be given up on:
/// fifteen times its bound, so that only an asker kept off its
/// processor for near three seconds is misjudged, and well under any
/// wait of seconds a socket might be left with in the bound's place.
const GIVEN_UP_WITHIN: Duration = Duration::from_secs(3);

/// The most bytes an asker here reads of an answer.
const MOST: u64 = 64;

/// An asker of what listens at `socket`, its connect bounded with
/// its ask by `within`.
fn bounded(socket: &Path, within: Duration) -> io::Result<Client> {
    Client::connect_bounded(socket, within, MOST)
}

/// The most connections a listener's queue is filled with here: one
/// that holds more is not the short queue a case asked for, and is
/// said so well before a process runs out of files to open.
const FILLED_BY: usize = 64;

/// A socket under `dir` whose listener takes no connection and has
/// place for none waiting. How many a queue holds is each system's
/// own, so none is counted on: the queue is filled here, by one
/// connect that does not block after another, until one is not
/// taken, which a full queue says as «try again» on Linux and as
/// refused elsewhere. The listener and every connection it holds are
/// given too, to be kept while a case runs.
fn taking_none(dir: &Path) -> (PathBuf, OwnedFd, Vec<OwnedFd>) {
    let socket = dir.join("node.sock");
    let listener =
        rustix::net::socket(AddressFamily::UNIX, SocketType::STREAM, None).expect("a socket");
    let named = SocketAddrUnix::new(&socket).expect("a path a socket can be named by");
    rustix::net::bind(&listener, &named).expect("the socket is named");
    rustix::net::listen(&listener, 1).expect("it listens");
    let mut waiting = Vec::new();
    loop {
        let end =
            rustix::net::socket(AddressFamily::UNIX, SocketType::STREAM, None).expect("a socket");
        rustix::io::ioctl_fionbio(&end, true).expect("its connect does not block");
        match rustix::net::connect(&end, &named) {
            Ok(()) => waiting.push(end),
            Err(Errno::AGAIN | Errno::CONNREFUSED) => break,
            Err(other) => panic!("a connect is taken, or not taken as a queue is full: {other}"),
        }
        assert!(
            waiting.len() <= FILLED_BY,
            "a queue asked to hold one is full before it holds {FILLED_BY}"
        );
    }
    assert!(
        !waiting.is_empty(),
        "the queue held a connection before it took none, so it is full and not gone"
    );
    (socket, listener, waiting)
}

// On Linux a connect to a listener whose queue is full waits for as
// long as it stays full: unbounded, an asker's connect to a node
// that stands and takes no connection never ends. A bounded one
// gives up as timed out, near its bound and not at some longer wait
// of the socket's, and says so as no node answering. Elsewhere such
// a connect is refused at once.
#[test]
fn a_bounded_connect_gives_up_on_a_listener_that_takes_no_connection() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _listener, _waits) = taking_none(dir.path());
    let (says, ended) = mpsc::channel();
    let asked_at = socket.clone();
    std::thread::spawn(move || {
        let began = Instant::now();
        let connected = bounded(&asked_at, Duration::from_millis(200));
        let took = began.elapsed();
        let told = connected.map(|_| ());
        let _ = says.send((
            took,
            told.map_err(|error| (error.kind(), error.to_string())),
        ));
    });

    let (took, ended) = ended
        .recv_timeout(ENDS_WITHIN)
        .expect("the connect ends, though nothing takes it");

    let (kind, said) = ended.expect_err("nothing took the connection");
    assert!(
        took < GIVEN_UP_WITHIN,
        "given up on near its bound of 200 ms, not after a longer wait: {took:?}"
    );
    let refused = !cfg!(target_os = "linux") && kind == io::ErrorKind::ConnectionRefused;
    assert!(
        kind == io::ErrorKind::TimedOut || refused,
        "given up on as timed out, or refused at once where a full queue refuses: {kind:?}"
    );
    let opens = format!("no node answers at {}: ", socket.display());
    assert!(
        said.starts_with(&opens),
        "said as no node answering: {said}"
    );
}

/// How long the listener of the case below leaves a connect
/// waiting, and the least of that the case holds the asker spent:
/// a quarter, so that only an asker kept off its processor for a
/// second and a half between two statements side by side is
/// misjudged.
const TAKEN_AFTER: Duration = Duration::from_secs(2);
const SPENT_AT_LEAST: Duration = Duration::from_millis(500);

// The bound is the connect's and the ask's together: what a connect
// long in being taken spent of it is not the ask's to spend again,
// or the two would end no sooner than twice the bound. Linux alone
// holds a connect at a full queue, so only there is one long in
// being taken.
#[cfg(target_os = "linux")]
#[test]
fn a_connect_long_in_being_taken_leaves_the_ask_what_it_didnt_spend() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, listener, _waits) = taking_none(dir.path());
    let (begins, begun) = mpsc::channel();
    let taking = std::thread::spawn(move || {
        begun.recv().expect("the connect is about to begin");
        std::thread::sleep(TAKEN_AFTER);
        let first = rustix::net::accept(&listener).expect("one that waited is taken");
        (listener, first)
    });
    let within = Duration::from_secs(60);
    begins.send(()).expect("the listener's thread stands");

    let asker = bounded(&socket, within).expect("connected once the queue had a place");

    let (left, most, bounds) = asker.bound.expect("an asker with a bound");
    assert!(
        left + SPENT_AT_LEAST <= within,
        "the ask has what the connect left of the bound, not the bound anew: {left:?}"
    );
    assert!(
        left >= within / 2,
        "and all of what it left, the connect having spent near two seconds of sixty: {left:?}"
    );
    assert_eq!(
        (most, bounds),
        (MOST, Bounds::Whole),
        "and gives up on a long answer and on a whole one late, as any such asker"
    );
    drop(taking.join());
}

/// A far end at a socket under `dir` that takes one asker, reads
/// the line it asks and answers nothing, holding the connection for
/// as long as what this gives with the socket is kept. The line it
/// read is given too, once read.
fn answering_nothing(dir: &Path) -> (PathBuf, mpsc::Sender<()>, mpsc::Receiver<String>) {
    let socket = dir.join("node.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    let (kept, until) = mpsc::channel::<()>();
    let (tells, written) = mpsc::channel();
    std::thread::spawn(move || {
        let (asker, _) = listening.accept().expect("an asker");
        let mut line = String::new();
        let _ = BufReader::new(&asker).read_line(&mut line);
        let _ = tells.send(line);
        let _ = until.recv();
    });
    (socket, kept, written)
}

// An asker whose connect is bounded is still one that a far end
// which took its connection and its ask can't hold: the answer is
// given up on within the bound.
#[test]
fn an_asker_past_its_connect_gives_up_on_an_answer_that_never_comes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _kept, written) = answering_nothing(dir.path());
    let (says, ended) = mpsc::channel();
    std::thread::spawn(move || {
        let answered = bounded(&socket, Duration::from_millis(200))
            .and_then(|mut asker| asker.ask(&Request::Sessions));
        let _ = says.send(answered.map(|_| ()).map_err(|error| error.kind()));
    });

    let ended = ended
        .recv_timeout(ENDS_WITHIN)
        .expect("the ask ends, though no answer comes");

    let kind = ended.expect_err("nothing answered");
    assert!(
        matches!(kind, io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut),
        "given up on as a wait that ran out: {kind:?}"
    );
    let line = written
        .recv_timeout(ENDS_WITHIN)
        .expect("the far end read a line");
    assert!(
        line.ends_with('\n') && line.len() > 1,
        "what was given up on is the answer, the ask having been written whole: {line:?}"
    );
}
