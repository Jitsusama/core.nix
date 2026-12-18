//! A quest its node's store doesn't hold, read through the worker
//! socket by a worker's session: asked of the machine the node hangs from,
//! over the link that machine dialled, and answered as that machine answers
//! it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::super::{Shared, document, hyphae, serve};
use super::reads::{client_of, worker_machine};
use crate::store::memory::Memory;

/// A quest the machine's own store holds.
pub(super) const SKIFF: &str = "QEST-20261124-SKIFF1";

/// A quest only the machine the worker hangs from holds.
pub(super) const OSPREY: &str = "QEST-20261101-OSPREY";

/// Another of them.
pub(super) const LATER: &str = "QEST-20261102-LATER1";

/// A plan of it.
pub(super) const PLAN: &str = "plans/PLAN-20261101-FISHES.md";

/// How long an ask past two waits for a turn on the node of a test
/// that waits one out.
const TURN_WAITED: Duration = Duration::from_secs(1);

/// A wait for a turn that no patience of a test's reaches, for a
/// node whose ask must be given one however slowly the machine runs:
/// a turn that never came would end the reader's own wait first.
const NEVER_LAPSES: Duration = Duration::from_secs(600);

/// The README of the machine's own quest.
const README: &str = "---\nstatus: active\n---\n# Skiff Rows Out\n";

/// How long a test waits on a line before it says none came.
const PATIENCE: Duration = Duration::from_secs(30);

/// Skiff as a worker hanging from osprey, its node sharing a store that
/// holds its own quest alone: the asking process in a hold its node
/// started in the fence `said` names.
pub(super) fn hanging(dir: &Path, said: &str) -> Shared<Memory> {
    hanging_to_wait(dir, said, None)
}

/// Skiff as [`hanging`] has it, an ask past the two its node asks
/// at once waiting `wait` for a turn, or as long as any node has
/// one wait where none is given.
pub(super) fn hanging_to_wait(dir: &Path, said: &str, wait: Option<Duration>) -> Shared<Memory> {
    let store = dir.join("quests");
    fs::create_dir_all(store.join(SKIFF)).expect("the quest's folder");
    fs::write(store.join(SKIFF).join("README.md"), README).expect("its README");
    let mut machine = worker_machine(dir, Some(said));
    let index = hyphae::Hyphae::at(Some(store.clone()));
    let index = Arc::new(match wait {
        Some(wait) => index.asking_within(wait),
        None => index,
    });
    machine.documents = Arc::new(document::Documents::of(Some(store), Arc::clone(&index)));
    machine.hyphae = index;
    machine.lends_from = Some("osprey".into());
    machine
}

/// The link osprey dialled, as its end of a `Carry` connection to
/// `room`'s node, opened saying `carry`, once the node carries.
pub(super) async fn dialled(
    shared: &Shared<Memory>,
    carry: &Value,
) -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf) {
    let machine = carry["Carry"]["machine"].as_str().expect("its machine");
    let end = crate::node::tests::carried::ends_link(shared, machine);
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, end));
    let (reading, mut writing) = ours.into_split();
    let mut lines = BufReader::new(reading).lines();
    said(&mut writing, carry).await;
    let first = heard(&mut lines).await;
    assert_eq!(first, json!({"Ok": "Carrying"}), "the node carries");
    (lines, writing)
}

/// Writes `line` to the node, as the link does.
pub(super) async fn said(writing: &mut OwnedWriteHalf, line: &Value) {
    let line = format!("{line}\n");
    writing
        .write_all(line.as_bytes())
        .await
        .expect("the link says it");
}

/// The next line the node hands the link.
pub(super) async fn heard(lines: &mut Lines<BufReader<OwnedReadHalf>>) -> Value {
    let line = tokio::time::timeout(PATIENCE, lines.next_line())
        .await
        .expect("the node says it in time")
        .expect("the connection holds")
        .expect("a line");
    serde_json::from_str(&line).expect("a line of JSON")
}

/// What `machine` answers `asked`, the first and only ask of a connection
/// of its own, once it is asked for.
pub(super) fn asking(machine: &Shared<Memory>, asked: Value) -> tokio::task::JoinHandle<Value> {
    let mut client = client_of(machine);
    tokio::task::spawn_blocking(move || client.ask(&asked))
}

