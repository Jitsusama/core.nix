//! The moves a machine holds, asked over its link: what skiff's end
//! does with the ask of tern, a worker it made.
//!
//! `mycelium timings --moves` printed nothing on a worker machine,
//! whose sessions' account holds none of what it reads, and nothing
//! carried an ask for them to the machine that holds every
//! machine's. These tests say the ask by its words, as a build from
//! before it would hear them, and hold the answering end to this:
//! it hands the ask to its own node, naming the machine that asks,
//! only for a worker its machine dialled, only over a link
//! something proved, only for hours an ask may name, and one ask at
//! a time over a link, let go where its node says nothing in the
//! thirty seconds its asker waits; and what its node answers goes
//! back only where it is an answer of moves that fits a line.

use super::super::*;
use super::sessions_here::{node_answering, node_answering_once_told};

/// How tern's link came in to skiff: as a worker skiff dialled or as
/// a machine beside it, and whether a key proved it.
#[derive(Debug, Clone, Copy)]
struct Came {
    worker: bool,
    proved: bool,
}

/// A worker skiff dialled, over a link its key proved.
const ITS_WORKER: Came = Came {
    worker: true,
    proved: true,
};

/// What a node answers of the moves it holds: a line of them all
/// and a line a move.
fn two_moves() -> Value {
    json!({"Ok": {"Moves": {
        "by": "skiff",
        "line": "moves hours=24 n=2 software=1 whole=2",
        "moves": ["clock kind=move session=01b2 from=skiff to=tern",
                  "clock kind=move session=7f3a from=tern to=skiff"],
    }}})
}

/// The line that asks, as the ask numbered `ask`, of the moves the
/// other end's machine holds over the last `hours`.
fn asking(ask: u64, hours: u32) -> String {
    format!("{}\n", json!({"Moves": {"ask": ask, "hours": hours}}))
}

/// What the end hands its node for tern's ask of `hours`.
fn handed(hours: u32) -> Value {
    json!({"MovesFor": {"hours": hours, "from": "tern"}})
}

/// Skiff, keeping what it keeps in `kept`, its link opened by tern
/// as `came` says and its node asked as `starting` says, if it runs
/// beside one: what skiff's end says, and where it is told.
async fn skiff_opened_by_tern(
    came: Came,
    kept: &std::path::Path,
    starting: Option<Starting>,
) -> (FarLines, WriteHalf<DuplexStream>) {
    let here = places_in(kept);
    std::fs::create_dir_all(&here.state).expect("its state");
    let (near, far) = tokio::io::duplex(1 << 18);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let end = Connection {
            worker: came.worker,
            ..connection(reading, writing)
        };
        let (store, here) = (Memory::default(), Some(here));
        if came.proved {
            run(store, &keyed(realm("skiff"), "tern"), end, here, starting).await
        } else {
            run(store, &realm("skiff"), end, here, starting).await
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &tern_opens_taking(true)).await;
    (BufReader::new(far_reading).lines(), far_writing)
}

/// What skiff answers each ask of `asks` that tern, come in as
/// `came` says, makes by the lines `asked`, as JSON, and what its
/// node, which answers `answer`, was asked for them.
async fn moves_asked_of_skiff(
    came: Came,
    asked: &str,
    asks: &[u64],
    answer: &Value,
) -> (Vec<Value>, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starting = steering(dir.path());
    let mut node = node_answering(&starting.node, answer);
    let (mut lines, mut far) = skiff_opened_by_tern(came, dir.path(), Some(starting)).await;
    far.write_all(asked.as_bytes()).await.expect("it asks");
    let mut answers = started_for(&mut lines, asks).await;
    let answers = asks
        .iter()
        .map(|ask| answers.remove(ask).expect("answered"))
        .map(|reply| serde_json::to_value(reply).expect("a reply is JSON"))
        .collect();
    // Each ask is answered only once its node answered or its end
    // refused it, so all the node was asked is heard by now.
    let node_asked = std::iter::from_fn(|| node.try_recv().ok()).collect();
    (answers, node_asked)
}

