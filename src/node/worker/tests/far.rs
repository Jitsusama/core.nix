//! A quest its node's store doesn't hold, read through the worker
//! socket by a room's session: asked of the machine the node hangs
//! from, over the link that machine dialled, and answered as that
//! machine answers it.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::super::{Shared, document, hyphae, serve};
use super::reads::{client_of, room};
use crate::store::memory::Memory;

/// A quest the room's own store holds.
const SKIFF: &str = "QEST-20261124-SKIFF1";

/// A quest only the machine the room hangs from holds.
const OSPREY: &str = "QEST-20261101-OSPREY";

/// A plan of it.
const PLAN: &str = "plans/PLAN-20261101-FISHES.md";

/// How long a test waits on a line before it says none came.
const PATIENCE: Duration = Duration::from_secs(30);

/// Skiff as a room hanging from osprey, its node sharing a store that
/// holds its own quest alone: the asking process in a hold its node
/// started in the fence `said` names.
fn hanging(dir: &Path, said: &str) -> Shared<Memory> {
    let store = dir.join("quests");
    fs::create_dir_all(store.join(SKIFF)).expect("the quest's folder");
    let readme = "---\nstatus: active\n---\n# Skiff Rows Out\n";
    fs::write(store.join(SKIFF).join("README.md"), readme).expect("its README");
    let mut room = room(dir, Some(said));
    let index = Arc::new(hyphae::Hyphae::at(Some(store.clone())));
    room.documents = Arc::new(document::Documents::of(Some(store), Arc::clone(&index)));
    room.hyphae = index;
    room.lends_from = Some("osprey".into());
    room
}

/// The link osprey dialled, as its end of a `Carry` connection to
/// `room`'s node, opened saying `carry`, once the node carries.
async fn dialled(
    room: &Shared<Memory>,
    carry: &Value,
) -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf) {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, room.clone()));
    let (reading, mut writing) = ours.into_split();
    let mut lines = BufReader::new(reading).lines();
    said(&mut writing, carry).await;
    let first = heard(&mut lines).await;
    assert_eq!(first, json!({"Ok": "Carrying"}), "the node carries");
    (lines, writing)
}

/// Writes `line` to the node, as the link does.
async fn said(writing: &mut OwnedWriteHalf, line: &Value) {
    let line = format!("{line}\n");
    writing
        .write_all(line.as_bytes())
        .await
        .expect("the link says it");
}

/// The next line the node hands the link.
async fn heard(lines: &mut Lines<BufReader<OwnedReadHalf>>) -> Value {
    let line = tokio::time::timeout(PATIENCE, lines.next_line())
        .await
        .expect("the node says it in time")
        .expect("the connection holds")
        .expect("a line");
    serde_json::from_str(&line).expect("a line of JSON")
}

/// What `room` answers `asked`, the first and only ask of a connection
/// of its own, once it is asked for.
fn asking(room: &Shared<Memory>, asked: Value) -> tokio::task::JoinHandle<Value> {
    let mut client = client_of(room);
    tokio::task::spawn_blocking(move || client.ask(&asked))
}

/// What the link is handed while `asking` waits on it, failing fast
/// where `asking` is answered with the link handed nothing.
async fn handed(
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    asking: &mut tokio::task::JoinHandle<Value>,
) -> Value {
    tokio::select! {
        biased;
        handed = heard(lines) => handed,
        answered = asking => panic!("the link was handed nothing: {answered:?}"),
    }
}

/// Osprey's record of its quest, as its node's index holds it.
fn record() -> Value {
    json!({
        "key": format!("hypha:{OSPREY}"), "kind": "hypha", "id": OSPREY,
        "title": "Osprey Fishes the Bay", "status": "active", "priority": null,
        "parent": null, "documents": [{"name": PLAN, "size": 12}],
        "heard": 1_796_000_000_000_u64,
    })
}

