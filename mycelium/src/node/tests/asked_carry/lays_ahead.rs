//! What skiff's node does asked, at its own socket, to have tern lay
//! the pass ahead of a session that runs on skiff, or drop that
//! landing: whom it asks for, what it says of the session, and how
//! it waits on tern's answer through a link that drops.
//!
//! Each ask is said as the JSON a client writes, and tern's link is
//! a connection the test holds that says by its words that it
//! carries the ask, so what a case holds is what a node and a link
//! of any build would hear and say.

use super::super::carried::{carried, handed as hears, said as says};
use super::super::entries_afar::asks_as;
use super::super::entries_said::{Said, next, skiff_unserved};
use super::super::makers::{Keeps, a_machine};
use super::super::recalled::socket_in;
use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// The session skiff's pi [`P7001`] runs, strictly fenced.
const SESSION: &str = "s-harbour";

/// Why skiff asks no machine that an ask names past its bounds.
const NAMED_LONG: &str = "skiff asks no machine to lay a pass ahead by a name that is none or \
                          past 253 bytes, or of a hypha or session past 128 or by no folder's \
                          name; name the machine the pass went to, its hypha and its session";

/// Why skiff asks nothing of itself.
const ITSELF: &str = "skiff is the machine that session runs on, so no pass lies here ahead of \
                      it; name the machine the pass went to";

/// Why skiff asks for no session but the asker's own.
const ANOTHERS: &str = "skiff asks a pass laid ahead for the person, its node's own programs, \
                        or a session of its own scratch, and this asker is none of them; ask \
                        it as the session whose scratch went ahead";

/// Why skiff asks for no session that doesn't stand on it.
const NOT_HERE: &str = "skiff doesn't hold that session as standing here, so it asks no pass \
                        laid ahead of it; ask it of the node where that session runs";

/// What skiff says where no link reaches tern.
const UNREACHED: &str = "skiff asked nothing, so no pass was laid; ask again once a link \
                         reaches that machine: no link reaches tern now";

/// What skiff says of an answer of tern's that says more than a lay
/// does.
const PAST_A_LAY: &str = "tern answered more than a lay says, a why past 240 bytes or trees \
                          past 2048, so skiff hands none of it on; ask again, which lays \
                          nothing twice";

/// What skiff says where the link that took its ask dropped and no
/// link held for it.
const NO_LINK_HELD: &str = "skiff heard no answer to its ask and no link held to tern for it, \
                            so the lay may be running there; ask again once a link reaches \
                            it, which lays nothing twice: the link to tern dropped before it \
                            answered";

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries an ask to lay a pass
/// ahead.
fn terns_end() -> Value {
    json!({"Carry": {"machine": "tern", "lays_ahead": true}})
}

/// What tern answers a lay of pass 3.
fn laid() -> Value {
    json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}})
}

/// The ask of tern for [`SESSION`]'s pass.
fn of_harbour() -> Value {
    json!({"quest": HARBOUR, "session": SESSION, "to": "tern"})
}

/// What tern's link is handed of [`of_harbour`]: the session's
/// fence as skiff reads it, and no machine, which tern's own end
/// says.
fn handed_of_harbour() -> Value {
    json!({"LayAhead": {"quest": HARBOUR, "session": SESSION, "fence": "strict"}})
}

/// Stands `session` on skiff, strictly fenced, as its node's record
/// holds it.
fn stands_here(node: &Shared<Memory>, session: &str, owner: i32) {
    let owner = json!({"pid": owner, "startTicks": started_at(owner)});
    let at = jiff::Timestamp::now().to_string();
    let says = json!({"session": session, "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "listening", "fence": "strict", "at": at,
                      "quest": HARBOUR, "owner": owner});
    node.store.start_here(session, says, true);
    node.read_sessions();
}

/// Has this process ask below the pi [`P7001`] from here on, which
/// runs [`SESSION`] and holds its log open: the node then proves
/// its asker that session.
fn asks_as_harbour(dir: &Path) {
    let socket = socket_in(dir);
    asks_below(&socket, P7001);
    holds_log(&socket, P7001, SESSION);
}

