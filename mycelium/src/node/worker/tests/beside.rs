//! A quest its node's store doesn't hold, read by a room's session
//! while the machine the node hangs from can't be asked: asked of the
//! machines beside it that its own record says were given the quest
//! too, and of no other; or, by a room whose record names none for
//! it and whose maker was asked nothing, of the machines beside it
//! that a link here reaches.
//!
//! Where the machines its record names are asked and none answers,
//! the refusal says a machine beside in two hundred letters at
//! most, keeps within them a longer word's ending that says to ask
//! again, and ends `; ask again` where the machine hung from or
//! any one beside said so by its last words, and only then.
//!
//! Long because both ways a machine beside comes to be asked are
//! held here, against the one stand-in room and its links.

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use super::super::hyphae::machines::{Unanswered, far, hung_then_beside, unnamed};
use super::far::{
    LATER, PLAN, asking, dialled, handed, hanging, hanging_to_wait, heard, read_of, record_of, said,
};
use crate::link::starts::Asks;
use crate::share::exchange::Places;
use crate::wire::{Hypha, Reply, Response};

/// A quest skiff was given whose files haven't come, which the
/// machine that made skiff said tern was given too.
const BOTH: &str = "QEST-20261120-BOTH01";

/// One it said wren was given too.
const WRENS: &str = "QEST-20261121-WRENS1";

/// How long a test's node waits on the machine it hangs from before
/// it asks a machine beside it too.
const AFTER: Duration = Duration::from_secs(10);

/// Who a test's ask is for.
const BY: &str = "the worker's session in 5e551011";

/// What a room beside refuses a quest with.
const NONE: &str = "this is none. Ask the machine that gave it";

/// What a refusal says after why the machine a node hangs from
/// answered nothing, ahead of each machine beside and why it didn't.
const NOR_BESIDE: &str = "; and none of the machines beside it that its record says were given \
                          the quest too answered for it: ";

/// Nine machines beside, in the order of their names.
const NINE: [&str; 9] = [
    "auk", "coot", "dove", "gull", "heron", "ibis", "pipit", "swift", "tern",
];

/// Where a room in `dir` keeps what it shares, osprey kept as the
/// machine that made it.
pub(super) fn shares_in(dir: &std::path::Path) -> Places {
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("the shares' state");
    fs::write(state.join("made-by"), "osprey").expect("who made the room");
    Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state,
    }
}

/// Keeps, as the machine that made the room said it, that `sibling`
/// was given `quest` too.
pub(super) fn maker_said_given(places: &Places, sibling: &str, quest: &str) {
    let mark = places.state.join("siblings").join(sibling).join(quest);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("the mark");
}

/// A link `machine` dialled that carries a quest's ask.
pub(super) fn carry(machine: &str) -> Value {
    json!({"Carry": {"machine": machine, "reopens": true, "hyphae": true}})
}

/// What the node's index holds none of, in its words for `quest`, and
/// that no link reaches osprey.
fn unlinked(quest: &str) -> String {
    format!(
        "this node's index holds no {quest}, so it asked osprey, the machine it hangs from: \
         no link reaches osprey now"
    )
}

/// A machine's answer for `quest`, keyed as its record.
fn answer_for(quest: &str) -> Response {
    Response::Hypha(Box::new(Hypha {
        record: record_of(quest),
        document: None,
    }))
}

/// What a link's stand-in is handed next while `reading` waits on it:
/// the quest asked and where its answer goes.
async fn asked_of<T>(
    link: &mut mpsc::UnboundedReceiver<(String, oneshot::Sender<Reply>)>,
    reading: &mut std::pin::Pin<&mut impl Future<Output = T>>,
) -> (String, oneshot::Sender<Reply>)
where
    T: std::fmt::Debug,
{
    tokio::select! {
        biased;
        handed = link.recv() => handed.expect("the link stands"),
        read = reading => panic!("the link was handed nothing: {read:?}"),
    }
}

// Joel, 5 December 2026 (b4b38cff): "a mycelial network that is self
// supporting and growing", which stands with the machine that made
// its rooms asleep. A room's node asked only that machine for a quest
// its index lacks (#1060), so with it asleep a room read nothing a
// room beside it holds. KP0L6A 42c233e0, a6d71620: it asks a room
// beside it too, and only one its own record, the maker's word, says
// was given the quest; never every room it links, since any of them
// could answer a record for a quest it was never given.
#[tokio::test]
async fn a_quest_is_asked_of_the_worker_machine_beside_that_the_makers_record_says_was_given_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    maker_said_given(&places, "wren", WRENS);
    // Given it too, and no link here reaches it.
    maker_said_given(&places, "gull", LATER);
    machine.shares = Some(Arc::new(places));
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;
    let (mut wren, mut wrens) = dialled(&machine, &carry("wren")).await;

    // No link reaches osprey, so tern is asked at once, as osprey is.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {"quest": BOTH, "by": BY, "held": "5e551011"}}}),
        "the quest, who asked, and the hold its session runs in, as the lender is told"
    );
    let answer = json!({"Ok": {"Hypha": {"record": record_of(BOTH)}}});
    said(&mut terns, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("tern", &answer),
        "the session reads the record as tern answered it"
    );

    // A quest the record names no linked machine for is asked of no
    // machine beside, and refused in the words it always was.
    for quest in [LATER, "QEST-20261122-NOONES"] {
        let refused = asking(&machine, json!({"Hyphae": {"quest": quest}}));
        assert_eq!(
            refused.await.expect("the reader's run"),
            json!({"Err": unlinked(quest)}),
            "{quest} is asked of no machine beside"
        );
    }

    // Wren was handed none of those: the first it is handed is the
    // quest the record names it for, and what it refuses is said.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut wren, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
        (&json!(0), &json!(WRENS)),
        "wren is asked only for the quest it was given: {asked}"
    );
    let why = format!("wren answers skiff for no such quest, and {NONE}");
    said(&mut wrens, &json!({"ask": 0, "reply": {"Err": why}})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{}{NOR_BESIDE}wren ({why})", unlinked(WRENS))}),
        "a quest no machine answered is refused, saying who was asked and why not"
    );
    let log = crate::lines::said();
    let line =
        format!("{BY} asked osprey and the machines beside it for a quest and none answered it");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");

    // Nor was tern: the next it is handed is its own quest again.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(asked["ask"], json!(1), "tern heard of no other: {asked}");
    said(&mut terns, &json!({"ask": 1, "reply": answer})).await;
    let read = read.await.expect("the reader's run");
    assert_eq!(read, read_of("tern", &answer));
    let log = crate::lines::said();
    let line = format!("{BY} read tern's record of {BOTH}");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");
    assert!(
        !log.iter().any(|line| line.contains(WRENS)),
        "and never a quest no machine answered for: {log:?}"
    );
}

