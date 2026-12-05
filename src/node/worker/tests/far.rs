//! A quest its node's store doesn't hold, read through the worker
//! socket by a room's session: asked of the machine the node hangs
//! from, over the link that machine dialled, and answered as that
//! machine answers it.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::super::hyphae::tests::faults::{Step, faulty};
use super::super::super::{Shared, document, hyphae, serve};
use super::reads::{client_of, room};
use crate::store::memory::Memory;

/// A quest the room's own store holds.
const SKIFF: &str = "QEST-20261124-SKIFF1";

/// A quest only the machine the room hangs from holds.
const OSPREY: &str = "QEST-20261101-OSPREY";

/// Another of them.
const LATER: &str = "QEST-20261102-LATER1";

/// A plan of it.
const PLAN: &str = "plans/PLAN-20261101-FISHES.md";

/// How long an ask past two waits for a turn on the node of a test
/// that waits one out.
const TURN_WAITED: Duration = Duration::from_secs(1);

/// A wait for a turn that no patience of a test's reaches, for a
/// node whose ask must be given one however slowly the machine runs:
/// a turn that never came would end the reader's own wait first.
const NEVER_LAPSES: Duration = Duration::from_secs(600);

/// The README of the room's own quest.
const README: &str = "---\nstatus: active\n---\n# Skiff Rows Out\n";

/// How long a test waits on a line before it says none came.
const PATIENCE: Duration = Duration::from_secs(30);

/// Skiff as a room hanging from osprey, its node sharing a store that
/// holds its own quest alone: the asking process in a hold its node
/// started in the fence `said` names.
fn hanging(dir: &Path, said: &str) -> Shared<Memory> {
    hanging_to_wait(dir, said, None)
}

/// Skiff as [`hanging`] has it, an ask past the two its node asks
/// at once waiting `wait` for a turn, or as long as any node has
/// one wait where none is given.
fn hanging_to_wait(dir: &Path, said: &str, wait: Option<Duration>) -> Shared<Memory> {
    let store = dir.join("quests");
    fs::create_dir_all(store.join(SKIFF)).expect("the quest's folder");
    fs::write(store.join(SKIFF).join("README.md"), README).expect("its README");
    let mut room = room(dir, Some(said));
    let index = hyphae::Hyphae::at(Some(store.clone()));
    let index = Arc::new(match wait {
        Some(wait) => index.asking_within(wait),
        None => index,
    });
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
    record_of(OSPREY)
}

/// Osprey's record of the quest `quest`.
fn record_of(quest: &str) -> Value {
    json!({
        "key": format!("hypha:{quest}"), "kind": "hypha", "id": quest,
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
            "this node's index holds no {OSPREY}, so it asked osprey, the machine it hangs \
             from: osprey answers skiff for a quest it was given"
        )}),
        "osprey's refusal, and that it came of asking osprey"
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
    let named = json!({"Hyphae": {"quest": SKIFF, "document": "README.md"}});
    let own = asking(&room, named).await.expect("the reader's run");
    assert_eq!(
        own["Ok"]["Hypha"]["document"]["Said"], README,
        "and so is a document of it: {own}"
    );
    let mut read = asking(&room, json!({"Hyphae": {"quest": OSPREY}}));
    let next = handed(&mut lines, &mut read).await;
    assert_eq!(
        (&next["ask"], &next["asked"]["Hypha"]["quest"]),
        (&json!(4), &json!(OSPREY)),
        "nothing of the room's own quest was handed: {next}"
    );
    // The reader still waiting is answered, so none outlives the test.
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});
    said(&mut writing, &json!({"ask": 4, "reply": answer})).await;
    assert_eq!(read.await.expect("the reader's run"), answer);
}

/// Answers the ask `number` as osprey would, with `answer`, which is
/// what `reader` is then answered.
async fn answered(
    writing: &mut OwnedWriteHalf,
    number: u64,
    reader: tokio::task::JoinHandle<Value>,
    answer: &Value,
) {
    said(writing, &json!({"ask": number, "reply": answer})).await;
    assert_eq!(&reader.await.expect("the reader's run"), answer, "answered");
}