/// What skiff's log says of tern's asks refused for `why`, since it
/// held `before` lines: one line for the two, where it says it once
/// a reason.
fn logged_once(before: usize, why: &str) -> Vec<String> {
    let line = format!(
        "tern asked of the moves this machine holds, refused: {why}; said once a reason \
         while this link stands"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|said| said.contains(why)).collect();
    assert_eq!(said, [line], "its log says who was refused, and why, once");
    said
}

// The machine that made the workers holds every machine's lines of a
// move, and a worker's sessions hold none. So a worker's node asks
// it over their link, and the end hands the ask to its own node,
// naming the worker, since that node says them only to a machine
// its book says it made: what it answers goes back as it answered.
#[tokio::test]
async fn an_ask_of_the_moves_a_machine_holds_is_handed_to_its_node_naming_the_worker() {
    let said = two_moves();
    let (answers, asked) = moves_asked_of_skiff(ITS_WORKER, &asking(1, 24), &[1], &said).await;
    assert_eq!(
        answers,
        std::slice::from_ref(&said),
        "what its node answered goes back as it answered"
    );
    assert_eq!(
        asked,
        [handed(24)],
        "its node is asked for those hours, and told which machine asks"
    );
}

// The lines name each machine of the realm and each session moved.
// A machine says them to a worker it dialled and to no machine
// beside it, whatever proved that one's link, and its node is handed
// nothing; the log says so once while the link stands.
#[tokio::test]
async fn a_machine_beside_is_said_nothing_of_the_moves_a_machine_holds() {
    let beside = Came {
        worker: false,
        proved: true,
    };
    let twice = format!("{}{}", asking(1, 24), asking(2, 24));
    let before = crate::lines::said().len();
    let (answers, asked) = moves_asked_of_skiff(beside, &twice, &[1, 2], &two_moves()).await;
    let why = "skiff says the moves it holds only to a machine it made, over the link it \
               dialled to it, which this one isn't; ask on skiff itself";
    makers::refused_alike(&answers, &asked, before, why);
    logged_once(before, why);
}

// The node is told the name of the machine that asks, and answers by
// what its book says of that name. So the ask is handed on only
// over a link something proved the other end of: an end that only
// says a name is refused, its node handed nothing.
#[tokio::test]
async fn an_end_nothing_proved_is_said_nothing_of_the_moves_a_machine_holds() {
    let unproved = Came {
        worker: true,
        proved: false,
    };
    let twice = format!("{}{}", asking(1, 24), asking(2, 24));
    let before = crate::lines::said().len();
    let (answers, asked) = moves_asked_of_skiff(unproved, &twice, &[1, 2], &two_moves()).await;
    let why = "skiff says the moves it holds only over a link something proved the other \
               end of, which this one isn't; ask on skiff itself";
    makers::refused_alike(&answers, &asked, before, why);
    logged_once(before, why);
}

// The other end chooses the hours, and a machine keeps fourteen days
// of its timings. An ask of no hours or of more than those days'
// is refused whole at this end, never cut to fit, its node asked
// nothing, in a line that says what to ask; at the most it is
// handed on as it was.
#[tokio::test]
async fn an_ask_of_hours_past_what_a_machine_keeps_is_refused_whole_at_the_end() {
    let asked = format!("{}{}", asking(1, 0), asking(2, 0));
    let before = crate::lines::said().len();
    let (answers, node) = moves_asked_of_skiff(ITS_WORKER, &asked, &[1, 2], &two_moves()).await;
    let why = "skiff says the moves of 1 to 336 hours, and was asked for 0: ask for hours \
               within that";
    makers::refused_alike(&answers, &node, before, why);
    logged_once(before, why);

    let (answers, node) =
        moves_asked_of_skiff(ITS_WORKER, &asking(1, 337), &[1], &two_moves()).await;
    let why = "skiff says the moves of 1 to 336 hours, and was asked for 337: ask for hours \
               within that";
    assert_eq!(
        answers,
        [json!({"Err": why})],
        "an hour past the most is refused"
    );
    assert!(
        why.len() < 240,
        "in a line a reader takes in: {}",
        why.len()
    );
    assert!(node.is_empty(), "and its node is asked nothing: {node:?}");

    let (answers, node) =
        moves_asked_of_skiff(ITS_WORKER, &asking(1, 336), &[1], &two_moves()).await;
    assert_eq!(answers, [two_moves()], "the most hours are answered");
    assert_eq!(node, [handed(336)], "and handed on as they were asked");
}