// The same: a room beside is the second asked. The machine a node
// hangs from answers for more (a quest under one the room was given),
// so it is asked first and waited on a while, and its word is the one
// taken while it may yet come: what it refuses, no room beside is
// asked to say otherwise.
#[tokio::test(start_paused = true)]
async fn a_worker_machine_beside_is_asked_once_the_machine_hung_from_has_said_nothing_a_while() {
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let beside = ["tern".to_owned()];
    let began = tokio::time::Instant::now();
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (quest, _unanswered) = asked_of(&mut osprey, &mut reading).await;
    assert_eq!(quest, BOTH, "osprey is asked first");
    assert_eq!(began.elapsed(), Duration::ZERO, "and at once");
    let (quest, answer) = asked_of(&mut tern, &mut reading).await;
    assert_eq!(quest, BOTH, "then tern is asked for it");
    assert!(
        began.elapsed() >= AFTER && began.elapsed() < AFTER + Duration::from_secs(1),
        "once osprey has said nothing for the wait, and no sooner: {:?}",
        began.elapsed()
    );
    let said = Ok(answer_for(BOTH));
    answer.send(said).expect("the node waits on it");
    let read = reading.await.expect("tern answered");
    assert_eq!(
        (read.0.as_str(), &read.1.record["id"]),
        ("tern", &json!(BOTH)),
        "and its answer is read as tern's"
    );

    // Osprey's answer is taken though tern was asked meanwhile.
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let (_, _terns) = asked_of(&mut tern, &mut reading).await;
    let said = Ok(answer_for(BOTH));
    ospreys.send(said).expect("the node waits on it");
    let read = reading.await.expect("osprey answered");
    assert_eq!(read.0, "osprey", "osprey's word is taken while it may come");

    // What osprey refuses is the answer, and tern is asked nothing.
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let refusal = "osprey answers skiff for a quest it was given".to_owned();
    ospreys
        .send(Err(refusal.clone()))
        .expect("the node waits on it");
    assert_eq!(reading.await, Err(refusal), "osprey's refusal stands");
    assert!(tern.try_recv().is_err(), "and tern heard nothing of it");
}

// The same, where none answers: an ask ends within the one wait a
// quest's ask has, however many machines were asked, so the session
// that reads through its node is never kept past its own wait. And a
// record under another key is no answer, from a room beside as from
// the machine the node hangs from.
#[tokio::test(start_paused = true)]
async fn worker_machines_beside_are_waited_on_no_longer_than_the_machine_hung_from() {
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let mut wren = asks.quests_asked_of("wren");
    let beside = ["tern".to_owned(), "wren".to_owned()];
    let began = tokio::time::Instant::now();
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, _ospreys) = asked_of(&mut osprey, &mut reading).await;
    let (_, terns) = asked_of(&mut tern, &mut reading).await;
    let (_, _wrens) = asked_of(&mut wren, &mut reading).await;
    // Tern answers another quest's record for the id asked.
    let mut other = record_of(BOTH);
    other["key"] = json!(format!("hypha:{WRENS}"));
    let other = Hypha {
        record: other,
        document: None,
    };
    terns
        .send(Ok(Response::Hypha(Box::new(other))))
        .expect("the node waits on it");
    let refused = reading.await.expect_err("none answered for the quest");
    let waited = crate::link::starts::QUEST_ANSWERED_WITHIN;
    assert_eq!(
        refused,
        format!(
            "osprey didn't answer within {waited:?}{NOR_BESIDE}tern (tern answered another quest \
             than was asked), wren (wren didn't answer within {:?})",
            waited.saturating_sub(AFTER)
        ),
        "who was asked, and why each answered nothing"
    );
    assert!(
        began.elapsed() >= waited && began.elapsed() < waited + Duration::from_secs(1),
        "within the one wait, the machines beside having what was left of it: {:?}",
        began.elapsed()
    );

    // The machines no record names are held to the same one wait,
    // from when the quest's asking began: eight are out at once, the
    // ninth is asked as one of them refuses, with what is left of
    // the wait, and once the wait is spent none is asked, the tenth
    // hearing nothing. One that says nothing is counted as asked.
    let mut first: Vec<_> = (NINE[..8].iter())
        .map(|machine| asks.quests_asked_of(machine))
        .collect();
    let began = tokio::time::Instant::now();
    tokio::time::sleep(AFTER).await;
    let reading = unnamed(&asks, (Some("osprey"), &[]), (BOTH, None, BY), began);
    let mut reading = std::pin::pin!(reading);
    let mut answers = Vec::new();
    for link in &mut first {
        answers.push(asked_of(link, &mut reading).await.1);
    }
    tokio::select! {
        biased;
        read = &mut reading => panic!("it ended before its wait: {read:?}"),
        () = tokio::time::sleep(AFTER) => {}
    }
    (answers.remove(0))
        .send(Err(
            "auk answers skiff 2 quests at a time; ask again".to_owned()
        ))
        .expect("the node waits on it");
    let (_, _terns) = asked_of(&mut tern, &mut reading).await;
    assert_eq!(
        reading.await.expect_err("none answered for the quest"),
        Unanswered {
            asked: 9,
            again: 1,
            unasked: 0
        },
        "the one that refused and the eight that said nothing were asked"
    );
    assert!(
        began.elapsed() >= waited && began.elapsed() < waited + Duration::from_secs(1),
        "within the one wait from when the asking began: {:?}",
        began.elapsed()
    );
    assert!(
        wren.try_recv().is_err() && osprey.try_recv().is_err(),
        "the tenth by name heard nothing, nor did osprey"
    );
    the_one_wait_begins_as_the_machine_hung_from_is_asked().await;
}

/// Holds, under a paused clock, that the one wait a quest's ask has
/// begins as the machine hung from is asked, however late its own
/// link refuses for it; and that a room alone asks the machines
/// beside it then.
async fn the_one_wait_begins_as_the_machine_hung_from_is_asked() {
    let waited = crate::link::starts::QUEST_ANSWERED_WITHIN;
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let began = tokio::time::Instant::now();
    let reading = hung_then_beside(&asks, "osprey", (BOTH, None, BY), async { true });
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    tokio::select! {
        biased;
        read = &mut reading => panic!("it ended before osprey's link answered: {read:?}"),
        () = tokio::time::sleep(AFTER * 6) => {}
    }
    (ospreys.send(Err(unproven("osprey")))).expect("the node waits on it");
    let (_, _terns) = asked_of(&mut tern, &mut reading).await;
    assert_eq!(
        reading.await.expect_err("none answered for the quest"),
        (
            unproven("osprey"),
            Unanswered {
                asked: 1,
                again: 0,
                unasked: 0
            }
        ),
        "tern was asked and said nothing"
    );
    assert!(
        began.elapsed() >= waited && began.elapsed() < waited + Duration::from_secs(1),
        "within the one wait from when osprey was asked: {:?}",
        began.elapsed()
    );

    // A machine that is no room asks none beside it.
    let reading = hung_then_beside(&asks, "osprey", (BOTH, None, BY), async { false });
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    (ospreys.send(Err(unproven("osprey")))).expect("the node waits on it");
    assert_eq!(
        reading.await.expect_err("none answered for the quest"),
        (
            unproven("osprey"),
            Unanswered {
                asked: 0,
                again: 0,
                unasked: 0
            }
        ),
        "no machine beside was asked"
    );
    assert!(tern.try_recv().is_err(), "tern heard nothing more");
}