/// What the link is handed while `asking` waits on it, failing fast
/// where `asking` is answered with the link handed nothing.
pub(super) async fn handed(
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    asking: &mut tokio::task::JoinHandle<Value>,
) -> Value {
    tokio::select! {
        biased;
        handed = heard(lines) => handed,
        answered = asking => panic!("the link was handed nothing: {answered:?}"),
    }
}

/// What a session reads where `machine` answered `answer`: the
/// answer, and that it was read from that machine.
pub(super) fn read_of(machine: &str, answer: &Value) -> Value {
    let mut read = answer.clone();
    read["Ok"]["Hypha"]["from"] = json!(machine);
    read
}

/// Osprey's record of its quest, as its node's index holds it.
fn record() -> Value {
    record_of(OSPREY)
}

/// Osprey's record of the quest `quest`.
pub(super) fn record_of(quest: &str) -> Value {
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
async fn a_quest_a_worker_machines_node_doesnt_hold_is_asked_of_the_machine_it_hangs_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&machine, &carry).await;

    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": OSPREY, "by": "the worker's session in 5e551011", "held": "5e551011",
        }}}),
        "the quest alone, and which hold of the machine asked: no session, where this node \
         lists none in that hold"
    );
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});
    said(&mut writing, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "the session reads the record as osprey answered it"
    );

    let named = json!({"Hyphae": {"quest": OSPREY, "document": PLAN}});
    let mut read = asking(&machine, named);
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
        read_of("osprey", &answer),
        "and read as osprey said it"
    );

    // What osprey refuses is said as what came of asking it.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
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
    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    let mut other = record();
    other["key"] = json!("hypha:QEST-20261101-TERN01");
    let answer = json!({"Ok": {"Hypha": {"record": other}}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    let refused = read.await.expect("the reader's run");
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.ends_with("osprey answered another hypha than was asked")),
        "a record keyed as another quest's is refused: {refused}"
    );

    // A quest the machine's own store holds is its node's to answer, and
    // the link hears nothing of it: the next line it is handed is the
    // next quest asked of osprey.
    let own = asking(&machine, json!({"Hyphae": {"quest": SKIFF}})).await;
    let own = own.expect("the reader's run");
    assert_eq!(
        own["Ok"]["Hypha"]["record"]["title"], "Skiff Rows Out",
        "the room's own quest is read from its own store: {own}"
    );
    let named = json!({"Hyphae": {"quest": SKIFF, "document": "README.md"}});
    let own = asking(&machine, named).await.expect("the reader's run");
    assert_eq!(
        own["Ok"]["Hypha"]["document"]["Said"], README,
        "and so is a document of it: {own}"
    );
    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
    let next = handed(&mut lines, &mut read).await;
    assert_eq!(
        (&next["ask"], &next["asked"]["Hypha"]["quest"]),
        (&json!(4), &json!(OSPREY)),
        "nothing of the room's own quest was handed: {next}"
    );
    // The reader still waiting is answered, so none outlives the test.
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});
    said(&mut writing, &json!({"ask": 4, "reply": answer})).await;
    let read = read.await.expect("the reader's run");
    assert_eq!(read, read_of("osprey", &answer));
}

// The machine above a worker machine reads a session a quest its
// machine wasn't given only by its own book of starts, so it must
// hear who asks. The node says which hold the asker runs in, its own
// reading, and the one session it lists there, by the id that session
// said, for the machine above to judge by that book.
#[tokio::test]
async fn a_quest_asked_of_the_machine_above_says_the_askers_hold_and_the_session_listed_in_it() {
    let by = "the worker's session in 5e551011";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    super::own::woken(&machine);
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&machine, &carry).await;
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});

    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked["asked"],
        json!({"Hypha": {"quest": OSPREY, "by": by, "held": "5e551011", "session": "01a1"}}),
        "the hold the asker runs in, and the one session this node lists there"
    );
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer)
    );

    // A second session listed in the hold: nothing says which of
    // them asked, so neither is named.
    let mut twin = super::presence("01a2", "TWIN01");
    twin["wake"] = json!(crate::hold::wake(&machine.held, "5e551011"));
    machine.store.start_here("01a2", twin, true);
    machine.read_sessions();
    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked["asked"],
        json!({"Hypha": {"quest": OSPREY, "by": by, "held": "5e551011"}}),
        "of two sessions listed in the hold, none is named"
    );
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer)
    );
}