// An end that runs beside no node has nothing to hand the ask to,
// and says so; the asker then reads its own node's lines and says
// they are its own.
#[tokio::test]
async fn an_end_beside_no_node_says_it_has_none_to_ask_of_the_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = skiff_opened_by_tern(ITS_WORKER, dir.path(), None).await;
    let before = crate::lines::said().len();
    let asked = format!("{}{}", asking(1, 24), asking(2, 24));
    far.write_all(asked.as_bytes()).await.expect("it asks");
    let mut answers = started_for(&mut lines, &[1, 2]).await;
    let why = "skiff runs beside no node to ask of the moves it holds";
    for ask in [1, 2] {
        assert_eq!(
            answers.remove(&ask),
            Some(Err(why.to_owned())),
            "ask {ask} is refused for want of a node"
        );
    }
    logged_once(before, why);
}

// Each answer is a read of the node's folders, and the other end
// chooses how often it asks. One ask is with the node at a time
// over a link: a second is refused in words while it is, the node
// handed none of it, and the next is taken once the first is
// answered.
#[tokio::test]
async fn a_second_ask_of_the_moves_is_refused_while_the_first_is_with_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starting = steering(dir.path());
    let (mut node, answers) = node_answering_once_told(&starting.node);
    let (mut lines, mut far) = skiff_opened_by_tern(ITS_WORKER, dir.path(), Some(starting)).await;

    far.write_all(asking(1, 24).as_bytes())
        .await
        .expect("it asks");
    let first = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        first.expect("its node is asked in time"),
        Some(handed(24)),
        "the first is handed to its node"
    );
    let before = crate::lines::said().len();
    far.write_all(asking(2, 24).as_bytes())
        .await
        .expect("it asks");
    let why = "skiff answers one ask of the moves it holds at a time over a link, and one is \
               with its node; ask again";
    let second = started_for(&mut lines, &[2]).await.remove(&2);
    assert_eq!(
        second,
        Some(Err(why.to_owned())),
        "the second is refused while the first is with its node"
    );
    assert!(node.try_recv().is_err(), "and its node is handed no second");
    logged_once(before, why);

    answers.send(two_moves()).expect("its node answers");
    let first = started_for(&mut lines, &[1]).await.remove(&1);
    assert_eq!(
        first.map(|reply| serde_json::to_value(reply).expect("a reply is JSON")),
        Some(two_moves()),
        "the first is answered as its node answered"
    );
    far.write_all(asking(3, 48).as_bytes())
        .await
        .expect("it asks");
    let third = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        third.expect("its node is asked in time"),
        Some(handed(48)),
        "and the next is handed to its node"
    );
}

// A node that takes the ask and never answers would keep the link's
// one ask in hand for as long as the link stands. The node has the
// thirty seconds its asker waits: past them the ask is answered that
// its node said nothing, and the next is handed on.
#[tokio::test]
async fn an_ask_of_the_moves_its_node_never_answers_is_let_go_and_the_next_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starting = steering(dir.path());
    let (mut node, answers) = node_answering_once_told(&starting.node);
    let (mut lines, mut far) = skiff_opened_by_tern(ITS_WORKER, dir.path(), Some(starting)).await;

    far.write_all(asking(1, 24).as_bytes())
        .await
        .expect("it asks");
    let first = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        first.expect("its node is asked in time"),
        Some(handed(24)),
        "the first is handed to its node"
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::time::resume();
    let first = started_for(&mut lines, &[1]).await.remove(&1);
    assert_eq!(
        first,
        Some(Err(
            "skiff's node took an ask of the moves it holds and answered nothing in 30 s, \
             so none is said; ask again"
                .to_owned()
        )),
        "past its thirty seconds the first is answered that its node said nothing"
    );

    // The node says its late word of the first, which nobody reads.
    answers.send(two_moves()).expect("its node answers late");
    far.write_all(asking(2, 24).as_bytes())
        .await
        .expect("it asks");
    let second = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        second.expect("its node is asked in time"),
        Some(handed(24)),
        "and the next is handed to its node"
    );
    answers.send(two_moves()).expect("its node answers");
    let second = started_for(&mut lines, &[2]).await.remove(&2);
    assert_eq!(
        second.map(|reply| serde_json::to_value(reply).expect("a reply is JSON")),
        Some(two_moves()),
        "and answered as its node answered"
    );
}

