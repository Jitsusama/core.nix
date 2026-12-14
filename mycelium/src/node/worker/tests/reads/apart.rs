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
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, Interest, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::Semaphore;

use super::super::super::reads::{Next, STRICT_ENDS, TURNS, turn};
use super::{client_of, worker_machine};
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
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let reader = client_of(&machine);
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
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&machine);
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
    let machine = worker_machine(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&machine);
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
        let machine = worker_machine(dir.path(), Some("\"fence\""));
        as_a_line_begins_apart({
            let begun = begun.clone();
            move || {
                begun.fetch_add(1, Ordering::SeqCst);
            }
        })
        .await;
        // Each asks and hangs up before the node has run, by ending its
        // socket both ways, which the node meets at once on Linux, where
        // this was counted. A close alone is met only once every copy of
        // the socket is shut, and a process another case starts holds
        // one from its fork to its exec: with eight threads starting
        // processes beside it, 69 of 300 runs of this case had a second
        // answer begun, and none of 300 so (7 December).
        for ask in ["Sessions", "Machines", "Sessions"] {
            let mut gone = client_of(&machine);
            gone.say(&json!(ask));
            gone.writing
                .shutdown(std::net::Shutdown::Both)
                .expect("it hangs up");
        }
        let stays = client_of(&machine);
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
        let machine = worker_machine(dir.path(), Some("\"fence\""));
        // Said as the answer's line begins: after the hold was last
        // asked of, and before anything is sent.
        as_a_line_begins_apart({
            let held = machine.held.clone();
            move || {
                crate::hold::say_fenced(&held, "5e551011", Kind::Strict).expect("strict is said");
            }
        })
        .await;
        let reader = client_of(&machine);
        let (read, hung_up) = on_a_thread(move || {
            let mut reader = reader.patient(PATIENCE);
            (reader.ask(&json!("Sessions")), reader.hung_up())
        })
        .await;
        // Our council 000141: the words the judgement at the door says
        // too would not tell this from a hold strict before it asked.
        assert!(
            read["Err"]
                .as_str()
                .is_some_and(|why| why.contains("has said since this connection opened")),
            "what was made is kept from a hold that has said strict since: {read}"
        );
        // `far::a_strict_hold_refused_a_quest_is_told_whom_to_say_what_its_work_needs`
        // holds these words whole, so the constant stands for them here.
        assert!(
            read["Err"]
                .as_str()
                .is_some_and(|why| why.ends_with(STRICT_ENDS)),
            "ending on what its session can do, as a strict hold's refusal at the door \
             does: {read}"
        );
        assert!(hung_up, "and nothing made follows the refusal");
    });
}

// HBZALA's reading of #1691 (969590f5, 8 December): the latest
// messages joined what a hold reads at this door, a stranger's text
// among them, so the cut-off that keeps an answer made as its hold
// said strict is held for them too.
#[test]
fn the_messages_made_as_their_hold_says_strict_are_not_sent() {
    one_thread_apart().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), Some("\"fence\""));
        let now = jiff::Timestamp::now();
        let id = format!("{}-KESTRL-1-00000001", now.as_millisecond());
        let sent = json!({
            "v": 1, "id": id, "at": now.to_string(), "from": "KESTRL",
            "to": ["@OTHER1"], "intent": "question", "text": "which build is yours?",
            "pid": 1,
        });
        machine.store.send_here(&id, sent);
        machine.read_message(&id);
        // Said as the answer's line begins: after the hold was last
        // asked of, and before anything is sent.
        as_a_line_begins_apart({
            let held = machine.held.clone();
            move || {
                crate::hold::say_fenced(&held, "5e551011", Kind::Strict).expect("strict is said");
            }
        })
        .await;
        let reader = client_of(&machine);
        let (read, hung_up) = on_a_thread(move || {
            let mut reader = reader.patient(PATIENCE);
            let latest = json!({"Messages": {"groups": ">", "limit": 20}});
            (reader.ask(&latest), reader.hung_up())
        })
        .await;
        assert!(
            read["Err"]
                .as_str()
                .is_some_and(|why| why.contains("has said since this connection opened")),
            "the cut-off, and no message, reaches a hold that has said strict since: {read}"
        );
        assert!(
            !read.to_string().contains("which build is yours?"),
            "nothing a stranger wrote is in what it was sent: {read}"
        );
        assert!(hung_up, "and nothing made follows the refusal");
    });
}