// A strict session refused a quest can do nothing with the reason
// alone. The refusal ends on what it can do: say what its work needs
// to the cell that started it, or to the person, whose answer it is.
#[tokio::test]
async fn a_strict_hold_refused_a_quest_is_told_whom_to_say_what_its_work_needs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"strict\"");
    let refused = asking(&machine, json!({"Hyphae": {"quest": OSPREY}})).await;
    assert_eq!(
        refused.expect("the reader's run"),
        json!({"Err": "5e551011 runs in the strict fence, so it reads its own machine's cells \
                       alone: what a strict session reads, a stranger's text may ask it to \
                       say. The strict fence refuses this read: say what the work needs to \
                       the cell that started this session, or to the person where none did; \
                       what comes back is theirs to decide"}),
        "the refusal whole, ending on whom to say it to"
    );
}

// What that refusal ends on is said of a read refused, and a strict
// hold's read of its own machine's cells is answered: it says why the
// hold reads no further, and nothing of a read refused, to the
// session and on the node's log alike. The log says a line once a
// minute whichever case it is said for, so the hold here is this
// case's own, 0dd5e551, which no other stands.
#[tokio::test]
async fn a_strict_hold_answered_its_own_machines_cells_is_told_of_no_read_refused() {
    let why = "0dd5e551 runs in the strict fence, so it reads its own machine's cells alone: \
               what a strict session reads, a stranger's text may ask it to say";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    // The hold's record, as a holder keeps it, and this process below
    // its program from here on.
    let program = crate::stand_in::pid(4545);
    let keeps = json!({
        "id": "0dd5e551", "command": ["pi"], "folder": dir.path(), "holder": std::process::id(),
        "pid": program, "parked": false, "since": "2026-11-28T06:00:00Z",
    });
    fs::write(machine.held.join("0dd5e551.json"), keeps.to_string()).expect("its record");
    fs::write(machine.held.join("0dd5e551.sock"), "").expect("its socket stands");
    let own = dir.path().join("proc").join(std::process::id().to_string());
    let below = format!("Name:\tpi\nPPid:\t{program}\n");
    fs::write(own.join("status"), below).expect("its status is written");
    let fence = machine.held.join("0dd5e551.fenced");
    fs::write(&fence, "\"strict\"").expect("its fence is said");
    // As the node writes it, whatever this run's mask.
    fs::set_permissions(&fence, fs::Permissions::from_mode(0o600))
        .expect("its fence is the node's alone to write");
    let mut reader = client_of(&machine);
    let read = tokio::task::spawn_blocking(move || reader.ask(&json!({"Cells": {}})))
        .await
        .expect("the reader's run");
    assert_eq!(
        read["Ok"]["Cells"]["alone"], why,
        "why it reads this machine alone, whole, and no word of a read refused: {read}"
    );
    assert_eq!(
        crate::lines::said_holding("0dd5e551 runs in"),
        [format!("a worker's session was refused the realm: {why}")],
        "the node's log says why once, whole, and no word of a read refused"
    );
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
    let read = reader.await.expect("the reader's run");
    assert_eq!(read, read_of("osprey", answer), "answered");
}