// HBZALA 8d55ded4, KP0L6A 0a6d7d6f: what a room's sessions cost the
// machine it hangs from is held to what that machine's link answers
// at once. An ask past it waits its turn on the room's own node, in
// the order it came, and is told to ask again where none comes: our
// council 000033 found a third refused at once, which failed a
// session reading three quests together.
#[tokio::test]
async fn a_rooms_node_asks_the_machine_it_hangs_from_for_two_quests_at_once() {
    let (short, long) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("another"),
    );
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let ask = json!({"Hyphae": {"quest": OSPREY}});
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});

    // A node that gives a turn a short wait, both its turns out.
    let room = hanging_to_wait(short.path(), "\"fence\"", Some(TURN_WAITED));
    let (mut lines, mut writing) = dialled(&room, &carry).await;
    let mut first = asking(&room, ask.clone());
    let one = handed(&mut lines, &mut first).await;
    let mut second = asking(&room, ask.clone());
    let two = handed(&mut lines, &mut second).await;
    assert_eq!((&one["ask"], &two["ask"]), (&json!(0), &json!(1)), "two");
    // A third waits for a turn, as long as its node gives one and
    // no less, and is then told to ask again.
    let began = Instant::now();
    let third = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a third at once was handed: {handed}"),
        refused = asking(&room, ask.clone()) => refused,
    };
    assert_eq!(
        third.expect("the reader's run"),
        json!({"Err":
            "this node is asking osprey for as many quests as it asks at once; ask again"}),
        "a third that found no turn is told to ask again"
    );
    assert!(
        began.elapsed() >= TURN_WAITED,
        "and only once it had waited its turn out: {:?}",
        began.elapsed()
    );
    answered(&mut writing, 0, first, &answer).await;
    answered(&mut writing, 1, second, &answer).await;
    // Osprey was handed nothing of the third, and the wait that
    // lapsed kept no turn: two more are asked at once, numbered next
    // (our council 000041, F19).
    let mut third = asking(&room, ask.clone());
    let three = handed(&mut lines, &mut third).await;
    let mut fourth = asking(&room, ask.clone());
    let four = handed(&mut lines, &mut fourth).await;
    assert_eq!((&three["ask"], &four["ask"]), (&json!(2), &json!(3)), "two");
    answered(&mut writing, 2, third, &answer).await;
    answered(&mut writing, 3, fourth, &answer).await;

    // A node whose wait for a turn can't lapse, both its turns out:
    // KP0L6A c9d872af, an ask given its turn inside the one short
    // wait read red on a machine that stalled.
    let room = hanging_to_wait(long.path(), "\"fence\"", Some(NEVER_LAPSES));
    let (mut lines, mut writing) = dialled(&room, &carry).await;
    let mut first = asking(&room, ask.clone());
    handed(&mut lines, &mut first).await;
    let mut second = asking(&room, ask);
    handed(&mut lines, &mut second).await;
    // The test's own ask for a turn is in line: polled once, it
    // waits there, and the turn that comes back is its own to hold.
    // An ask through the socket can't be seen to reach the line, so
    // the order of the line is proved off the socket, by the index's
    // own tests (our councils 000041, F18, and 000045, F13).
    let index = Arc::clone(&room.hyphae);
    let mut mine = std::pin::pin!(index.asking());
    tokio::select! {
        biased;
        turn = &mut mine => panic!("a turn past two: {turn:?}"),
        () = std::future::ready(()) => {}
    }
    let mut next = asking(&room, json!({"Hyphae": {"quest": LATER}}));
    answered(&mut writing, 0, first, &answer).await;
    let turn = tokio::select! {
        biased;
        turn = &mut mine => turn.expect("the turn given back"),
        handed = heard(&mut lines) => panic!("one that came later was asked first: {handed}"),
    };
    // Two turns are out again, so the ask through the socket waits,
    // refused nothing and handed nothing meanwhile: our council's
    // re-read (000035) found an ask refused at once read the same.
    let still = tokio::time::timeout(Duration::from_millis(250), heard(&mut lines)).await;
    assert!(
        still.is_err() && !next.is_finished(),
        "an ask past two waits its turn: {still:?}"
    );
    // And is asked once a turn is given back.
    drop(turn);
    let three = handed(&mut lines, &mut next).await;
    assert_eq!(
        (&three["ask"], &three["asked"]["Hypha"]["quest"]),
        (&json!(2), &json!(LATER)),
        "and is asked once a turn is given back: {three}"
    );
    // Each still waiting is answered, so no reader outlives the test.
    answered(&mut writing, 1, second, &answer).await;
    let answer = json!({"Ok": {"Hypha": {"record": record_of(LATER)}}});
    answered(&mut writing, 2, next, &answer).await;
}