/// Hands `node` an ask to lay a pass ahead that says `asked`, on a
/// connection of its own as a client writes it, and answers what
/// the node says there.
async fn asks(node: &Shared<Memory>, asked: &Value) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    let line = format!("{}\n", json!({ "LayAhead": asked }));
    (asking.write_all(line.as_bytes()).await).expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// What `node` answers an ask to lay a pass ahead that says `asked`.
async fn answers(node: &Shared<Memory>, asked: &Value) -> Value {
    next(&mut asks(node, asked).await).await
}

/// What `node` answers [`of_harbour`] where tern's link, which is
/// handed the ask, answers it `reply`.
async fn answers_where_tern_says(node: &Shared<Memory>, reply: Value) -> Value {
    let (mut lines, mut writing) = carried(node, &terns_end()).await;
    let mut said = asks(node, &of_harbour()).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    says(&mut writing, &json!({"ask": handed["ask"], "reply": reply})).await;
    answer.await
}

// What sends a session's scratch ahead runs on the machine the
// session runs on, and only the landing's node can lay what it
// sent. So it asks its own node, which asks the landing's over
// their link: of the session named, in the fence the node itself
// reads it running in, whatever the asker says. What the landing
// answers is handed on as it said it, and a drop goes the same
// road.
#[tokio::test]
async fn a_node_asks_the_landing_to_lay_the_pass_ahead_of_a_session_that_runs_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;

    let mut asked = of_harbour();
    asked["fence"] = json!("none");
    let mut said = asks(&node, &asked).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["asked"],
        handed_of_harbour(),
        "tern is asked of the session named, in the fence skiff reads it in"
    );
    let reply = json!({"ask": handed["ask"], "reply": {"Ok": laid()}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({"Ok": laid()}),
        "what tern says stands laid is handed on as it said it"
    );

    let mut drops = of_harbour();
    drops["drop"] = json!(true);
    let mut said = asks(&node, &drops).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    let mut dropping = handed_of_harbour();
    dropping["LayAhead"]["drop"] = json!(true);
    assert_eq!(handed["asked"], dropping, "a drop is asked as one");
    let why = "tern reads that session as standing here";
    let reply = json!({"ask": handed["ask"], "reply": {"Err": why}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({"Err": why}),
        "what tern refuses is said in tern's words"
    );
}

// Who may have a pass laid: the person and the node's own programs
// for any session that stands here, and a session for itself alone,
// so one session has no other's landing laid or dropped. And only
// for a session this node holds as standing here: of one that runs
// elsewhere its word of the fence would be a guess.
#[tokio::test]
async fn a_node_asks_for_a_session_that_stands_on_it_and_a_session_asks_for_itself_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);
    stands_here(&node, "s-wren", P7002);
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    let mut elsewhere = of_harbour();
    elsewhere["session"] = json!("s-heron");
    assert_eq!(
        answers(&node, &elsewhere).await,
        json!({"Err": NOT_HERE}),
        "the person asks for no session that doesn't stand here"
    );

    asks_as_harbour(dir.path());
    let mut anothers = of_harbour();
    anothers["session"] = json!("s-wren");
    assert_eq!(
        answers(&node, &anothers).await,
        json!({"Err": ANOTHERS}),
        "a session asks for no other that stands here"
    );
    let mut said = asks(&node, &of_harbour()).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        (&handed["ask"], &handed["asked"]),
        (&json!(0), &handed_of_harbour()),
        "the first ask tern's link is handed is the session's own"
    );
}

// On a machine no person works on every asker is judged an agent's.
// There a process of the node's account that nothing marks as a
// session's asks for any session that stands on it, as the end of a
// link is read, and one a fence marks, proved no session, for none.
#[tokio::test]
async fn where_no_person_works_the_nodes_account_asks_for_any_and_a_fenced_process_for_none() {
    for (a_sessions, wanted) in [(false, UNREACHED), (true, ANOTHERS)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (node, _) = a_machine(dir.path(), Keeps::AsAWorker, false);
        asks_as(dir.path(), a_sessions);
        stands_here(&node, SESSION, P7001);
        assert_eq!(
            answers(&node, &of_harbour()).await,
            json!({ "Err": wanted }),
            "a session's own process {a_sessions}: only the first is asked for, of no link"
        );
    }
}

