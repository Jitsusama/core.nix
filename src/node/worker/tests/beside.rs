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
use super::far::{LATER, PLAN, asking, dialled, handed, hanging, heard, read_of, record_of, said};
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
        read_of("tern", &answer),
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
    let mut read = asking(&room, json!({"Hyphae": {"quest": BOTH}}));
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

// Our council (000059, 5 December 2026) found the order answers are
// taken in held by no test. What the machine a node hangs from
// refuses of a quest stands though a room beside was asked by then,
// its answer is the one taken where both have come, and the asks
// still out are let go.
#[tokio::test(start_paused = true)]
async fn the_word_of_the_machine_hung_from_stands_though_a_room_beside_was_asked() {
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
async fn a_room_beside_that_refuses_leaves_the_machine_hung_from_waited_on() {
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
async fn a_room_beside_is_asked_as_soon_as_the_machine_hung_from_cant_answer() {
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
            Err(format!("{cant}{NOR_BESIDE}tern ({why})")),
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
async fn a_room_beside_is_asked_where_the_machine_hung_from_answers_no_quest_at_all() {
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
async fn no_more_than_eight_rooms_beside_are_asked_the_first_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    for machine in NINE {
        maker_said_given(&places, machine, BOTH);
    }
    maker_said_given(&places, "tern", LATER);
    // No maker names itself, and nothing else holds that it doesn't.
    maker_said_given(&places, "osprey", WRENS);
    room.shares = Some(Arc::new(places));
    // Linked last first, so no order of linking is the order asked.
    let mut links = Vec::new();
    for machine in NINE.iter().rev() {
        links.push(dialled(&room, &carry(machine)).await);
    }
    links.reverse();

    let mut read = asking(&room, json!({"Hyphae": {"quest": BOTH}}));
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
    let mut read = asking(&room, json!({"Hyphae": {"quest": LATER}}));
    let asked = handed(terns, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["quest"]),
        (&json!(0), &json!(LATER)),
        "tern, the ninth, heard nothing of the quest nine were given: {asked}"
    );
    read.abort();

    // Osprey, linked, is asked as the machine hung from and never as
    // one beside: what it says is said as it always was.
    let (mut osprey, mut ospreys) = dialled(&room, &carry("osprey")).await;
    let mut read = asking(&room, json!({"Hyphae": {"quest": WRENS}}));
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
async fn a_document_is_read_from_a_room_beside_as_its_record_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    room.shares = Some(Arc::new(places));
    let (mut tern, mut terns) = dialled(&room, &carry("tern")).await;

    let named = json!({"Hyphae": {"quest": BOTH, "document": PLAN}});
    let mut read = asking(&room, named.clone());
    let asked = handed(&mut tern, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {"quest": BOTH, "document": PLAN, "by": BY}}}),
        "the document by its name, and which hold of the room asked"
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

    let mut read = asking(&room, named);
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
