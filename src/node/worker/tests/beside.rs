//! A quest its node's store doesn't hold, read by a room's session
//! while the machine the node hangs from can't be asked: asked of the
//! machines beside it that its own record says were given the quest
//! too, and of no other.

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use super::super::hyphae::far;
use super::far::{LATER, asking, dialled, handed, hanging, heard, record_of, said};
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

/// Where a room in `dir` keeps what it shares, osprey kept as the
/// machine that made it.
fn shares_in(dir: &std::path::Path) -> Places {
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
fn maker_said_given(places: &Places, sibling: &str, quest: &str) {
    let mark = places.state.join("siblings").join(sibling).join(quest);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("the mark");
}

/// A link `machine` dialled that carries a quest's ask.
fn carry(machine: &str) -> Value {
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
async fn a_quest_is_asked_of_the_room_beside_that_the_makers_record_says_was_given_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    maker_said_given(&places, "wren", WRENS);
    // Given it too, and no link here reaches it.
    maker_said_given(&places, "gull", LATER);
    room.shares = Some(Arc::new(places));
    let (mut tern, mut terns) = dialled(&room, &carry("tern")).await;
    let (mut wren, mut wrens) = dialled(&room, &carry("wren")).await;

    // No link reaches osprey, so tern is asked at once, as osprey is.
    let mut read = asking(&room, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {"quest": BOTH, "by": BY}}}),
        "the quest alone, and which hold of the room asked"
    );
    let answer = json!({"Ok": {"Hypha": {"record": record_of(BOTH)}}});
    said(&mut terns, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        answer,
        "the session reads the record as tern answered it"
    );

    // A quest the record names no linked machine for is asked of no
    // machine beside, and refused in the words it always was.
    for quest in [LATER, "QEST-20261122-NOONES"] {
        let refused = asking(&room, json!({"Hyphae": {"quest": quest}}));
        assert_eq!(
            refused.await.expect("the reader's run"),
            json!({"Err": unlinked(quest)}),
            "{quest} is asked of no machine beside"
        );
    }

    // Wren was handed none of those: the first it is handed is the
    // quest the record names it for, and what it refuses is said.
    let mut read = asking(&room, json!({"Hyphae": {"quest": WRENS}}));
    let asked = handed(&mut wren, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
        (&json!(0), &json!(WRENS)),
        "wren is asked only for the quest it was given: {asked}"
    );
    let refusal = json!({"Err": format!("wren answers skiff for no such quest, and {NONE}")});
    said(&mut wrens, &json!({"ask": 0, "reply": refusal})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "{}; and none of the machines beside it that its record says were given the \
             quest too answered for it: wren",
            unlinked(WRENS)
        )}),
        "a quest no machine answered is refused, saying who was asked"
    );

    // Nor was tern: the next it is handed is its own quest again.
    let mut read = asking(&room, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(asked["ask"], json!(1), "tern heard of no other: {asked}");
    said(&mut terns, &json!({"ask": 1, "reply": answer})).await;
    assert_eq!(read.await.expect("the reader's run"), answer);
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
async fn a_room_beside_is_asked_once_the_machine_hung_from_has_said_nothing_a_while() {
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
async fn rooms_beside_are_waited_on_no_longer_than_the_machine_hung_from() {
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
            "osprey didn't answer within {waited:?}; and none of the machines beside it that \
             its record says were given the quest too answered for it: tern, wren"
        ),
        "who was asked, and that none answered"
    );
    assert!(
        began.elapsed() >= waited && began.elapsed() < waited + Duration::from_secs(1),
        "within the one wait, the machines beside having what was left of it: {:?}",
        began.elapsed()
    );
}

// HBZALA 8d55ded4: what a room may read is bounded by a record this
// machine holds, never by what it can't say. A record that can't be
// looked at names no machine, so none beside is asked, and the log
// says once that it couldn't be.
#[tokio::test]
async fn a_record_that_cant_be_looked_at_has_no_room_beside_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    let siblings = places.state.join("siblings");
    fs::create_dir_all(&siblings).expect("the record's folder");
    std::os::unix::fs::symlink("tern", siblings.join("tern")).expect("a link to itself");
    room.shares = Some(Arc::new(places));
    let (mut tern, _terns) = dialled(&room, &carry("tern")).await;

    for _ in 0..2 {
        let refused = tokio::select! {
            biased;
            handed = heard(&mut tern) => panic!("tern was asked: {handed}"),
            refused = asking(&room, json!({"Hyphae": {"quest": BOTH}})) => refused,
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