// HBZALA 8d55ded4: what a room may read is bounded by a record this
// machine holds, never by what it can't say. A record that can't be
// looked at names no machine, so none beside is asked, and the log
// says once that it couldn't be.
#[tokio::test]
async fn a_record_that_cant_be_looked_at_has_no_worker_machine_beside_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    let siblings = places.state.join("siblings");
    fs::create_dir_all(&siblings).expect("the record's folder");
    std::os::unix::fs::symlink("tern", siblings.join("tern")).expect("a link to itself");
    machine.shares = Some(Arc::new(places));
    let (mut tern, _terns) = dialled(&machine, &carry("tern")).await;

    for _ in 0..2 {
        let refused = tokio::select! {
            biased;
            handed = heard(&mut tern) => panic!("tern was asked: {handed}"),
            refused = asking(&machine, json!({"Hyphae": {"quest": BOTH}})) => refused,
        };
        assert_eq!(
            refused.expect("the reader's run"),
            json!({"Err": unlinked(BOTH)}),
            "refused as a quest no record names a machine for"
        );
    }
    let log = crate::lines::said();
    let line = format!("{BY} found the record of what tern was given can't be looked at");
    assert_eq!(
        log.iter().filter(|said| **said == line).count(),
        1,
        "the log says so once, naming no quest: {log:?}"
    );
}

// Our council (000059, 5 December 2026) found the order answers are
// taken in held by no test. What the machine a node hangs from
// refuses of a quest stands though a room beside was asked by then,
// its answer is the one taken where both have come, and the asks
// still out are let go.
#[tokio::test(start_paused = true)]
async fn the_word_of_the_machine_hung_from_stands_though_a_worker_machine_beside_was_asked() {
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let beside = ["tern".to_owned()];
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let (_, mut terns) = asked_of(&mut tern, &mut reading).await;
    let refusal = "osprey answers skiff for a quest it was given".to_owned();
    let said = Err(refusal.clone());
    ospreys.send(said).expect("the node waits on it");
    assert_eq!(reading.await, Err(refusal), "osprey's refusal stands");
    tokio::time::timeout(Duration::from_secs(1), terns.closed())
        .await
        .expect("tern's ask is let go");

    // Both have answered by the time the node looks: osprey's.
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let (_, terns) = asked_of(&mut tern, &mut reading).await;
    let said = Ok(answer_for(BOTH));
    terns.send(said).expect("the node waits on it");
    // Tern's answer reaches the node's ask of it before osprey's does.
    for _ in 0..3 {
        tokio::task::yield_now().await;
    }
    let said = Ok(answer_for(BOTH));
    ospreys.send(said).expect("the node waits on it");
    let read = reading.await.expect("both answered");
    assert_eq!(read.0, "osprey", "osprey's answer is the one taken");
}

// The same: a room beside that refuses ends nothing, so the machine
// a node hangs from is waited on as long as it ever was.
#[tokio::test(start_paused = true)]
async fn a_worker_machine_beside_that_refuses_leaves_the_machine_hung_from_waited_on() {
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let beside = ["tern".to_owned()];
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let (_, terns) = asked_of(&mut tern, &mut reading).await;
    let said = Err(format!("tern answers skiff for no such quest, and {NONE}"));
    terns.send(said).expect("the node waits on it");
    let waiting = tokio::time::timeout(AFTER, &mut reading).await;
    assert!(waiting.is_err(), "osprey is waited on still: {waiting:?}");
    let said = Ok(answer_for(BOTH));
    ospreys.send(said).expect("the node waits on it");
    let read = reading.await.expect("osprey answered");
    assert_eq!(read.0, "osprey", "and its answer is read");
}

// The same council: "at once where no link reaches that machine" was
// timed by no test, and a link that drops by none. And a machine that
// says it can't answer now, or whose link here is too old to be asked
// for a quest, has said nothing of the quest, so the rooms beside are
// asked then too (KP0L6A 42c233e0: "where that machine doesn't answer
// or isn't linked").
#[tokio::test(start_paused = true)]
async fn a_worker_machine_beside_is_asked_as_soon_as_the_machine_hung_from_cant_answer() {
    let beside = ["tern".to_owned()];
    // No link reaches osprey.
    let asks = Asks::default();
    let mut tern = asks.quests_asked_of("tern");
    let began = tokio::time::Instant::now();
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, terns) = asked_of(&mut tern, &mut reading).await;
    assert_eq!(began.elapsed(), Duration::ZERO, "tern is asked at once");
    let why = format!("tern answers skiff for no such quest, and {NONE}");
    terns.send(Err(why.clone())).expect("the node waits on it");
    assert_eq!(
        reading.await,
        Err(format!(
            "no link reaches osprey now{NOR_BESIDE}tern ({why})"
        )),
        "why osprey answered nothing, and why tern didn't"
    );

    // Its link drops with the quest asked.
    let mut osprey = asks.quests_asked_of("osprey");
    let began = tokio::time::Instant::now();
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let dropped = Duration::from_secs(3);
    assert!(
        tokio::time::timeout(dropped, &mut reading).await.is_err(),
        "nothing is read while osprey may answer"
    );
    drop(ospreys);
    let (_, terns) = asked_of(&mut tern, &mut reading).await;
    assert_eq!(began.elapsed(), dropped, "tern is asked as the link drops");
    let said = Ok(answer_for(BOTH));
    terns.send(said).expect("the node waits on it");
    assert_eq!(reading.await.expect("tern answered").0, "tern");

    // It says it can't answer now, or its link is too old to ask.
    for cant in [
        "osprey answers skiff 2 quests at a time; ask again",
        "osprey's link here is too old to carry a quest's ask",
    ] {
        let began = tokio::time::Instant::now();
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        let said = Err(cant.to_owned());
        ospreys.send(said).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        assert_eq!(began.elapsed(), Duration::ZERO, "{cant}: tern is asked");
        let why = "tern answers skiff 2 quests at a time; ask again".to_owned();
        terns.send(Err(why.clone())).expect("the node waits on it");
        assert_eq!(
            reading.await,
            Err(format!("{cant}{NOR_BESIDE}tern ({why}); ask again")),
            "what osprey said, and what tern did"
        );
    }
}

// Our council 000062 (finding 32), and KP0L6A f8a26006, toward a
// quest read with no hub: a machine hung from that is awake and
// answers no quest at all, for its mycelium is older than a quest's
// ask or its end holds no node's socket, said so in words the node
// took for its word on the quest. The read ended there, with a room
// beside that holds the quest unasked. These are the words a link
// refuses in (src/link/mod.rs, where its tests hold them).
#[tokio::test(start_paused = true)]
async fn a_worker_machine_beside_is_asked_where_the_machine_hung_from_answers_no_quest_at_all() {
    let beside = ["tern".to_owned()];
    let asks = Asks::default();
    let mut tern = asks.quests_asked_of("tern");
    let mut osprey = asks.quests_asked_of("osprey");
    for cant in [
        "osprey's mycelium is too old to answer a quest asked of it",
        "osprey answers no quest over this link",
    ] {
        let began = tokio::time::Instant::now();
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        let said = Err(cant.to_owned());
        ospreys.send(said).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        assert_eq!(began.elapsed(), Duration::ZERO, "{cant}: tern is asked");
        let said = Ok(answer_for(BOTH));
        terns.send(said).expect("the node waits on it");
        assert_eq!(reading.await.expect("tern answered").0, "tern", "{cant}");

        // And where no room beside answers either, the refusal says
        // why the machine hung from didn't, as it said it.
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        let said = Err(cant.to_owned());
        ospreys.send(said).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        let why = format!("tern answers skiff for no such quest, and {NONE}");
        terns.send(Err(why.clone())).expect("the node waits on it");
        assert_eq!(
            reading.await,
            Err(format!("{cant}{NOR_BESIDE}tern ({why})")),
            "what osprey said, and what tern did"
        );
    }

    // Words that only begin as those do are that machine's word on
    // the quest, which stands with no room beside asked (our
    // council 000077).
    let stands = "osprey answers no quest for skiff until it says what it declares";
    let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
    let mut reading = std::pin::pin!(reading);
    let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
    let said = Err(stands.to_owned());
    ospreys.send(said).expect("the node waits on it");
    assert_eq!(reading.await, Err(stands.to_owned()), "its word stands");
}

