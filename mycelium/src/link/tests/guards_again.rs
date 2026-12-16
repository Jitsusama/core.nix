//! What a link another machine dialled keeps of the networks its
//! node guards. Such a link's end runs apart from its node and
//! outlives a start of it, and a node started again may guard other
//! networks than the one that went: the end asks again each time a
//! node answers its asking, and at each keep of its link while its
//! last ask read no answer, and judges what it next hears by the
//! last answer it read.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::node_away::{Took, goes, node_that};
use super::*;

mod held;
mod held_lines;
mod taken;
mod told;

/// Has `starting`, a dialled end's, keep of what its node guards
/// what `ask` reads, put as the end is made and each time the end
/// asks again.
fn asks_by(starting: &mut Starting, ask: impl Fn() -> Guarded + Send + Sync + 'static) {
    starting.guarded = crate::guarded::Kept::asking(ask(), ask);
}

/// Whether the end started with a copy of `starting` comes to keep
/// `networks` as what its node guards, within [`PATIENCE`].
async fn keeps(starting: &Starting, networks: &[&str]) -> bool {
    keeps_within(starting, networks, PATIENCE).await
}

/// As [`keeps`], within `most` of the link's clock.
async fn keeps_within(starting: &Starting, networks: &[&str], most: Duration) -> bool {
    let kept = (starting.guarded).until(|guarded| guarded.said() == networks);
    tokio::time::timeout(most, kept).await.is_ok()
}

/// The networks the end started with a copy of `starting` judges a
/// machine by now.
fn judges_by(starting: &Starting) -> Vec<String> {
    starting.guarded.now().said().to_vec()
}

/// Has the end started with a copy of `starting` do what its link
/// does of this at each keep.
fn keeps_once(starting: &Starting) {
    starting.guarded.asks_where_unanswered();
}

/// Whether an ask of the end started with a copy of `starting` is
/// on its way.
fn asks_now(starting: &Starting) -> bool {
    starting.guarded.asks_now()
}

/// Waits until no ask of the end started with a copy of `starting`
/// is on its way and what the last read is kept.
async fn asks_no_more(starting: &Starting) {
    starting.guarded.idle().await;
}

/// Has the end started with a copy of `starting` ask its node again,
/// as it does each time a node answers its asking.
async fn asks_again(starting: &Starting) {
    starting.guarded.ask_again().await;
}

/// Waits for a node of these tests to take a link's asks, as `took`
/// tells it.
async fn takes(took: &mut Took) {
    let taken = tokio::time::timeout(PATIENCE, took.recv()).await;
    assert_eq!(taken, Ok(Some(())), "the node takes the link's asks");
}

/// Whether `asks` comes to count `so_many` asks read, within
/// [`PATIENCE`].
async fn read(asks: &watch::Sender<usize>, so_many: usize) -> bool {
    let mut asks = asks.subscribe();
    let read = asks.wait_for(|read| *read >= so_many);
    tokio::time::timeout(PATIENCE, read).await.is_ok()
}

/// Whether an ask of these tests comes to stand at its gate, as
/// `stands` tells it, within [`PATIENCE`].
async fn at_its_gate(stands: &watch::Sender<bool>) -> bool {
    let mut stands = stands.subscribe();
    let there = stands.wait_for(|there| *there);
    tokio::time::timeout(PATIENCE, there).await.is_ok()
}

/// A declaration of a machine that always reaches `network`, costs
/// nothing and never leaves: a worker only to an end whose node
/// guards that network.
fn reaches(network: &str) -> crate::declared::Declared {
    serde_json::from_value(json!({
        "reach": [network], "outlives": [], "costs_money": false, "taints": []
    }))
    .expect("a declaration")
}

/// Skiff's end of a link tern dialled, run apart from skiff's node
/// as `starting` says and sharing `home`'s quests: what tern reads
/// of it, and where tern writes to it, once tern has greeted it.
async fn dialled_by_tern(home: Places, starting: Starting) -> (FarLines, WriteHalf<DuplexStream>) {
    let (lines, far, _ended) = dialled_by_tern_until(home, starting).await;
    (lines, far)
}

/// A stand-in for skiff's node, for as long as it is held.
type Node = tokio::task::JoinHandle<()>;

/// How an end these tests run comes to end.
type Ended = tokio::task::JoinHandle<io::Result<Ending>>;

