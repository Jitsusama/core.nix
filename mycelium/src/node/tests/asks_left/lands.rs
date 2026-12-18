//! A session that runs on skiff asks tern, the machine its carry is
//! bound for, whether that carry would land there, before it quits,
//! through skiff's own node: at the node's socket, where the node
//! proves which session asks, and at the worker socket of a worker
//! machine, where it reads the one session of the hold its asker
//! runs in.
//!
//! Each ask is said as the JSON a client writes, and tern's link is
//! a connection the test holds that says by its words that it
//! carries the ask.

use super::super::carries_itself::PlayedSession;
use super::*;
use crate::node::worker::tests::presence;

/// The hypha HARBOR's session extends.
const QUEST: &str = "QEST-20261115-HARBOR";

/// How every line skiff says of its own that is no answer opens.
const CANNOT: &str = "skiff can't say whether this carry would land: ";

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries the ask.
fn terns_end() -> Value {
    json!({"Carry": {"machine": "tern", "lands": true}})
}

/// The one tree HARBOR's session would bring.
fn tree() -> Value {
    json!({"path": "~/w/harbour", "origin": "git@forge.example:quay/harbour.git",
           "branch": "harbour", "head": "0123456789abcdef0123456789abcdef01234567"})
}

/// What HARBOR's session asks of its carry to `machine`.
fn to(machine: &str) -> Value {
    json!({"machine": machine, "quest": QUEST, "trees": [tree()]})
}

/// What tern's link is handed of that ask, for the session skiff
/// read asking, `session`, in the fence skiff reads it to run in,
/// which is strict.
fn of(session: &str) -> Value {
    json!({"Lands": {"session": session, "quest": QUEST, "fence": "strict",
                     "trees": [tree()]}})
}

/// The fence tern's link is handed where the session of [`HELD`]
/// asks of its carry to tern at `skiff`'s worker socket. The link
/// is let go with the ask on it, so the ask is over as this ends.
async fn held_fence_handed(skiff: &PlayedSession) -> Value {
    let (mut lines, writing) = carried(skiff, &terns_end()).await;
    let mut answer = std::pin::pin!(worker_asks(skiff, json!({ "Lands": to("tern") })));
    let handed = hears(&mut lines, &mut answer).await;
    drop((lines, writing));
    answer.await;
    handed["asked"]["Lands"]["fence"].clone()
}

/// Has [`HARBOUR`], which stands on skiff ([`harbour_runs_here`]),
/// say in its presence that it runs in `fence`, and skiff read it.
fn harbour_says_it_runs_in(node: &Shared<Memory>, fence: &str) {
    let owner = json!({"pid": P7001, "startTicks": started_at(P7001)});
    let at = jiff::Timestamp::now().to_string();
    let says = json!({"session": HARBOUR, "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "listening", "fence": fence, "at": at,
                      "owner": owner});
    node.store.start_here(HARBOUR, says, true);
    node.read_sessions();
}

/// The fence tern's link is handed where [`HARBOUR`]'s ask of its
/// carry to tern says a `fence` of `said`, or none where `said` is
/// null.
async fn fence_handed(node: &Shared<Memory>, said: Value) -> Value {
    let (mut lines, _writing) = carried(node, &terns_end()).await;
    let mut asked = to("tern");
    if !said.is_null() {
        asked["fence"] = said;
    }
    let mut said = asks(node, &asked).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    handed["asked"]["Lands"]["fence"].clone()
}

/// Hands `node` an ask whether a carry would land that says
/// `asked`, on a connection of its own as a client writes it, and
/// answers what the node says there.
async fn asks(node: &Shared<Memory>, asked: &Value) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    let line = format!("{}\n", json!({ "Lands": asked }));
    (asking.write_all(line.as_bytes()).await).expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// What `node` answers an ask that says `asked`.
async fn answers(node: &Shared<Memory>, asked: &Value) -> Value {
    next(&mut asks(node, asked).await).await
}

/// What `node` answers its session's ask of tern where tern's link,
/// which is handed the ask, answers it `reply`.
async fn answers_where_tern_says(node: &Shared<Memory>, reply: Value) -> Value {
    let (mut lines, mut writing) = carried(node, &terns_end()).await;
    let mut said = asks(node, &to("tern")).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    says(&mut writing, &json!({"ask": handed["ask"], "reply": reply})).await;
    answer.await
}

