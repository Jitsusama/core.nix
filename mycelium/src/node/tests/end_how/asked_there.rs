//! Who asked an end, read of another machine. A node says how its
//! own sessions stand, and who asked an end only of one that ended
//! on it, so whoever reads that of a session on another machine asks
//! the one node whose socket it reaches to ask there: over the link
//! that reaches the machine now, once, of the sessions it names. It
//! is answered what that machine said of those sessions alone, or
//! why not in words that open with the machine's name.

use tokio::io::{AsyncBufReadExt, BufReader};

use super::super::carried::{heard, said};
use super::super::lost_asked::{Link, handed_nothing, skiff_linked, terns_end};
use super::super::*;

// What sessions use there, asked the same way.
mod uses;

// A machine's own sessions, read of its own node.
mod own_sessions;

// A carry that machine says failed, beside how its session stands.
mod carry_said;
// A window joined back, asked of the machine that dialled.
mod joins_back;

/// What came first of a line said at a node's socket.
#[derive(Debug)]
enum Came {
    /// The node's answer to it.
    Answered(Value),
    /// What the node handed a link for it.
    Handed(Value),
}

/// The line that asks how each of `sessions` stands on `machine`.
fn on(machine: &str, sessions: &[&str]) -> Value {
    json!({"StandsOn": {"machine": machine, "sessions": sessions}})
}

/// What the link answers `handed`, an ask it was handed: `reply`.
fn replied(handed: &Value, reply: &Value) -> Value {
    json!({"ask": handed["ask"], "reply": reply})
}

/// What a node answers that says each session stands as `stands`.
fn standing(stands: &Value) -> Value {
    json!({"Ok": {"Stands": stands}})
}

/// The words `answer` refuses in, or none where it refuses nothing.
fn refused(answer: &Value) -> &str {
    answer["Err"].as_str().unwrap_or_default()
}

/// Puts `machine` at rest among those `skiff` links: its rest is
/// asked and then taken.
fn rests(skiff: &Shared<Memory>, machine: &str) {
    assert!(
        skiff.at_rest.ask(machine, "nothing is on it"),
        "{machine}'s rest is asked"
    );
    skiff.at_rest.taken(machine, 7).expect("and taken");
}

/// A connection to `skiff`'s own socket, as any client's.
fn at_socket(skiff: &Shared<Memory>) -> Link {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, skiff.clone()));
    let (reading, writing) = ours.into_split();
    (BufReader::new(reading).lines(), writing)
}

/// What comes first once a line is said at a node's socket: its
/// answer there, on `answers`, or what it hands the link whose
/// `lines` these are.
async fn first(answers: &mut Link, lines: &mut Link) -> Came {
    tokio::select! {
        answered = heard(&mut answers.0) => Came::Answered(answered),
        handed = heard(&mut lines.0) => Came::Handed(handed),
    }
}

/// What `skiff` answers `ask`, said at its own socket, and what it
/// handed tern's `link` for it, if anything: the link answers what
/// it is handed with `reply`.
async fn asked(
    skiff: &Shared<Memory>,
    link: &mut Link,
    ask: &Value,
    reply: &Value,
) -> (Value, Option<Value>) {
    let mut client = at_socket(skiff);
    said(&mut client.1, ask).await;
    match first(&mut client, link).await {
        Came::Answered(answer) => (answer, None),
        Came::Handed(handed) => {
            said(&mut link.1, &replied(&handed, reply)).await;
            (heard(&mut client.0).await, Some(handed["asked"].clone()))
        }
    }
}

// The reader of ended sessions runs on one machine and the sessions
// ended on others, whose nodes alone keep who asked each end: what
// it read of its own node said `unknown` of every one. Its node asks
// the machine over the link reaching it and passes on what that
// machine said of the sessions asked, and of no other.
#[tokio::test]
async fn how_sessions_stand_on_another_machine_is_passed_on_with_who_asked_each_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let ended = json!({"is": "ended", "since": "2026-12-16T07:00:00Z",
                       "by": ["own", "seen"], "how": "asked", "asked_by": "OAR001"});
    let said_there = json!({"0f01": ended, "0f02": {"is": "runs"},
                            "0f99": {"is": "ended", "since": "2026-12-16T08:00:00Z"}});
    let ask = on("tern", &["0f01", "0f02", "0f03"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&said_there)).await;

    assert_eq!(
        answer,
        standing(&json!({"0f01": ended, "0f02": {"is": "runs"}, "0f03": {"is": "unknown"}})),
        "each session asked as tern said it, one it left out not known, and none unasked"
    );
    assert_eq!(
        handed,
        Some(json!({"Stands": {"sessions": ["0f01", "0f02", "0f03"]}})),
        "tern is asked over its link, by the ids"
    );
    assert!(handed_nothing(&mut link.0).await, "and it is asked once");
}

// Whoever reads every machine's sessions names this node's own
// among them, and it answers as it does of its own sessions.
#[tokio::test]
async fn asked_of_its_own_machine_a_node_answers_as_of_its_own_sessions_and_asks_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let ask = on(&skiff.machine, &["0f10"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&json!({}))).await;

    assert_eq!(
        answer,
        standing(&json!({"0f10": {"is": "unknown"}})),
        "as its own socket answers how a session stands here"
    );
    assert_eq!(handed, None, "no link is asked");
}