/// As [`dialled_by_tern`], with how skiff's end comes to end.
async fn dialled_by_tern_until(
    home: Places,
    starting: Starting,
) -> (FarLines, WriteHalf<DuplexStream>, Ended) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let ended = tokio::spawn(async move {
        let end = connection(reading, writing);
        let store = Memory::default();
        run(store, &realm("skiff"), end, Some(home), Some(starting)).await
    });
    let (far_reading, mut far) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far, &[Frame::Hello(realm("tern").hello()), have]).await;
    (BufReader::new(far_reading).lines(), far, ended)
}

/// A node at `socket` that says skiff's machine, declaring what
/// `declared` holds, to whoever asks what it measures its machine
/// to be, and refuses all else.
fn node_saying_skiff(socket: &std::path::Path, declared: Option<Value>) -> Node {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    tokio::spawn(async move {
        while let Ok((asker, _)) = listener.accept().await {
            let (reading, mut writing) = asker.into_split();
            let asked = BufReader::new(reading).lines().next_line().await;
            let asked = asked.ok().flatten().unwrap_or_default();
            let reply: Reply = match serde_json::from_str(&asked) {
                Ok(crate::wire::Request::Machine) => {
                    let mut skiff = facts::measure("skiff", &facts::Sources::nowhere());
                    let declared = declared.clone().map(serde_json::from_value);
                    skiff.declared = declared.map(|said| said.expect("a declaration"));
                    Ok(Response::Machine(Box::new(skiff)))
                }
                _ => Err(format!("not a request this node answers: {asked}")),
            };
            let mut said = serde_json::to_vec(&reply).expect("a reply");
            said.push(b'\n');
            let _ = writing.write_all(&said).await;
        }
    })
}

/// What an ask of an end of these tests reads of the networks its
/// node guards: no answer until `answers` is set, then that it
/// guards none.
fn guards_none_once(answers: &Arc<AtomicBool>) -> impl Fn() -> Guarded + Send + Sync + 'static {
    let answers = Arc::clone(answers);
    move || {
        if answers.load(Ordering::SeqCst) {
            Guarded::of(&[])
        } else {
            Guarded::of_no_node()
        }
    }
}

/// Skiff's end of a link tern dialled, on `store`, behind a node
/// that says skiff's machine declares what `declared` holds and
/// gives the end no answer of what it guards until `answers` is
/// set: what tern reads of it and where tern writes to it, tern
/// having greeted it, and what started the end, to have it ask.
async fn skiff_unanswered(
    dir: &std::path::Path,
    store: Memory,
    declared: Value,
    answers: &Arc<AtomicBool>,
) -> (FarLines, WriteHalf<DuplexStream>, Starting) {
    skiff_unanswered_judging(realm("skiff"), dir, store, declared, answers).await
}

/// As [`skiff_unanswered`], where skiff's end judges tern by
/// `membership`.
async fn skiff_unanswered_judging(
    membership: impl Membership + 'static,
    dir: &std::path::Path,
    store: Memory,
    declared: Value,
    answers: &Arc<AtomicBool>,
) -> (FarLines, WriteHalf<DuplexStream>, Starting) {
    let starting = skiff_starting(dir, declared, answers);
    skiff_dialled(membership, dir, store, starting).await
}

/// What starts skiff's end of [`skiff_unanswered`], behind its node.
fn skiff_starting(dir: &std::path::Path, declared: Value, answers: &Arc<AtomicBool>) -> Starting {
    let socket = dir.join("node.sock");
    std::mem::forget(node_saying_skiff(&socket, Some(declared)));
    let mut starting = dialled_starting(dir, socket);
    asks_by(&mut starting, guards_none_once(answers));
    starting
}

/// As [`skiff_unanswered`], where skiff's end is told its machine's
/// health by what is given last, as a node's own link is, so the
/// end says its machine anew the moment that health moves, which it
/// does besides only at a keep, a minute on.
async fn skiff_unanswered_watched(
    dir: &std::path::Path,
    store: Memory,
    declared: Value,
    answers: &Arc<AtomicBool>,
) -> (
    FarLines,
    WriteHalf<DuplexStream>,
    Starting,
    own_health::Slot,
) {
    let health = own_health::Slot::new(None);
    let mut starting = skiff_starting(dir, declared, answers);
    starting.health = Some(health.subscribe());
    let (lines, far, starting) = skiff_dialled(realm("skiff"), dir, store, starting).await;
    (lines, far, starting, health)
}