/// The line skiff says of its own in an answer's place, `why` last.
fn cannot(why: &str) -> Value {
    json!({ "Err": format!("{CANNOT}{why}") })
}

// A carry is refused where it lands, after its session has quit
// where it ran. So the session asks first, of its own machine's
// node, naming the machine, its quest and each tree, and the node
// asks for the session it proves the asker to be, whatever the ask
// says of whose carry is meant. What that machine answers
// is handed on as it said it.
#[tokio::test]
async fn a_session_asks_the_machine_its_carry_is_bound_for_through_its_node_for_itself_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    let mut asked = to("tern");
    asked["session"] = json!("s-wren");
    let mut said = asks(&node, &asked).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["asked"],
        of(HARBOUR),
        "tern is asked of the session skiff proved asks, with its quest and trees, in \
         the fence skiff reads it to run in"
    );
    let refuses = json!({"WouldLand": {"refusals": [
        "tern ~/w/harbour: its branch here has commits the carried one lacks; push them"
    ], "unjudged": 1}});
    let reply = json!({"ask": handed["ask"], "reply": {"Ok": refuses}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({ "Ok": refuses }),
        "each thing tern says would refuse the carry, and how many trees it could tell \
         nothing of, is handed on as it said it"
    );
}

// The program that answers runs on tern as the session's arrival
// would, in its fence. Were that fence a word of the session's, a
// fenced session that said none would have a program run for it
// outside every fence. So the fence asked of is skiff's own word,
// the fence it would have that session's arrival declare, and a
// fence the ask says is read past.
#[tokio::test]
async fn the_machine_asked_is_told_the_fence_the_node_reads_the_session_to_run_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let runs_in = [
        ("strict", json!("strict")),
        ("fence", json!("fence")),
        ("none", Value::Null),
    ];
    for (runs_in, asked_of) in runs_in {
        harbour_says_it_runs_in(&node, runs_in);
        for said in [Value::Null, json!("fence"), json!("strict"), json!("open")] {
            assert_eq!(
                fence_handed(&node, said.clone()).await,
                asked_of,
                "a session skiff reads to run in {runs_in} is asked of in that, where its \
                 ask says a fence of {said}"
            );
        }
    }
    harbour_says_it_runs_in(&node, "moat");
    assert_eq!(
        fence_handed(&node, Value::Null).await,
        json!("strict"),
        "one that says a fence skiff can't read is asked of as strict"
    );
}

// Only a list that holds a refusal refuses a carry. Whatever else
// comes of the ask is one line that opens with a machine and that
// it can't say, the cause last, which its asker reads as no word of
// the carry: tern's own such line as tern said it, any other
// refusal as tern's, and an answer that is none or says more than
// one as skiff's.
#[tokio::test]
async fn what_is_no_answer_whether_a_carry_would_land_is_handed_on_as_a_line_that_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let terns = "tern can't say whether this carry would land: pi-carry on tern is from \
                 before this ask";
    assert_eq!(
        answers_where_tern_says(&node, json!({ "Err": terns })).await,
        json!({ "Err": terns }),
        "tern's own line is handed on as tern said it"
    );
    assert_eq!(
        answers_where_tern_says(&node, json!({"Err": "tern's node\u{7} is stopping"})).await,
        json!({"Err": "tern can't say whether this carry would land: tern's node\\u{7} is \
                       stopping"}),
        "a refusal in other words is said as tern's, with no control character as itself"
    );
    let many = |refusals: usize, bytes: usize| -> Value {
        json!({"Ok": {"WouldLand": {"refusals": vec!["r".repeat(bytes); refusals]}}})
    };
    let unjudged =
        |trees: u64| -> Value { json!({"Ok": {"WouldLand": {"refusals": [], "unjudged": trees}}}) };
    let more = cannot(
        "tern answered more than such an answer says, past 64 refusals, one of 240 bytes \
         or more, or more than 64 trees unjudged",
    );
    assert_eq!(
        answers_where_tern_says(&node, unjudged(65)).await,
        more,
        "an answer that counts more trees than an ask may name is handed on as none"
    );
    assert_eq!(
        answers_where_tern_says(&node, unjudged(64)).await,
        unjudged(64),
        "one that counts as many is handed on as it was said, and is no yes"
    );
    assert_eq!(
        answers_where_tern_says(&node, many(65, 1)).await,
        more,
        "an answer of more refusals than one says is handed on as none"
    );
    assert_eq!(
        answers_where_tern_says(&node, many(1, 240)).await,
        more,
        "nor one with a refusal at its bound"
    );
    assert_eq!(
        answers_where_tern_says(&node, many(64, 239)).await,
        many(64, 239),
        "one within both bounds is handed on as it was said"
    );
    assert_eq!(
        answers_where_tern_says(&node, json!({"Ok": "Noted"})).await,
        cannot("tern answered what is no answer to this ask"),
        "an answer of another kind is said so"
    );
}