// The same council: nothing held the most machines asked, which of
// them, or that the machine a node hangs from is none of those
// beside it. A record names up to thirty-two machines a quest; one
// ask writes to the first eight by name and no more.
#[tokio::test]
async fn no_more_than_eight_machines_beside_are_asked_the_first_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    for machine in NINE {
        maker_said_given(&places, machine, BOTH);
    }
    maker_said_given(&places, "tern", LATER);
    // No maker names itself, and nothing else holds that it doesn't.
    maker_said_given(&places, "osprey", WRENS);
    shared.shares = Some(Arc::new(places));
    // Linked last first, so no order of linking is the order asked.
    let mut links = Vec::new();
    for machine in NINE.iter().rev() {
        links.push(dialled(&shared, &carry(machine)).await);
    }
    links.reverse();

    let mut read = asking(&shared, json!({"Hyphae": {"quest": BOTH}}));
    let mut refused = Vec::new();
    for (machine, (lines, writing)) in NINE.iter().zip(&mut links).take(8) {
        let asked = handed(lines, &mut read).await;
        assert_eq!(asked["asked"]["Hypha"]["quest"], json!(BOTH), "{machine}");
        let why = format!("{machine} answers skiff for no such quest, and {NONE}");
        said(
            writing,
            &json!({"ask": asked["ask"], "reply": {"Err": why}}),
        )
        .await;
        refused.push(format!("{machine} ({why})"));
    }
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{}{NOR_BESIDE}{}", unlinked(BOTH), refused.join(", "))}),
        "the first eight by name were asked, and are named in that order"
    );
    // The ninth was asked nothing: the first it is handed is another.
    let (terns, _) = &mut links[8];
    let mut read = asking(&shared, json!({"Hyphae": {"quest": LATER}}));
    let asked = handed(terns, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
        (&json!(0), &json!(LATER)),
        "tern, the ninth, heard nothing of the quest nine were given: {asked}"
    );
    read.abort();

    // Osprey, linked, is asked as the machine hung from and never as
    // one beside: what it says is said as it always was.
    let (mut osprey, mut ospreys) = dialled(&shared, &carry("osprey")).await;
    let mut read = asking(&shared, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut osprey, &mut read).await;
    let cant = "osprey's node gave no answer for the quest; ask again";
    said(
        &mut ospreys,
        &json!({"ask": asked["ask"], "reply": {"Err": cant}}),
    )
    .await;
    let refusal = format!(
        "this node's index holds no {WRENS}, so it asked osprey, the machine it hangs from: {cant}"
    );
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": refusal}),
        "osprey is asked once, and no machine beside"
    );
}

// The same council: no test asked a room beside for a document. One
// is asked of it by name as of the machine a node hangs from, read as
// that room said it, and a record alone is no answer to it.
#[tokio::test]
async fn a_document_is_read_from_a_machine_beside_as_its_record_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    machine.shares = Some(Arc::new(places));
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;

    let named = json!({"Hyphae": {"quest": BOTH, "document": PLAN}});
    let mut read = asking(&machine, named.clone());
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        asked["asked"]["Hypha"],
        json!({"quest": BOTH, "document": PLAN, "by": BY, "held": "5e551011"}),
        "the document by its name, who asked and the hold its session runs in"
    );
    let answer = json!({"Ok": {"Hypha": {
        "record": record_of(BOTH), "document": {"Said": "# Fishes\n"},
    }}});
    said(&mut terns, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("tern", &answer),
        "and read as tern said it"
    );
    let log = crate::lines::said();
    let line = format!("{BY} read a document of {BOTH} from tern");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");

    let mut read = asking(&machine, named);
    let asked = handed(&mut tern, &mut read).await;
    let bare = json!({"Ok": {"Hypha": {"record": record_of(BOTH)}}});
    said(&mut terns, &json!({"ask": asked["ask"], "reply": bare})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "{}{NOR_BESIDE}tern (tern answered another quest or document than was asked)",
            unlinked(BOTH)
        )}),
        "a record alone is no answer where a document was asked"
    );
}

/// What a refusal says after why the machine a node hangs from
/// couldn't be asked, ahead of how many machines beside were asked
/// with no record naming them.
const NOR_PROVEN: &str = "; nor did any machine beside it that a link here proves answer for it: ";

/// How skiff's own end of a link refuses to ask `machine` a quest,
/// where nothing proves the link is that machine's.
fn unproven(machine: &str) -> String {
    format!(
        "skiff is a worker, and neither a key nor a line of skiff's SSH file proves this link \
         is {machine}'s, so no quest is asked of it"
    )
}

/// A room's node, as a test of this file holds one.
type PlayedWorker = super::super::super::Shared<crate::store::memory::Memory>;

/// Skiff as [`hanging`] has it, declaring itself a worker as a room
/// does, with osprey kept as the machine that made it.
fn a_machine(dir: &std::path::Path) -> PlayedWorker {
    a_machine_to_wait(dir, None)
}

/// The same, an ask past the two its node asks at once waiting
/// `wait` for a turn.
fn a_machine_to_wait(dir: &std::path::Path, wait: Option<Duration>) -> PlayedWorker {
    let mut machine = hanging_to_wait(dir, "\"fence\"", wait);
    let declared = crate::declared::Declared {
        costs_money: true,
        ..Default::default()
    };
    let file = dir.join("declared.json");
    fs::write(&file, serde_json::to_vec(&declared).expect("a declaration")).expect("it is written");
    machine.declared = file;
    machine.shares = Some(Arc::new(shares_in(dir)));
    machine
}

/// What a lasting machine declares of itself, as its file holds it.
fn lasting() -> Vec<u8> {
    serde_json::to_vec(&crate::declared::Declared::default()).expect("a declaration")
}