// A machine's name goes into what the node says, and a hypha and a
// session to the landing's program, so none is taken past its
// bound; and no pass lies ahead of a session on the machine it runs
// on. Each is refused in a line that says what to name, and tern's
// link is handed nothing.
#[tokio::test]
async fn an_ask_to_lay_that_names_no_landing_or_more_than_its_bounds_asks_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    let named = |quest: &str, session: &str, machine: &str| json!({"quest": quest, "session": session, "to": machine});
    let long = "t".repeat(254);
    let past = "s".repeat(129);
    for asked in [
        named(HARBOUR, SESSION, ""),
        named(HARBOUR, SESSION, "te rn"),
        named(HARBOUR, SESSION, "tern\n"),
        named(HARBOUR, SESSION, &long),
        named(HARBOUR, &past, "tern"),
        named(HARBOUR, "--dropped", "tern"),
        named(&past, SESSION, "tern"),
        named("../QEST", SESSION, "tern"),
    ] {
        assert_eq!(
            answers(&node, &asked).await,
            json!({"Err": NAMED_LONG}),
            "refused in the one line: {}",
            asked.to_string().chars().take(80).collect::<String>()
        );
    }
    assert_eq!(
        answers(&node, &named(HARBOUR, SESSION, "skiff")).await,
        json!({"Err": ITSELF}),
        "skiff asks nothing of itself"
    );
    let mut said = asks(&node, &of_harbour()).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["ask"],
        json!(0),
        "the first ask tern's link is handed is the one named well"
    );
}

// Where no link reaches the landing, or the link here was started
// before the ask and can't read it, that machine was asked nothing,
// and the asker is told so and what to do.
#[tokio::test]
async fn an_ask_to_lay_that_reaches_no_link_that_carries_it_says_nothing_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);
    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({ "Err": UNREACHED }),
        "no link reaches tern"
    );
    let from_before = json!({"Carry": {"machine": "tern", "settles": true}});
    let _link = carried(&node, &from_before).await;
    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Err": "tern's link here is from before this ask, so tern was asked nothing \
                       and laid no pass; send nothing ahead and carry without a pass"}),
        "a link that said no `lays_ahead` as it connected is handed none"
    );
}

// The landing chooses what it answers, and the asker reads it as
// that machine's word of what stands there. So the node hands on an
// answer only where it is a lay's and says no more than one, a why
// of 240 bytes at the most and trees of 2048 as written.
#[tokio::test]
async fn an_answer_that_is_no_lays_or_says_more_than_one_is_handed_on_as_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);
    let why = |long: usize| json!({"Ok": {"LaidAhead": {"why": "y".repeat(long)}}});
    assert_eq!(
        answers_where_tern_says(&node, why(241)).await,
        json!({"Err": PAST_A_LAY}),
        "an answer with a why past its bound is handed on as none"
    );
    let trees = |long: usize| json!({"Ok": {"LaidAhead": {"pass": 3, "trees": "t".repeat(long)}}});
    assert_eq!(
        answers_where_tern_says(&node, trees(2047)).await,
        json!({"Err": PAST_A_LAY}),
        "and so is one whose trees, written, are past theirs"
    );
    assert_eq!(
        answers_where_tern_says(&node, trees(2046)).await,
        trees(2046),
        "trees at their bound are handed on as they were said"
    );
    assert_eq!(
        answers_where_tern_says(&node, why(240)).await,
        why(240),
        "one at its bound is handed on as it was said"
    );
    assert_eq!(
        answers_where_tern_says(&node, json!({"Ok": "Noted"})).await,
        json!({"Err": "tern answered what is no lay's answer, so skiff can't say what it \
                       laid; ask again, which lays nothing twice"}),
        "an answer that is no lay's is said so"
    );
}

