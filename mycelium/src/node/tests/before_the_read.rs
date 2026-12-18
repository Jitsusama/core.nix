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
//! asks of what its node keeps and guards, who started its sessions
//! and how their returns stand, while that read runs, and to keeping
//! every word that reads its messages waiting until the read is over.
//!
//! And to what becomes of one that waits. An asker that hangs up is
//! let go at once, where a node at home reads for minutes and each
//! asker tries again every few seconds; one that only ended its
//! saying is answered. A line of more keys than one waits whatever
//! its first is, as the daemon interface reads its hello from any.
//! The log says the first word to wait only where it is a plain
//! one, since a fenced session writes it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;

use super::super::worker::tests::presence;
use super::*;

/// How long a word that waits is watched saying nothing.
const QUIET: Duration = Duration::from_millis(400);

/// The reads of a store's messages, held as a busy disk holds them,
/// until this lets them go or is dropped.
pub(super) struct Held {
    letting_go: std::sync::mpsc::Sender<()>,
    holding: std::thread::JoinHandle<()>,
}

impl Held {
    /// Lets the reads go, so the node's read of its store ends.
    pub(super) fn let_go(self) {
        let _ = self.letting_go.send(());
        self.holding.join().expect("the reads are let go");
    }
}

/// A store that holds one message, every read of which waits until
/// what comes with it lets go: a node started on it reads its store
/// for as long. A test that fails first drops that, which lets the
/// reads go too, so no node's read outlives its test.
pub(super) fn read_for_long() -> (Memory, Held) {
    let store = Memory::default();
    let (id, body) = read_abreast::written_held();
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
fn a_machine(socket: &Path, worker: &Path) -> Given {
    Given {
        worker: Some(Worker {
            socket: worker.to_owned(),
            uid: rustix::process::geteuid().as_raw(),
            senses: false,
        }),
        ..bare(inboxes(socket), None)
    }
}

/// How long one read of an [`Asking`] waits before its clock is
/// looked at again.
const STEP: Duration = Duration::from_millis(5);

/// One connection to a socket of the node's, a line at a time.
struct Asking {
    lines: BufReader<UnixStream>,
    writing: UnixStream,
    /// What was read of a line the node hadn't ended yet.
    part: Vec<u8>,
}

impl Asking {
    /// Connects to the socket at `path`, once the node has bound it.
    /// How long a read waits is set here, once, before a line is
    /// said: a Mac refuses a timeout on a stream whose far end has
    /// shut, as a node's is once it has answered and gone.
    fn of(path: &Path) -> Self {
        let began = std::time::Instant::now();
        loop {
            match UnixStream::connect(path) {
                Ok(stream) => {
                    stream
                        .set_read_timeout(Some(STEP))
                        .expect("the stream takes a timeout");
                    let writing = stream.try_clone().expect("the stream clones");
                    let lines = BufReader::new(stream);
                    let part = Vec::new();
                    return Self {
                        lines,
                        writing,
                        part,
                    };
                }
                Err(_) if began.elapsed() < PATIENCE => {
                    // The node binds its socket as it starts and
                    // tells nobody: it is tried again shortly.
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
    /// most, to a [`STEP`]: none where it says nothing in that time
    /// or has hung up. A read that ends with no line ended only
    /// looks at the clock and reads on, keeping what it read.
    fn answer(&mut self, within: Duration) -> Option<Value> {
        let began = std::time::Instant::now();
        loop {
            match self.lines.read_until(b'\n', &mut self.part) {
                Ok(read) if read > 0 => {
                    let line = std::mem::take(&mut self.part);
                    return Some(serde_json::from_slice(&line).expect("a line of JSON"));
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) && began.elapsed() < within => {}
                _ => return None,
            }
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

// The loss itself: a session that ran across its node's start says its
// presence, and its row stands in the store, where an end of a link reads
// who lives, while the node still reads its messages. What the session
// sends on that connection waits for the read, in its turn.
#[tokio::test]
async fn a_session_says_its_presence_and_stands_while_its_node_reads_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_machine(&socket, &worker));
    tokio::task::spawn_blocking(move || {
        let mut session = Asking::of(&worker);
        session.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            session.next("its presence is taken while the store is read"),
            json!({"Ok": "Present"}),
            "a seat's presence is taken while the store is read"
        );
        let row = (store.presences().into_iter()).find(|kept| kept.session == "01b2");
        assert!(
            row.is_some_and(|row| row.lives && row.elsewhere.is_none()),
            "its row stands for an end of a link to read"
        );
        session.say(&json!({"Send": {"message": line_sent()}}));
        assert_eq!(
            session.answer(QUIET),
            None,
            "what it sends waits for the read"
        );
        session.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            session.answer(QUIET),
            None,
            "and a presence behind what waits is taken after it"
        );
        held.let_go();
        let answered = session.next("what it sent is answered once the store is read");
        assert!(answered["Ok"]["Sent"].is_object(), "{answered}");
        assert_eq!(
            session.next("then the presence behind it"),
            json!({"Ok": "Present"}),
            "the presence said behind what waited is taken after it"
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
            json!({"Ok": "Present"}),
            "a process is counted present while the store is read"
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
            json!({"Ok": {"StartedBy": {}}}),
            "a node that booked no start says none started the session asked of"
        );
        let mut returns = Asking::of(&socket);
        returns.say(&json!({"Returns": ["01b2"]}));
        assert_eq!(
            returns.next("how their returns stand is said while the store is read"),
            json!({"Ok": {"Returns": {}}}),
            "a node that keeps no line says no return of the session asked of"
        );
        held.let_go();
    })
    .await
    .expect("the end's run");
    stopped(running).await;
}

// An end of a link asks its node what it keeps and what it guards
// before it says its hello to the machine that dialled it, and a
// node answers both from what it was started with, reading no
// message for either. Held for the store's read, an end begun
// while it ran said no hello to the machine that dialled it until
// the read was over, which on one worker took 26 s.
#[tokio::test]
async fn a_links_end_is_told_what_its_node_keeps_and_guards_while_it_reads_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    tokio::task::spawn_blocking(move || {
        let mut keeps = Asking::of(&socket);
        keeps.say(&json!({"Keeps": {}}));
        let kept = keeps.next("what it keeps is said while the store is read");
        assert_eq!(
            kept["Ok"]["Keeps"]["state"],
            json!(socket.with_file_name("state")),
            "the folders the node was started with: {kept}"
        );
        assert_eq!(kept["Ok"]["Keeps"]["relays"], json!(true), "it relays");
        let mut guards = Asking::of(&socket);
        guards.say(&json!({"Guarded": {}}));
        assert_eq!(
            guards.next("what it guards is said while the store is read"),
            json!({"Ok": {"Guarded": []}}),
            "a node started to guard no network says none"
        );
        held.let_go();
    })
    .await
    .expect("the end's run");
    stopped(running).await;
}

// A worker's node says no such word, so its links relay nothing.
#[test]
fn a_node_that_is_anothers_worker_says_its_links_relay_nothing() {
    let said = folders_said(&a_machine("/a".as_ref(), "/b".as_ref()), (None, None));
    assert_eq!(json!(said.expect("said")).get("relays"), None, "says none");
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
    let running = alone_with(&store, &socket, a_machine(&socket, &worker));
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
        // The first is given the whole quiet stretch to be answered
        // in, and each after it, said before that began, an instant
        // more.
        for (at, one) in asking.iter_mut().enumerate() {
            let within = if at == 0 {
                QUIET
            } else {
                Duration::from_millis(1)
            };
            assert_eq!(one.answer(within), None, "word {at} waits for the read");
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
    let shared = skiff_a_machine_beside(dir.path(), None, &[]);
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
/// read again every ten milliseconds, for [`PATIENCE`] at most. The
/// log a case reads is its own thread's: these cases run their node
/// on the one thread their runtime has, and a case on a runtime of
/// many threads would read a log its node never wrote to.
pub(super) async fn logged(before: usize, what: &str) -> String {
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
async fn a_word_behind_a_sessions_presence_waits_though_it_reads_no_message() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_machine(&socket, &worker));
    tokio::task::spawn_blocking(move || {
        let mut session = Asking::of(&worker);
        session.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            session.next("its presence is taken while the store is read"),
            json!({"Ok": "Present"}),
            "a seat's presence is taken while the store is read"
        );
        session.say(&json!({"Tidies": {}}));
        assert_eq!(
            session.answer(QUIET),
            None,
            "what the node tidies reads no message, and waits for the read all the same"
        );
        held.let_go();
        let tidies = session.next("what the node tidies is said once the store is read");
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

/// What the log says of the first ask it lets go: read by the
/// cases of a hang-up, which only Linux tells.
#[cfg(target_os = "linux")]
pub(super) const LET_GO: &str = "is let go unanswered, since its asker hung up";

// A session that gave up while what it sent waited leaves at once: its row
// goes from the store while the node still reads its messages, where it
// stood until the read's end and a link's end said it lived. What it sent
// is not done: nothing of it is put once the read is over, as nobody was
// left to be told how it went. The control is
// `a_seat_says_its_presence_and_stands_while_its_node_reads_its_store`,
// whose session stays and whose same send is answered `Sent`.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_session_that_hangs_up_while_its_ask_waits_leaves_before_the_read_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_machine(&socket, &worker));
    let mut told = store.changes().expect("the store tells its changes");
    let put = store.messages_put();
    tokio::task::spawn_blocking(move || {
        let mut session = Asking::of(&worker);
        session.say(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(
            session.next("its presence is taken while the store is read"),
            json!({"Ok": "Present"}),
            "a seat's presence is taken while the store is read"
        );
        session.say(&json!({"Send": {"message": line_sent()}}));
        assert_eq!(
            session.answer(QUIET),
            None,
            "what it sends waits for the read"
        );
    })
    .await
    .expect("the seat's run");
    let stands = || (store.presences().iter()).any(|kept| kept.session == "01b2" && kept.lives);
    let left = async {
        while stands() {
            told.changes.recv().await;
        }
    };
    tokio::time::timeout(PATIENCE, left)
        .await
        .expect("its row leaves while the store is still read");
    held.let_go();
    stopped(running).await;
    assert_eq!(
        store.messages_put(),
        put,
        "what it sent before it hung up is put nowhere"
    );
}

// An ask at the node's own socket whose asker gave up is let go
// while the store is read, and the log counts it apart from those
// the read's end answers.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn an_ask_whose_asker_hung_up_is_let_go_while_the_store_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    let before = crate::lines::said().len();
    let path = socket.clone();
    tokio::task::spawn_blocking(move || {
        let mut gone = Asking::of(&path);
        gone.say(&json!("Sessions"));
        assert_eq!(gone.answer(QUIET), None, "its ask waits for the read");
    })
    .await
    .expect("the run of the asker that gives up");
    logged(before, LET_GO).await;
    let listed = tokio::task::spawn_blocking(move || {
        let mut stays = Asking::of(&socket);
        stays.say(&json!("Sessions"));
        assert_eq!(
            stays.answer(QUIET),
            None,
            "a second ask waits as the first did"
        );
        held.let_go();
        stays.next("its sessions are listed once the store is read")
    })
    .await
    .expect("the run of the asker that stays");
    assert!(
        listed["Ok"]["Sessions"].is_array(),
        "the asker that stayed is answered: {listed}"
    );
    let over = logged(before, "is over").await;
    assert!(
        over.ends_with("are answered now, 1; let go as their askers hung up, 1"),
        "the log counts the one answered and the one let go: {over}"
    );
    stopped(running).await;
}

// A worker whose first word waits and who gives up is let go too,
// holding nothing. The log's line is all this shows: a watch that
// never began leaves nothing else to read.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_workers_first_ask_is_let_go_as_its_asker_hangs_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_machine(&socket, &worker));
    let before = crate::lines::said().len();
    tokio::task::spawn_blocking(move || {
        let mut watch = Asking::of(&worker);
        watch.say(&json!({"Watch": {"session": "01b2"}}));
        assert_eq!(watch.answer(QUIET), None, "its watch waits for the read");
    })
    .await
    .expect("the worker's run");
    logged(before, LET_GO).await;
    drop(held);
    stopped(running).await;
}

// A line that fills the node's reader whole leaves the socket's
// word that something could be read standing, with nothing behind
// it: that is not taken for more said, and its asker's hang-up is
// told all the same. The log's line is all this shows: the ask
// names no word and changes nothing.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn an_ask_that_filled_the_readers_buffer_is_let_go_as_its_asker_hangs_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    let before = crate::lines::said().len();
    tokio::task::spawn_blocking(move || {
        let mut gone = Asking::of(&socket);
        // With its quotes and its line's end this is 8,192 bytes,
        // the most the node's reader takes at once.
        gone.say(&json!("A".repeat(8189)));
        assert_eq!(gone.answer(QUIET), None, "its ask waits for the read");
    })
    .await
    .expect("the run of the asker that gives up");
    logged(before, LET_GO).await;
    drop(held);
    stopped(running).await;
}

/// What the log says of the first ask that waits, where a node that
/// reads its store is asked `word` first.
async fn first_to_wait(word: Value) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (store, held) = read_for_long();
    let running = alone(&store, "skiff", &socket);
    let before = crate::lines::said().len();
    let asking = tokio::task::spawn_blocking(move || {
        let mut asking = Asking::of(&socket);
        asking.say(&word);
        asking
    })
    .await
    .expect("the asker's run");
    let waits = logged(before, "waits for the messages this node's store held").await;
    drop((asking, held));
    stopped(running).await;
    waits
}

// The word is the asker's own writing, and a fenced session is an
// asker: one longer than any word of the wire is not said, and one
// of the most letters a word may have still is.
#[tokio::test]
async fn a_waiting_word_past_sixty_four_letters_is_not_said_in_the_log() {
    let most = "A".repeat(64);
    let waits = first_to_wait(json!(most)).await;
    assert!(
        waits.starts_with(&format!("{most} waits for the messages")),
        "a word of 64 letters is said: {waits}"
    );
    let long = "A".repeat(65);
    let waits = first_to_wait(json!(long)).await;
    assert!(
        waits.starts_with("a line that names no word waits for the messages"),
        "a word of 65 letters is said as none: {waits}"
    );
}

// Nor is one that holds anything but letters and digits.
#[tokio::test]
async fn a_waiting_word_of_other_than_letters_is_not_said_in_the_log() {
    let waits = first_to_wait(json!("Sessions [31m of mine")).await;
    assert!(
        waits.starts_with("a line that names no word waits for the messages"),
        "a word with a space and a bracket in it is said as none: {waits}"
    );
}

// A line of more keys than one is no ask of one word, whatever its
// first key is: the daemon interface reads its hello from any key
// of a line, so one that opened with a word answered before the
// read was let by, and spoke that interface while the store was
// read.
#[tokio::test]
async fn a_line_of_two_keys_waits_whatever_its_first_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (store, held) = read_for_long();
    let running = alone_with(&store, &socket, a_machine(&socket, &worker));
    tokio::task::spawn_blocking(move || {
        let mut hello = Asking::of(&socket);
        hello.say(&json!({"Present": null, "id": 1, "ask": "hello"}));
        let mut session = Asking::of(&worker);
        let presence = presence("01b2", "7WRKR1");
        session.say(&json!({"Presence": {"presence": presence}, "id": 1, "ask": "hello"}));
        // The first is given the whole quiet stretch to be answered
        // in, and the second, said before it began, an instant more.
        let instant = Duration::from_millis(1);
        for (whose, one, within) in [
            ("the node's", &mut hello, QUIET),
            ("the worker's", &mut session, instant),
        ] {
            assert_eq!(
                one.answer(within),
                None,
                "{whose} line of two keys waits for the read"
            );
        }
        held.let_go();
        // Each is then heard as the daemon interface's hello, which
        // is what a line of those keys is: the node's socket answers
        // it, and a worker's refuses a process that runs in no hold.
        let answered = hello.next("the node's is answered once the store is read");
        assert_eq!(
            answered["domain"], "node",
            "the node's socket answers the hello it was: {answered}"
        );
        assert_eq!(answered["id"], 1, "by the id it was asked with: {answered}");
        let answered = session.next("the worker's is answered once the store is read");
        assert_eq!(
            answered["error"]["code"], "refused",
            "the worker's socket refuses it in that interface's words: {answered}"
        );
        assert_eq!(answered["id"], 1, "by the id it was asked with: {answered}");
    })
    .await
    .expect("the askers' run");
    stopped(running).await;
}
