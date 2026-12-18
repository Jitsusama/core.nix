//! A machine's starts asked stopped, resumed or listed through the
//! worker socket: asked of the machine that made this one, naming
//! the machine whose starts they are, for a hold its node says it
//! started looser than strict, and for no other.
//!
//! Where the person works, their own login or an agent shown
//! unfenced has a machine's starts stopped, resumed or listed. A
//! session on a worker machine reaches its node by the worker socket
//! alone, which took no such ask, so a cell that had to hold a
//! machine's starts could do it from the person's machine and from
//! no machine in the cloud.

// The hour's moves, asked of the machine that made this one.
mod moves;

use tokio::io::{AsyncWriteExt as _, BufReader, Lines};
use tokio::net::unix::OwnedReadHalf;

use super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;
use crate::declared::Kind;
use crate::node::tests::carried::{carried, handed, heard, said};

/// How long a case waits on an answer before failing.
const PATIENCE: Duration = Duration::from_secs(30);

/// What the link with kestrel, which made skiff, says as it
/// connects: that it carries an ask of a machine's starts, and that
/// it carries one that names a machine only where `named`.
fn carries(named: bool) -> Value {
    let mut carry = json!({"Carry": {"machine": "kestrel", "reopens": true, "starts_of": true}});
    if named {
        carry["Carry"]["starts_named"] = json!(true);
    }
    carry
}

/// An ask of tern's starts, as a session says it at the worker
/// socket.
fn of_terns(act: &str) -> Value {
    json!({"StartsOf": {"machine": "tern", "act": act}})
}

/// How an ask of tern's starts ended, as its asker hears it.
fn ended(how: &Value) -> Value {
    json!({"Ok": {"StartsOf": {"machine": "tern", "ended": how}}})
}

/// What skiff's node answers this process, which runs in the hold
/// `5e551011`, asking `asked` at its worker socket on a connection
/// of its own.
async fn asks(skiff: &Shared<Memory>, asked: &Value) -> Value {
    let mut session = BufReader::new(served(skiff, &Holdings::default()));
    let line = format!("{asked}\n");
    let asking = session.get_mut().write_all(line.as_bytes());
    asking.await.expect("the session asks");
    let mut answer = String::new();
    let read = tokio::time::timeout(PATIENCE, session.read_line(&mut answer)).await;
    read.expect("the node answers in time")
        .expect("its answer reads");
    serde_json::from_str(&answer).expect("a line of JSON")
}

/// Why skiff's node took the ask `asked` to no machine, where it is
/// handed to no link.
async fn unasked(
    skiff: &Shared<Memory>,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    asked: &Value,
) -> String {
    let answer = tokio::select! {
        biased;
        handed = heard(lines) => panic!("what the node refuses was handed on: {handed}"),
        answer = asks(skiff, asked) => answer,
    };
    let why = &answer["Ok"]["StartsOf"]["ended"]["unasked"]["why"];
    why.as_str()
        .unwrap_or_else(|| panic!("it is ended as asked of no machine: {answer}"))
        .to_owned()
}

#[tokio::test]
async fn a_session_has_a_machines_starts_stopped_by_the_machine_that_made_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let (mut lines, mut writing) = carried(&skiff, &carries(true)).await;
    let before = crate::lines::said().len();
    for (act, how) in [
        ("stop", json!({"stopped": {"newest": []}})),
        ("list", json!({"stopped": {"newest": []}})),
        ("resume", json!({"allowed": {"newest": []}})),
    ] {
        let asked = of_terns(act);
        let mut asking = std::pin::pin!(asks(&skiff, &asked));
        let handed = handed(&mut lines, &mut asking).await;
        assert_eq!(
            handed["asked"],
            json!({"StartsOf": {"machine": "tern", "act": act}}),
            "the link with the machine that made skiff is handed it, tern named: {handed}"
        );
        let there = ended(&how);
        said(
            &mut writing,
            &json!({"ask": handed["ask"], "reply": there.clone()}),
        )
        .await;
        assert_eq!(
            asking.await,
            there,
            "and the session hears how tern's starts stand, as that machine said"
        );
    }
    // What that machine refuses is said as refused, in its words.
    let asked = of_terns("resume");
    let mut asking = std::pin::pin!(asks(&skiff, &asked));
    let handed = handed(&mut lines, &mut asking).await;
    let refused = "kestrel keeps no agent's word as what stopped tern's starts by name";
    said(
        &mut writing,
        &json!({"ask": handed["ask"], "reply": {"Err": refused}}),
    )
    .await;
    assert_eq!(
        asking.await,
        ended(&json!({"refused": {"why": refused}})),
        "a refusal of the machine that made skiff reaches the session as one"
    );
    let log: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    for act in ["stop", "list", "resume"] {
        let line =
            format!("5e551011 asks kestrel, which made skiff, to {act} agents' starts on \"tern\"");
        assert!(
            log.contains(&line),
            "skiff's log says which hold asked which of which machine: {log:?}"
        );
    }
}

// The machine that made a worker takes the ask as an agent's on the
// word of that worker's node, so the node asks for no hold it
// started strict itself, and for no ask that says a machine it comes
// from, which a link's end says and no session.
#[tokio::test]
async fn a_strictly_fenced_hold_has_no_machines_starts_stopped_and_is_asked_of_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let (mut lines, _writing) = carried(&skiff, &carries(true)).await;
    let from = json!({"StartsOf": {"machine": "tern", "act": "stop", "from": "kestrel"}});
    let said_from = unasked(&skiff, &mut lines, &from).await;
    assert!(
        said_from.ends_with("which only a link's end says; ask again leaving that out"),
        "an ask that says a machine it comes from is no session's: {said_from}"
    );
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    for act in ["stop", "list", "resume"] {
        let strict = unasked(&skiff, &mut lines, &of_terns(act)).await;
        assert_eq!(
            strict,
            "this node says 5e551011 runs strictly fenced, so 5e551011 has no machine's \
             starts stopped, resumed or listed: only a hold its node says it started looser \
             than strict asks that",
            "a strictly fenced hold asks no machine to {act} them"
        );
    }
}

// A link runs apart from its node and is older after each update. One
// from before an ask of starts named a machine reads that ask as its
// own machine's, or not at all, so it is handed none.
#[tokio::test]
async fn a_link_that_never_said_it_carries_a_named_ask_of_starts_is_handed_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    assert_eq!(
        asks(&skiff, &of_terns("stop")).await,
        ended(&json!({"unreached": {"why": "no link reaches kestrel now"}})),
        "with no link to the machine that made skiff, none is reached"
    );
    let (mut lines, _writing) = carried(&skiff, &carries(false)).await;
    let asked = of_terns("stop");
    let answer = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        answer = asks(&skiff, &asked) => answer,
    };
    assert_eq!(
        answer,
        ended(&json!({"too-old": {
            "why": "kestrel's link here is too old to carry an ask of a room's starts"
        }})),
        "the node answers the ask itself, and writes the link nothing"
    );
}