/// Waits until `worker`'s node reaches `machine` through a link, or no
/// longer does.
async fn until_reached(worker: &PlayedWorker, machine: &str, reached: bool) {
    tokio::time::timeout(Duration::from_secs(30), async {
        while worker.asks.reached().iter().any(|name| name == machine) != reached {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the node's links move");
}

// KP0L6A 3aa67042, toward a quest read with no hub (Joel b4b38cff):
// on 6 December 2026 a room with its maker held off asked no room
// beside it for a quest its own record named none for, since no
// link reached its maker; so a room that never heard its maker,
// which keeps no record at all, could read nothing. A room whose record
// names no machine for a quest, and whose maker no link reaches,
// asks the rooms beside it that a link here reaches: each answers by
// its own record of what the maker said this room reaches. Where the
// maker can be asked, its word stands and no room beside hears of it.
#[tokio::test]
async fn a_machine_whose_maker_no_link_reaches_reads_a_quest_through_the_machines_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = a_machine(dir.path());
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;
    let (mut wren, mut wrens) = dialled(&machine, &carry("wren")).await;

    // A lasting machine is no room, and asks none beside it.
    let declared = fs::read(&machine.declared).expect("the declaration");
    fs::write(&machine.declared, lasting()).expect("it is written");
    let refused = tokio::select! {
        biased;
        handed = heard(&mut tern) => panic!("tern was asked: {handed}"),
        refused = asking(&machine, json!({"Hyphae": {"quest": LATER}})) => refused,
    };
    assert_eq!(
        refused.expect("the reader's run"),
        json!({"Err": unlinked(LATER)}),
        "a machine that is no worker is refused as it was"
    );
    fs::write(&machine.declared, declared).expect("it is written again");

    let mut read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {"quest": LATER, "by": BY, "held": "5e551011"}}}),
        "tern is asked, though no record names it, and told the hold the session runs in"
    );
    let asked = handed(&mut wren, &mut read).await;
    assert_eq!(asked["asked"]["Hypha"]["quest"], json!(LATER), "and wren");
    let why = format!("tern answers skiff for no such quest, and {NONE}");
    said(&mut terns, &json!({"ask": 0, "reply": {"Err": why}})).await;
    let answer = json!({"Ok": {"Hypha": {"record": record_of(LATER)}}});
    said(&mut wrens, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("wren", &answer),
        "the session reads the record as wren answered it"
    );
    let log = crate::lines::said();
    let line = format!("{BY} read wren's record of {LATER}");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");

    // Linked, osprey is asked alone, and what it refuses stands.
    let (mut osprey, mut ospreys) = dialled(&machine, &carry("osprey")).await;
    until_reached(&machine, "osprey", true).await;
    let mut read = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut osprey, &mut read).await;
    let cant = "osprey answers skiff for no such quest";
    said(
        &mut ospreys,
        &json!({"ask": asked["ask"], "reply": {"Err": cant}}),
    )
    .await;
    let refusal = format!(
        "this node's index holds no {WRENS}, so it asked osprey, the machine it hangs from: {cant}"
    );
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": refusal}),
        "osprey's word stands"
    );
    // An ask osprey's link took and never answered is none unsent:
    // osprey may have heard it, so no room beside is asked.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    handed(&mut osprey, &mut read).await;
    drop((osprey, ospreys));
    let dropped = format!(
        "this node's index holds no {WRENS}, so it asked osprey, the machine it hangs from: \
         the link to osprey dropped before it answered"
    );
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": dropped}),
        "a link that dropped under an ask is refused as it was"
    );
    // No room beside heard of that quest: with osprey's link gone,
    // the next each is handed is its second ask, for another.
    until_reached(&machine, "osprey", false).await;
    let mut read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    for lines in [&mut tern, &mut wren] {
        let asked = handed(lines, &mut read).await;
        assert_eq!(
            (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
            (&json!(1), &json!(LATER)),
            "a room beside heard nothing of a quest osprey answered for: {asked}"
        );
    }
    read.abort();
}

// The same: where no room beside answers, the session is told once
// each asked has, with how many were asked and no names, since the maker said
// of none of them that it was given the quest. Eight are out at a
// time, the next asked as one of those answers. A link whose own end
// asked nothing, since nothing proves its far end, is none of them;
// and where one of those asked can't answer now, the session is told
// to ask again.
#[tokio::test]
async fn a_quest_no_worker_machine_beside_answers_is_refused_with_how_many_were_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path());
    let mut links = Vec::new();
    for machine in NINE.iter().rev() {
        links.push(dialled(&shared, &carry(machine)).await);
    }
    links.reverse();

    // Where one of the first eight answers, the ninth hears nothing.
    let mut read = asking(&shared, json!({"Hyphae": {"quest": WRENS}}));
    let mut asks = Vec::new();
    for (lines, _) in links.iter_mut().take(8) {
        asks.push(handed(lines, &mut read).await["ask"].clone());
    }
    let answer = json!({"Ok": {"Hypha": {"record": record_of(WRENS)}}});
    let swifts = &mut links[7].1;
    said(swifts, &json!({"ask": asks[7], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("swift", &answer),
        "the eighth by name answered"
    );

    let mut read = asking(&shared, json!({"Hyphae": {"quest": LATER}}));
    let mut asks = Vec::new();
    for (lines, _) in links.iter_mut().take(8) {
        asks.push(handed(lines, &mut read).await["ask"].clone());
    }
    for ((machine, (_, writing)), ask) in NINE.iter().zip(&mut links).zip(&asks) {
        // Gull's link asked nothing of its far end, and says why.
        let why = match *machine {
            "gull" => unproven("gull"),
            // Coot can't answer now, and says so.
            "coot" => "coot answers skiff 2 quests at a time; ask again".to_owned(),
            _ => format!("{machine} answers skiff for no such quest, and {NONE}"),
        };
        said(writing, &json!({"ask": ask, "reply": {"Err": why}})).await;
    }
    // Tern, the ninth by name, is asked only as one of the eight
    // before it has answered.
    let (terns, writing) = &mut links[8];
    let asked = handed(terns, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
        (&json!(0), &json!(LATER)),
        "the ninth heard nothing of a quest one of the eight answered: {asked}"
    );
    let why = format!("tern answers skiff for no such quest, and {NONE}");
    said(
        writing,
        &json!({"ask": asked["ask"], "reply": {"Err": why}}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "{}{NOR_PROVEN}8 asked, 1 of which said to ask again; ask again",
            unlinked(LATER)
        )}),
        "eight of the nine linked were asked, none is named, and one said to ask again"
    );
    let log = crate::lines::said();
    let line =
        format!("{BY} asked osprey and the machines beside it for a quest and none answered it");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");
}

// The same, for a room whose unit names no machine it hangs from: it
// asks the rooms beside it alone, where its node said only that its
// index holds no such quest.
#[tokio::test]
async fn a_worker_machine_that_hangs_from_no_machine_reads_a_quest_through_those_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = a_machine(dir.path());
    machine.lends_from = None;
    let none = json!({"Err": "this node's index holds no such quest"});
    let read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    assert_eq!(
        read.await.expect("the reader's run"),
        none,
        "a room no link reaches refuses as it did"
    );
    // A machine that declares nothing is no room, and asks none;
    // nor is one that declares itself a lasting machine.
    let declared = fs::read(&machine.declared).expect("the declaration");
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;
    for lasting in [None, Some(lasting())] {
        match lasting {
            None => fs::remove_file(&machine.declared).expect("it is taken away"),
            Some(lasting) => fs::write(&machine.declared, lasting).expect("it is written"),
        }
        let refused = tokio::select! {
            biased;
            handed = heard(&mut tern) => panic!("tern was asked: {handed}"),
            refused = asking(&machine, json!({"Hyphae": {"quest": LATER}})) => refused,
        };
        assert_eq!(
            refused.expect("the reader's run"),
            none,
            "a machine that is no worker asks no machine beside it"
        );
    }
    fs::write(&machine.declared, declared).expect("it is written again");

    let mut read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {"quest": LATER, "by": BY, "held": "5e551011"}}}),
        "tern is asked and told the hold its session runs in, and was asked nothing before"
    );
    let answer = json!({"Ok": {"Hypha": {"record": record_of(LATER)}}});
    said(&mut terns, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("tern", &answer),
        "and its answer is read as tern's"
    );

    let mut read = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut tern, &mut read).await;
    let why = format!("tern answers skiff for no such quest, and {NONE}");
    said(
        &mut terns,
        &json!({"ask": asked["ask"], "reply": {"Err": why}}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "this node's index holds no {WRENS}, and it hangs from no machine{NOR_PROVEN}1 asked"
        )}),
        "none answered, and one was asked"
    );
    let log = crate::lines::said();
    let line = format!("{BY} asked the machines beside it for a quest and none answered it");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");

    // Where its one link asked tern nothing, no machine was asked,
    // and the room answers as one no link reaches does.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut tern, &mut read).await;
    let why = unproven("tern");
    said(
        &mut terns,
        &json!({"ask": asked["ask"], "reply": {"Err": why}}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        none,
        "no machine was asked, so the refusal is as it was"
    );
    let log = crate::lines::said();
    let line =
        format!("{BY} found this machine's own links asked 1 of the machines beside it nothing");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");
}

