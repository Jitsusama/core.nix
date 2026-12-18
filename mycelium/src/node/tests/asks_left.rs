//! A session that runs on skiff asks tern, the machine it was
//! carried from, to let go the trees its carry left there, through
//! skiff's own node: at the node's socket, where the node proves
//! which session asks by the process that owns it, and at the
//! worker socket of a worker machine, where it reads the one session
//! of the hold its asker runs in.
//!
//! Each ask is said as the JSON a client writes, and tern's link is
//! a connection the test holds that says by its words that it
//! carries the ask, so what a case holds is what a node and a link
//! of any build would hear and say.

use super::super::worker::Holdings;
use super::super::worker::tests::reads::client_with;
use super::carried::{carried, handed as hears, said as says};
use super::carries_itself::{
    asks as worker_asks, skiff_given_a_session_alone, skiff_worker_machine,
};
use super::entries_said::{Said, next, skiff_unserved};
use super::recalled::socket_in;
use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

mod landed;
// Whether its carry would land, asked the same two ways.
mod lands;

/// The session skiff's pi [`P7001`] runs, carried there from tern.
const HARBOUR: &str = "s-harbour";

/// The session held on skiff by [`skiff_given_a_session_alone`],
/// and the hold its node started it in.
const HELD: (&str, &str) = ("01b2", "5e551011");

/// Why skiff asks no machine that an ask names past its bounds.
const NAMED_LONG: &str = "skiff asks no machine to settle a carry by a name that is none or \
                          past 253 bytes, or of a tree by no whole path or one past 4096; name \
                          the machine you were carried from and a tree as its path there";

/// Why skiff asks nothing of itself.
const ITSELF: &str = "skiff is the machine that session runs on, and its trees there are in \
                      use; name the machine it was carried from";

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries an ask to settle.
fn terns_end() -> Value {
    json!({"Carry": {"machine": "tern", "settles": true}})
}

/// What tern answers a settling that let one tree go, kept one and
/// let a temporary folder go.
fn settled() -> Value {
    json!({"Settled": {
        "trees": [
            {"path": "/w/harbour", "did": "let go"},
            {"path": "/w/quay", "did": "kept", "why": "holds work the carry didn't take"},
        ],
        "scratch": [{"path": "/s/harbour", "did": "let go", "bytes": 4096}],
        "let": 1,
    }})
}

/// Stands [`HARBOUR`] on skiff as the session its pi [`P7001`]
/// runs, holding its log open, and has this process ask below that
/// pi from here on.
fn harbour_runs_here(node: &Shared<Memory>, dir: &Path) {
    let owner = json!({"pid": P7001, "startTicks": started_at(P7001)});
    let at = jiff::Timestamp::now().to_string();
    let says = json!({"session": HARBOUR, "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "listening", "fence": "strict", "at": at,
                      "owner": owner});
    node.store.start_here(HARBOUR, says, true);
    let socket = socket_in(dir);
    asks_below(&socket, P7001);
    holds_log(&socket, P7001, HARBOUR);
}

/// Hands `node` an ask to settle that says `asked`, on a connection
/// of its own as a client writes it, and answers what the node
/// says there.
async fn asks(node: &Shared<Memory>, asked: &Value) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    let line = format!("{}\n", json!({ "Settle": asked }));
    (asking.write_all(line.as_bytes()).await).expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// What `node` answers an ask to settle that says `asked`.
async fn answers(node: &Shared<Memory>, asked: &Value) -> Value {
    next(&mut asks(node, asked).await).await
}

/// What `node` answers an ask to settle that says `asked` at its
/// worker socket, the first ask of a connection kept among no
/// others: one through which it took no session's presence.
async fn answers_apart(node: &Shared<Memory>, asked: &Value) -> Value {
    let (node, asked) = (node.clone(), json!({ "Settle": asked }));
    let asking = move || client_with(&node, &Holdings::default()).ask(&asked);
    tokio::task::spawn_blocking(asking).await.expect("it asks")
}

