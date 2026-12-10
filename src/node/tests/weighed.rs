//! The room a carry goes to, asked before the seat is told anything.
//!
//! On 10 December 2026 a seat was carried from one room to a room
//! beside it whose launcher took no arrival: the seat ended where it
//! ran and nothing started. These tests hold a room's node to asking
//! first, once, with its seat still running: what the room beside
//! declares of its launcher, and then that room's own end of the
//! link, whose yes alone lets the carry be kept and told. The link
//! is a stand-in that speaks by its words, as a node from before the
//! ask would hear them.

use super::carried::{carried, heard};
use super::carried_beside::{as_its_links_end, tells_its_seat};
use super::carries_itself::{Seated, skiff_seated_alone, told_its_seat};
use super::room_eases::its_seat_to_tern;
use super::seated::QUEST;
use super::*;

/// What a room beside answers an arrival weighed that it would let.
const WEIGHED: &str = r#"{"Ok":"Weighed"}"#;

/// Stands in for `machine`'s end of its link with `room`: a
/// connection that says it carries an arrival to weigh and nothing
/// else, and answers each ask handed to it with `reply`, a line of
/// JSON, or leaves it unanswered where there is none. Each ask
/// comes back to the test as it was handed. Said by its words, as a
/// node from before the ask would hear them.
async fn weighs_beside(
    room: &Shared<Memory>,
    machine: &str,
    reply: Option<&'static str>,
) -> mpsc::UnboundedReceiver<Value> {
    let carries = json!({"Carry": {"machine": machine, "weighs": true}});
    let (mut lines, mut writing) = carried(room, &carries).await;
    let (handed, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            if let Some(reply) = reply {
                let reply: Value = serde_json::from_str(reply).expect("a reply is JSON");
                let answer = json!({"ask": asked["ask"], "reply": reply});
                carried::said(&mut writing, &answer).await;
            }
            let _ = handed.send(asked);
        }
    });
    asks
}

/// Skiff with its seat ([`skiff_seated_alone`]), where tern and
/// heron each answer an arrival skiff weighs that they would let
/// it ([`weighs_beside`]): the room every test of a carry between
/// rooms stands in, but those of the ask itself.
pub(super) async fn skiff_seated(dir: &Path, store: &Memory) -> Seated {
    let room = skiff_seated_alone(dir, store).await;
    for beside in ["tern", "heron"] {
        drop(weighs_beside(&room, beside, Some(WEIGHED)).await);
    }
    room
}

/// Why the program on kestrel asks.
const WHY: &str = "tern has more room";

/// The carry of skiff's seat to tern that a program on kestrel,
/// which made skiff, asks.
fn asks_tern() -> Request {
    let said = json!({"CarryAsked": {
        "quest": QUEST, "to": "tern", "from": "kestrel", "unit": "mover.service", "why": WHY,
    }});
    serde_json::from_value(said).expect("a node of this build reads the ask")
}

/// Why `told` was refused, where it was.
fn refused(told: &Answer) -> &str {
    match told {
        Answer::Err(why) => why,
        Answer::Refused(refused) => &refused.why,
        Answer::Ok(_) => "",
    }
}

/// Whether skiff's seat was told nothing and no carry is kept.
fn untold(dir: &Path) -> bool {
    told_its_seat(dir).is_empty() && !dir.join("carries.jsonl").exists()
}

/// The next ask the stand-in for a room beside was handed, where one
/// comes within a few seconds.
async fn handed(asks: &mut mpsc::UnboundedReceiver<Value>) -> Option<Value> {
    tokio::time::timeout(Duration::from_secs(5), asks.recv())
        .await
        .ok()
        .flatten()
}

/// What skiff answers the carry of its seat to tern that a program
/// asks, as `end`, with skiff stopped once it has answered: a carry
/// it made where it should have refused goes no further, so a test
/// of a refusal ends where it fails rather than waits on that carry.
async fn asked_of(end: &Shared<Memory>) -> Answer {
    let told = answered(end, Ok(asks_tern())).await;
    end.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    told
}

/// What opens each refusal of a carry the room beside didn't say yes
/// to.
const UNSAID: &str = "7WRKR1 isn't carried to tern, and still runs here: tern was asked first \
                      whether it would let its arrival, and didn't say it would: ";

#[tokio::test]
async fn a_room_asks_the_room_beside_once_before_its_seat_is_told_and_carries_on_its_yes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&room, "tern", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &room);
    let told = answered(&end, Ok(asks_tern())).await;
    // Stopped, so the carry it carries on goes no further.
    room.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let asked = handed(&mut asks).await.expect("tern is asked first");
    let command = &asked["asked"]["Weigh"]["start"]["command"];
    let why = format!("asked by mover.service on kestrel: {WHY}");
    assert_eq!(
        (
            &command[3],
            &command[4],
            &command[5],
            &command[6],
            &command[8],
            &command[9]
        ),
        (
            &json!("pi-carry"),
            &json!(QUEST),
            &json!("skiff"),
            &json!("01b2"),
            &json!("node@skiff"),
            &json!(why)
        ),
        "with the arrival its carry will ask, of its seat, as ordered: {asked}"
    );
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "and on tern's yes the carry is made as it was: {told:?}"
    );
    assert_eq!(
        told_its_seat(dir.path()).len(),
        1,
        "its seat told once, after the yes"
    );
    assert!(
        dir.path().join("carries.jsonl").exists(),
        "and the carry kept"
    );
    let again = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(again.is_err(), "tern is asked once: {again:?}");
}