// The ask is made once, of the link that reaches the machine now,
// and only where it names a machine other than its own and no more
// than its bounds. Where it names more, where no link reaches that
// machine, and where the link here is from before the ask, that
// machine was asked nothing and the session is told so in the one
// way. An asker the node proves no session is told so too.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_that_is_asked_of_no_machine_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    let unproved = answers(&node, &to("tern")).await;
    let unproved = unproved["Err"]
        .as_str()
        .expect("no session asks, so no answer");
    assert!(
        unproved.starts_with(CANNOT),
        "an asker proved no session is told skiff can't say, and why: {unproved}"
    );
    harbour_runs_here(&node, dir.path());
    assert_eq!(
        answers(&node, &to("tern")).await,
        cannot("it asked nothing: no link reaches tern now"),
        "no link reaches tern"
    );
    let from_before = json!({"Carry": {"machine": "tern", "settles": true}});
    let _link = carried(&node, &from_before).await;
    assert_eq!(
        answers(&node, &to("tern")).await,
        json!({"Err": "tern can't say whether this carry would land: the link that reaches \
                       it is from before this ask"}),
        "a link that said no `lands` as it connected is handed none"
    );
    assert_eq!(
        answers(&node, &to("skiff")).await,
        cannot("it is the machine that session runs on, and a carry is bound elsewhere"),
        "skiff asks nothing of itself"
    );
    let past = cannot(
        "the ask names no machine or hypha, more than 64 trees, a tree past its bounds, or \
         trees past 196608 bytes between them, so no machine was asked",
    );
    let with = |key: &str, value: Value| {
        let mut asked = to("tern");
        asked[key] = value;
        asked
    };
    let named_long = [
        with("machine", json!("")),
        with("machine", json!("te rn")),
        with("machine", json!("t".repeat(254))),
        with("quest", json!("")),
        with("quest", json!("--dropped")),
        with("trees", json!(vec![tree(); 65])),
        with(
            "trees",
            json!([{"path": "/etc", "origin": "o", "branch": "b", "head": "abc"}]),
        ),
    ];
    for asked in named_long {
        assert_eq!(
            answers(&node, &asked).await,
            past,
            "told in the one line: {}",
            asked.to_string().chars().take(80).collect::<String>()
        );
    }
}

// Nothing waits on the answer but a carry that goes on without it.
// So an ask that went and has no answer, the link dropped or
// fifteen seconds gone, is said as no answer and asked of no second
// link: tern's next link is handed the ask after as its first.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_that_has_no_answer_is_said_so_and_asked_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    harbour_runs_here(&node, dir.path());
    let (mut lines, writing) = carried(&node, &terns_end()).await;
    let mut said = asks(&node, &to("tern")).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let _handed = hears(&mut lines, &mut answer).await;
    drop((lines, writing));
    assert_eq!(
        answer.await,
        cannot("it heard no answer to its ask: the link to tern dropped before it answered"),
        "a link that dropped with the ask is said as an ask that went"
    );
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    let mut said = asks(&node, &to("tern")).await;
    let handed = {
        let mut answer = std::pin::pin!(next(&mut said));
        hears(&mut lines, &mut answer).await
    };
    assert_eq!(
        handed["ask"],
        json!(0),
        "the link after is handed the ask after as its first"
    );
    // The node's clock alone moves on: no answer comes in fifteen seconds.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(16)).await;
    let unanswered = next(&mut said).await;
    tokio::time::resume();
    assert_eq!(
        unanswered,
        cannot("it heard no answer to its ask: tern didn't answer within 15s"),
        "an ask unanswered in fifteen seconds is said as no answer"
    );
}