// KP0L6A 3548e318, 0a6d7d6f: a link from before a quest's ask is
// handed none, and the session that asked is told so in the node's
// own words, while the link's connection and every other ask it
// carries stand. So is a hold that reads no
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
            "this node's index holds no {OSPREY}, so it asked osprey, the machine it hangs \
             from: osprey's link here is too old to carry a quest's ask"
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
    assert_eq!(first_handed(&room, &mut lines).await, json!(0), "of anyone");
}

/// The number of the first ask `room`'s link is handed from now, a
/// steer asked of osprey: nought where the link was handed nothing
/// before it, since it counts each ask it is handed. It fails where
/// the next line the link is handed is any ask but that steer.
async fn first_handed(room: &Shared<Memory>, lines: &mut Lines<BufReader<OwnedReadHalf>>) -> Value {
    let steer = crate::steer::Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let steering = room.asks.steer("osprey", steer);
    let mut steering = std::pin::pin!(steering);
    let steered = tokio::select! {
        biased;
        handed = heard(lines) => handed,
        answered = &mut steering => panic!("the link was handed no steer: {answered:?}"),
    };
    assert!(
        steered["asked"]["Steer"].is_object(),
        "the link was handed something before the steer: {steered}"
    );
    steered["ask"].clone()
}

// Our council 000033 (F1, F4, F18): any plain word passed for a
// quest's id and any text at all for a document's name, so a session
// could have its node hand the link, and the machine past it, a name
// as long as a line and a word shaped like a token, and say both in
// the log. Only an id shaped as a quest's and a name an index could
// list a document under are asked of anyone, and the log names a
// quest only once it is answered.
#[tokio::test]
async fn only_what_a_record_could_name_is_asked_of_the_machine_a_room_hangs_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&room, &carry).await;
    let token = format!("ghp_{}", "0aB1cD2eF3".repeat(4));
    let long = format!("plans/{}.md", "a".repeat(4096));
    let tokened = format!("plans/{token}.md");
    let asks = [
        json!({"Hyphae": {"quest": "../QEST-20261101-OSPREY"}}),
        json!({"Hyphae": {"quest": token}}),
        json!({"Hyphae": {"quest": "hello"}}),
        json!({"Hyphae": {"quest": "QEST-20261101-osprey"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "../README.md"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "attachments/chart.md"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "plans/notes.txt"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "plans/deeper/PLAN.md"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": long}}),
        json!({"Hyphae": {"quest": OSPREY, "document": tokened}}),
        json!({"Hyphae": {"quest": OSPREY, "after": SKIFF}}),
    ];
    for ask in &asks {
        let refused = asking(&room, ask.clone()).await.expect("the reader's run");
        assert!(refused["Err"].is_string(), "{ask} is refused: {refused}");
    }
    // A folder named as a token is one the store holds and the index
    // never does: it stays this node's to refuse, in the store's name.
    let folder = dir.path().join("quests").join(&token);
    fs::create_dir_all(&folder).expect("the quest's folder");
    fs::write(folder.join("README.md"), README).expect("its README");
    let named = json!({"Hyphae": {"quest": token, "document": "README.md"}});
    assert_eq!(
        asking(&room, named).await.expect("the reader's run"),
        json!({"Err": "this node's store holds that quest and its index doesn't; ask again"}),
        "what the store holds under a token's name is asked of no machine"
    );
    assert_eq!(
        first_handed(&room, &mut lines).await,
        json!(0),
        "and osprey's link was handed none of them"
    );
    // A quest's README and journey are a record's to name, so each
    // is asked for (our council's re-read, 000035).
    for (ask, name) in [(1, "README.md"), (2, "JOURNEY.md")] {
        let named = json!({"Hyphae": {"quest": OSPREY, "document": name}});
        let mut read = asking(&room, named);
        let asked = handed(&mut lines, &mut read).await;
        assert_eq!(
            (&asked["ask"], &asked["asked"]["Hypha"]["document"]),
            (&json!(ask), &json!(name)),
            "{name} is asked of osprey: {asked}"
        );
        let answer = json!({"Ok": {"Hypha": {
            "record": record(), "document": {"Said": "# Osprey\n"},
        }}});
        said(&mut writing, &json!({"ask": ask, "reply": answer})).await;
        assert_eq!(read.await.expect("the reader's run"), answer, "{name}");
    }

    // A quest osprey refuses is named in no line of the log, since
    // its asker made the name; one it answers is.
    let answered = "QEST-20261101-LOGGED";
    let made_up = "QEST-20261101-MADEUP";
    let mut read = asking(&room, json!({"Hyphae": {"quest": made_up}}));
    let asked = handed(&mut lines, &mut read).await;
    let refusal = json!({"Err": "osprey answers skiff for a quest it was given"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    let _ = read.await.expect("the reader's run");
    let mut read = asking(&room, json!({"Hyphae": {"quest": answered}}));
    let asked = handed(&mut lines, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {"record": record_of(answered)}}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(read.await.expect("the reader's run"), answer, "answered");
    let said = crate::lines::said();
    for line in [
        "the worker's session in 5e551011 read osprey's record of QEST-20261101-LOGGED",
        "the worker's session in 5e551011 asked osprey for a quest and was refused",
    ] {
        assert!(
            said.iter().any(|said| said == line),
            "the log says {line:?}: {said:?}"
        );
    }
    assert!(
        !said.iter().any(|line| line.contains("MADEUP")),
        "and never a name osprey didn't answer for: {said:?}"
    );
}

// Our council 000033 (F11, F37): a turn was shown to come back only
// where osprey answered. One whose ask no link took, or whose link
// dropped under it, kept none, or two such asks would have left every
// other hold on the room told to ask again.
#[tokio::test]
async fn an_ask_no_link_answers_is_refused_and_gives_its_turn_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(dir.path(), "\"fence\"");
    let ask = json!({"Hyphae": {"quest": OSPREY}});
    let after = |why: &str| {
        json!({"Err": format!(
            "this node's index holds no {OSPREY}, so it asked osprey, the machine it hangs \
             from: {why}"
        )})
    };
    // More than are asked at once, one after another, with no link.
    for _ in 0..3 {
        assert_eq!(
            asking(&room, ask.clone()).await.expect("the reader's run"),
            after("no link reaches osprey now"),
            "an ask no link takes is refused as that, each time"
        );
    }
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, writing) = dialled(&room, &carry).await;
    let mut first = asking(&room, ask.clone());
    let _ = handed(&mut lines, &mut first).await;
    let mut second = asking(&room, ask.clone());
    let _ = handed(&mut lines, &mut second).await;
    // The link drops with both waiting on it.
    drop((lines, writing));
    for waiting in [first, second] {
        assert_eq!(
            waiting.await.expect("the reader's run"),
            after("the link to osprey dropped before it answered"),
            "each is told its link dropped"
        );
    }
    let next = asking(&room, ask).await.expect("the reader's run");
    assert!(
        next["Err"]
            .as_str()
            .is_some_and(|why| !why.ends_with("ask again")),
        "and each gave its turn back, so the next is asked for: {next}"
    );
}

// Our council 000033 (F10, F22): a node that can't read its own store
// can't say it holds no such quest, so it asks no machine for one.
#[tokio::test]
async fn a_node_that_cant_read_its_store_asks_no_machine_for_a_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    // A store that is there and is no folder can't be read.
    let unread = dir.path().join("a-file");
    fs::write(&unread, "no folder\n").expect("written");
    let index = Arc::new(hyphae::Hyphae::at(Some(unread.clone())));
    room.documents = Arc::new(document::Documents::of(Some(unread), Arc::clone(&index)));
    room.hyphae = index;
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&room, &carry).await;
    for ask in [
        json!({"Hyphae": {"quest": OSPREY}}),
        json!({"Hyphae": {"quest": OSPREY, "document": PLAN}}),
    ] {
        let refused = asking(&room, ask.clone()).await.expect("the reader's run");
        assert_eq!(
            refused,
            json!({"Err": "this node can't read its quest store now; ask again"}),
            "{ask} is refused as its own store's to answer first"
        );
    }
    assert_eq!(first_handed(&room, &mut lines).await, json!(0), "unasked");
}