// Hyphae step 2 (BRIF-20261201-KW38WA), 5 December 2026: a room's node
// holds the quests its room was given and no others, so a session
// there read nothing of any other quest: its node said only that its
// index holds none. KP0L6A's brief, change four: "a node that doesn't
// hold a quest asks the node it hangs from."
#[tokio::test]
async fn a_quest_a_rooms_node_doesnt_hold_is_asked_of_the_machine_it_hangs_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&room, &carry).await;

    let mut read = asking(&room, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": OSPREY, "by": "the worker's session in 5e551011",
        }}}),
        "the quest alone, and which hold of the room asked"
    );
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});
    said(&mut writing, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        answer,
        "the session reads the record as osprey answered it"
    );

    let named = json!({"Hyphae": {"quest": OSPREY, "document": PLAN}});
    let mut read = asking(&room, named);
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["document"]),
        (&json!(1), &json!(PLAN)),
        "a document is asked by its name: {asked}"
    );
    let answer = json!({"Ok": {"Hypha": {
        "record": record(), "document": {"Said": "# Fishes\n"},
    }}});
    said(&mut writing, &json!({"ask": 1, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        answer,
        "and read as osprey said it"
    );

    // What osprey refuses is said as what came of asking it.
    let mut read = asking(&room, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    let refusal = json!({"Err": "osprey answers skiff for a quest it was given"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "this node holds no {OSPREY} and asked osprey, the machine it hangs from: \
             osprey answers skiff for a quest it was given"
        )}),
        "osprey's refusal, and that it is osprey's"
    );

    // A record under another key than the quest's is no answer to it.
    let mut read = asking(&room, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    let mut other = record();
    other["key"] = json!("hypha:QEST-20261101-TERN01");
    let answer = json!({"Ok": {"Hypha": {"record": other}}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    let refused = read.await.expect("the reader's run");
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.ends_with("osprey answered another quest than was asked")),
        "a record keyed as another quest's is refused: {refused}"
    );

    // A quest the room's own store holds is its node's to answer, and
    // the link hears nothing of it: the next line it is handed is the
    // next quest asked of osprey.
    let own = asking(&room, json!({"Hyphae": {"quest": SKIFF}})).await;
    let own = own.expect("the reader's run");
    assert_eq!(
        own["Ok"]["Hypha"]["record"]["title"], "Skiff Rows Out",
        "the room's own quest is read from its own store: {own}"
    );
    let mut read = asking(&room, json!({"Hyphae": {"quest": OSPREY}}));
    let next = handed(&mut lines, &mut read).await;
    assert_eq!(
        (&next["ask"], &next["asked"]["Hypha"]["quest"]),
        (&json!(4), &json!(OSPREY)),
        "nothing of the room's own quest was handed: {next}"
    );
}

// HBZALA 8d55ded4, KP0L6A 0a6d7d6f: what a room's sessions cost the
// machine it hangs from is held to what that machine's link answers
// at once, and an ask past it is told to ask again, never queued on
// a machine that isn't the room's.
#[tokio::test]
async fn a_rooms_node_asks_the_machine_it_hangs_from_for_two_quests_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&room, &carry).await;
    let ask = json!({"Hyphae": {"quest": OSPREY}});

    let mut first = asking(&room, ask.clone());
    let one = handed(&mut lines, &mut first).await;
    let mut second = asking(&room, ask.clone());
    let two = handed(&mut lines, &mut second).await;
    assert_eq!((&one["ask"], &two["ask"]), (&json!(0), &json!(1)), "two");
    let third = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a third at once was handed: {handed}"),
        refused = asking(&room, ask.clone()) => refused,
    };
    assert_eq!(
        third.expect("the reader's run"),
        json!({"Err":
            "this node is asking osprey for as many quests as it asks at once; ask again"}),
        "a third is told to ask again, and osprey hears nothing of it"
    );

    // One answered frees its turn for the next.
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});
    said(&mut writing, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(first.await.expect("the reader's run"), answer, "answered");
    let mut next = asking(&room, ask);
    let three = handed(&mut lines, &mut next).await;
    assert_eq!(three["ask"], json!(2), "the next is asked: {three}");
    // Each still waiting is answered, so no reader outlives the test.
    for (ask, waiting) in [(1, second), (2, next)] {
        said(&mut writing, &json!({"ask": ask, "reply": answer})).await;
        assert_eq!(waiting.await.expect("the reader's run"), answer);
    }
}

// KP0L6A 3548e318, 0a6d7d6f: a link from before a quest's ask is
// handed none, and the session that asked is told so in the node's
// own words, with what to do about it, while the link's connection
// and every other ask it carries stand. So is a hold that reads no
// quest refused before anything is asked of anyone.
#[tokio::test]
async fn a_far_quest_is_refused_where_the_link_is_older_or_the_hold_reads_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(dir.path(), "\"fence\"");
    let older = json!({"Carry": {"machine": "osprey", "reopens": true}});
    let (mut lines, mut writing) = dialled(&room, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = asking(&room, json!({"Hyphae": {"quest": OSPREY}})) => refused,
    };
    assert_eq!(
        refused.expect("the reader's run"),
        json!({"Err": format!(
            "this node holds no {OSPREY} and asked osprey, the machine it hangs from: \
             osprey's link here is too old to carry a quest's ask"
        )}),
        "the node answers for the link, and writes it nothing"
    );
    // The connection stands: a steer asked next is handed and answered.
    let steer = crate::steer::Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let steering = room.asks.steer("osprey", steer);
    let mut steering = std::pin::pin!(steering);
    let steered = tokio::select! {
        biased;
        handed = heard(&mut lines) => handed,
        answered = &mut steering => panic!("the link was handed no steer: {answered:?}"),
    };
    assert_eq!(steered["ask"], json!(0), "the steer is handed: {steered}");
    said(
        &mut writing,
        &json!({"ask": 0, "reply": {"Ok": "Carrying"}}),
    )
    .await;
    assert!(
        tokio::time::timeout(PATIENCE, steering)
            .await
            .is_ok_and(|answered| answered.is_ok()),
        "and answered over the connection that stood"
    );

    // A strict hold reads no quest, here or there, and osprey is asked
    // nothing for it.
    let strict = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(strict.path(), "\"strict\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&room, &carry).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("osprey was asked for a strict hold: {handed}"),
        refused = asking(&room, json!({"Hyphae": {"quest": OSPREY}})) => refused,
    };
    let refused = refused.expect("the reader's run");
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.contains("runs in the strict fence")),
        "a strict hold is refused before anything is asked: {refused}"
    );
}