// A worker machine's session has no node socket to ask through, so
// it asks its node's worker socket. Who asks is never what the ask
// says: the node asks for the one session it lists in the hold the
// asking process runs in, whose presence it took through that
// socket from a process of that hold. Nor is the fence asked of the
// session's word: that session's presence says none, and skiff said
// it started its hold fenced, so tern is asked of a fenced session,
// and of a strictly fenced one where skiff's word of the hold is
// gone.
#[tokio::test]
async fn a_held_session_asks_whether_its_carry_would_land_at_its_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_given_a_session_alone(dir.path(), &store).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let mut asked = to("tern");
    asked["session"] = json!("s-wren");
    let mut answer = std::pin::pin!(worker_asks(&skiff, json!({ "Lands": asked })));
    let handed = hears(&mut lines, &mut answer).await;
    let mut held = of(HELD.0);
    held["Lands"]["fence"] = json!("fence");
    assert_eq!(
        handed["asked"], held,
        "tern is asked of the session of the asker's hold, whatever the ask names, in \
         the fence skiff said it started that hold in"
    );
    let lands = json!({"WouldLand": {"refusals": []}});
    let reply = json!({"ask": handed["ask"], "reply": {"Ok": lands}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({ "Ok": lands }),
        "and what tern says of the carry is handed on as it said it"
    );
    fs::remove_file(hold::fenced(&skiff.held, HELD.1)).expect("its word goes");
    assert_eq!(
        held_fence_handed(&skiff).await,
        json!("strict"),
        "a hold skiff can't say the fence of is asked of as strict"
    );
}

// The worker socket is open to every process of its machine. So the
// node asks no machine where it can't tell whose carry is meant:
// where it lists no session in the asker's hold, or more than one,
// and where it took that session's presence through no connection
// of that hold's.
#[tokio::test]
async fn a_worker_socket_asks_no_machine_where_it_cant_tell_whose_carry_is_asked_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_worker_machine(dir.path(), &store);
    let _link = carried(&node, &terns_end()).await;
    let apart = |node: &Shared<Memory>| {
        let (node, asked) = (node.clone(), json!({ "Lands": to("tern") }));
        let asking = move || client_with(&node, &Holdings::default()).ask(&asked);
        async move { tokio::task::spawn_blocking(asking).await.expect("it asks") }
    };
    let untold = |listed: &str| {
        cannot(&format!(
            "it lists {listed} session in {}, so it can't tell whose carry is asked of and \
             asks no machine",
            HELD.1
        ))
    };
    assert_eq!(
        apart(&node).await,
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
        apart(&node).await,
        untold("more than one"),
        "two sessions are listed in the asker's hold"
    );
    node.lock()
        .state
        .set_sessions(vec![in_its_hold(HELD.0, "7WRKR1")]);
    assert_eq!(
        apart(&node).await,
        cannot(&format!(
            "it can't prove the session listed in {} is that hold's own, so it asks no \
             machine",
            HELD.1
        )),
        "the one session listed there was presented through no connection of that hold's"
    );
}

// A session's ask whether its carry would land is the first and
// only ask of a connection of its own. So one asked on the
// connection a session is held by is refused, and that connection
// stands and takes its presence again.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_opens_a_connection_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_worker_machine(dir.path(), &Memory::default());
    let _link = carried(&node, &terns_end()).await;
    let asked = tokio::task::spawn_blocking(move || {
        let mut session = client_with(&node, &Holdings::default());
        let says = json!({"Presence": {"presence": presence(HELD.0, "7WRKR1")}});
        let first = session.ask(&says);
        let refused = session.ask(&json!({ "Lands": to("tern") }));
        (first, refused, session.ask(&says))
    });
    let (first, refused, again) = asked.await.expect("it asks");
    assert_eq!(
        first,
        json!({"Ok": "Present"}),
        "its node keeps its presence"
    );
    assert_eq!(
        refused,
        json!({"Err": "an ask whether a carry would land opens a connection of its own"}),
        "wanted the ask on a held connection refused one of its own"
    );
    assert_eq!(
        again,
        json!({"Ok": "Present"}),
        "wanted the connection to stand and its presence to be taken again"
    );
}