/// Whether `waits` is still waiting once it has been asked the once.
async fn waits_on<T>(waits: std::pin::Pin<&mut impl Future<Output = T>>) -> bool {
    let mut waits = waits;
    std::future::poll_fn(|context| Poll::Ready(waits.as_mut().poll(context).is_pending())).await
}

/// What `waits` comes to; a case fails where it still waits once its
/// patience is out, rather than hanging for good.
async fn in_time<T>(waits: impl Future<Output = T>) -> T {
    tokio::time::timeout(PATIENCE, waits)
        .await
        .expect("it ends within a case's patience")
}

/// Has `reader` send `line`, or end its sending where there is none,
/// and waits until that has reached the node's end, which `writing` is
/// the other half of: so the next ask of what waits there hears it.
async fn sent(reader: &mut UnixStream, line: Option<&[u8]>, writing: &OwnedWriteHalf) {
    match line {
        Some(line) => reader.write_all(line).await.expect("its line is sent"),
        None => reader.shutdown().await.expect("its sending ends"),
    }
    in_time(writing.ready(Interest::READABLE))
        .await
        .expect("the node's end hears of it");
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
    // Our council 000141: waited for without bound, a hang-up taken
    // for a sending ended showed as a case that never ends.
    assert!(
        in_time(asked).await.is_none(),
        "and takes no turn once it is gone"
    );
}

// Our council 000144: a reader keeps the one place it waits in, so a
// turn may be given to that place as its reader is found gone, and
// nothing asked that such a turn goes back.
#[tokio::test]
async fn a_turn_given_to_a_reader_found_gone_goes_back_to_the_turns() {
    let turns = Semaphore::new(0);
    let (mut lines, writing, reader) = connection();
    let mut next = Next::Unheard;
    {
        let mut asked = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
        assert!(waits_on(asked.as_mut()).await, "it waits while it is there");
        turns.add_permits(1);
        drop(reader);
        in_time(writing.ready(Interest::READABLE))
            .await
            .expect("the node's end hears of it");
        assert!(in_time(asked).await.is_none(), "gone, it takes none");
    }
    assert_eq!(
        turns.available_permits(),
        1,
        "and the turn its place was given is free for the next"
    );
}

// Our council 000141: nothing asked what a reader sends once its ask
// already waits a turn, which is heard at an edge of its own and not
// with the ask.
#[tokio::test]
async fn what_a_reader_sends_as_its_ask_waits_is_kept_until_its_turn() {
    let builders: &[u8] = b"\"Builders\"\n";
    let kept = [
        (Some(builders), Next::Asked("\"Builders\"".to_owned())),
        (None, Next::Ended),
    ];
    for (line, kept) in kept {
        let turns = Semaphore::new(0);
        let (mut lines, writing, mut reader) = connection();
        let mut next = Next::Unheard;
        {
            let mut asked = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
            assert!(
                waits_on(asked.as_mut()).await,
                "it waits while none is free"
            );
            sent(&mut reader, line, &writing).await;
            assert!(
                waits_on(asked.as_mut()).await,
                "heard, it waits on: {kept:?}"
            );
            turns.add_permits(1);
            assert!(in_time(asked).await.is_some(), "its turn: {kept:?}");
        }
        assert_eq!(next, kept, "what it sent is kept for after its answer");
    }
}

