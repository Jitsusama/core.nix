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

/// The line the link hears while `asking` waits on it, failing where
/// `asking` is answered with the link handed nothing.
async fn handed<T: std::fmt::Debug>(
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    asking: &mut (impl Future<Output = T> + Unpin),
) -> Value {
    tokio::select! {
        biased;
        handed = heard(lines) => handed,
        answered = asking => panic!("the link was handed nothing: {answered:?}"),
    }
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
    let steered = handed(&mut lines, &mut steering).await;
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
    // A take is refused as it was, in the words it always had.
    let take = crate::take::Take {
        kind: crate::take::Kind::Harness,
        path: PathBuf::from("/nix/store/harness"),
    };
    assert_eq!(
        shared.asks.take("tern", take).await,
        Ok(Err(
            "tern isn't asked that: it dialled this machine, and a take \
                goes only where this machine dialled"
                .to_owned()
        )),
        "what never crossed this connection is still refused here"
    );
    // An asker that went leaves its ask on the link: the next line the
    // link hears is that steer, so nothing of the quest or the take
    // was written.
    let mut left = Box::pin(shared.asks.steer("tern", steer.clone()));
    let unheard = handed(&mut lines, &mut left).await;
    assert_eq!(
        (&unheard["ask"], unheard["asked"]["Steer"].is_object()),
        (&json!(1), true),
        "the next line handed is the next steer: {unheard}"
    );
    drop(left);
    // Its answer, crossing once it went, is dropped, and so is an
    // answer said a second time: the next ask is handed under the next
    // number and hears its own.
    said(&mut writing, &json!({"ask": 1, "reply": {"Err": "late"}})).await;
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": "twice"}})).await;
    let mut again = std::pin::pin!(shared.asks.steer("tern", steer));
    let next = handed(&mut lines, &mut again).await;
    assert_eq!(next["ask"], json!(2), "the next ask is handed: {next}");
    said(
        &mut writing,
        &json!({"ask": 2, "reply": {"Ok": "Carrying"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, again).await,
        Ok(Ok(Response::Carrying)),
        "and a late answer ends nothing on the link"
    );
    // A link that says it carries one is handed it, as it was asked;
    // a word this node doesn't know, as a link newer than it would say,
    // is passed over.
    let newer = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "later": true,
    }});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.hypha(
        "tern",
        quest,
        Some("README.md"),
        "5e551011"
    ));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": quest, "document": "README.md", "by": "5e551011",
        }}}),
        "a link that says it carries a quest's ask is handed it"
    );
}

// KP0L6A's 6b75f718, 6 December 2026: what a room's node asks the
// machine that made it of a source goes over a link that machine
// dialled, which is the room's image's build and may be older than the
// ask. The node reads the link's own word for it as it connects.
#[tokio::test]
async fn what_a_room_senses_is_handed_only_to_a_link_that_says_it_carries_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let units = vec!["threads/harbour/rooms/1".to_owned()];
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.senses("tern", "threads", units.clone(), 7) => refused,
    };
    assert_eq!(
        refused,
        Err("tern's link here is too old to carry what a room senses".to_owned()),
        "the node answers the ask itself"
    );
    // The next line tern's link hears is the steer handed after, under
    // the first number: nothing of the ask was written, and the
    // connection stands.
    let steer = Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let mut steering = std::pin::pin!(shared.asks.steer("tern", steer));
    let next = handed(&mut lines, &mut steering).await;
    assert_eq!(
        (&next["ask"], next["asked"]["Steer"].is_object()),
        (&json!(0), true),
        "the link was written nothing of what a room senses: {next}"
    );
    // Another machine's link says it carries one, and is handed it as
    // it was asked.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true,
    }});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.senses("wren", "threads", units, 7));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": {"Senses": {
            "source": "threads", "units": ["threads/harbour/rooms/1"], "after": 7,
        }}}),
        "a link that says it carries what a room senses is handed it"
    );
}

// KP0L6A's a74e5f48, 5 December 2026: a run the node asks of a machine
// that dialled this one crosses that machine's link, which runs apart
// from the node and may be older than a carried run. The node reads
// the link's own word for it as it connects.
#[tokio::test]
async fn a_run_is_handed_only_to_a_link_that_says_it_carries_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let run: Run = serde_json::from_value(json!({"work": {}, "command": ["true"]})).expect("a run");
    let older = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true,
    }});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.run("tern", run.clone()) => refused.map(drop),
    };
    assert_eq!(
        refused,
        Err("tern's link here is too old to carry a run".to_owned()),
        "the node answers the run itself"
    );
    // Another machine's link says it carries one, and is handed it as
    // it was asked.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.run("wren", run));
    let next = handed(&mut lines, &mut asking).await;
    assert_eq!(
        (&next["ask"], &next["asked"]["Run"]["command"]),
        (&json!(0), &json!(["true"])),
        "a link that says it carries a run is handed it: {next}"
    );
    // The words a link and its node say of a run, as they cross: a
    // link is a process apart and may be another build, so each is
    // held here as it is written.
    let running = json!({"ask": 0, "reply": {"Ok": {"Running": {"machine": "wren"}}}});
    said(&mut writing, &running).await;
    let mut ran = asking.await.expect("wren's link says it runs");
    said(&mut writing, &json!({"ask": 0, "ran": {"Out": "b25l"}})).await;
    assert_eq!(
        heard(&mut lines).await,
        json!({"took": 0}),
        "the node says a piece went on to the run's asker"
    );
    assert_eq!(ran.recv().await, Some(Ran::Out("b25l".to_owned())));
    drop(ran);
    assert_eq!(
        heard(&mut lines).await,
        json!({"unrun": 0}),
        "and lets the run go once that asker hangs up"
    );
}