// HBZALA 8d55ded4, KP0L6A 0a6d7d6f: what a room's sessions cost the
// machine it hangs from is held to what that machine's link answers
// at once. An ask past it waits its turn on the room's own node, in
// the order it came, and is told to ask again where none comes: our
// council 000033 found a third refused at once, which failed a
// session reading three quests together.
#[tokio::test]
async fn a_worker_machines_node_asks_the_machine_it_hangs_from_for_two_quests_at_once() {
    let (short, long) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("another"),
    );
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let ask = json!({"Hyphae": {"quest": OSPREY}});
    let answer = json!({"Ok": {"Hypha": {"record": record()}}});

    // A node that gives a turn a short wait, both its turns out.
    let machine = hanging_to_wait(short.path(), "\"fence\"", Some(TURN_WAITED));
    let (mut lines, mut writing) = dialled(&machine, &carry).await;
    let mut first = asking(&machine, ask.clone());
    let one = handed(&mut lines, &mut first).await;
    let mut second = asking(&machine, ask.clone());
    let two = handed(&mut lines, &mut second).await;
    assert_eq!((&one["ask"], &two["ask"]), (&json!(0), &json!(1)), "two");
    // A third waits for a turn, as long as its node gives one and
    // no less, and is then told to ask again.
    let began = Instant::now();
    let third = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a third at once was handed: {handed}"),
        refused = asking(&machine, ask.clone()) => refused,
    };
    assert_eq!(
        third.expect("the reader's run"),
        json!({"Err":
            "this node is asking osprey for as many hyphae as it asks at once; ask again"}),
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
    let mut third = asking(&machine, ask.clone());
    let three = handed(&mut lines, &mut third).await;
    let mut fourth = asking(&machine, ask.clone());
    let four = handed(&mut lines, &mut fourth).await;
    assert_eq!((&three["ask"], &four["ask"]), (&json!(2), &json!(3)), "two");
    answered(&mut writing, 2, third, &answer).await;
    answered(&mut writing, 3, fourth, &answer).await;

    // A node whose wait for a turn can't lapse, both its turns out:
    // KP0L6A c9d872af, an ask given its turn inside the one short
    // wait read red on a machine that stalled.
    let machine = hanging_to_wait(long.path(), "\"fence\"", Some(NEVER_LAPSES));
    let (mut lines, mut writing) = dialled(&machine, &carry).await;
    let mut first = asking(&machine, ask.clone());
    handed(&mut lines, &mut first).await;
    let mut second = asking(&machine, ask);
    handed(&mut lines, &mut second).await;
    // The test's own ask for a turn is in line: polled once, it
    // waits there, and the turn that comes back is its own to hold.
    // An ask through the socket can't be seen to reach the line, so
    // the order of the line is proved off the socket, by the index's
    // own tests (our councils 000041, F18, and 000045, F13).
    let index = Arc::clone(&machine.hyphae);
    let mut mine = std::pin::pin!(index.asking());
    tokio::select! {
        biased;
        turn = &mut mine => panic!("a turn past two: {turn:?}"),
        () = std::future::ready(()) => {}
    }
    let mut next = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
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
    let machine = hanging(dir.path(), "\"fence\"");
    let older = json!({"Carry": {"machine": "osprey", "reopens": true}});
    let (mut lines, mut writing) = dialled(&machine, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = asking(&machine, json!({"Hyphae": {"quest": OSPREY}})) => refused,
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
    let steering = machine.asks.steer("osprey", steer);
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
    let machine = hanging(strict.path(), "\"strict\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&machine, &carry).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("osprey was asked for a strict hold: {handed}"),
        refused = asking(&machine, json!({"Hyphae": {"quest": OSPREY}})) => refused,
    };
    let refused = refused.expect("the reader's run");
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.contains("runs in the strict fence")),
        "a strict hold is refused before anything is asked: {refused}"
    );
    assert_eq!(
        first_handed(&machine, &mut lines).await,
        json!(0),
        "of anyone"
    );
}

