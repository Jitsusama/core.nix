//! The cases of a thread the system refuses: the caller it was wanted
//! for is hung up on, which is said once, and whoever asks next is
//! answered, where the program that served them went down before.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};

use super::hang_up::Peer;
use super::hang_ups::hearing;
use super::*;

/// A daemon served as `served` serves one, its hang-ups heard, where the
/// system refuses the first thread asked for by the name `refused` and
/// grants each after it. Its own ask `wait` is a slow one, and its own
/// ask `mark` leaves a file called `marked` beside its socket.
fn short_of(name: &str, refused: &'static str) -> (Arc<Shared>, Folder, Receiver<String>) {
    let folder = std::env::temp_dir().join(format!("daemon-serve-{name}-{}", std::process::id()));
    let socket = folder.join("daemon.sock");
    let marked = folder.join("marked");
    let own: Own = Box::new(move |said| {
        if said["ask"] == "mark" {
            return std::fs::write(&marked, "").ok().map(|()| json!({}));
        }
        (said["ask"] == "wait").then(|| json!({"waited": true}))
    });
    let shared = Shared::new(ROWS, own);
    shared.slow(&["wait"]);
    let said = hearing(&shared);
    let once = AtomicBool::new(false);
    shared.starts_by(Box::new(move |name, work| {
        if name == refused && !once.swap(true, Ordering::Relaxed) {
            return Err(std::io::Error::from(std::io::ErrorKind::WouldBlock));
        }
        std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(work)
            .map(drop)
    }));
    accept(
        Arc::clone(&shared),
        listen(&socket).expect("the socket is bound"),
    );
    (shared, Folder(folder), said)
}

/// What a caller that asks each of `asked` of the daemon in `folder`,
/// in one write, reads to the end of its connection, or why it read
/// none within its patience.
fn read_out(folder: &Folder, asked: &[Value]) -> std::io::Result<String> {
    let mut caller = UnixStream::connect(folder.0.join("daemon.sock"))?;
    caller.set_read_timeout(Some(Duration::from_secs(10)))?;
    let asked: Vec<String> = asked.iter().map(Value::to_string).collect();
    // One hung up on already may refuse the write: what it reads says so.
    let _ = caller.write_all((asked.join("\n") + "\n").as_bytes());
    let mut told = String::new();
    caller.read_to_string(&mut told).map(|_| told)
}

/// Whether what a caller read out says it was hung up on unanswered: it
/// read nothing to its connection's end, or its connection was reset,
/// as one shut with its ask still unread is.
fn hung_up(told: &std::io::Result<String>) -> bool {
    match told {
        Ok(told) => told.is_empty(),
        Err(why) => why.kind() == std::io::ErrorKind::ConnectionReset,
    }
}

#[test]
fn a_caller_no_thread_could_be_had_for_is_hung_up_on_and_the_next_is_answered() {
    for (name, refused) in [("thread-c", "connection"), ("thread-w", "writer")] {
        let (_shared, folder, said) = short_of(name, refused);
        let told = read_out(&folder, &[json!({"id": 1, "ask": "hello"})]);
        let unanswered = hung_up(&told);
        assert!(unanswered, "with no {refused} thread one read {told:?}");
        let line = in_time(&said).unwrap_or_default();
        // Its process is read before the connection is handed on, so
        // one refused a thread is still named by it.
        let own = format!("connection 1 (pid {}, ", std::process::id());
        let named = line.starts_with(&format!("agents: hung up on {own}"));
        let why = line.ends_with("), for which no thread could be had");
        assert!(named && why, "with no {refused} thread it said {line:?}");
        let mut next = Client::connect(&folder.0.join("daemon.sock"));
        let hello = next.ask(&json!({"id": 2, "ask": "hello"}));
        assert_eq!(
            hello["state"], "answering",
            "the next caller, after no {refused} thread: {hello}"
        );
    }
}