// KP0L6A 9773fc1e, our council 000039 (F2, F13, F17, F23, F32): the
// rule above held for one quest. A quest a look left out for a fault
// of the disk under it is one this node can't say it holds none of,
// so no machine is asked for it, and it is no quest the index lacks.
#[tokio::test]
async fn a_quest_a_look_left_out_is_asked_of_no_machine_until_a_look_reads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    // The room's store holds a second quest, which its disk faults
    // under.
    let store = dir.path().join("quests");
    fs::create_dir_all(store.join(OSPREY)).expect("the quest's folder");
    fs::write(store.join(OSPREY).join("README.md"), "# Osprey, Here\n").expect("its README");
    let (index, disk) = faulty(store.clone());
    disk.fault(OSPREY, Step::Folder, Errno::IO);
    let index = Arc::new(index);
    let documents = document::Documents::of(Some(store.clone()), Arc::clone(&index));
    room.documents = Arc::new(documents);
    room.hyphae = Arc::clone(&index);
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&room, &carry).await;
    let mut alone = room.clone();
    alone.lends_from = None;

    // The look went on past it, so the quest beside it is read.
    let own = asking(&room, json!({"Hyphae": {"quest": SKIFF}})).await;
    let own = own.expect("the reader's run");
    assert_eq!(own["Ok"]["Hypha"]["record"]["id"], json!(SKIFF), "{own}");
    let ask = json!({"Hyphae": {"quest": OSPREY}});
    for (room, ask) in [
        (&room, ask.clone()),
        (
            &room,
            json!({"Hyphae": {"quest": OSPREY, "document": PLAN}}),
        ),
        // A node that hangs from no machine says the same, never
        // that its index holds no such quest, of the record and of
        // a document alike (our council 000043, F2, F7, F17, F23).
        (&alone, ask.clone()),
        (
            &alone,
            json!({"Hyphae": {"quest": OSPREY, "document": PLAN}}),
        ),
    ] {
        let refused = asking(room, ask.clone()).await.expect("the reader's run");
        assert_eq!(
            refused,
            json!({"Err": "this node can't read its quest store now; ask again"}),
            "{ask} is refused as its own store's to answer"
        );
    }
    assert_eq!(first_handed(&room, &mut lines).await, json!(0), "unasked");
    // Only the quest left out is refused so: one the store has no
    // folder of is still one the index lacks (council 000043, F10).
    let lacked = asking(&alone, json!({"Hyphae": {"quest": LATER}})).await;
    assert_eq!(
        lacked.expect("the reader's run"),
        json!({"Err": "this node's index holds no such quest"}),
        "a quest beside the one left out"
    );

    // It is let go at the first look that reads its folder again.
    disk.mend();
    let began = Instant::now();
    let look = |minutes: u64| {
        let (index, asked) = (
            Arc::clone(&index),
            began + Duration::from_secs(60 * minutes),
        );
        tokio::task::spawn_blocking(move || index.ready(asked))
    };
    look(1).await.expect("the look's run");
    let read = asking(&room, ask.clone()).await.expect("the reader's run");
    assert_eq!(
        read["Ok"]["Hypha"]["record"]["title"],
        json!("Osprey, Here"),
        "this node's own record of it, asked of no machine: {read}"
    );
    // And where that look finds no quest in the folder, the index
    // holds none of it: left out once more, its README gone when
    // the folder next reads.
    disk.fault(OSPREY, Step::Folder, Errno::STALE);
    look(2).await.expect("the look's run");
    let again = asking(&alone, ask.clone()).await.expect("the reader's run");
    assert_eq!(
        again,
        json!({"Err": "this node can't read its quest store now; ask again"}),
        "left out once more"
    );
    fs::remove_file(store.join(OSPREY).join("README.md")).expect("its README gone");
    disk.mend();
    look(3).await.expect("the look's run");
    let unheld = asking(&alone, ask).await.expect("the reader's run");
    assert_eq!(
        unheld,
        json!({"Err": "this node's index holds no such quest"}),
        "one let go is no longer a store that can't be read"
    );
}