/// Skiff's end of a link tern dialled, on `store`, judging tern by
/// `membership` and started by `starting`: what tern reads of it
/// and where tern writes to it, tern having greeted it, and what
/// started the end.
async fn skiff_dialled(
    membership: impl Membership + 'static,
    dir: &std::path::Path,
    store: Memory,
    starting: Starting,
) -> (FarLines, WriteHalf<DuplexStream>, Starting) {
    let opens = opening("tern");
    let (lines, far, starting, _ended) =
        skiff_dialled_until(membership, dir, store, (starting, &opens)).await;
    (lines, far, starting)
}

/// As [`skiff_dialled`], tern greeting it with `opens`, and with how
/// skiff's end comes to end.
async fn skiff_dialled_until(
    membership: impl Membership + 'static,
    dir: &std::path::Path,
    store: Memory,
    (starting, opens): (Starting, &[Frame]),
) -> (FarLines, WriteHalf<DuplexStream>, Starting, Ended) {
    let (home, started) = (top_and_child(dir, None), starting.clone());
    let (near, far) = tokio::io::duplex(1 << 20);
    let (reading, writing) = tokio::io::split(near);
    let ended = tokio::spawn(async move {
        let end = connection(reading, writing);
        run(store, &membership, end, Some(home), Some(started)).await
    });
    let (far_reading, mut far) = tokio::io::split(far);
    says(&mut far, opens).await;
    (BufReader::new(far_reading).lines(), far, starting, ended)
}

/// Has the end started with a copy of `starting` keep its link
/// until an ask of its has read its node's answer.
async fn keeps_until_answered(starting: &Starting) {
    let answered = async {
        while !starting.guarded.now().answered() {
            keeps_once(starting);
            asks_no_more(starting).await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, answered).await.is_ok(),
        "an ask of the end's reads its node's answer"
    );
}

/// Waits until this thread's log holds a line with `words`. Nothing
/// tells of a line said, so it looks again every few milliseconds
/// until one is, or gives up.
async fn until_said(words: &str) {
    let said = async {
        while crate::lines::said_holding(words).is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, said).await.is_ok(),
        "the log didn't come to say {words:?} within {PATIENCE:?}: {:?}",
        crate::lines::said()
    );
}

/// Tern's machine, saying that it always reaches cove.
fn tern_reaching_cove() -> Frame {
    let mut tern = tern_undeclared();
    tern.declared = Some(reaches("cove"));
    Frame::Machine(Box::new(tern))
}

/// A steer tern sends, numbered 2, which an end that takes tern for
/// no machine of the person's refuses: what is heard up to its
/// answer is all the end said of what tern said before it.
fn a_steer() -> Frame {
    a_workers_frames(TOP, "none").remove(7)
}

/// Whether `frame` answers [`a_steer`].
fn answers_the_steer(frame: &Frame) -> bool {
    matches!(frame, Frame::Started { ask: 2, .. })
}

// Our council 000009 and a lead's row of 12 December 2026: a dialled
// end asked its node once as it started and kept what it read for
// its life, so a node started again to guard another network left
// every end that stood judging by the old ones, with nothing to
// show which. The end is asked for here as a link makes it, with a
// node that takes its asks, goes, and comes back guarding one
// network more. Each ask counts as read once it has read what the
// node guards, so the node's word changes only after the ask before
// it has read.
#[tokio::test]
async fn a_dialled_end_asks_what_its_node_guards_again_each_time_a_node_answers_its_asking() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let guards = Arc::new(Mutex::new(vec!["moorage"]));
    let asks = Arc::new(watch::Sender::new(0));
    let (node, _relayed, mut took) = node_that(&socket, true, true);
    let mut starting = dialled_starting(dir.path(), socket.clone());
    let (said, asked) = (Arc::clone(&guards), Arc::clone(&asks));
    asks_by(&mut starting, move || {
        let read = Guarded::of(&said.lock().expect("what the node guards"));
        asked.send_modify(|asks| *asks += 1);
        read
    });
    let (_handing, handed) = asks::biddings::for_node();
    let (_saying, twice) = watch::channel(Vec::new());

    let _asking = asked_of(Some(&starting), ("skiff", false), (handed, twice)).await;
    takes(&mut took).await;
    assert!(
        read(&asks, 2).await,
        "asked as it was made, and again as a node first answered its asking"
    );
    goes(node, &socket).await;
    *guards.lock().expect("what the node guards") = vec!["moorage", "cove"];
    let (_node, _relayed, mut took) = node_that(&socket, true, true);
    takes(&mut took).await;

    assert!(
        read(&asks, 3).await,
        "asked once more as a node answered its asking anew"
    );
    assert!(
        keeps(&starting, &["moorage", "cove"]).await,
        "what the node that came back guards, read once that node answered the end's asking"
    );
    assert_eq!(judges_by(&starting), ["moorage", "cove"], "and judged by");
    assert_eq!(
        *asks.borrow(),
        3,
        "one ask for each answer, and none beside"
    );
}