#[tokio::test]
async fn a_no_from_the_room_beside_refuses_the_carry_with_its_seat_told_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let no = r#"{"Err":"tern would start no arrival for skiff: its launcher is away"}"#;
    let mut asks = weighs_beside(&room, "tern", Some(no)).await;
    let end = as_its_links_end(dir.path(), &room);
    let told = asked_of(&end).await;
    assert!(handed(&mut asks).await.is_some(), "tern is asked");
    let why = format!("{UNSAID}tern would start no arrival for skiff: its launcher is away");
    assert!(
        refused(&told).contains(&why),
        "refused in tern's own words, saying the seat still runs: {told:?}"
    );
    assert!(
        untold(dir.path()),
        "its seat is told nothing and nothing is kept"
    );
    // Any answer but the one word is no yes.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let _asks = weighs_beside(&room, "tern", Some(r#"{"Ok":"Noted"}"#)).await;
    let end = as_its_links_end(dir.path(), &room);
    let told = asked_of(&end).await;
    assert!(
        refused(&told).contains(UNSAID) && refused(&told).contains("which is no yes"),
        "an answer that is no yes refuses it: {told:?}"
    );
    assert!(untold(dir.path()), "with its seat told nothing");
}

#[tokio::test]
async fn a_room_beside_with_no_link_or_one_too_old_to_weigh_is_carried_no_seat() {
    // No link to tern stands at all.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &room);
    let told = asked_of(&end).await;
    assert!(
        refused(&told).contains(UNSAID),
        "a room no link reaches is asked nothing, so says no yes: {told:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    // Tern's end is of a build from before the ask.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "unbegun": true}});
    let (mut lines, _writing) = carried(&room, &older).await;
    let end = as_its_links_end(dir.path(), &room);
    let told = asked_of(&end).await;
    let old = format!("{UNSAID}tern's link here is too old to carry an arrival to weigh");
    assert!(
        refused(&told).contains(&old),
        "a far build without the word refuses the carry: {told:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    let read = tokio::time::timeout(Duration::from_millis(50), heard(&mut lines));
    assert!(read.await.is_err(), "and the link is handed nothing");
}

// The ask is bounded and never made again of itself: a room that
// answers nothing within its ten seconds is no room to carry to.
#[tokio::test]
async fn a_room_beside_that_answers_nothing_in_time_is_carried_no_seat() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&room, "tern", None).await;
    let end = as_its_links_end(dir.path(), &room);
    let began = std::time::Instant::now();
    let told = asked_of(&end).await;
    let took = began.elapsed();
    assert!(handed(&mut asks).await.is_some(), "tern is asked");
    assert!(
        refused(&told).contains(UNSAID),
        "its silence refuses the carry: {told:?}"
    );
    assert!(
        took >= Duration::from_secs(9) && took < Duration::from_secs(25),
        "once its ten seconds are out, and no later: {took:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    let again = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(again.is_err(), "and tern isn't asked again: {again:?}");
}

/// Has tern say `word` of what its launcher makes of an arrival, or
/// nothing, as a room of an image from before the word says nothing.
fn tern_says_of_arrivals(store: &Memory, word: Option<Value>) {
    let machines = store.machines();
    let mut tern = (machines.into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff holds tern's facts");
    let mut said = serde_json::to_value(tern.declared.take()).expect("written");
    if let Some(said) = said.as_object_mut() {
        said.remove("arrives_fenced");
        said.extend(word.map(|word| ("arrives_fenced".to_owned(), word)));
    }
    tern.declared = Some(serde_json::from_value(said).expect("read again"));
    store.put_machine(&tern).expect("what it said is kept");
}

// A carry a room makes to ease itself is judged first by what its
// own disk says the room beside would refuse it for, so a carry it
// knows it won't make spends no ask of that room: skiff shares none
// of its seat's quest itself, and tern, which would say yes, is
// asked nothing.
#[tokio::test]
async fn a_carry_to_ease_a_room_that_its_own_disk_refuses_asks_the_room_beside_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&room, "tern", Some(WEIGHED)).await;
    assert_eq!(
        room.carry_to_ease(&its_seat_to_tern(), None).await,
        Err(format!(
            "skiff shares none of {QUEST} itself, so it carries no seat of it to ease itself"
        )),
        "a quest the room only reaches is refused by its own record"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    let asked = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(asked.is_err(), "and tern's end is asked nothing: {asked:?}");
}

// A room that doesn't say its launcher makes an arrival a session is
// no room to carry a seat to, whatever its node would answer: only
// the room knows it, and the seat of 10 December ended on a room
// whose node would have said yes. Said in any shape but `true` it is
// not said, and all else tern declares is still read.
#[tokio::test]
async fn a_room_beside_that_doesnt_declare_its_launcher_takes_an_arrival_is_carried_no_seat() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&room, "tern", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &room);
    let undeclared = "7WRKR1 isn't carried to tern: tern, a room beside this one, doesn't say \
                      that its launcher makes an arrival a session (`arrives_fenced` in what \
                      it declares), so a seat carried there would end here and start nowhere";
    for word in [Some(json!("yes")), Some(json!(false)), None] {
        tern_says_of_arrivals(&store, word.clone());
        let told = asked_of(&end).await;
        assert!(
            refused(&told).contains(undeclared),
            "a carry its node would make is refused where tern says {word:?}: {told:?}"
        );
    }
    // The person's own carry between the two, which this node carries
    // on, is held to the same word.
    let told = tells_its_seat(&end, "tern").await;
    assert!(
        refused(&told).contains(undeclared),
        "and the person's own carry is: {told:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing by either");
    let asked = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(asked.is_err(), "and tern's end is asked nothing: {asked:?}");
}
