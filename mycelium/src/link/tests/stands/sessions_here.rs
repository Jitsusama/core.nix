//! A machine's own sessions, asked over its link: what skiff's end
//! does with the other end's ask.
//!
//! A node is told another machine's sessions cut to what routing
//! reads, and nothing carried an ask for the rest between machines.
//! These tests say the ask by its words, as a build from before it
//! would hear them, and hold the answering end to four things: it
//! hands the ask to its own node as an asker at that node's socket
//! asks it of this machine; only for an end something proved; for
//! a worker only where its own machine declares itself one; and
//! one ask at a time over a link, let go where its node says
//! nothing in the thirty seconds its asker waits.

use super::super::*;
use super::asked_of_skiff;

/// A node at `socket` that tells of each line it is asked, as JSON,
/// and answers each with `answer`.
pub(super) fn node_answering(
    socket: &std::path::Path,
    answer: &Value,
) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    let answer = format!("{answer}\n");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let _ = heard.send(serde_json::from_str(&line).expect("a request is JSON"));
            let _ = writing.write_all(answer.as_bytes()).await;
        }
    });
    asks
}

/// A node at `socket` that tells of each line it is asked, as JSON,
/// and answers each only once it is handed an answer for it.
pub(super) fn node_answering_once_told(
    socket: &std::path::Path,
) -> (mpsc::UnboundedReceiver<Value>, mpsc::UnboundedSender<Value>) {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    let (answers, mut told) = mpsc::unbounded_channel::<Value>();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let _ = heard.send(serde_json::from_str(&line).expect("a request is JSON"));
            let Some(answer) = told.recv().await else {
                return;
            };
            let _ = writing.write_all(format!("{answer}\n").as_bytes()).await;
        }
    });
    (asks, answers)
}

/// The line that asks, as the ask numbered `ask`, for the other
/// end's machine's own sessions.
fn asking(ask: u64) -> String {
    format!("{}\n", json!({"Sessions": {"ask": ask}}))
}

/// What skiff, a machine kestrel made, answers each ask of `asks`
/// for its own sessions that `carrier` makes, as JSON, and what its
/// node, which answers `answer`, was asked for them.
async fn sessions_asked_of_skiff(
    carrier: Carrier,
    asks: &[u64],
    answer: &Value,
) -> (Vec<Value>, Vec<Value>) {
    let asked: String = asks.iter().copied().map(asking).collect();
    let node = |socket: &std::path::Path| node_answering(socket, answer);
    asked_of_skiff(carrier, &asked, asks, node).await
}

// Only a machine's own node holds its sessions whole, so the node
// that would move them asks it over their link, and the end hands
// the ask to its node as an asker at its socket asks it of this
// machine, for an end something proved to be the machine it says
// and for no other: what a session here has standing to the person
// is said to no end that only says a name.
#[tokio::test]
async fn an_ask_of_a_machines_own_sessions_is_handed_to_its_node_for_a_proved_end_alone() {
    let said = json!({"Ok": {"SessionsOn": [
        {"id": "s-harbour", "address": "OAR001", "machine": "skiff", "state": "idle",
         "window": true, "presence": {"wanting": [{"kind": "question", "forPerson": true}]}},
    ]}});
    for carrier in [Carrier::Sibling, Carrier::Maker, Carrier::Line] {
        let (answers, asked) = sessions_asked_of_skiff(carrier, &[1], &said).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&said),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            asked,
            [json!({"SessionsOn": {"machine": "skiff"}})],
            "{carrier:?}: its node is asked of this machine, as an asker at its socket asks"
        );
    }
    let before = crate::lines::said().len();
    let (answers, asked) = sessions_asked_of_skiff(Carrier::Unkeyed, &[1, 2], &said).await;
    let why = "skiff says of its own sessions only over a link something proved the other \
               end of, which this one isn't";
    // An end no key proved is refused.
    let logged = makers::refused_alike(&answers, &asked, before, why);
    let line = format!(
        "kestrel asked of this machine's own sessions, refused: {why}; said once a reason \
         while this link stands"
    );
    assert_eq!(
        logged,
        [line],
        "and skiff's log says who was refused, and why, once for the two"
    );
}

// A worker is told the sessions of a machine that is none cut
// short, those of a quest kept from it among them, and an answer
// to this ask would say it the rest: what each has standing to the
// person and whether they are at it. So a machine that declares
// itself no worker answers a worker nothing, whatever proved its
// link, and its node is handed nothing.
#[tokio::test]
async fn a_worker_is_said_nothing_of_the_own_sessions_of_a_machine_that_is_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = quests_given_to_tern(dir.path(), &["QEST-20261210-HARBOR"]);
    let starting = steering(dir.path());
    let mut node = node_answering(&starting.node, &json!({"Ok": {"SessionsOn": []}}));
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let worker = Connection {
            worker: true,
            ..connection(reading, writing)
        };
        let (store, here, starting) = (Memory::default(), Some(here), Some(starting));
        run(store, &realm("skiff"), worker, here, starting).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &tern_opens_taking(true)).await;
    let before = crate::lines::said().len();
    let asked = format!("{}{}", asking(1), asking(2));
    (far_writing.write_all(asked.as_bytes()).await).expect("it asks");
    let mut lines = BufReader::new(far_reading).lines();
    let mut answers = started_for(&mut lines, &[1, 2]).await;
    let why = "skiff says of its own sessions to a worker only where it declares itself one; \
               ask on skiff itself";
    for ask in [1, 2] {
        assert_eq!(
            answers.remove(&ask),
            Some(Err(why.to_owned())),
            "a worker's ask {ask} is refused"
        );
    }
    assert!(node.try_recv().is_err(), "and its node is handed nothing");
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    assert_eq!(said.len(), 1, "said once in its log for the two: {said:?}");
}