// Our council 000009: a node too busy to answer inside the ask's
// time left its end judging by no answer for as long as the end
// stood. An end whose last ask read no answer asks once more at
// each keep of its link, apart from the keep: here the first keep's
// ask reads none too, and the next keep asks again. A keep that
// finds an ask still on its way joins none to it, and one that
// finds the last ask answered asks nothing. The third ask is held
// at a gate until two keeps have gone by.
#[tokio::test]
async fn a_dialled_end_whose_ask_read_no_answer_asks_once_more_at_each_keep_until_one_comes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
    let asks = Arc::new(AtomicUsize::new(0));
    let asked = Arc::clone(&asks);
    let stands = Arc::new(watch::Sender::new(false));
    let standing = Arc::clone(&stands);
    let (let_by, gate) = std::sync::mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    asks_by(&mut starting, move || {
        if asked.fetch_add(1, Ordering::SeqCst) < 2 {
            return Guarded::of_no_node();
        }
        standing.send_replace(true);
        let _ = gate.lock().expect("the gate").recv();
        Guarded::of(&["moorage"])
    });

    keeps_once(&starting);
    assert!(asks_now(&starting), "the first keep puts an ask");
    asks_no_more(&starting).await;
    assert_eq!(
        asks.load(Ordering::SeqCst),
        2,
        "as it was made and at the first keep, each reading none"
    );
    keeps_once(&starting);
    assert!(
        asks_now(&starting),
        "the next keep asks again, the last ask having read none"
    );
    assert!(at_its_gate(&stands).await, "and that ask is on its way");
    keeps_once(&starting);
    let _ = let_by.send(());
    drop(let_by);

    assert!(
        keeps(&starting, &["moorage"]).await,
        "what the ask of the second keep read is kept"
    );
    asks_no_more(&starting).await;
    keeps_once(&starting);
    assert!(
        !asks_now(&starting),
        "a keep that finds the last ask answered puts none"
    );
    assert_eq!(
        asks.load(Ordering::SeqCst),
        3,
        "as it was made and at two keeps: none beside the ask on its way, none once answered"
    );
}

// Our council 000014: an ask that read none took the place of an
// answer the end held, so one missed answer as a node started had
// the end judge by no network its node named, the open way, until a
// keep's ask landed. An ask that reads none leaves the last answer
// standing, and the end asks again at its next keep all the same.
#[tokio::test]
async fn a_dialled_end_whose_ask_reads_none_keeps_the_answer_it_held_and_asks_at_the_next_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
    let answers = Arc::new(AtomicBool::new(true));
    let answering = Arc::clone(&answers);
    let asks = Arc::new(AtomicUsize::new(0));
    let asked = Arc::clone(&asks);
    asks_by(&mut starting, move || {
        asked.fetch_add(1, Ordering::SeqCst);
        if answering.load(Ordering::SeqCst) {
            Guarded::of(&["moorage"])
        } else {
            Guarded::of_no_node()
        }
    });

    keeps_once(&starting);
    assert!(
        !asks_now(&starting),
        "an end whose last ask was answered asks nothing at a keep"
    );
    answers.store(false, Ordering::SeqCst);
    asks_again(&starting).await;

    assert_eq!(
        judges_by(&starting),
        ["moorage"],
        "the answer it held stands where an ask after reads none"
    );
    keeps_once(&starting);
    assert!(
        asks_now(&starting),
        "and its next keep asks again, though an answer is held"
    );
    asks_no_more(&starting).await;
    assert_eq!(
        asks.load(Ordering::SeqCst),
        3,
        "asked as it was made, as it was asked again, and at that keep"
    );
}