// Our council 000047 and its judge 000048 (F13, F14, F17), KP0L6A
// 777ca5d1: a look that stops writes no id it left out, so where a
// quest's record was refused a document of it was still sent, by
// the record from before, or refused in the store's other words;
// and no ask proved the look a document's refusal rests on. A
// room's node whose every folder faults asks no machine for any
// quest, as one that can't read its store asks none.
#[tokio::test]
async fn a_document_is_refused_as_its_record_is_where_the_index_cant_say_its_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    let store = dir.path().join("quests");
    fs::create_dir_all(store.join(OSPREY)).expect("the quest's folder");
    fs::write(store.join(OSPREY).join("README.md"), "# Osprey, Here\n").expect("its README");
    let (index, disk) = faulty(store.clone());
    // Before any look, so the one that leaves it out is the first
    // ask's own.
    disk.fault(OSPREY, Step::Folder, Errno::IO);
    let index = Arc::new(index);
    let documents = document::Documents::of(Some(store.clone()), Arc::clone(&index));
    room.documents = Arc::new(documents);
    room.hyphae = Arc::clone(&index);
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&room, &carry).await;
    let mut alone = room.clone();
    alone.lends_from = None;
    let cant = json!({"Err": "this node can't read its quest store now; ask again"});
    let document = json!({"Hyphae": {"quest": OSPREY, "document": "README.md"}});

    let first = asking(&alone, document.clone()).await;
    assert_eq!(
        first.expect("the reader's run"),
        cant,
        "a document, a node's first ask, is refused by a look of its own"
    );

    // Every quest is read, and the disk then fails under each: the
    // look stops, the records it held standing.
    disk.mend();
    let began = Instant::now();
    let look = |minutes: u64| {
        let (index, asked) = (
            Arc::clone(&index),
            began + Duration::from_secs(60 * minutes),
        );
        tokio::task::spawn_blocking(move || index.ready(asked))
    };
    look(1).await.expect("the look's run");
    let read = asking(&alone, document.clone()).await;
    let read = read.expect("the reader's run");
    assert_eq!(
        read["Ok"]["Hypha"]["record"]["title"],
        json!("Osprey, Here"),
        "a document of a quest the index holds: {read}"
    );
    disk.fault(SKIFF, Step::Documents, Errno::IO);
    disk.fault(OSPREY, Step::Documents, Errno::IO);
    look(2).await.expect("the look's run");
    for (node, ask) in [
        (&alone, document.clone()),
        (&alone, json!({"Hyphae": {"quest": OSPREY}})),
        // A room's node asks no machine either, for a quest of its
        // own or for one only that machine holds.
        (&room, document),
        (&room, json!({"Hyphae": {"quest": LATER}})),
    ] {
        let refused = asking(node, ask.clone()).await.expect("the reader's run");
        assert_eq!(refused, cant, "{ask} is refused, by no record from before");
    }
    assert_eq!(first_handed(&room, &mut lines).await, json!(0), "unasked");
}
