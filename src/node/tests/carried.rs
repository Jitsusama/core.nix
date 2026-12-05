//! The tests of what a node hands the link another machine dialled, on
//! the `Carry` connection that link opens ([`crate::link::carried`]),
//! by what the link said it carries as it connected.

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::*;

/// A node of the realm `work` on skiff, sharing and serving nothing.
fn node(dir: &Path) -> Shared<Memory> {
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let node = (membership.hello(), dir.join("node"));
    Shared::of(
        Memory::default(),
        node,
        bare(dir.join("steer"), None),
        to_dial,
    )
    .0
}

/// A link's end of a `Carry` connection to `shared`'s node, opened
/// saying `carry`, once the node has said it carries.
async fn carried(
    shared: &Shared<Memory>,
    carry: &Value,
) -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf) {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, shared.clone()));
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

// Hyphae step 2 (BRIF-20261201-KW38WA), 5 December 2026: a link process
// older than a quest's ask can't read one, and the line ended its
// connection and with it every ask and lend the link carried. A link
// runs apart from its node and is older after each update, so one
// session asking for quests kept a machine's starts and lends failing
// (our council 000025; KP0L6A 3548e318).
#[tokio::test]
async fn a_link_that_doesnt_say_it_carries_a_quests_ask_is_handed_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let quest = "QEST-20261124-SKIFF1";
    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (mut lines, mut writing) = carried(&shared, &older).await;
    // A steer the link carries waits on its answer meanwhile.
    let steer = Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let mut steering = std::pin::pin!(shared.asks.steer("tern", steer.clone()));
    let steered = tokio::select! {
        biased;
        steered = heard(&mut lines) => steered,
        answered = &mut steering => panic!("the link was handed no steer: {answered:?}"),
    };
    assert_eq!(steered["ask"], json!(0), "the steer is handed: {steered}");
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.hypha("tern", quest, None, "5e551011") => refused,
    };
    assert_eq!(
        refused,
        Err("tern's link here is too old to carry a quest's ask".to_owned()),
        "the node answers the ask itself, and writes the link nothing"
    );
    // The connection stands, and the steer that waited is answered.
    said(
        &mut writing,
        &json!({"ask": 0, "reply": {"Ok": "Carrying"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, steering).await,
        Ok(Ok(Response::Carrying)),
        "an ask that waited on the link still hears its answer"
    );
    // An answer said again, as one that crosses once its asker went, is
    // dropped: the next ask is handed under the next number and hears
    // its own.
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": "late"}})).await;
    let mut again = std::pin::pin!(shared.asks.steer("tern", steer));
    let next = tokio::select! {
        biased;
        next = heard(&mut lines) => next,
        answered = &mut again => panic!("the link was handed no steer: {answered:?}"),
    };
    assert_eq!(next["ask"], json!(1), "the next ask is handed: {next}");
    said(
        &mut writing,
        &json!({"ask": 1, "reply": {"Ok": "Carrying"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, again).await,
        Ok(Ok(Response::Carrying)),
        "and a late answer ends nothing on the link"
    );
    // A link that says it carries one is handed it, as it was asked.
    let newer = json!({"Carry": {"machine": "tern", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.hypha(
        "tern",
        quest,
        Some("README.md"),
        "5e551011"
    ));
    let handed = tokio::select! {
        biased;
        handed = heard(&mut lines) => handed,
        answered = &mut asking => panic!("the link was handed nothing: {answered:?}"),
    };
    assert_eq!(
        handed,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": quest, "document": "README.md", "by": "5e551011",
        }}}),
        "a link that says it carries a quest's ask is handed it"
    );
}
