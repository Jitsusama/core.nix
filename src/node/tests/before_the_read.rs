//! What a node answers while it still reads the messages its store
//! held as it started.
//!
//! On 11 December 2026 a room's node read 50,000 messages for 28.8 s
//! as it started and took no client until it had. Its sessions each
//! try its socket again to say their presence, the last of those
//! tries inside a quarter minute, and the machine that made the room
//! carries a session's end out 20 s after it hears it: so the room's
//! rows ended there at each start of its node, and came back. These
//! hold the node to taking a session's presence, and a link end's
//! asks of who started its sessions and how their returns stand,
//! while that read runs, and to keeping every word that reads its
//! messages waiting until the read is over.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;

use super::super::worker::tests::presence;
use super::*;

/// How long a word that waits is watched saying nothing.
const QUIET: Duration = Duration::from_millis(400);

/// The reads of a store's messages, held as a busy disk holds them,
/// until this lets them go or is dropped.
struct Held {
    letting_go: std::sync::mpsc::Sender<()>,
    holding: std::thread::JoinHandle<()>,
}

impl Held {
    /// Lets the reads go, so the node's read of its store ends.
    fn let_go(self) {
        let _ = self.letting_go.send(());
        self.holding.join().expect("the reads are let go");
    }
}

/// A store that holds one message, every read of which waits until
/// what comes with it lets go: a node started on it reads its store
/// for as long. A test that fails first drops that, which lets the
/// reads go too, so no node's read outlives its test.
fn read_for_long() -> (Memory, Held) {
    let store = Memory::default();
    let draft = Draft {
        from: "joel".to_owned(),
        groups: vec![Group::new("peer.4uhc5q").expect("a valid group")],
        intent: None,
        text: "held".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    };
    let (id, body) = mesh::written(&draft, 1);
    store.send_here(&id, body);
    let reads = store.hold_reads();
    let (letting_go, let_go) = std::sync::mpsc::channel::<()>();
    let holding = std::thread::spawn(move || {
        let _ = let_go.recv_timeout(4 * PATIENCE);
        drop(reads);
    });
    let held = Held {
        letting_go,
        holding,
    };
    (store, held)
}

/// What a node on `socket` whose sessions run as this account, on
/// the worker socket `worker`, is given.
fn a_room(socket: &Path, worker: &Path) -> Given {
    Given {
        worker: Some(Worker {
            socket: worker.to_owned(),
            uid: rustix::process::geteuid().as_raw(),
            senses: false,
        }),
        ..bare(inboxes(socket), None)
    }
}

/// One connection to a socket of the node's, a line at a time.
struct Asking {
    lines: BufReader<UnixStream>,
    writing: UnixStream,
}

impl Asking {
    /// Connects to the socket at `path`, once the node has bound it.
    fn of(path: &Path) -> Self {
        let began = std::time::Instant::now();
        loop {
            match UnixStream::connect(path) {
                Ok(stream) => {
                    let writing = stream.try_clone().expect("the stream clones");
                    let lines = BufReader::new(stream);
                    return Self { lines, writing };
                }
                Err(_) if began.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(error) => panic!("the node never bound {}: {error}", path.display()),
            }
        }
    }

    /// Sends `said` as a line, waiting for no answer.
    fn say(&mut self, said: &Value) {
        let mut line = said.to_string();
        line.push('\n');
        self.writing
            .write_all(line.as_bytes())
            .expect("the line is sent");
    }

    /// The next line the node answers with, read for `within` at
    /// most: none where it says nothing in that time.
    fn answer(&mut self, within: Duration) -> Option<Value> {
        self.writing
            .set_read_timeout(Some(within))
            .expect("the stream takes a timeout");
        let mut line = String::new();
        match self.lines.read_line(&mut line) {
            Ok(read) if read > 0 => Some(serde_json::from_str(&line).expect("a line of JSON")),
            _ => None,
        }
    }

    /// The next line the node answers with, failing as `what` where
    /// none comes.
    fn next(&mut self, what: &str) -> Value {
        self.answer(PATIENCE)
            .unwrap_or_else(|| panic!("{what}: the node said nothing"))
    }
}

/// A line `7WRKR1` sends to a peer, as its harness writes one.
fn line_sent() -> Value {
    let now = jiff::Timestamp::now().as_millisecond();
    json!({
        "v": 1,
        "id": format!("{now}-7WRKR1-4242-ab12cd"),
        "at": jiff::Timestamp::from_millisecond(now).expect("a time").to_string(),
        "from": "7WRKR1",
        "to": ["@P9R1KI"],
        "text": "hello",
        "intent": "fyi",
        "pid": 4242,
    })
}

