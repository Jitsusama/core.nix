//! Where the worker socket's reads are answered: the sessions and the
//! machines apart from the thread every link's hearing and sending
//! shares, as the node's own socket answers them, and the builders on
//! it.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::Poll;
use std::time::Duration;

use serde_json::json;
use tokio::io::{AsyncBufReadExt as _, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::Semaphore;

use super::super::super::reads::{Next, TURNS, turn};
use super::{client_of, room};
use crate::declared::Kind;
use crate::node::{ANSWERED_HERE, AS_A_LINE_BEGINS};

/// How long a case waits for an answer that may never come.
const PATIENCE: Duration = Duration::from_secs(30);

// A room's sessions reach the node through the worker socket alone,
// and those answers were still made, and written as JSON, on the
// thread every link's hearing and sending shares, as the node's own
// socket's were.
#[tokio::test]
async fn a_read_through_the_worker_socket_is_answered_apart_from_the_nodes_thread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let reader = client_of(&room);
    let written = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    AS_A_LINE_BEGINS.set(Some(Box::new({
        let written = written.clone();
        move || written.set(written.get() + 1)
    })));
    let answered = ANSWERED_HERE.get();
    let asked = tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        ["Machines", "Sessions", "Builders"].map(|ask| reader.ask(&json!(ask)))
    })
    .await
    .expect("asked");
    AS_A_LINE_BEGINS.set(None);
    let [machines, sessions, builders] = asked;
    assert!(machines["Ok"]["Machines"].is_array(), "{machines}");
    assert!(sessions["Ok"]["Sessions"].is_array(), "{sessions}");
    assert!(builders["Ok"]["Builders"].is_array(), "{builders}");
    assert_eq!(
        (ANSWERED_HERE.get() - answered, written.get()),
        (1, 1),
        "the builders' alone is made, and written, on the thread every link shares"
    );
}

// Pinned before a reader waiting on its answer is listened to for its
// hanging up: one that ends its sending once it has asked, and reads
// on, has not hung up.
#[tokio::test]
async fn a_reader_that_ends_its_sending_once_it_has_asked_still_hears_its_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&room);
    // Both before the node has run, so it meets them together.
    reader.say(&json!("Machines"));
    reader
        .writing
        .shutdown(std::net::Shutdown::Write)
        .expect("its sending ends");
    let read = tokio::task::spawn_blocking(move || reader.patient(PATIENCE).next())
        .await
        .expect("read");
    assert!(read["Ok"]["Machines"].is_array(), "{read}");
}

// Pinned with it: what a reader sends while its answer is in the making
// is its next ask, answered after it.
#[tokio::test]
async fn asks_sent_together_are_each_answered_in_the_order_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&room);
    for ask in ["Sessions", "Builders", "Machines"] {
        reader.say(&json!(ask));
    }
    let read = tokio::task::spawn_blocking(move || {
        let mut reader = reader.patient(PATIENCE);
        [reader.next(), reader.next(), reader.next()]
    })
    .await
    .expect("read");
    let [sessions, builders, machines] = read;
    assert!(sessions["Ok"]["Sessions"].is_array(), "{sessions}");
    assert!(builders["Ok"]["Builders"].is_array(), "{builders}");
    assert!(machines["Ok"]["Machines"].is_array(), "{machines}");
}

/// A runtime of the one thread a node runs on and one thread more for
/// what is made apart, kept for as long as a case runs, so what that
/// thread is told to run as a line begins ([`as_a_line_begins_apart`])
/// is run at every line made apart.
fn one_thread_apart() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .thread_keep_alive(Duration::from_secs(600))
        .build()
        .expect("a runtime")
}

/// Has the one thread answers are made apart on run `begins` as each
/// line it writes begins.
async fn as_a_line_begins_apart(begins: impl Fn() + Send + 'static) {
    tokio::task::spawn_blocking(move || AS_A_LINE_BEGINS.set(Some(Box::new(begins))))
        .await
        .expect("the thread is told");
}

/// What `asks` comes to on a thread of its own, which is none of the
/// runtime's: the one thread answers are made apart on is left to them.
async fn on_a_thread<T: Send + 'static>(asks: impl FnOnce() -> T + Send + 'static) -> T {
    let (saying, said) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || saying.send(asks()));
    said.await.expect("the thread's run")
}