// Our councils 000012 and 000014: an end that read no answer said
// nothing, so nothing in a log showed that a link judged by a word
// its node hadn't just said, nor for how long. The end says one
// line as an ask reads none where the one before read an answer,
// or as it starts, with what it judges by until one comes, and one
// line as an answer comes; an ask that reads as the one before did
// says none.
#[tokio::test]
async fn a_dialled_end_says_when_an_ask_reads_no_answer_and_when_one_comes() {
    let none = "this link's end read no answer from its node of the networks it guards, so it \
                asks again at each keep of the link until one comes, and until then it";
    let unread = format!(
        "{none} holds every machine that says a reach to a worker's rules, and gives a \
         worker's standing by its reach only to one that reaches the network the source \
         names"
    );
    let stale = format!("{none} judges by the answer it last read");
    let one = "this link's end now holds its node's answer of the networks it guards";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
    let answers = Arc::new(AtomicBool::new(false));
    let answering = Arc::clone(&answers);
    let before = crate::lines::said().len();
    asks_by(&mut starting, move || {
        if answering.load(Ordering::SeqCst) {
            Guarded::of(&["moorage"])
        } else {
            Guarded::of_no_node()
        }
    });

    asks_again(&starting).await;
    answers.store(true, Ordering::SeqCst);
    asks_again(&starting).await;
    asks_again(&starting).await;
    answers.store(false, Ordering::SeqCst);
    asks_again(&starting).await;
    asks_again(&starting).await;
    answers.store(true, Ordering::SeqCst);
    keeps_once(&starting);
    asks_no_more(&starting).await;

    let lines = crate::lines::said();
    let said: Vec<&str> = (lines[before..].iter())
        .map(String::as_str)
        .filter(|line| line.contains("of the networks it guards"))
        .collect();
    assert_eq!(
        said,
        [unread.as_str(), one, stale.as_str(), one],
        "no answer as it starts, and none said for a second; an answer, and none said for a \
         second; no answer after one, and none said for a second; and the answer a keep's ask \
         read"
    );
}

// Our council 000014: no case ran an end, so an end that judged by
// the word it started with for its life passed every case here.
// Skiff's end hears tern declare that it always reaches cove: a
// machine of the person's own while skiff's node guards nothing, so
// tern is sent the parent of the quest it shares; once the node
// guards cove and the end has asked again, what tern next says of
// itself is judged a worker's, and it is sent nothing of the parent.
#[tokio::test]
async fn a_dialled_end_judges_the_machine_it_next_hears_by_what_its_node_answered_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let guards = Arc::new(Mutex::new(Vec::new()));
    let mut starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
    let said = Arc::clone(&guards);
    asks_by(&mut starting, move || {
        Guarded::of(&said.lock().expect("what the node guards"))
    });
    let home = top_and_child(dir.path(), None);
    let (mut lines, mut far) = dialled_by_tern(home, starting.clone()).await;
    let mut tern = tern_undeclared();
    tern.declared = Some(reaches("cove"));
    let says_itself = Frame::Machine(Box::new(tern));

    says(&mut far, std::slice::from_ref(&says_itself)).await;
    says(&mut far, &[want_readme(CHILD), want_readme(TOP)]).await;
    heard_until(&mut lines, |frame| carries_of(frame, TOP)).await;
    *guards.lock().expect("what the node guards") = vec!["cove"];
    asks_again(&starting).await;
    says(&mut far, &[says_itself]).await;
    says(&mut far, &[want_readme(TOP), want_readme(CHILD)]).await;

    let sent = heard_until(&mut lines, |frame| carries_of(frame, CHILD)).await;
    assert!(
        !sent.iter().any(|frame| carries_of(frame, TOP)),
        "tern reaches a network skiff's node now guards, so it is sent nothing of the \
         parent: {sent:?}"
    );
}