#[test]
fn callers_no_thread_could_be_had_for_are_said_once_a_minute_and_then_how_many_went_unsaid() {
    // An account at its limit of threads refuses each caller that asks
    // again, ten a second: a line for each would fill a journal.
    let shared = Shared::new(ROWS, Box::new(|_| None));
    let said = hearing(&shared);
    let began = Instant::now();
    for (connection, second) in [(1, 0), (2, 1), (3, 59)] {
        let after = began + Duration::from_secs(second);
        shared.threadless(&Peer::by(connection, None), after);
    }
    let first = in_time(&said).unwrap_or_default();
    let wanted = "agents: hung up on connection 1 (an unknown process), \
        for which no thread could be had";
    assert_eq!(first, wanted, "the first that was refused a thread");
    let minute = began + Duration::from_secs(60);
    shared.threadless(&Peer::by(4, None), minute);
    let next = in_time(&said).unwrap_or_default();
    let wanted = "agents: hung up on connection 4 (an unknown process), \
        for which no thread could be had; 2 more like it went unsaid since the last";
    assert_eq!(next, wanted, "the one said a minute on");
    // Its second minute is paced as its first was, and counted afresh.
    shared.threadless(&Peer::by(5, None), minute + Duration::from_secs(1));
    assert_eq!(said.try_recv().ok(), None, "more was said");
    shared.threadless(&Peer::by(6, None), minute + Duration::from_secs(60));
    let third = in_time(&said).unwrap_or_default();
    let wanted = "agents: hung up on connection 6 (an unknown process), \
        for which no thread could be had; 1 more like it went unsaid since the last";
    assert_eq!(third, wanted, "the one said two minutes on");
}

#[test]
fn a_caller_hung_up_on_for_want_of_a_thread_has_nothing_it_asked_after_done() {
    let (_shared, folder, said) = short_of("thread-l", "slow ask");
    // Both in one write, so the daemon holds the second as it refuses
    // the first: an act done for a caller already hung up on would be
    // one nobody was answered for.
    let asked = [
        json!({"id": 1, "ask": "wait"}),
        json!({"id": 2, "ask": "mark"}),
    ];
    let told = read_out(&folder, &asked);
    let unanswered = hung_up(&told);
    assert!(
        unanswered,
        "refused its slow ask's thread one read {told:?}"
    );
    let line = in_time(&said).unwrap_or_default();
    let why = line.ends_with("), for which no thread could be had");
    assert!(why, "refused its slow ask's thread it said {line:?}");
    // Whoever asks next is answered on a thread begun after the hang-up,
    // by when the connection hung up on has read what it still held.
    let mut next = Client::connect(&folder.0.join("daemon.sock"));
    let hello = next.ask(&json!({"id": 3, "ask": "hello"}));
    assert_eq!(hello["state"], "answering", "the next caller: {hello}");
    let marked = folder.0.join("marked").exists();
    assert!(!marked, "what it asked after its slow ask was done");
}

#[test]
fn a_slow_ask_no_thread_could_be_had_for_hangs_its_caller_up_and_the_next_is_answered() {
    let (_shared, folder, said) = short_of("thread-s", "slow ask");
    let told = read_out(&folder, &[json!({"id": 1, "ask": "wait"})]);
    let unanswered = hung_up(&told);
    assert!(
        unanswered,
        "with no thread for its slow ask one read {told:?}"
    );
    let line = in_time(&said).unwrap_or_default();
    let named = line.starts_with("agents: hung up on connection 1 (");
    let why = line.ends_with("), for which no thread could be had");
    assert!(
        named && why,
        "with no thread for a slow ask it said {line:?}"
    );
    assert_eq!(said.try_recv().ok(), None, "it was said a second time");
    let mut next = Client::connect(&folder.0.join("daemon.sock"));
    let waited = next.ask(&json!({"id": 2, "ask": "wait"}));
    assert_eq!(
        waited["waited"], true,
        "the next caller's slow ask: {waited}"
    );
}