// The council on #1483: an answer was made for every ask, on threads
// the node's other blocking work shares, whether or not its reader was
// still there to hear it.
#[test]
fn a_reader_gone_before_its_answer_is_begun_has_none_made() {
    let begun = Arc::new(AtomicU32::new(0));
    one_thread_apart().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room(dir.path(), Some("\"fence\""));
        as_a_line_begins_apart({
            let begun = begun.clone();
            move || {
                begun.fetch_add(1, Ordering::SeqCst);
            }
        })
        .await;
        // Each asks and hangs up before the node has run.
        for ask in ["Sessions", "Machines", "Sessions"] {
            client_of(&room).say(&json!(ask));
        }
        let stays = client_of(&room);
        let read = on_a_thread(move || stays.patient(PATIENCE).ask(&json!("Sessions"))).await;
        assert!(read["Ok"]["Sessions"].is_array(), "{read}");
    });
    assert_eq!(
        begun.load(Ordering::SeqCst),
        1,
        "the one answer made is the one a reader is still there to hear"
    );
}

// The council on #1483: whether a hold still reads was asked before
// its answer was made, apart, and not again, so one made as its
// session said strict was sent all the same.
#[test]
fn an_answer_made_as_its_hold_says_strict_is_not_sent() {
    one_thread_apart().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room(dir.path(), Some("\"fence\""));
        // Said as the answer's line begins: after the hold was last
        // asked of, and before anything is sent.
        as_a_line_begins_apart({
            let held = room.held.clone();
            move || {
                crate::hold::say_fenced(&held, "5e551011", Kind::Strict).expect("strict is said");
            }
        })
        .await;
        let reader = client_of(&room);
        let read = on_a_thread(move || reader.patient(PATIENCE).ask(&json!("Sessions"))).await;
        assert!(
            read["Err"]
                .as_str()
                .is_some_and(|why| why.contains("runs in the strict fence")),
            "what was made is kept from a hold that has said strict since: {read}"
        );
    });
}

/// Whether `waits` is still waiting once it has been asked the once.
async fn waits_on<T>(waits: std::pin::Pin<&mut impl Future<Output = T>>) -> bool {
    let mut waits = waits;
    std::future::poll_fn(|context| Poll::Ready(waits.as_mut().poll(context).is_pending())).await
}

/// The node's two halves of a connection, and the reader's end of it.
fn connection() -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf, UnixStream) {
    let (ours, theirs) = UnixStream::pair().expect("a pair of sockets");
    let (reading, writing) = theirs.into_split();
    (BufReader::new(reading).lines(), writing, ours)
}

#[tokio::test]
async fn a_read_waits_for_a_turn_while_every_turn_is_out() {
    let turns = Semaphore::new(1);
    let out = turns.acquire().await.expect("the one turn");
    let (mut lines, writing, _reader) = connection();
    let mut next = Next::Unheard;
    let mut asked = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
    assert!(waits_on(asked.as_mut()).await, "no turn while it is out");
    drop(out);
    assert!(asked.await.is_some(), "its turn, once one is given back");
}

#[tokio::test]
async fn a_reader_that_hangs_up_waiting_for_a_turn_waits_no_more() {
    let turns = Semaphore::new(0);
    let (mut lines, writing, reader) = connection();
    let mut next = Next::Unheard;
    let mut asked = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
    assert!(waits_on(asked.as_mut()).await, "it waits while it is there");
    drop(reader);
    assert!(asked.await.is_none(), "and takes no turn once it is gone");
    assert_eq!(turns.available_permits(), 0, "none was there to take");
}

// The turns are the node's, one set for every connection: with three
// of the four out, the one left is out too as an answer's line begins.
#[test]
fn an_answer_made_apart_holds_one_of_the_nodes_turns_as_it_is_made() {
    let left = Arc::new(AtomicU32::new(u32::MAX));
    one_thread_apart().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room(dir.path(), Some("\"fence\""));
        as_a_line_begins_apart({
            let left = left.clone();
            move || {
                let free = u32::try_from(TURNS.available_permits()).unwrap_or(u32::MAX);
                left.store(free, Ordering::SeqCst);
            }
        })
        .await;
        let _out = TURNS.acquire_many(3).await.expect("three of the turns");
        let reader = client_of(&room);
        let read = on_a_thread(move || reader.patient(PATIENCE).ask(&json!("Machines"))).await;
        assert!(read["Ok"]["Machines"].is_array(), "{read}");
    });
    assert_eq!(left.load(Ordering::SeqCst), 0, "turns left as it was made");
}