// The same: a room links more machines than a quest is named as
// given to. No more than thirty-two are asked, in the order of their
// names, and a machine asked nothing is none of the thirty-two.
#[tokio::test]
async fn no_more_than_thirty_two_machines_no_record_names_are_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path());
    let names: Vec<String> = (1..=34).map(|n| format!("tern{n:02}")).collect();
    let mut links = Vec::new();
    for machine in names.iter().rev() {
        links.push(dialled(&shared, &carry(machine)).await);
    }
    links.reverse();

    let mut read = asking(&shared, json!({"Hyphae": {"quest": LATER}}));
    let refused = format!("it answers skiff for no such quest, and {NONE}");
    // The first by name was asked nothing by its own link, so the
    // thirty-third is the thirty-second asked.
    let mut why = unproven("tern01");
    for round in links[..33].chunks_mut(8) {
        let mut asks = Vec::new();
        for (lines, _) in round.iter_mut() {
            asks.push(handed(lines, &mut read).await["ask"].clone());
        }
        for ((_, writing), ask) in round.iter_mut().zip(&asks) {
            said(writing, &json!({"ask": ask, "reply": {"Err": why}})).await;
            why.clone_from(&refused);
        }
    }
    let last = &mut links[33].0;
    let refused = tokio::select! {
        biased;
        refused = &mut read => refused.expect("the reader's run"),
        asked = heard(last) => panic!("a thirty-third was asked: {asked}"),
    };
    assert_eq!(
        refused,
        json!({"Err": format!("{}{NOR_PROVEN}32 asked", unlinked(LATER))}),
        "thirty-two were asked, and the last by name nothing"
    );
}

// The same: a machine this node's own link refused for was asked
// nothing, and is no machine asked: the link's end asks no quest of
// an end nothing proves, now or yet, or the link or the other
// machine's mycelium is too old for a quest's ask. Where every link
// is such, the refusal is as it was with no machine beside, and the
// log says how many were asked nothing. And a record that can't be
// looked at names no machine, so a room asks none by it.
#[tokio::test]
async fn a_machine_asked_nothing_is_none_asked_and_a_record_unread_asks_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = a_machine(dir.path());
    let (mut gull, mut gulls) = dialled(&machine, &carry("gull")).await;
    let (mut heron, mut herons) = dialled(&machine, &carry("heron")).await;
    let (mut ibis, mut ibises) = dialled(&machine, &carry("ibis")).await;
    let (mut pipit, mut pipits) = dialled(&machine, &carry("pipit")).await;

    let mut read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    let yet = "skiff has yet to say whether it is a worker, and neither a key nor a line of \
               skiff's SSH file proves this link is ibis's, so no quest is asked of it yet; \
               ask again";
    for (lines, writing, why) in [
        (&mut gull, &mut gulls, unproven("gull").as_str()),
        (
            &mut heron,
            &mut herons,
            "heron's mycelium is too old to answer a quest asked of it",
        ),
        (&mut ibis, &mut ibises, yet),
        (
            &mut pipit,
            &mut pipits,
            "pipit's link here is too old to carry a quest's ask",
        ),
    ] {
        let asked = handed(lines, &mut read).await;
        said(
            writing,
            &json!({"ask": asked["ask"], "reply": {"Err": why}}),
        )
        .await;
    }
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": unlinked(LATER)}),
        "no machine was asked, so none is counted"
    );
    let log = crate::lines::said();
    let line = format!("{BY} asked osprey for a quest and was refused");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");
    let line =
        format!("{BY} found this machine's own links asked 4 of the machines beside it nothing");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");
    assert!(
        !log.iter().any(|line| line.contains("none answered it")),
        "and of no machine beside as asked: {log:?}"
    );

    // The record of what gull was given can't be looked at.
    let siblings = dir.path().join("state").join("siblings");
    fs::create_dir_all(&siblings).expect("the record's folder");
    std::os::unix::fs::symlink("gull", siblings.join("gull")).expect("a link to itself");
    let refused = tokio::select! {
        biased;
        handed = heard(&mut gull) => panic!("gull was asked: {handed}"),
        handed = heard(&mut heron) => panic!("heron was asked: {handed}"),
        refused = asking(&machine, json!({"Hyphae": {"quest": LATER}})) => refused,
    };
    assert_eq!(
        refused.expect("the reader's run"),
        json!({"Err": unlinked(LATER)}),
        "a record that can't be looked at has no machine asked"
    );
}

// The same: one machine beside that takes the ask and says nothing,
// as one asleep whose link hasn't dropped, holds one of the eight
// asks out and not the read. The ninth by name is asked as another
// of the eight refuses, and its answer is read: a document, asked
// of it by name as a record is.
#[tokio::test]
async fn a_machine_beside_that_says_nothing_holds_one_ask_and_not_the_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path());
    let mut links = Vec::new();
    for machine in NINE.iter().rev() {
        links.push(dialled(&shared, &carry(machine)).await);
    }
    links.reverse();

    let named = json!({"Hyphae": {"quest": LATER, "document": PLAN}});
    let mut read = asking(&shared, named);
    let mut asks = Vec::new();
    for (lines, _) in links.iter_mut().take(8) {
        asks.push(handed(lines, &mut read).await["ask"].clone());
    }
    // Auk, the first by name, says nothing; coot refuses.
    let why = format!("coot answers skiff for no such quest, and {NONE}");
    let coots = &mut links[1].1;
    said(coots, &json!({"ask": asks[1], "reply": {"Err": why}})).await;
    let (terns, writing) = &mut links[8];
    let asked = handed(terns, &mut read).await;
    assert_eq!(
        asked["asked"]["Hypha"],
        json!({"quest": LATER, "document": PLAN, "by": BY, "held": "5e551011"}),
        "the ninth is asked for the document by its name, and told the hold as each is"
    );
    let answer = json!({"Ok": {"Hypha": {
        "record": record_of(LATER), "document": {"Said": "# Fishes\n"},
    }}});
    said(writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("tern", &answer),
        "the ninth by name answered while the first said nothing"
    );
    let log = crate::lines::said();
    let line = format!("{BY} read a document of {LATER} from tern");
    assert!(log.contains(&line), "the log says {line:?}: {log:?}");
}

