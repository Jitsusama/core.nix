//! The tests of what a session told to carry is told of the bulk
//! road: that the node which tells it sends the parts of its scratch
//! to the machine it goes to. The node says so only where that
//! machine declares that it takes a bulk stream and a way this node
//! keeps to it carries one, and it is only ever the node's own word:
//! nothing whoever asks the carry said of it is written.

use super::bulk_sent::line_to;
use super::*;
use crate::link::dial::bulk::Unborne;

mod ahead_asked;
mod ahead_own;
mod ahead_said;
mod ahead_sent;

/// `machine` as it says, in the word that crosses the wire, that its
/// node takes a bulk stream.
fn taking_bulk(mut machine: facts::Machine) -> facts::Machine {
    let said = machine.declared.take().unwrap_or_default();
    let mut said = serde_json::to_value(said).expect("what it declares is written");
    said["takes_bulk"] = json!(true);
    machine.declared = Some(serde_json::from_value(said).expect("and read again"));
    machine
}

/// What tern's node answers a lay where pass `pass` stands laid
/// there with nothing new to lay.
fn laid(pass: u64) -> Value {
    json!({"Ok": {"LaidAhead": {"pass": pass, "files": 0, "bytes": 0}}})
}

/// Tern's end of its link with `node`, of a build that weighs an
/// arrival and carries an ask to lay a pass ahead and one to hold
/// a hypha for it ([`tern_lays_as`]).
async fn tern_lays(node: &Shared<Memory>, lays: Vec<Value>) -> mpsc::UnboundedReceiver<Value> {
    let carries = json!({"machine": "tern", "weighs": true, "lays_ahead": true,
                         "binds_ahead": true});
    tern_lays_as(
        node,
        &carries,
        json!({"Ok": {"LaidAhead": {"bound": true}}}),
        lays,
    )
    .await
}

/// Tern's end of its link with `node`, which says as it connects
/// that it carries what `carries` says. It answers each ask to hold
/// a hypha for a pass with `holds`, each lay asked of it the next
/// of `lays`, the last of them from then on, and lets every arrival
/// it is asked to weigh; what it was asked to hold or lay comes out
/// of what this hands back, an ask each.
async fn tern_lays_as(
    node: &Shared<Memory>,
    carries: &Value,
    holds: Value,
    mut lays: Vec<Value>,
) -> mpsc::UnboundedReceiver<Value> {
    let carries = json!({ "Carry": carries });
    let (mut lines, mut writing) = carried::carried(node, &carries).await;
    let (handed, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            let reply = if asked["asked"].get("LayAhead").is_none() {
                serde_json::from_str(weighed::WEIGHED).expect("a reply is JSON")
            } else if asked["asked"]["LayAhead"]["bind"] == true {
                let _ = handed.send(asked["asked"].clone());
                holds.clone()
            } else {
                let _ = handed.send(asked["asked"].clone());
                if lays.len() > 1 {
                    lays.remove(0)
                } else {
                    lays[0].clone()
                }
            };
            let answer = json!({"ask": asked["ask"], "reply": reply});
            carried::said(&mut writing, &answer).await;
        }
    });
    asks
}

/// Waits until a stand-in for the harness says, through the pipe
/// `began`, that it runs. One never run fails its case here, the
/// read of the pipe let go and `node` stopped first so the case
/// ends: a carry the node went on to make with no pass waits on its
/// session for as long as its order stands, and a case that fails
/// ends only once what its node began has.
async fn harness_began(node: &Shared<Memory>, began: PathBuf) {
    let pipe = began.clone();
    let running = tokio::task::spawn_blocking(move || fs::read(pipe));
    let Ok(read) = tokio::time::timeout(PATIENCE, running).await else {
        // A pipe opened to write lets go whoever waits to read it.
        fs::write(&began, "").expect("the pipe is let go");
        weighed::stopped(node);
        panic!("the harness was run for no pass");
    };
    (read.expect("the pipe is read")).expect("the harness says it began");
}

/// What the one steer HARBOR was told says of the bulk road, once a
/// node on skiff whose socket is `socket` carried it to tern to ease
/// itself, tern being `tern` and `way` the way skiff keeps to it,
/// where it keeps one.
async fn told_of_bulk(
    socket: &Path,
    tern: facts::Machine,
    way: Option<Result<(), Unborne>>,
) -> Vec<Value> {
    let shared = easing_skiff(socket, &["remote"]).await;
    shared
        .store
        .put_machine(&tern)
        .expect("what tern said is kept");
    let _way = way.map(|carries| shared.run.ways.keeping(line_to("tern", carries)));
    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Ok(()),
        "the carry is made"
    );
    held_in(&inboxes(socket).join("HARBOR"))
        .iter()
        .map(|steer| steer["bulk"].clone())
        .collect()
}

// The harness packs a scratch past one archive in parts only where
// its node says it sends them, and the node sends them only by a way
// that carries a bulk stream to a machine that lands one.
#[tokio::test]
async fn a_session_told_to_carry_is_told_its_node_sends_parts_where_a_way_carries_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let tern = taking_bulk(fenced("tern", &["remote"]));

    let told = told_of_bulk(&socket, tern, Some(Ok(()))).await;

    assert_eq!(
        told,
        [json!(true)],
        "the one steer says skiff's node sends a scratch's parts to tern"
    );
}

// Parts packed for a machine that lands no bulk stream would lie on
// the machine left with the one archive unmade, so a way that
// carries one says nothing where the machine doesn't declare it.
#[tokio::test]
async fn a_machine_that_declares_no_bulk_stream_is_sent_no_parts_by_any_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let tern = fenced("tern", &["remote"]);

    let told = told_of_bulk(&socket, tern, Some(Ok(()))).await;

    assert_eq!(
        told,
        [Value::Null],
        "the one steer says nothing of parts, tern declaring no bulk stream"
    );
}

// Nor where the machine lands one and this node has no way that
// carries one to it: none kept at all, or a provider's program
// whose way holds no name yet, which carries none.
#[tokio::test]
async fn a_machine_no_way_carries_a_bulk_stream_to_is_sent_no_parts() {
    for (name, way) in [("none", None), ("unnamed", Some(Err(Unborne::Unnamed)))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let tern = taking_bulk(fenced("tern", &["remote"]));

        let told = told_of_bulk(&socket, tern, way).await;

        assert_eq!(
            told,
            [Value::Null],
            "the one steer says nothing of parts, the way to tern being {name}"
        );
    }
}

// The word is the node's to lay: a session that says it of a
// machine this node sends no parts to has its carry made, and is
// told nothing of parts.
#[tokio::test]
async fn an_askers_word_that_parts_are_sent_is_never_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    asks_below(&socket, P7003);
    let ordered = Request::Steer(Tell::to(
        "harbor",
        json!({"act": "self-carry", "to": "tern", "why": "it needs the camera",
                      "bulk": true}),
    ));

    assert!(
        matches!(
            ask(socket.clone(), ordered).await,
            Ok(Response::Steered { .. })
        ),
        "the carry is made"
    );

    let told = held_in(&inboxes(&socket).join("HARBOR"));
    assert_eq!(
        told.iter().map(|steer| &steer["bulk"]).collect::<Vec<_>>(),
        [&Value::Null],
        "the one steer says nothing of parts, whatever its session said"
    );
}