// Our council 000141: the place a reader waited in was given up as
// anything of its was heard, and a new one taken behind every reader
// that came after it, for doing what a reader may.
#[tokio::test]
async fn a_reader_heard_as_its_ask_waits_keeps_its_place_among_those_waiting() {
    let builders: &[u8] = b"\"Builders\"\n";
    for line in [Some(builders), None] {
        let turns = Semaphore::new(0);
        let (mut lines, writing, mut reader) = connection();
        let (mut after, later_writing, _later) = connection();
        let (mut next, mut later_next) = (Next::Unheard, Next::Unheard);
        let mut first = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
        let mut second = std::pin::pin!(turn(&turns, &mut after, &later_writing, &mut later_next));
        assert!(waits_on(first.as_mut()).await, "the first waits");
        assert!(waits_on(second.as_mut()).await, "and one behind it");
        sent(&mut reader, line, &writing).await;
        assert!(waits_on(first.as_mut()).await, "heard, it waits on");
        turns.add_permits(1);
        assert!(
            !waits_on(first.as_mut()).await,
            "the turn given back is its own, which waited longest, having sent {line:?}"
        );
    }
}

// Our council 000141: a line that is no text, heard as an ask waited,
// read as its reader having hung up, so the ask in hand lost the
// answer it had when that line came a moment later.
#[tokio::test]
async fn a_line_that_is_no_text_heard_as_an_ask_waits_costs_it_no_turn() {
    let turns = Semaphore::new(0);
    let (mut lines, writing, mut reader) = connection();
    let mut next = Next::Unheard;
    {
        let mut asked = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
        assert!(
            waits_on(asked.as_mut()).await,
            "it waits while none is free"
        );
        sent(&mut reader, Some(b"\xff\n"), &writing).await;
        turns.add_permits(1);
        assert!(
            in_time(asked).await.is_some(),
            "its reader is still there, so the ask in hand keeps its turn"
        );
    }
    assert_eq!(next, Next::Ended, "and nothing more of its is heard");
}

// Our council 000144: a line that is no text was taken for its
// reader being still there, unasked, so one that left such bytes and
// hung up kept its place and had an answer made for nobody.
#[tokio::test]
async fn a_reader_gone_leaving_what_is_no_text_waits_no_more() {
    let left: [&[u8]; 2] = [b"\xff", b"\xff\n"];
    for left in left {
        let turns = Semaphore::new(0);
        let (mut lines, writing, mut reader) = connection();
        let mut next = Next::Unheard;
        let mut asked = std::pin::pin!(turn(&turns, &mut lines, &writing, &mut next));
        assert!(waits_on(asked.as_mut()).await, "it waits while it is there");
        reader.write_all(left).await.expect("its bytes are sent");
        // Gone by ending its socket both ways, as the readers gone
        // before their answer are: closed alone, 22 of 300 runs of the
        // line that ends had it taken for one still there and waited
        // on for good, with eight threads starting processes beside,
        // and none of 300 so (our council 000150, 7 December).
        reader
            .into_std()
            .expect("its socket")
            .shutdown(std::net::Shutdown::Both)
            .expect("it hangs up");
        assert!(
            in_time(asked).await.is_none(),
            "and takes no turn once it is gone, having left {left:?}"
        );
    }
}

// The turns are the node's, one set for every connection: with three
// of the four out, the one left is out too as an answer's line begins.
#[test]
fn an_answer_made_apart_holds_one_of_the_nodes_turns_as_it_is_made() {
    let left = Arc::new(AtomicU32::new(u32::MAX));
    one_thread_apart().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), Some("\"fence\""));
        as_a_line_begins_apart({
            let left = left.clone();
            move || {
                let free = u32::try_from(TURNS.available_permits()).unwrap_or(u32::MAX);
                left.store(free, Ordering::SeqCst);
            }
        })
        .await;
        let _out = TURNS.acquire_many(3).await.expect("three of the turns");
        let reader = client_of(&machine);
        let read = on_a_thread(move || reader.patient(PATIENCE).ask(&json!("Machines"))).await;
        assert!(read["Ok"]["Machines"].is_array(), "{read}");
    });
    assert_eq!(left.load(Ordering::SeqCst), 0, "turns left as it was made");
}