// The same: a machine hung from whose own link here asks it no
// quest, since nothing proves that link is its, was asked nothing
// and so can't be asked, as one no link reaches can't. A room asks
// the machines beside it then: those a link here reaches where its
// record names none, and those its record names at once.
#[tokio::test]
async fn a_maker_its_link_asks_nothing_is_one_that_cant_be_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = a_machine(dir.path());
    maker_said_given(&shares_in(dir.path()), "tern", BOTH);
    let (mut osprey, mut ospreys) = dialled(&machine, &carry("osprey")).await;
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;
    let why = unproven("osprey");

    for quest in [LATER, BOTH] {
        let mut read = asking(&machine, json!({"Hyphae": {"quest": quest}}));
        let asked = handed(&mut osprey, &mut read).await;
        assert_eq!(
            asked["asked"]["Hypha"]["quest"],
            json!(quest),
            "osprey is asked first, and once a quest"
        );
        said(
            &mut ospreys,
            &json!({"ask": asked["ask"], "reply": {"Err": why}}),
        )
        .await;
        let asked = handed(&mut tern, &mut read).await;
        assert_eq!(
            asked["asked"]["Hypha"]["quest"],
            json!(quest),
            "tern is asked"
        );
        let answer = json!({"Ok": {"Hypha": {"record": record_of(quest)}}});
        said(&mut terns, &json!({"ask": asked["ask"], "reply": answer})).await;
        assert_eq!(
            read.await.expect("the reader's run"),
            read_of("tern", &answer),
            "{quest} is read from tern, osprey having been asked nothing"
        );
    }
}

// The same: a room that hangs from no machine looks at its record as
// any room does, and asks none while it can't be looked at; and a
// document no record could name is asked of no machine, the node
// answering both as it always did.
#[tokio::test]
async fn a_machine_that_hangs_from_none_asks_none_by_a_record_it_cant_look_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = a_machine(dir.path());
    machine.lends_from = None;
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;

    let mut read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    let asked = handed(&mut tern, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {"record": record_of(LATER)}}});
    said(&mut terns, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("tern", &answer),
        "tern is asked while the record can be looked at"
    );

    let named = json!({"Hyphae": {"quest": WRENS, "document": "notes.txt"}});
    let refused = tokio::select! {
        biased;
        handed = heard(&mut tern) => panic!("tern was asked: {handed}"),
        refused = asking(&machine, named) => refused,
    };
    assert_eq!(
        refused.expect("the reader's run"),
        json!({"Err": "this node holds no such quest"}),
        "a document no record could name is refused as it always was"
    );

    let siblings = dir.path().join("state").join("siblings");
    fs::create_dir_all(&siblings).expect("the record's folder");
    std::os::unix::fs::symlink("tern", siblings.join("tern")).expect("a link to itself");
    let refused = tokio::select! {
        biased;
        handed = heard(&mut tern) => panic!("tern was asked: {handed}"),
        refused = asking(&machine, json!({"Hyphae": {"quest": WRENS}})) => refused,
    };
    assert_eq!(
        refused.expect("the reader's run"),
        json!({"Err": "this node's index holds no such quest"}),
        "a record that can't be looked at has no machine asked"
    );
}

// The same: a room that hangs from no machine keeps its maker's
// record all the same. Where that names a room a link reaches for a
// quest, that room is asked and no other, as on a room that hangs
// from a machine: the maker's word bounds who hears of a quest.
#[tokio::test]
async fn a_machine_that_hangs_from_none_asks_the_machines_its_record_names_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = a_machine(dir.path());
    machine.lends_from = None;
    maker_said_given(&shares_in(dir.path()), "wren", WRENS);
    let (mut tern, _terns) = dialled(&machine, &carry("tern")).await;
    let (mut wren, mut wrens) = dialled(&machine, &carry("wren")).await;

    let mut read = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut wren, &mut read).await;
    assert_eq!(
        asked["asked"]["Hypha"]["quest"],
        json!(WRENS),
        "wren, which the record names, is asked"
    );
    let answer = json!({"Ok": {"Hypha": {"record": record_of(WRENS)}}});
    said(&mut wrens, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("wren", &answer),
        "and its answer is read as wren's"
    );
    // Tern heard nothing of that quest: the next it is handed is
    // its first ask, for a quest the record names no room for.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
        (&json!(0), &json!(LATER)),
        "tern heard nothing of a quest the record names wren for: {asked}"
    );
    read.abort();
}

// The same: a room that hangs from no machine asks the rooms beside
// it for as many quests at once as any room asks, a session's read
// past them told to ask again, so what its sessions cost the rooms
// beside it is bounded.
#[tokio::test]
async fn a_machine_that_hangs_from_none_asks_the_machines_beside_it_for_two_quests_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = a_machine_to_wait(dir.path(), Some(Duration::from_secs(1)));
    machine.lends_from = None;
    let (mut tern, _terns) = dialled(&machine, &carry("tern")).await;
    let mut first = asking(&machine, json!({"Hyphae": {"quest": LATER}}));
    handed(&mut tern, &mut first).await;
    let mut second = asking(&machine, json!({"Hyphae": {"quest": WRENS}}));
    handed(&mut tern, &mut second).await;
    let third = tokio::select! {
        biased;
        handed = heard(&mut tern) => panic!("a third at once was handed: {handed}"),
        refused = asking(&machine, json!({"Hyphae": {"quest": BOTH}})) => refused,
    };
    assert_eq!(
        third.expect("the reader's run"),
        json!({"Err": "this node is asking the machines beside it for as many quests as it \
                       asks at once; ask again"}),
        "a third that found no turn is told to ask again"
    );
    first.abort();
    second.abort();
}

// A room beside that waits on a way for a quest refuses it in more
// letters than a refusal says of one machine, and ends them `; ask
// again`. The cut lost that ending, and the whole refusal never
// ended so whoever said it, so a session that read the refusal
// learned from nothing in it that the quest was worth asking for
// again.
#[tokio::test(start_paused = true)]
async fn a_refusal_that_names_the_machines_beside_says_to_ask_again_where_any_machine_said_so() {
    let beside = ["tern".to_owned()];
    let asks = Asks::default();
    let mut tern = asks.quests_asked_of("tern");
    let mut osprey = asks.quests_asked_of("osprey");
    let old = "osprey's link here is too old to carry a quest's ask";
    let busy = "osprey answers skiff 2 quests at a time; ask again";
    let firm = format!("tern answers skiff for no such quest, and {NONE}");
    let again = "tern answers skiff 2 quests at a time; ask again".to_owned();
    let long = format!("tern waits on a way, {}", "w".repeat(260));
    let long_again = format!("{long}; ask again");
    let cut = |why: &str| why.chars().take(200).collect::<String>();
    let kept = |why: &str| why.chars().take(186).collect::<String>();
    for (what, ospreys_word, terns_word, terns_said, ends) in [
        ("neither said so", old, firm.clone(), firm.clone(), ""),
        ("neither, cut", old, long.clone(), cut(&long), ""),
        (
            "the machine hung from",
            busy,
            firm.clone(),
            firm.clone(),
            "; ask again",
        ),
        (
            "a room beside",
            old,
            again.clone(),
            again.clone(),
            "; ask again",
        ),
        (
            "a room beside, past the cut",
            old,
            long_again.clone(),
            format!("{}...; ask again", kept(&long_again)),
            "; ask again",
        ),
    ] {
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        (ospreys.send(Err(ospreys_word.to_owned()))).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        terns.send(Err(terns_word)).expect("the node waits on it");
        assert_eq!(
            reading.await,
            Err(format!(
                "{ospreys_word}{NOR_BESIDE}tern ({terns_said}){ends}"
            )),
            "{what}"
        );
    }
}