/// Stops the node `running` and waits for its end.
async fn stopped(
    running: (
        tokio::sync::oneshot::Sender<()>,
        tokio::task::JoinHandle<io::Result<()>>,
    ),
) {
    let (stop, node) = running;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The loss itself: a seat that ran across its node's start says its
// presence, and its row stands in the store, where an end of a link
// reads who lives, while the node still reads its messages. What the
// seat sends on that connection waits for the read, in its turn.
#[tokio::test]
async fn a_seat_says_its_presence_and_stands_while_its_node_reads_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_room(&socket, &worker));
    tokio::task::spawn_blocking(move || {
        let mut seat = Asking::of(&worker);
        seat.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            seat.next("its presence is taken while the store is read"),
            json!({"Ok": "Present"})
        );
        let row = (store.presences().into_iter()).find(|kept| kept.session == "01b2");
        assert!(
            row.is_some_and(|row| row.lives && row.elsewhere.is_none()),
            "its row stands for an end of a link to read"
        );
        seat.say(&json!({"Send": {"message": line_sent()}}));
        assert_eq!(seat.answer(QUIET), None, "what it sends waits for the read");
        seat.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            seat.answer(QUIET),
            None,
            "and a presence behind what waits is taken after it"
        );
        held.let_go();
        let answered = seat.next("what it sent is answered once the store is read");
        assert!(answered["Ok"]["Sent"].is_object(), "{answered}");
        assert_eq!(
            seat.next("then the presence behind it"),
            json!({"Ok": "Present"})
        );
    })
    .await
    .expect("the seat's run");
    stopped(running).await;
}

// A session at home, and any process that says it is present on the
// node's own socket, is counted while the store is read.
#[tokio::test]
async fn a_process_is_counted_present_while_its_node_reads_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    tokio::task::spawn_blocking(move || {
        let mut present = Asking::of(&socket);
        present.say(&json!("Present"));
        assert_eq!(
            present.next("it is counted present while the store is read"),
            json!({"Ok": "Present"})
        );
        held.let_go();
    })
    .await
    .expect("the process's run");
    stopped(running).await;
}

// An end of a link asks its node who started the sessions it says
// and how their returns stand, each for five seconds at most: a
// node that read its store for longer left both unanswered.
#[tokio::test]
async fn a_links_end_is_answered_while_its_node_reads_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    tokio::task::spawn_blocking(move || {
        let mut starters = Asking::of(&socket);
        starters.say(&json!({"StartedBy": ["5e551011"]}));
        assert_eq!(
            starters.next("who started its sessions is said while the store is read"),
            json!({"Ok": {"StartedBy": {}}})
        );
        let mut returns = Asking::of(&socket);
        returns.say(&json!({"Returns": ["01b2"]}));
        assert_eq!(
            returns.next("how their returns stand is said while the store is read"),
            json!({"Ok": {"Returns": {}}})
        );
        held.let_go();
    })
    .await
    .expect("the end's run");
    stopped(running).await;
}

// The words left off the list: each reads the node's messages, or
// what is made of them, or was not asked by an end at a start, and
// each waits for the read as it did in the socket's backlog. A word
// that names nothing the node knows waits as well, so a new one
// does until it is named.
#[tokio::test]
async fn every_other_word_waits_until_its_node_has_read_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_room(&socket, &worker));
    tokio::task::spawn_blocking(move || {
        let words = [
            json!("Machine"),
            json!("Sessions"),
            json!({"Stands": ["01b2"]}),
            json!({"Messages": {"groups": "peer.*", "limit": 10}}),
            json!({"what": "hello", "version": 1}),
            json!("NoSuchWord"),
        ];
        let mut asking: Vec<Asking> = words
            .iter()
            .map(|word| {
                let mut asking = Asking::of(&socket);
                asking.say(word);
                asking
            })
            .collect();
        let mut watch = Asking::of(&worker);
        watch.say(&json!({"Watch": {"session": "01b2"}}));
        asking.push(watch);
        std::thread::sleep(QUIET);
        for (at, one) in asking.iter_mut().enumerate() {
            assert_eq!(
                one.answer(Duration::from_millis(1)),
                None,
                "word {at} waits for the read"
            );
        }
        held.let_go();
        for (at, one) in asking.iter_mut().enumerate() {
            let answered = one.next("each is answered once the store is read");
            assert!(
                answered.is_object(),
                "word {at} is answered or refused in words: {answered}"
            );
        }
    })
    .await
    .expect("the askers' run");
    stopped(running).await;
}