/// The number of the first ask `machine`'s link is handed from now, a
/// steer asked of osprey: nought where the link was handed nothing
/// before it, since it counts each ask it is handed. It fails where
/// the next line the link is handed is any ask but that steer.
pub(super) async fn first_handed(
    machine: &Shared<Memory>,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
) -> Value {
    let steer = crate::steer::Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let steering = machine.asks.steer("osprey", steer);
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
// list a document under, or one a quest's attachments are asked by,
// are asked of anyone, and the log names a quest only once it is
// answered.
#[tokio::test]
async fn only_what_a_record_could_name_is_asked_of_the_machine_a_worker_machine_hangs_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&machine, &carry).await;
    let token = format!("ghp_{}", "0aB1cD2eF3".repeat(4));
    let long = format!("plans/{}.md", "a".repeat(4096));
    let tokened = format!("plans/{token}.md");
    let attached_long = format!("attachments/{}.md", "a".repeat(256));
    let attached_token = format!("attachments/{token}.md");
    let asks = [
        json!({"Hyphae": {"quest": "../QEST-20261101-OSPREY"}}),
        json!({"Hyphae": {"quest": token}}),
        json!({"Hyphae": {"quest": "hello"}}),
        json!({"Hyphae": {"quest": "QEST-20261101-osprey"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "../README.md"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "attachments/a/b/chart.md"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": attached_long}}),
        json!({"Hyphae": {"quest": OSPREY, "document": attached_token}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "plans/notes.txt"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": "plans/deeper/PLAN.md"}}),
        json!({"Hyphae": {"quest": OSPREY, "document": long}}),
        json!({"Hyphae": {"quest": OSPREY, "document": tokened}}),
        json!({"Hyphae": {"quest": OSPREY, "after": SKIFF}}),
    ];
    for ask in &asks {
        let refused = asking(&machine, ask.clone())
            .await
            .expect("the reader's run");
        assert!(refused["Err"].is_string(), "{ask} is refused: {refused}");
    }
    // A folder named as a token is one the store holds and the index
    // never does: it stays this node's to refuse, in the store's name.
    let folder = dir.path().join("quests").join(&token);
    fs::create_dir_all(&folder).expect("the quest's folder");
    fs::write(folder.join("README.md"), README).expect("its README");
    let named = json!({"Hyphae": {"quest": token, "document": "README.md"}});
    assert_eq!(
        asking(&machine, named).await.expect("the reader's run"),
        json!({"Err": "this node's store holds that hypha and its index doesn't; ask again"}),
        "what the store holds under a token's name is asked of no machine"
    );
    assert_eq!(
        first_handed(&machine, &mut lines).await,
        json!(0),
        "and osprey's link was handed none of them"
    );
    // A quest's README and journey are a record's to name, so each
    // is asked for (our council's re-read, 000035); and so are the
    // list of its attachments and a file of it by name.
    let attached = "attachments/charts/DATA.csv";
    let asked_for = [
        (1, "README.md"),
        (2, "JOURNEY.md"),
        (3, "attachments"),
        (4, attached),
    ];
    for (ask, name) in asked_for {
        let named = json!({"Hyphae": {"quest": OSPREY, "document": name}});
        let mut read = asking(&machine, named);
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
        let read = read.await.expect("the reader's run");
        assert_eq!(read, read_of("osprey", &answer), "{name}");
    }

    // A quest osprey refuses is named in no line of the log, since
    // its asker made the name; one it answers is.
    let answered = "QEST-20261101-LOGGED";
    let made_up = "QEST-20261101-MADEUP";
    let mut read = asking(&machine, json!({"Hyphae": {"quest": made_up}}));
    let asked = handed(&mut lines, &mut read).await;
    let refusal = json!({"Err": "osprey answers skiff for a quest it was given"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    let _ = read.await.expect("the reader's run");
    let mut read = asking(&machine, json!({"Hyphae": {"quest": answered}}));
    let asked = handed(&mut lines, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {"record": record_of(answered)}}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    let read = read.await.expect("the reader's run");
    assert_eq!(read, read_of("osprey", &answer), "answered");
    let said = crate::lines::said();
    for line in [
        "the worker's session in 5e551011 read osprey's record of QEST-20261101-LOGGED",
        "the worker's session in 5e551011 asked osprey for a hypha and was refused",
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
    let machine = hanging(dir.path(), "\"fence\"");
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
            asking(&machine, ask.clone())
                .await
                .expect("the reader's run"),
            after("no link reaches osprey now"),
            "an ask no link takes is refused as that, each time"
        );
    }
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, writing) = dialled(&machine, &carry).await;
    let mut first = asking(&machine, ask.clone());
    let _ = handed(&mut lines, &mut first).await;
    let mut second = asking(&machine, ask.clone());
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
    let next = asking(&machine, ask).await.expect("the reader's run");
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
    let mut machine = hanging(dir.path(), "\"fence\"");
    // A store that is there and is no folder can't be read.
    let unread = dir.path().join("a-file");
    fs::write(&unread, "no folder\n").expect("written");
    let index = Arc::new(hyphae::Hyphae::at(Some(unread.clone())));
    machine.documents = Arc::new(document::Documents::of(Some(unread), Arc::clone(&index)));
    machine.hyphae = index;
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&machine, &carry).await;
    for ask in [
        json!({"Hyphae": {"quest": OSPREY}}),
        json!({"Hyphae": {"quest": OSPREY, "document": PLAN}}),
    ] {
        let refused = asking(&machine, ask.clone())
            .await
            .expect("the reader's run");
        assert_eq!(
            refused,
            json!({"Err": "this node can't read its store of hyphae now; ask again"}),
            "{ask} is refused as its own store's to answer first"
        );
    }
    assert_eq!(
        first_handed(&machine, &mut lines).await,
        json!(0),
        "unasked"
    );
}