// What the word to ask again is read by, as it stood: each machine
// the refusal names, the machine hung from and every room beside,
// and a why's last words alone, whatever stands before them.
#[tokio::test(start_paused = true)]
async fn the_word_to_ask_again_is_read_of_each_machine_named_and_at_a_whys_end_alone() {
    let beside = ["tern".to_owned(), "wren".to_owned()];
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let mut wren = asks.quests_asked_of("wren");
    let old = "osprey's link here is too old to carry a quest's ask";
    let busy = "osprey answers skiff 2 quests at a time; ask again";
    let again = |machine: &str| format!("{machine} answers skiff 2 quests at a time; ask again");
    let firm = |machine: &str| format!("{machine} answers skiff for no such quest, and {NONE}");
    let colon = "tern's way here is not proven yet: ask again".to_owned();
    let before = format!("tern said to ask again, and then that {NONE}");
    for (what, ospreys_word, terns_word, wrens_word, ends) in [
        (
            "the first room alone",
            old,
            again("tern"),
            firm("wren"),
            "; ask again",
        ),
        (
            "the second room alone",
            old,
            firm("tern"),
            again("wren"),
            "; ask again",
        ),
        (
            "all three",
            busy,
            again("tern"),
            again("wren"),
            "; ask again",
        ),
        ("none of the three", old, firm("tern"), firm("wren"), ""),
        (
            "by other marks before the words",
            old,
            colon,
            firm("wren"),
            "; ask again",
        ),
        ("said before a why's end", old, before, firm("wren"), ""),
    ] {
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        (ospreys.send(Err(ospreys_word.to_owned()))).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        let (_, wrens) = asked_of(&mut wren, &mut reading).await;
        (terns.send(Err(terns_word.clone()))).expect("the node waits on it");
        (wrens.send(Err(wrens_word.clone()))).expect("the node waits on it");
        assert_eq!(
            reading.await,
            Err(format!(
                "{ospreys_word}{NOR_BESIDE}tern ({terns_word}), wren ({wrens_word}){ends}"
            )),
            "{what}"
        );
    }
}

// The cut's edge, as it stood: a why is said whole up to two hundred
// letters, counted as letters and not as bytes, whether or not it
// says to ask again; and one that says no such word is cut to its
// first two hundred.
#[tokio::test(start_paused = true)]
async fn a_why_is_said_whole_to_two_hundred_letters_and_one_with_no_word_is_cut_there() {
    let beside = ["tern".to_owned()];
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let old = "osprey's link here is too old to carry a quest's ask";
    // A why of `letters` letters that ends `tail`, filled with `fill`.
    let why_of = |letters: usize, fill: char, tail: &str| {
        let head = "tern waits on a way, ";
        let filling = letters - head.chars().count() - tail.chars().count();
        format!("{head}{}{tail}", String::from(fill).repeat(filling))
    };
    for (letters, fill, tail, ends) in [
        (200, 'w', " and no more", ""),
        (201, 'w', " and no more", ""),
        (201, '\u{e9}', " and no more", ""),
        (200, 'w', "; ask again", "; ask again"),
        (161, '\u{e9}', "; ask again", "; ask again"),
    ] {
        let why = why_of(letters, fill, tail);
        assert_eq!(why.chars().count(), letters, "as long as meant");
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        (ospreys.send(Err(old.to_owned()))).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        terns.send(Err(why.clone())).expect("the node waits on it");
        let said: String = why.chars().take(200).collect();
        assert_eq!(
            reading.await,
            Err(format!("{old}{NOR_BESIDE}tern ({said}){ends}")),
            "{letters} letters of {fill:?} ending {tail:?}"
        );
    }
}

// The same ending as a session reads it at the socket, the node's
// own words before it: nothing the node adds follows the word.
#[tokio::test]
async fn a_session_reads_the_refusal_ending_with_the_word_to_ask_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    machine.shares = Some(Arc::new(places));
    let (mut tern, mut terns) = dialled(&machine, &carry("tern")).await;

    let mut read = asking(&machine, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(asked["asked"]["Hypha"]["quest"], json!(BOTH), "{asked}");
    let why = "tern answers skiff 2 quests at a time; ask again";
    said(&mut terns, &json!({"ask": 0, "reply": {"Err": why}})).await;

    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{}{NOR_BESIDE}tern ({why}); ask again", unlinked(BOTH))}),
        "the refusal whole, as the session reads it"
    );
}

// A why a few letters past two hundred that ended `; ask again` was
// cut inside those words and then given them again, and any longer
// one was said in two hundred and fourteen letters, more than the
// two hundred a refusal says of one machine. The word is kept
// within the two hundred instead, the why's first letters giving
// way to it.
#[tokio::test(start_paused = true)]
async fn a_why_past_two_hundred_letters_keeps_its_word_to_ask_again_within_them() {
    let beside = ["tern".to_owned()];
    let asks = Asks::default();
    let mut osprey = asks.quests_asked_of("osprey");
    let mut tern = asks.quests_asked_of("tern");
    let old = "osprey's link here is too old to carry a quest's ask";
    // A why of `letters` letters that says to ask again, filled
    // with `fill`.
    let why_of = |letters: usize, fill: char| {
        let (head, tail) = ("tern waits on a way, ", "; ask again");
        let filling = letters - head.chars().count() - tail.chars().count();
        format!("{head}{}{tail}", String::from(fill).repeat(filling))
    };
    for (letters, fill) in [
        (201, 'w'),
        (205, 'w'),
        (210, 'w'),
        (213, 'w'),
        (214, 'w'),
        (292, 'w'),
        (201, '\u{e9}'),
        (213, '\u{e9}'),
    ] {
        let why = why_of(letters, fill);
        assert_eq!(why.chars().count(), letters, "as long as meant");
        let reading = far(&asks, ("osprey", &beside), (BOTH, None, BY), AFTER);
        let mut reading = std::pin::pin!(reading);
        let (_, ospreys) = asked_of(&mut osprey, &mut reading).await;
        (ospreys.send(Err(old.to_owned()))).expect("the node waits on it");
        let (_, terns) = asked_of(&mut tern, &mut reading).await;
        terns.send(Err(why.clone())).expect("the node waits on it");
        let first: String = why.chars().take(186).collect();
        let said = format!("{first}...; ask again");
        assert_eq!(said.chars().count(), 200, "two hundred letters in all");
        assert_eq!(
            reading.await,
            Err(format!("{old}{NOR_BESIDE}tern ({said}); ask again")),
            "{letters} letters of {fill:?}"
        );
    }
}