// Each answer is the node's whole listing, and the other end
// chooses how often it asks. One ask is with the node at a time
// over a link: a second is refused in words while it is, the node
// handed none of it, and the next is taken once the first is
// answered.
#[tokio::test]
async fn a_second_ask_over_a_link_is_refused_while_the_first_is_with_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let (mut node, answers) = node_answering_once_told(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let empty = json!({"Ok": {"SessionsOn": []}});
    let handed = json!({"SessionsOn": {"machine": "skiff"}});

    far.write_all(asking(1).as_bytes()).await.expect("it asks");
    let first = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        first.expect("its node is asked in time"),
        Some(handed.clone()),
        "the first is handed to its node"
    );
    far.write_all(asking(2).as_bytes()).await.expect("it asks");
    let second = started_for(&mut lines, &[2]).await.remove(&2);
    assert_eq!(
        second,
        Some(Err(
            "skiff answers one ask of its own sessions at a time over a link, and one is \
             with its node; ask again"
                .to_owned()
        )),
        "the second is refused while the first is with its node"
    );
    assert!(node.try_recv().is_err(), "and its node is handed no second");

    answers.send(empty.clone()).expect("its node answers");
    let first = started_for(&mut lines, &[1]).await.remove(&1);
    assert_eq!(
        first.map(|reply| serde_json::to_value(reply).expect("a reply is JSON")),
        Some(empty.clone()),
        "the first is answered as its node answered"
    );
    far.write_all(asking(3).as_bytes()).await.expect("it asks");
    let third = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        third.expect("its node is asked in time"),
        Some(handed),
        "and the next is handed to its node"
    );
    answers.send(empty.clone()).expect("its node answers");
    let third = started_for(&mut lines, &[3]).await.remove(&3);
    assert_eq!(
        third.map(|reply| serde_json::to_value(reply).expect("a reply is JSON")),
        Some(empty),
        "and answered"
    );
}

// A node that takes the ask and never answers would keep the link's
// one ask in hand for as long as the link stands, and every later
// ask would be refused for one that never ends. The node has the
// thirty seconds its asker waits: past them the ask is answered that
// its node said nothing, and the next is handed on.
#[tokio::test]
async fn an_ask_its_node_never_answers_is_let_go_and_the_next_is_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let (mut node, answers) = node_answering_once_told(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let handed = json!({"SessionsOn": {"machine": "skiff"}});

    far.write_all(asking(1).as_bytes()).await.expect("it asks");
    let first = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        first.expect("its node is asked in time"),
        Some(handed.clone()),
        "the first is handed to its node"
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::time::resume();
    let first = started_for(&mut lines, &[1]).await.remove(&1);
    assert_eq!(
        first,
        Some(Err(
            "skiff's node took an ask of its own sessions and answered nothing in 30 s, so \
             none is said; ask again"
                .to_owned()
        )),
        "past its thirty seconds the first is answered that its node said nothing"
    );

    // The node says its late word of the first, which nobody reads.
    let empty = json!({"Ok": {"SessionsOn": []}});
    answers.send(empty.clone()).expect("its node answers late");
    far.write_all(asking(2).as_bytes()).await.expect("it asks");
    let second = tokio::time::timeout(PATIENCE, node.recv()).await;
    assert_eq!(
        second.expect("its node is asked in time"),
        Some(handed),
        "and the next is handed to its node"
    );
    answers.send(empty.clone()).expect("its node answers");
    let second = started_for(&mut lines, &[2]).await.remove(&2);
    assert_eq!(
        second.map(|reply| serde_json::to_value(reply).expect("a reply is JSON")),
        Some(empty),
        "and answered as its node answered"
    );
}

// The end's node runs apart from it and may be from before the ask,
// and whoever asked tells a machine that was asked nothing from one
// that refused by the answer's shape. So a node that doesn't know
// the ask is said as `older` in the list's place, an answer to
// something else is said as none, and neither passes on what that
// node wrote.
#[tokio::test]
async fn a_node_that_answers_no_sessions_is_said_by_the_machines_name_and_none_passed_on() {
    let unknown = json!({"Err": "not a request: unknown variant `SessionsOn`, expected one \
                                 of `Sessions`, `Shown`"});
    let (answers, asked) = sessions_asked_of_skiff(Carrier::Maker, &[1], &unknown).await;
    assert_eq!(
        answers,
        [json!({"Ok": {"SessionsOn": "older"}})],
        "a node from before the ask is said in the list's place, as no refusal"
    );
    assert_eq!(asked.len(), 1, "its node was asked: {asked:?}");

    let other = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let (answers, _) = sessions_asked_of_skiff(Carrier::Maker, &[1], &other).await;
    assert_eq!(
        answers,
        [
            json!({"Err": "skiff's node answered an ask of its own sessions with an answer to \
                        something else, so none of it is said"})
        ],
        "an answer to something else is said as none"
    );
}