// The end's node runs apart from it and may be from before the ask.
// Whoever asked reads a machine that was asked nothing apart from
// one that refused, and prints its own node's lines for the first.
// So a node that doesn't know the ask is said in the words an end
// from before it is said in, and what that node wrote isn't passed
// on; nor is an answer to something else.
#[tokio::test]
async fn a_node_from_before_the_ask_of_moves_is_said_as_an_end_from_before_it_is() {
    let unknown = json!({"Err": "not a request: unknown variant `MovesFor`, expected one \
                                 of `Sessions`, `Shown`"});
    let (answers, asked) = moves_asked_of_skiff(ITS_WORKER, &asking(1, 24), &[1], &unknown).await;
    assert_eq!(
        answers,
        [
            json!({"Err": "skiff runs a node from before this ask, so it was asked nothing of \
                        the moves it holds"})
        ],
        "a node from before the ask is said so, by the machine's name"
    );
    assert_eq!(asked.len(), 1, "its node was asked: {asked:?}");

    let refused = json!({"Err": "skiff's book of the machines it made holds none standing \
                                 as \"tern\""});
    let (answers, _) = moves_asked_of_skiff(ITS_WORKER, &asking(1, 24), &[1], &refused).await;
    assert_eq!(
        answers,
        [refused],
        "its node's own refusal goes back as it said it"
    );

    let other = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let (answers, _) = moves_asked_of_skiff(ITS_WORKER, &asking(1, 24), &[1], &other).await;
    assert_eq!(
        answers,
        [
            json!({"Err": "skiff's node answered an ask of the moves it holds with an answer \
                        to something else, so none of it is said; ask again"})
        ],
        "an answer to something else is said as none"
    );
}

// A link carries a line at a time, and the other end waits thirty
// seconds on this one. A node of this build answers no more than
// fits; one that answered more is passed on none of it, in a line
// that says what to ask.
#[tokio::test]
async fn an_answer_of_moves_past_what_a_link_says_in_one_line_is_passed_on_none_of() {
    let moves: Vec<String> = (0..300)
        .map(|one| format!("clock kind=move n={one} {}", "x".repeat(500)))
        .collect();
    let long = json!({"Ok": {"Moves": {"by": "skiff", "moves": moves}}});
    let (answers, asked) = moves_asked_of_skiff(ITS_WORKER, &asking(1, 24), &[1], &long).await;
    assert_eq!(
        answers,
        [
            json!({"Err": "skiff's answer of the moves it holds is past what a link answers in \
                        one line, so none of it is said; ask of fewer hours"})
        ],
        "an answer past a line is said as none"
    );
    assert_eq!(asked, [handed(24)], "its node was asked");
}

// An end says in its hello what it hands on, and an asker's node
// reads that before it asks: an end that doesn't say it hands on an
// ask of moves is one from before the ask, asked nothing. So this
// build's hello says it.
#[test]
fn a_hello_says_its_end_hands_on_an_ask_of_the_moves_its_machine_holds() {
    let hello = serde_json::to_value(member("skiff").hello()).expect("a hello is JSON");
    assert_eq!(
        hello["moves"],
        json!(true),
        "the hello says it hands the ask on: {hello}"
    );
    let mut before = hello.clone();
    before.as_object_mut().expect("a map").remove("moves");
    let before: Hello = serde_json::from_value(before).expect("a hello from before reads");
    let before = serde_json::to_value(before).expect("a hello is JSON");
    assert_ne!(
        before["moves"],
        json!(true),
        "and one that never said so is read as not handing it on"
    );
}