// A laying runs seconds to minutes, and the link may drop under it.
// The run goes on at the landing, so the node asks again as a link
// takes that machine's asks, which joins that run: the asker hears
// the pass stand through a link that dropped, and nothing but a
// link's coming asks again.
#[tokio::test]
async fn an_ask_whose_link_dropped_is_asked_again_as_a_link_reaches_the_landing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);

    let (mut lines, writing) = carried(&node, &terns_end()).await;
    let mut said = asks(&node, &of_harbour()).await;
    let mut answer = std::pin::pin!(next(&mut said));
    let _handed = hears(&mut lines, &mut answer).await;
    drop((lines, writing));

    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    let handed = hears(&mut lines, &mut answer).await;
    assert_eq!(
        handed["asked"],
        handed_of_harbour(),
        "the link that reaches tern next is handed the same ask"
    );
    let reply = json!({"ask": handed["ask"], "reply": {"Ok": laid()}});
    says(&mut writing, &reply).await;
    assert_eq!(
        answer.await,
        json!({"Ok": laid()}),
        "and its answer is the asker's"
    );
    // Which of the two asks again is the drop's timing, and either
    // joins the run there: the node, where it heard the link go
    // before another took tern's asks, or the link's own asking,
    // where another had them already as the first let go.
    let asked_here = "an ask to lay a pass ahead lost its link to tern unanswered and a link \
                      reaches it again, so it is asked again, which joins what runs there";
    let by_its_link = "the link to tern dropped what was asked of it before it answered, \
                       and another reaches it now, so it is asked once more";
    let again: Vec<String> = ([asked_here, by_its_link].iter())
        .flat_map(|line| crate::lines::said_holding(line))
        .collect();
    assert!(
        again == [asked_here] || again == [by_its_link],
        "the log says once that it asked again, and why: {again:?}"
    );
}

// An asker is never left with silence. Where no link takes the
// landing's asks within the time a machine whose link went still
// counts as linked, and where three links in turn each dropped the
// ask, it is told the lay may be running there and what to do.
#[tokio::test]
async fn an_ask_no_link_holds_for_is_told_the_lay_may_run_there_yet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_unserved(dir.path());
    stands_here(&node, SESSION, P7001);

    let mut link = Some(carried(&node, &terns_end()).await);
    let mut said = asks(&node, &of_harbour()).await;
    {
        let mut answer = std::pin::pin!(next(&mut said));
        for nth in 1..=3 {
            let mut took = link.take().expect("a link stands for each ask");
            let _handed = hears(&mut took.0, &mut answer).await;
            // The link that took the ask goes, and but for the last a
            // link takes tern's asks after it.
            drop(took);
            if nth < 3 {
                link = Some(carried(&node, &terns_end()).await);
            }
        }
        assert_eq!(
            answer.await,
            json!({"Err": NO_LINK_HELD}),
            "three links each dropped it, and it is asked of no fourth"
        );
    }

    let (mut lines, writing) = carried(&node, &terns_end()).await;
    let mut said = asks(&node, &of_harbour()).await;
    {
        let mut answer = std::pin::pin!(next(&mut said));
        let _handed = hears(&mut lines, &mut answer).await;
    }
    drop((lines, writing));
    // The clock stands still but for what waits on it, so the 150
    // seconds the node waits for a link pass at once, and none comes.
    tokio::time::pause();
    let waited = tokio::time::timeout(Duration::from_secs(200), said.next_line()).await;
    tokio::time::resume();
    let heard = waited
        .expect("the node answers once its wait for a link is over")
        .expect("the node's line is read")
        .expect("the node says a line before it hangs up");
    let unanswered: Value = serde_json::from_str(&heard).expect("the node says JSON");
    assert_eq!(
        unanswered,
        json!({"Err": NO_LINK_HELD}),
        "no link took tern's asks in the time its link still counts"
    );
}