/// What `node` answers its session's ask of tern where tern's link,
/// which is handed the ask, answers it `reply`.
async fn answers_where_tern_says(node: &Shared<Memory>, reply: Value) -> Value {
    let (mut lines, mut writing) = carried(node, &terns_end()).await;
    let mut said = asks(node, &json!({"machine": "tern"})).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    says(&mut writing, &json!({"ask": handed["ask"], "reply": reply})).await;
    answer.await
}

// Only the node of the machine a session left lets the trees its
// carry left go, and the session runs on another. It asks its own
// machine's node, naming the machine and at most a tree, and the
// node asks for the session it proves the asker to be, whatever
// the ask says of whose trees are meant: one session has let go no
// other's. What that machine answers is handed on as it said it,
// and what it refuses in its words.
#[tokio::test]
async fn a_session_asks_the_machine_it_left_through_its_node_for_itself_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;

    let mut said = asks(&node, &json!({"machine": "tern", "session": "s-wren"})).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["asked"],
        json!({"Settle": {"session": HARBOUR}}),
        "tern is asked of the session skiff proved asks, and of no tree"
    );
    let reply = json!({"ask": handed["ask"], "reply": {"Ok": settled()}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({"Ok": settled()}),
        "what tern says became of each tree is handed on as it said it"
    );

    let mut said = asks(&node, &json!({"machine": "tern", "tree": "/w/harbour"})).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["asked"],
        json!({"Settle": {"session": HARBOUR, "tree": "/w/harbour"}}),
        "and of the one tree where the ask names one"
    );
    let why = "tern doesn't see that session running on skiff now";
    let reply = json!({"ask": handed["ask"], "reply": {"Err": why}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({"Err": why}),
        "what tern refuses is said in tern's words"
    );
}

// A machine's name goes into what the node says and a tree's path
// to the machine asked, so neither is taken past its bound, and the
// machine a session runs on holds the trees it works in: asked of
// itself it lets none go. Each is refused in a line that says what
// to name, and tern's link is handed nothing until an ask names it
// well, which it is handed as its first.
#[tokio::test]
async fn an_ask_to_settle_that_names_no_machine_it_left_or_a_tree_past_its_bounds_asks_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    let long_tree = format!("/{}", "t".repeat(4096));
    let named_long = [
        json!({"machine": ""}),
        json!({"machine": "te rn"}),
        json!({"machine": "tern\n"}),
        json!({"machine": "t".repeat(254)}),
        json!({"machine": "tern", "tree": "w/harbour"}),
        json!({"machine": "tern", "tree": "--force"}),
        json!({"machine": "tern", "tree": long_tree}),
    ];
    for asked in named_long {
        assert_eq!(
            answers(&node, &asked).await,
            json!({"Err": NAMED_LONG}),
            "refused in the one line: {}",
            asked.to_string().chars().take(80).collect::<String>()
        );
    }
    assert_eq!(
        answers(&node, &json!({"machine": "skiff"})).await,
        json!({"Err": ITSELF}),
        "skiff asks nothing of itself"
    );
    let whole_tree = format!("/{}", "t".repeat(4095));
    let mut said = asks(&node, &json!({"machine": "tern", "tree": whole_tree})).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        (&handed["ask"], &handed["asked"]["Settle"]["tree"]),
        (&json!(0), &json!(whole_tree)),
        "the first ask tern's link is handed is the one that names a tree at its bound"
    );
}

// The node asks for the session it proves its asker to be. An asker
// it proves no session, as the person's own login is none, has no
// carry of its own to settle, and names none: it is refused, and
// tern's link is handed nothing until a session asks.
#[tokio::test]
async fn an_ask_to_settle_by_no_session_is_refused_and_asks_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    let said = answers(&node, &json!({"machine": "tern", "session": HARBOUR})).await;
    assert!(
        said["Err"].is_string(),
        "an asker proved no session is refused, whatever session it names: {said}"
    );
    harbour_runs_here(&node, dir.path());
    let mut said = asks(&node, &json!({"machine": "tern"})).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        (&handed["ask"], &handed["asked"]),
        (&json!(0), &json!({"Settle": {"session": HARBOUR}})),
        "the first ask tern's link is handed is the session's own"
    );
}