// An ask of every ended session's machine names machines that are
// gone and machines whose link the node let rest to spare them: a
// read that dialled each would wake what was put to rest. A machine
// no link reaches is refused in words, and nothing is dialled.
#[tokio::test]
async fn a_machine_no_link_reaches_is_refused_by_name_and_one_at_rest_is_left_resting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;
    rests(&skiff, "heron");

    for machine in ["wren", "heron"] {
        let ask = on(machine, &["0f20"]);
        let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&json!({}))).await;
        let why = refused(&answer);
        assert!(
            why.starts_with(&format!("{machine} is reached by no link here now"))
                && why.contains("this ask dials none")
                && why.ends_with("ask again once `mycelium machines` says a link reaches it"),
            "refused by its name, saying what to do: {answer}"
        );
        assert_eq!(handed, None, "tern's link is asked nothing");
    }
    assert!(
        skiff.at_rest.of_machine("heron").is_some(),
        "heron rests yet: the ask dialled nothing"
    );
}

// A link's end runs apart from its node and is older after each
// update, and one from before the ask carries none: the machine was
// asked nothing, which reads as no word of its sessions.
#[tokio::test]
async fn a_machine_whose_link_is_from_before_the_ask_is_refused_by_name_and_handed_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &older).await;

    let ask = on("tern", &["0f30"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&json!({}))).await;

    let why = refused(&answer);
    assert!(
        why.starts_with("tern's link here is too old to carry an ask how sessions stand")
            && why.ends_with("`mycelium stood tern` says the build it runs"),
        "refused by its name, saying what to read: {answer}"
    );
    assert_eq!(handed, None, "the link is handed nothing it can't read");
}

// A link carries what its far end holds an ask to, and that end
// would refuse more; the node says so itself, before it asks.
#[tokio::test]
async fn more_sessions_than_a_link_carries_are_refused_by_the_machines_name_before_it_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let many: Vec<String> = (0..257).map(|one| format!("0f{one:04}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let long = "f".repeat(129);
    for sessions in [many.as_slice(), &[long.as_str()]] {
        let ask = on("tern", sessions);
        let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&json!({}))).await;
        let why = refused(&answer);
        assert!(
            why.starts_with("tern is asked how 256 sessions stand at most in one ask")
                && why.contains("128 bytes")
                && why.ends_with("ask of fewer in each ask, by their ids"),
            "refused by its name, saying what to do: {answer}"
        );
        assert_eq!(handed, None, "the link is asked nothing");
    }
}

// What comes back was chosen word by word on the other machine, and
// whoever asked reads it here as this node's answer. Words shaped as
// no node says them, an answer to something else and that machine's
// own refusal each pass on nothing it said of a session.
#[tokio::test]
async fn what_another_machine_answers_out_of_shape_is_refused_by_its_name_and_none_passed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let steers = json!({"0f40": {"is": "ended", "since": "2026-12-16T07:00:00Z",
                                 "how": "asked", "asked_by": "OAR\u{1b}[2J"}});
    let long = json!({"0f40": {"is": "carried", "to": "t".repeat(129)}});
    let shaped = "tern answered how sessions stand in words shaped as no node says them";
    let other = "tern answered how sessions stand with an answer to something else";
    let answers = [
        (standing(&steers), shaped),
        (standing(&long), shaped),
        (json!({"Ok": "Carrying"}), other),
        (
            json!({"Err": "nothing proved who\u{1b}[2J asks"}),
            "tern answered nothing of how sessions stand there: nothing proved who [2J asks",
        ),
    ];
    for (reply, opens) in answers {
        let ask = on("tern", &["0f40"]);
        let (answer, handed) = asked(&skiff, &mut link, &ask, &reply).await;
        let why = refused(&answer);
        assert!(
            why.starts_with(opens) && why.contains("ask again"),
            "refused by its name, and what it said steers no terminal: {answer}"
        );
        assert!(handed.is_some(), "tern was asked");
    }
}

// A link carries one machine's asks in the order they came, and a
// reader started twice would keep two of these waiting on it at
// once. One is out to a machine at a time: a second is refused
// while it is, and asked once it is answered.
#[tokio::test]
async fn a_second_ask_of_a_machine_is_refused_while_one_is_out_and_asked_once_that_is_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let mut one = at_socket(&skiff);
    said(&mut one.1, &on("tern", &["0f51"])).await;
    let came = first(&mut one, &mut link).await;
    let (second, handed) = asked(
        &skiff,
        &mut link,
        &on("tern", &["0f52"]),
        &standing(&json!({})),
    )
    .await;
    let why = refused(&second);
    assert!(
        why.starts_with("tern is being asked how sessions stand there for another ask")
            && why.ends_with("ask again once that one is answered"),
        "the second is refused by the machine's name while the first is out: {second}"
    );
    assert_eq!(handed, None, "and the link is handed no second ask");

    let Came::Handed(out) = came else {
        panic!("the first was handed to tern's link: {came:?}");
    };
    let runs = json!({"0f51": {"is": "runs"}});
    said(&mut link.1, &replied(&out, &standing(&runs))).await;
    assert_eq!(
        heard(&mut one.0).await,
        standing(&runs),
        "the first is answered"
    );
    let parked = json!({"0f52": {"is": "parked"}});
    let ask = on("tern", &["0f52"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&parked)).await;
    assert_eq!(
        answer,
        standing(&parked),
        "and the next is asked and answered"
    );
    assert!(handed.is_some(), "over the link");
}