// A read that ends badly frees what waited for it, as it let the
// node take its clients before: each then reads the part it held,
// and the log says the read fell short.
#[tokio::test]
async fn a_read_that_ended_badly_holds_no_ask_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_a_room_beside(dir.path(), None, &[]);
    let path = dir.path().join("node").join("work.sock");
    let socket = bind(&path).expect("it binds");
    let lost = tokio::spawn(std::future::pending::<()>());
    lost.abort();
    let before = crate::lines::said().len();
    let taking = tokio::spawn(take_clients(
        (Arc::new(socket), None),
        Some(lost),
        shared.clone(),
        worker::Holdings::default(),
    ));
    let listed = tokio::task::spawn_blocking(move || {
        let mut asking = Asking::of(&path);
        asking.say(&json!("Sessions"));
        asking.next("its sessions are listed after a read that ended badly")
    })
    .await
    .expect("the asker's run");
    assert!(listed["Ok"]["Sessions"].is_array(), "{listed}");
    let said: Vec<String> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        said.iter()
            .any(|line| line.contains("the messages the store holds couldn't all be read")),
        "the log says the read fell short, after this case began its read: {said:?}"
    );
    taking.abort();
}

/// Waits until this thread's log, past its first `before` lines,
/// says a line that holds `what`, and answers that line. Nothing
/// tells a case of a line the log takes but the log itself, so it is
/// read again every ten milliseconds, for [`PATIENCE`] at most.
async fn logged(before: usize, what: &str) -> String {
    let said = async {
        loop {
            let said = crate::lines::said();
            let new = said.into_iter().skip(before);
            if let Some(line) = new.into_iter().find(|line| line.contains(what)) {
                return line;
            }
            // The log wakes nobody: see above.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, said)
        .await
        .unwrap_or_else(|_| panic!("the log says a line holding {what:?}"))
}

// A worker's later line is held to the door whatever it reads: a
// word that reads no message waits behind its presence as one that
// sends does, where the fake store's held reads would not hold it.
#[tokio::test]
async fn a_word_behind_a_seats_presence_waits_though_it_reads_no_message() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_room(&socket, &worker));
    tokio::task::spawn_blocking(move || {
        let mut seat = Asking::of(&worker);
        seat.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            seat.next("its presence is taken while the store is read"),
            json!({"Ok": "Present"}),
            "a seat's presence is taken while the store is read"
        );
        seat.say(&json!({"Tidies": {}}));
        assert_eq!(
            seat.answer(QUIET),
            None,
            "what the node tidies reads no message, and waits for the read all the same"
        );
        held.let_go();
        let tidies = seat.next("what the node tidies is said once the store is read");
        assert!(
            tidies["Ok"]["Tidies"].is_object(),
            "the ask is answered as it would have been, once the read is over: {tidies}"
        );
    })
    .await
    .expect("the seat's run");
    stopped(running).await;
}

// An asker that ends its own saying and goes on reading has not
// hung up: its ask waits for the read and is answered.
#[tokio::test]
async fn an_asker_that_only_ends_its_saying_is_still_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    tokio::task::spawn_blocking(move || {
        let mut asking = Asking::of(&socket);
        asking.say(&json!("Sessions"));
        asking
            .writing
            .shutdown(std::net::Shutdown::Write)
            .expect("its saying ends");
        assert_eq!(
            asking.answer(QUIET),
            None,
            "its ask waits for the read though it says no more"
        );
        held.let_go();
        let listed = asking.next("its sessions are listed once the store is read");
        assert!(
            listed["Ok"]["Sessions"].is_array(),
            "an asker that only ended its saying is answered: {listed}"
        );
    })
    .await
    .expect("the asker's run");
    stopped(running).await;
}

// The log says which word waited first, where it is a plain one.
#[tokio::test]
async fn the_first_word_that_waits_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    let before = crate::lines::said().len();
    let asking = tokio::task::spawn_blocking(move || {
        let mut asking = Asking::of(&socket);
        asking.say(&json!("Sessions"));
        asking
    })
    .await
    .expect("the asker's run");
    let waits = logged(before, "waits for the messages this node's store held").await;
    assert!(
        waits.starts_with("Sessions waits for the messages"),
        "the log names the word that waited first: {waits}"
    );
    drop((asking, held));
    stopped(running).await;
}