// A settling is asked once, of the link that reaches the machine
// now. Where none does, or the link here was started before the
// ask and can't read it, that machine was asked nothing, and the
// session is told so and when to ask again.
#[tokio::test]
async fn an_ask_to_settle_that_reaches_no_link_that_carries_it_says_nothing_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    assert_eq!(
        answers(&node, &json!({"machine": "tern"})).await,
        json!({"Err": "skiff asked nothing, so no tree was let go: no link reaches tern \
                       now; ask again once a link reaches that machine"}),
        "no link reaches tern"
    );
    let from_before = json!({"Carry": {"machine": "tern", "stands": true}});
    let _link = carried(&node, &from_before).await;
    assert_eq!(
        answers(&node, &json!({"machine": "tern"})).await,
        json!({"Err": "tern's link here is from before this ask, so tern was asked nothing \
                       and let no tree go; ask again once that link is made afresh"}),
        "a link that said no `settles` as it connected is handed none"
    );
}

// The machine asked chooses what it answers, and the session reads
// it as that machine's word of its own trees. So the node hands on
// an answer only where it is a settling's and says no more than
// one: 1024 trees and folders at the most, a why of 1024 bytes. A
// refusal is that machine's own words, which the node says with no
// control character as itself and cut to 480 characters.
#[tokio::test]
async fn an_answer_that_is_no_settlings_or_says_more_than_one_is_handed_on_as_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let trees = |many: usize, why: usize| -> Value {
        let tree = json!({"path": "/w/harbour", "did": "kept", "why": "y".repeat(why)});
        json!({"Ok": {"Settled": {"trees": vec![tree; many], "let": 0}}})
    };
    let more = json!({"Err": "tern answered more than a settling says, past 1024 trees or \
                              folders or a why past 1024 bytes, so skiff hands none of it on; \
                              look at what trees stand there before asking again"});
    assert_eq!(
        answers_where_tern_says(&node, trees(1025, 1)).await,
        more,
        "an answer of more trees than a settling names is handed on as none"
    );
    assert_eq!(
        answers_where_tern_says(&node, trees(1, 1025)).await,
        more,
        "nor one with a why past its bound"
    );
    assert_eq!(
        answers_where_tern_says(&node, trees(1024, 1024)).await,
        trees(1024, 1024),
        "one at both bounds is handed on as it was said"
    );
    assert_eq!(
        answers_where_tern_says(&node, json!({"Ok": "Noted"})).await,
        json!({"Err": "tern answered what is no settling's answer, so skiff can't say what \
                       it let go; look at what trees stand there before asking again"}),
        "an answer that is no settling's is said so"
    );
    let long = format!("tern\u{7} refuses{}", "x".repeat(600));
    let cut = format!("tern\\u{{7}} refuses{}…", "x".repeat(463));
    assert_eq!(
        answers_where_tern_says(&node, json!({"Err": long})).await,
        json!({"Err": cut}),
        "a refusal is said with its control character escaped, cut to 480 characters"
    );
}

// A settling begun on the machine asked runs to its end there
// whether or not its answer comes. So an ask that went to the link
// and has no answer, the link dropped or two minutes gone, is said
// as one that may run there yet, and nothing asks it again: tern's
// next link is handed none of it.
#[tokio::test]
async fn an_ask_to_settle_that_went_and_has_no_answer_is_said_as_one_that_may_run_yet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());

    let (mut lines, writing) = carried(&node, &terns_end()).await;
    let mut said = asks(&node, &json!({"machine": "tern"})).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let _handed = hears(&mut lines, &mut answer).await;
    drop((lines, writing));
    assert_eq!(
        answer.await,
        json!({"Err": "skiff heard no answer to its ask: the link to tern dropped before \
                       it answered; the settling may run there yet, so look at what \
                       trees stand there before asking again"}),
        "a link that dropped with the ask is said as an ask that went"
    );

    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    let mut said = asks(&node, &json!({"machine": "tern"})).await;
    let handed = {
        let mut answer = std::pin::pin!(next(&mut said));
        hears(&mut lines, &mut answer).await
    };
    assert_eq!(
        handed["ask"],
        json!(0),
        "the link after is handed the ask after as its first: the one that went is asked \
         of no second link"
    );
    // The node's clock alone moves on: no answer comes in two minutes.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(121)).await;
    let unanswered = next(&mut said).await;
    tokio::time::resume();
    assert_eq!(
        unanswered,
        json!({"Err": "skiff heard no answer to its ask: tern didn't answer within 120s; \
                       the settling may run there yet, so look at what trees stand \
                       there before asking again"}),
        "an ask unanswered in two minutes is said as one that went"
    );
}