// Our council 000014: that a link's keep reaches the ask was held by
// the letters of the call alone. Skiff's end starts with no answer
// read, its node answering any ask after, and nothing asks but the
// link's own keep, a minute on the link's clock after it began: a
// clock that stands still but where every task waits, so two keeps'
// time on it is waited only as long as the keep's ask takes.
#[tokio::test(start_paused = true)]
async fn a_dialled_end_whose_ask_read_no_answer_asks_again_as_its_link_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
    let asks = AtomicUsize::new(0);
    asks_by(&mut starting, move || {
        if asks.fetch_add(1, Ordering::SeqCst) == 0 {
            Guarded::of_no_node()
        } else {
            Guarded::of(&["cove"])
        }
    });
    let home = top_and_child(dir.path(), None);
    let (_lines, _far) = dialled_by_tern(home, starting.clone()).await;

    assert!(
        keeps_within(&starting, &["cove"], 2 * KEEP_EVERY).await,
        "the link's keep asks once more, and what that reads is kept"
    );
}

// Our council 000014: an ask put as a node answered and a keep's ask
// could both be on their way, and what ended last was kept, so an
// older ask's read could take the place of a newer one's. An ask
// put while another is on its way waits for it: here a keep's ask
// is held at a gate, the end is asked again, and the later ask
// reads only once the gate has let the earlier by. That it reads
// nothing sooner is a thing that doesn't happen, so it is waited on
// a quarter second and no longer: a later ask that read at once
// would be seen inside it on any machine but one too busy to start
// a thread in that time, where this case passes and holds less.
#[tokio::test]
async fn a_dialled_end_asked_again_while_an_ask_is_on_its_way_asks_after_it_and_keeps_the_later() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
    let asks = Arc::new(AtomicUsize::new(0));
    let asked = Arc::clone(&asks);
    let stands = Arc::new(watch::Sender::new(false));
    let standing = Arc::clone(&stands);
    let reads = Arc::new(watch::Sender::new(false));
    let reading = Arc::clone(&reads);
    let (let_by, gate) = std::sync::mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    asks_by(&mut starting, move || {
        match asked.fetch_add(1, Ordering::SeqCst) {
            0 => Guarded::of_no_node(),
            1 => {
                standing.send_replace(true);
                let _ = gate.lock().expect("the gate").recv();
                Guarded::of(&["moorage"])
            }
            _ => {
                reading.send_replace(true);
                Guarded::of(&["cove"])
            }
        }
    });

    keeps_once(&starting);
    assert!(asks_now(&starting), "the keep puts an ask");
    assert!(at_its_gate(&stands).await, "which is on its way");
    let again = starting.clone();
    let later = tokio::spawn(async move { asks_again(&again).await });
    let mut sooner = reads.subscribe();
    let sooner = sooner.wait_for(|reads| *reads);
    let sooner = tokio::time::timeout(Duration::from_millis(250), sooner).await;
    assert!(
        sooner.is_err(),
        "the ask put after reads nothing while the keep's is on its way"
    );
    let _ = let_by.send(());
    drop(let_by);
    assert!(later.await.is_ok(), "the later ask ends");
    asks_no_more(&starting).await;

    assert_eq!(
        judges_by(&starting),
        ["cove"],
        "what the later ask read is kept, and not what the earlier read after it was put"
    );
    assert_eq!(asks.load(Ordering::SeqCst), 3, "one ask each, none beside");
}

// Our council 000015: the end asks again at each answer of a node,
// one that refuses the end's asking among them, since a refusal
// tells no start of the node from the one before; no case ran a
// node that refuses. Here one refuses, and refuses again when the
// link asks it again a second on.
#[tokio::test]
async fn a_dialled_end_asks_what_its_node_guards_each_time_a_node_refuses_its_asking() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let asks = Arc::new(watch::Sender::new(0));
    let (_node, _relayed, _took) = node_that(&socket, false, true);
    let mut starting = dialled_starting(dir.path(), socket.clone());
    let asked = Arc::clone(&asks);
    asks_by(&mut starting, move || {
        asked.send_modify(|asks| *asks += 1);
        Guarded::of(&["moorage"])
    });
    let (_handing, handed) = asks::biddings::for_node();
    let (_saying, twice) = watch::channel(Vec::new());

    let _asking = asked_of(Some(&starting), ("skiff", false), (handed, twice)).await;

    assert!(
        read(&asks, 2).await,
        "asked as it was made, and again as a node answered its asking with a refusal"
    );
    assert!(
        read(&asks, 3).await,
        "and once more as the node refused the asking put again"
    );
}