// A worker machine's session has no node socket to ask through,
// so it asks its node's worker socket. Who asks is never what the ask says:
// the node asks for the one session it lists in the hold the
// asking process runs in, whose presence it took through that
// socket from a process of that hold.
#[tokio::test]
async fn a_held_session_asks_the_machine_it_left_at_its_worker_socket_for_its_holds_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_given_a_session_alone(dir.path(), &store).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let asked = json!({"Settle": {"machine": "tern", "session": "s-wren"}});
    let mut answer = std::pin::pin!(worker_asks(&skiff, asked));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["asked"],
        json!({"Settle": {"session": HELD.0}}),
        "tern is asked of the session of the asker's hold, whatever the ask names"
    );
    let reply = json!({"ask": handed["ask"], "reply": {"Ok": settled()}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({"Ok": settled()}),
        "and what tern says became of each tree is handed on as it said it"
    );
}

// The worker socket is open to every process of its machine. So the
// node asks no machine where it can't tell whose trees are meant:
// where it lists no session in the asker's hold, or more than one,
// and where it took that session's presence through no connection
// of that hold's, as one written into its record another way.
#[tokio::test]
async fn a_worker_socket_asks_no_machine_to_settle_where_it_cant_tell_whose_trees_are_meant() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_worker_machine(dir.path(), &store);
    let both = json!({"Carry": {"machine": "tern", "settles": true, "stands": true}});
    let (mut lines, _writing) = carried(&node, &both).await;
    let ask = json!({"machine": "tern"});
    let untold = |listed: &str| {
        json!({"Err": format!(
            "skiff lists {listed} session in {}, so it can't tell whose trees are asked let \
             go and asks no machine; ask from the session's own hold",
            HELD.1
        )})
    };
    assert_eq!(
        answers_apart(&node, &ask).await,
        untold("no"),
        "no session is listed in the asker's hold"
    );
    let in_its_hold = |id: &str, address: &str| Session {
        held: Some(HELD.1.to_owned()),
        ..on_quest(id, address, "skiff", "busy", "QEST-20261106-KP0L6A")
    };
    let two = vec![in_its_hold(HELD.0, "7WRKR1"), in_its_hold("01b3", "7WRKR2")];
    node.lock().state.set_sessions(two);
    assert_eq!(
        answers_apart(&node, &ask).await,
        untold("more than one"),
        "two sessions are listed in the asker's hold"
    );
    node.lock()
        .state
        .set_sessions(vec![in_its_hold(HELD.0, "7WRKR1")]);
    assert_eq!(
        answers_apart(&node, &ask).await,
        json!({"Err": format!(
            "skiff can't prove the session listed in {} is that hold's own, so it asks no \
             machine to let its trees go; ask from the session's own hold",
            HELD.1
        )}),
        "the one session listed there was presented through no connection of that hold's"
    );
    // Tern's link was handed none of the three: what it hears first
    // is the node's own ask after, as its first.
    let node_asks = node.clone();
    let mut asking =
        std::pin::pin!(async move { node_asks.asks.stands("tern", vec![HARBOUR.into()]).await });
    let handed = hears(&mut lines, &mut asking).await;
    assert_eq!(
        (&handed["ask"], handed["asked"].get("Stands").is_some()),
        (&json!(0), true),
        "tern's link was handed no ask to settle"
    );
}
