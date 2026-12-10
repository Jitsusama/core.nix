//! A lane sprouted beside, once its room began it: its asker is
//! answered when a session of it is present there, one not yet
//! present is refused naming it and ended by nothing, and the cell
//! that sprouted it ends it through the worker socket, from the hold
//! it sprouted it from, which ends nothing else it names.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

use super::super::super::super::Shared;
use super::beside::{lane_present, skiff_beside_rooms, sprouts};
use super::*;
use crate::hold::end::Asker;
use crate::node::tests::P4343;

/// What `room`'s worker socket answers a connection of this process's
/// that opens with `asked`, as a line's JSON.
async fn asks_socket(room: &Shared<Memory>, asked: &Value) -> Value {
    let (mut ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    let answers = super::super::super::socket::Answers {
        uid: rustix::process::geteuid().as_raw(),
        senses: false,
    };
    let holdings = super::super::super::Holdings::default();
    tokio::spawn(super::super::super::serve(
        theirs,
        room.clone(),
        answers,
        holdings,
    ));
    ours.write_all(format!("{asked}\n").as_bytes())
        .await
        .expect("it is asked");
    let mut answer = String::new();
    BufReader::new(ours)
        .read_line(&mut answer)
        .await
        .expect("it is answered");
    serde_json::from_str(&answer).expect("an answer is JSON")
}

/// Has the session `01a1`, in hold `5e551011` on `room`, answer to
/// `address`, as a presence of its own says.
fn answers_to(room: &Shared<Memory>, address: &str) {
    let mut own = presence("01a1", address);
    own["owner"] = json!({"pid": P4242});
    room.store.start_here("01a1", own, true);
    room.read_sessions();
}

/// What tern, standing in, was asked to end, and for whom.
fn ended_for(ends: &Mutex<Vec<(String, Asker)>>) -> Vec<(String, Asker)> {
    ends.lock().expect("what tern was asked").clone()
}

// KP0L6A a5cfb495, 855a6a07, on Joel's "a mycelial network that is self
// supporting and growing" (5 December 2026, b4b38cff): a sprout beside
// was answered as the room began its hold, before its tree was cut and
// any session stood in it, so a seat was told of a lane that might
// never live and, having no way to end it, left its hold on a room
// that counted it. It is answered now once a session of the lane is
// present, as the person's sprout is. KP0L6A 16eb34fd: one not
// present by then is refused naming the hold and how to end it, and
// the wait ends nothing, since a node that merely can't see a lane
// must never end one that may live.
#[tokio::test(start_paused = true)]
async fn a_sprout_beside_is_answered_once_its_lane_is_present_and_ended_where_it_never_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    // tern begins a lane in a hold no session is present in.
    let ends = room.asks.ending_as("tern", "7a7a7a7a", None);
    let asked = || json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    let sprouting = sprouts(&room, asked());
    tokio::pin!(sprouting);
    let early = tokio::time::timeout(Duration::from_secs(60), &mut sprouting).await;
    assert!(
        early.is_err(),
        "it answered before a session of its lane was present: {early:?}"
    );
    // One parked proves no lane that lives, nor does another hold's.
    lane_present(&room.store, "tern", "7a7a7a7a", true);
    lane_present(&room.store, "wren", "7a7a7a7a", false);
    room.read_sessions();
    let early = tokio::time::timeout(Duration::from_secs(60), &mut sprouting).await;
    assert!(
        early.is_err(),
        "a parked session, or one on another room, proved it: {early:?}"
    );
    lane_present(&room.store, "tern", "7a7a7a7a", false);
    room.read_sessions();
    let sprouted = sprouting.await.expect("it answers once present");
    assert_eq!(
        (sprouted.machine.as_str(), sprouted.held.as_str()),
        ("tern", "7a7a7a7a"),
        "where tern says it began"
    );
    assert_eq!(ended_for(&ends), Vec::new(), "and nothing is ended");

    // A lane no session of which is present by then is refused its
    // asker in a line that names it and says how to end it, after the
    // five minutes a cold cut and a session's start have. The node
    // ends nothing: a lane it can't see may live.
    let wren = room.asks.ending_as("wren", "3a3a3a3a", None);
    let asked = || json!({"words": ["Look"], "on": "wren", "zone": "areas/rows", "once": "look-1"});
    let unseen = "it started on wren as 3a3a3a3a, but no session of it was present within 300 \
                  seconds: it may yet be, so asking again under its name waits again, and \
                  `mycelium holds 3a3a3a3a end` ends it";
    // Asked again under its name it joins that start and waits again.
    for _ in 0..2 {
        let began = tokio::time::Instant::now();
        let refused = sprouts(&room, asked())
            .await
            .expect_err("no session of it is present yet");
        assert_eq!(refused, unseen);
        let waited = began.elapsed();
        assert!(
            (300..301).contains(&waited.as_secs()),
            "after its patience and no sooner: {waited:?}"
        );
    }
    assert_eq!(
        ended_for(&wren),
        Vec::new(),
        "the node ends no lane it merely can't see"
    );
    lane_present(&room.store, "wren", "3a3a3a3a", false);
    room.read_sessions();
    let late = sprouts(&room, asked())
        .await
        .expect("answered once present");
    assert_eq!(late.held, "3a3a3a3a", "the lane that began, come up late");
}

/// What a cell asks the worker socket to sprout a lane on tern, in a
/// tree cut there for a zone.
fn sprout_on_tern() -> Value {
    json!({"Sprout": {"words": ["Look"], "on": "tern", "zone": "areas/rows"}})
}

// A lead's row of 10 December 2026: the person's sprout is answered
// the address its session is present as, and a cell's own, asked of
// the worker socket, was answered the room and the hold alone, so the
// cell that began a lane beside its room had to look for whom it
// began among the sessions listed. It is answered the address now,
// as the session this node waited for says it.
#[tokio::test]
async fn a_sprout_beside_is_answered_the_address_its_lane_is_present_as() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let _ends = room.asks.ending_as("tern", "7a7a7a7a", None);
    lane_present(&room.store, "tern", "7a7a7a7a", false);
    room.read_sessions();
    assert_eq!(
        asks_socket(&room, &sprout_on_tern()).await,
        json!({"Ok": {"Sprouted": {
            "machine": "tern",
            "held": "7a7a7a7a",
            "address": "T7A7A7",
        }}}),
        "the address tern's link tells the lane's session as"
    );
}

// The same row: a session's hold is its own presence's word, so
// where two say the lane's hold, both idle here, which is the
// lane's own can't be told, and the answer says neither. The word is
// left out, as an answer from before it leaves it.
#[tokio::test]
async fn a_sprout_beside_is_answered_no_address_where_two_sessions_say_its_hold() {
    assert_eq!(
        answered_where(&[("T7A7A7", "idle"), ("SECOND", "idle")]).await,
        sprouted_as(None),
        "neither session's address, and no word for one"
    );
}

/// What a cell that sprouts a lane on tern is answered where tern's
/// link tells `sessions` in the lane's hold, each by its address and
/// how it says it stands: `busy`, `idle` or `parked`.
async fn answered_where(sessions: &[(&str, &str)]) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let _ends = room.asks.ending_as("tern", "7a7a7a7a", None);
    for (address, state) in sessions {
        let session = format!("lane-{address}");
        let mut said = presence(&session, address);
        said[crate::mesh::HELD_AS] = json!("7a7a7a7a");
        said["state"] = json!(state);
        room.store.start_elsewhere(&session, "tern", said);
    }
    room.read_sessions();
    asks_socket(&room, &sprout_on_tern()).await
}

/// A sprout on tern answered, with `address` where one is said.
fn sprouted_as(address: Option<&str>) -> Value {
    let mut lane = json!({"machine": "tern", "held": "7a7a7a7a"});
    if let Some(address) = address {
        lane["address"] = json!(address);
    }
    json!({"Ok": {"Sprouted": lane}})
}

// A keeper's row of 10 December 2026 on the cases above: a presence
// that says neither `busy` nor a state is read idle, as the lane's
// own there is, so none here held a busy session in the lane's
// hold. One busy alone is answered as one idle alone is.
#[tokio::test]
async fn a_sprout_beside_is_answered_the_address_of_a_busy_session_alone_in_its_hold() {
    assert_eq!(
        answered_where(&[("B7A7A7", "busy")]).await,
        sprouted_as(Some("B7A7A7")),
        "the busy session's own address"
    );
}

// The same row: busy and idle are one kind to the count, so one of
// each in the lane's hold is two, and the answer says neither.
#[tokio::test]
async fn a_sprout_beside_is_answered_no_address_where_one_busy_and_one_idle_say_its_hold() {
    assert_eq!(
        answered_where(&[("B7A7A7", "busy"), ("I7A7A7", "idle")]).await,
        sprouted_as(None),
        "neither the busy session's address nor the idle one's"
    );
}

// The same row: two busy are told apart no better than two idle.
#[tokio::test]
async fn a_sprout_beside_is_answered_no_address_where_two_busy_sessions_say_its_hold() {
    assert_eq!(
        answered_where(&[("B7A7A7", "busy"), ("C7A7A7", "busy")]).await,
        sprouted_as(None),
        "neither busy session's address"
    );
}

// The same row: a session parked lives no more, though it says the
// lane's hold, so it isn't counted beside the lane's own, whose
// address is answered still.
#[tokio::test]
async fn a_sprout_beside_is_answered_its_address_though_a_parked_session_says_its_hold() {
    assert_eq!(
        answered_where(&[("P7A7A7", "parked"), ("I7A7A7", "idle")]).await,
        sprouted_as(Some("I7A7A7")),
        "the idle session's address, the parked one passed over"
    );
}

// KP0L6A a5cfb495: a seat could begin a lane on a room beside its own
// and end none: `holds ID end` asks the node's own socket, which a
// room's session can't open, and the worker socket ended only the hold
// its asker runs in. The cell this node's own book names the starter
// of a start that landed on another machine ends it now, through the
// link reaching that room, and nothing else it names.
#[tokio::test]
async fn a_session_ends_the_lane_its_cell_sprouted_beside_and_no_other_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    let end = |held: &str| json!({"EndStarted": {"held": held}});
    let none_from = |address: &str, held: &str, below: &str| {
        json!({"Err": format!(
            "this node's book names no lane held as {held} on a room beside skiff that \
             {address} sprouted from {below}, so nothing is ended: a cell ends here the \
             lane it sprouted beside from the hold it still runs in, and its own hold by \
             holds self end"
        )})
    };
    let none = |address: &str, held: &str| none_from(address, held, "5e551011");

    // Another cell in the same hold ends no lane of this one's.
    answers_to(&room, "7WRKR9");
    assert_eq!(
        asks_socket(&room, &end("7e7e7e7e")).await,
        none("7WRKR9", "7e7e7e7e"),
        "a cell the book doesn't name its starter"
    );
    assert_eq!(ended_for(&ends), Vec::new(), "and tern is asked nothing");

    answers_to(&room, "4UHC5Q");
    assert_eq!(
        asks_socket(&room, &end("7e7e7e7e")).await,
        json!({"Ok": {"Ended": {"machine": "tern", "held": "7e7e7e7e", "ending": "gently"}}}),
        "the cell that sprouted it ends it, answered of the room and hold it asked"
    );
    assert_eq!(
        ended_for(&ends),
        vec![("7e7e7e7e".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "asked of tern for that cell, as its start's starter"
    );

    // A lane it sprouted below its own hold, here, is no start beside,
    // nor is its own hold, one the book never kept or what is no id.
    let below = sprouts(&room, json!({"words": ["Look"]}))
        .await
        .expect("it sprouts below its hold");
    assert_eq!(below.machine, "skiff", "begun here");
    for held in [below.held.as_str(), "5e551011", "0a0a0a0a", "../7e7e7e7e"] {
        assert_eq!(
            asks_socket(&room, &end(held)).await,
            none("4UHC5Q", held),
            "{held} is no lane it sprouted beside"
        );
    }
    assert_eq!(ended_for(&ends).len(), 1, "and tern is asked no more");

    // Why its room refuses the end is said as that room's, after
    // this node's words.
    let wren = room
        .asks
        .ending_as("wren", "3e3e3e3e", Some("3e3e3e3e isn't held here"));
    let asked = json!({"words": ["Look"], "on": "wren", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on wren");
    assert_eq!(
        asks_socket(&room, &end("3e3e3e3e")).await,
        json!({"Err": "3e3e3e3e wasn't ended on wren, which refused in its own words: \
                       3e3e3e3e isn't held here"}),
        "as wren refused it, said as no word of this node's"
    );
    assert_eq!(ended_for(&wren).len(), 1, "asked of wren once");

    // What a room answers as its hold is that room's word. One that is
    // no id, a second line in it here, is refused where it is answered
    // and booked as no lane, so its sprout is refused, naming none of
    // it; and it is ended by no name, so it goes to no link as one.
    // No session of it is waited for; the clock is stopped all the
    // same, so a wait come back fails here and hangs nothing.
    let odd = "3e3e3e3e\n3e3e3e3e";
    let wren = room.asks.ending_as("wren", odd, None);
    let asked = json!({"words": ["Look"], "on": "wren", "zone": "areas/rows"});
    tokio::time::pause();
    let unseen = sprouts(&room, asked).await;
    tokio::time::resume();
    let unseen = unseen.expect_err("no session is read as held so");
    assert!(
        unseen.starts_with("wren answered its start as a hold that is no id")
            && !unseen.contains("3e3e3e3e"),
        "refused naming none of the hold wren said: {unseen}"
    );
    assert_eq!(
        asks_socket(&room, &end(odd)).await,
        none("4UHC5Q", odd),
        "a hold its room named that is no id"
    );
    assert_eq!(ended_for(&wren), Vec::new(), "and wren is asked nothing");

    // KP0L6A 16eb34fd: an address is what a session says of itself, so
    // the cell's address said from another hold ends nothing: the book
    // says which hold the lane was sprouted from, and the kernel which
    // hold the asker runs in.
    let status = dir
        .path()
        .join("proc")
        .join(std::process::id().to_string())
        .join("status");
    fs::write(status, format!("Name:\tpi\nPPid:\t{P4343}\n")).expect("it runs below another hold");
    let mut other = presence("02b2", "4UHC5Q");
    other["owner"] = json!({"pid": P4343});
    room.store.start_here("02b2", other, true);
    answers_to(&room, "7WRKR9");
    assert_eq!(
        asks_socket(&room, &end("7e7e7e7e")).await,
        none_from("4UHC5Q", "7e7e7e7e", "b0b0d1ce"),
        "the cell's address, from a hold the lane wasn't sprouted from"
    );
    assert_eq!(ended_for(&ends).len(), 1, "and tern is asked nothing");

    // It names its hold and nothing else.
    let more = json!({"EndStarted": {"held": "7e7e7e7e", "on": "wren"}});
    let refused = asks_socket(&room, &more).await;
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.contains("unknown field")),
        "a machine named is refused: {refused}"
    );
}

// Our council 000124, 7 December 2026: a node tells the cell that
// started a lane when it ends elsewhere by no end this node relayed.
// An end asked here went to the lane's room and was noted nowhere, so
// ten minutes on a cell that had ended the lane it sprouted beside,
// as each does to tidy up, was told that lane was lost, with words to
// bring it back.
#[tokio::test]
async fn an_end_a_cell_asks_of_the_lane_it_sprouted_beside_is_noted_as_relayed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let _ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    assert!(
        !room.lost.end_relayed("tern", "7e7e7e7e"),
        "none is relayed before it asks"
    );
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    assert_eq!(ended["Ok"]["Ended"]["held"], "7e7e7e7e", "{ended}");
    assert!(
        room.lost.end_relayed("tern", "7e7e7e7e"),
        "the end tern took is noted, so the cell is told of no loss"
    );
}

// G2E0EI's finding (30cc017b, 9 December 2026): a hold held here that
// two living sessions claim is ended for no starter, since the book
// can't say which of them it started, and a lane sprouted beside was
// read without that and sent to its room to end for the cell.
#[tokio::test]
async fn a_lane_beside_that_two_sessions_claim_is_sent_to_end_for_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    // The rooms' fixture stands the lane's own session on tern.
    twin_claims_it(&room);
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    assert_eq!(ended["Err"], SHARED, "{ended}");
    assert_eq!(ended_for(&ends), vec![], "and tern is asked nothing");
    assert!(
        !room.lost.end_relayed("tern", "7e7e7e7e"),
        "so no end is noted as relayed"
    );
}

/// What 4UHC5Q is refused of the lane it sprouted on tern while two
/// sessions there claim it.
const SHARED: &str = "7e7e7e7e is held on tern, and more than one session there claims it, so \
                      this node's book can't say which of them 4UHC5Q started, and nothing is \
                      ended: only the person ends it, from a machine they work on";

/// Stands a second session on tern in the hold of the lane sprouted
/// there, beside the one the rooms' fixture stands.
fn twin_claims_it(room: &Shared<Memory>) {
    let mut twin = presence("lane-twin", "TWIN01");
    twin[crate::mesh::HELD_AS] = json!("7e7e7e7e");
    room.store.start_elsewhere("lane-twin", "tern", twin);
}

// KP0L6A (f67a8843, 9 December 2026) and our council 000037: a room's
// cell refused so has only the person left to end that lane, and
// nothing told the person: the refusal named nobody who could end it
// and the log said "two claim it" whatever their count, naming none.
// The refusal names the person, and the log says who asked, from
// which hold, of which lane and room, and which sessions claim it.
#[tokio::test]
async fn a_shared_lanes_refused_end_is_said_in_the_log_with_who_claims_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    twin_claims_it(&room);
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    assert_eq!(ended["Err"], SHARED, "{ended}");
    let line = "4UHC5Q in 5e551011 asked to end 7e7e7e7e on tern, refused: 2 sessions there \
                claim it (\"lane-tern-7e7e7e7e\", \"lane-twin\"), so only the person ends it";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|said| said.contains(line)),
        "the log says who asked and who claims it: {said:?}"
    );
    assert_eq!(ended_for(&ends), vec![], "and tern is asked nothing");
}

// Our council 000037 (four reviewers): the words that say a lane is
// shared tell that it is a start in this node's book, so they are
// said to the cell the book names and to no other. Another cell in
// the same hold hears of a shared lane what it hears of any lane
// that isn't its own.
#[tokio::test]
async fn a_shared_lane_beside_is_said_so_to_no_cell_but_its_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    twin_claims_it(&room);
    answers_to(&room, "7WRKR9");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    assert_eq!(
        ended["Err"],
        "this node's book names no lane held as 7e7e7e7e on a room beside skiff that \
         7WRKR9 sprouted from 5e551011, so nothing is ended: a cell ends here the lane \
         it sprouted beside from the hold it still runs in, and its own hold by holds \
         self end",
        "{ended}"
    );
    assert_eq!(ended_for(&ends), vec![], "and tern is asked nothing");
}

// Our council 000128, 7 December 2026: the end noted was the machine
// and hold the lane's room answered, not the one asked of it. A room
// answering by another machine's name had this node keep a pair no
// going matches, and the lane asked was told as lost.
#[tokio::test]
async fn the_end_noted_is_of_the_lane_asked_by_whatever_name_its_room_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let says = ("osprey", "7e7e7e7e");
    let _ends = room.asks.ending_another_as("tern", "7e7e7e7e", says);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    assert!(ended["Ok"]["Ended"].is_object(), "{ended}");
    assert!(
        room.lost.end_relayed("tern", "7e7e7e7e"),
        "the lane asked is noted as ended"
    );
    assert!(
        !room.lost.end_relayed("osprey", "7e7e7e7e"),
        "and the pair its room named is not"
    );
}

// Our council 000129, 8 December 2026: a room answering the end of
// a lane with another hold says nothing of the lane asked, which was
// noted as ended on purpose all the same. Neither is noted. What
// the cell is answered is held by the cases below.
#[tokio::test]
async fn an_end_a_room_answers_as_another_hold_is_noted_of_neither() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let says = ("osprey", "0a0a0a0a");
    let ends = room.asks.ending_another_as("tern", "7e7e7e7e", says);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    // Our council 000145: that tern was asked, and of that hold, or
    // a refusal before any ask would note neither as well.
    assert_eq!(
        ended_for(&ends),
        vec![("7e7e7e7e".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "tern is asked once to end the hold, for its starter"
    );
    assert!(ended["Err"].is_string(), "and the cell is refused: {ended}");
    assert!(
        !room.lost.end_relayed("tern", "7e7e7e7e"),
        "the lane asked is not noted as ended"
    );
    assert!(
        !room.lost.end_relayed("osprey", "0a0a0a0a"),
        "nor the hold its room named"
    );
    assert!(
        !room.lost.end_relayed("tern", "0a0a0a0a") && !room.lost.end_relayed("osprey", "7e7e7e7e"),
        "nor either crossed with the other's machine"
    );
}

// Our council 000131, 8 December 2026: a cell was answered with its
// room's own words of the end, the machine and the hold that room
// named, held to nothing, so text a lent room chose reached a
// session as this node's answer. A cell is answered of the room and
// the hold it asked, and the log says the name the room gave where
// it is another.
#[tokio::test]
async fn a_cell_is_answered_of_the_room_and_hold_it_asked_by_whatever_name_the_room_gives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let says = ("osprey", "7e7e7e7e");
    let _ends = room.asks.ending_another_as("tern", "7e7e7e7e", says);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    assert_eq!(
        (
            &ended["Ok"]["Ended"]["machine"],
            &ended["Ok"]["Ended"]["held"]
        ),
        (&json!("tern"), &json!("7e7e7e7e")),
        "the room and the hold it asked, not the name tern gave: {ended}"
    );
    let logged = crate::lines::said();
    let named = "tern answered the end of 7e7e7e7e this node asked of it by the name osprey";
    assert!(
        logged.iter().any(|line| line.contains(named)),
        "the log says the name tern gave: {logged:?}"
    );
}

// The same council: an answer of another hold went back to the cell
// as its lane ended, so an agent read success while its lane may
// have run on, and learnt the id of a hold that was not its own. It
// is refused in this node's words, which name the hold asked alone.
#[tokio::test]
async fn a_cell_whose_room_answers_of_another_hold_is_refused_in_this_nodes_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let says = ("osprey", "0a0a0a0a");
    let _ends = room.asks.ending_another_as("tern", "7e7e7e7e", says);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    let why = ended["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains("tern answered the end of 7e7e7e7e as an end of another hold"),
        "refused, since the lane asked may still run: {ended}"
    );
    assert!(
        !why.contains("0a0a0a0a") && !why.contains("osprey"),
        "nothing its room named reaches the cell: {why}"
    );
}

// Our council 000145, 8 December 2026: why a room refused an end
// went back to the cell as that room wrote it, any length and any
// character, as this node's own refusal. So a room that refused
// where it might have answered still put its own words, another
// hold's id among them, before a session as the node's. It is said
// as that room's, after this node's words of the room and the hold
// asked: each character a log line would escape as a space, and no
// more of it than a refusal passed on holds.
#[tokio::test]
async fn why_a_room_refused_an_end_reaches_its_cell_as_that_rooms_plain_and_bounded() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    // A line of its own, a terminal's escape and a mark that turns
    // the way a line reads, then far more than a refusal says.
    let chosen = format!(
        "0a0a0a0a ended\non osprey\u{1b}[2J so\u{202e}run{}",
        "x".repeat(2000)
    );
    let _ends = room.asks.ending_as("tern", "7e7e7e7e", Some(&chosen));
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    let ended = asks_socket(&room, &json!({"EndStarted": {"held": "7e7e7e7e"}})).await;
    let why = ended["Err"].as_str().unwrap_or_default();
    let opens = "7e7e7e7e wasn't ended on tern, which refused in its own words: ";
    assert!(
        why.starts_with(opens),
        "this node's words come first: {why}"
    );
    let its = why.strip_prefix(opens).unwrap_or_default();
    let plain = format!(
        "0a0a0a0a ended on osprey [2J so run{} (cut short)",
        "x".repeat(565)
    );
    assert_eq!(plain.chars().count(), 600 + " (cut short)".len());
    assert_eq!(its, plain, "one line, and 600 characters of it");
}

// Our council 000147, 8 December 2026: what the link to a room said
// where no answer came went back in the sentence a room's refusal
// does, as that room's or the link's, so a cell could not tell an
// end never asked from one that may still take, and a room that
// refused in the link's words read as the link. Each is told apart
// where the link answers, never by what is said, and the link's is
// this node's own word; an answer that is no end is named by none
// of what it said.
#[tokio::test]
async fn an_end_no_answer_came_to_is_told_apart_from_one_its_room_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let links = "the link to tern dropped before it answered";
    let _ends = room.asks.ending_as("tern", "7e7e7e7e", Some(links));
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    answers_to(&room, "4UHC5Q");
    let end = json!({"EndStarted": {"held": "7e7e7e7e"}});
    let refused = "7e7e7e7e wasn't ended on tern, which refused in its own words";
    assert_eq!(
        asks_socket(&room, &end).await,
        json!({"Err": format!("{refused}: {links}")}),
        "a room's refusal is that room's, whatever it reads as"
    );

    room.asks.dropping_unanswered_as("tern");
    let sent = "7e7e7e7e may still end on tern, since the end went to the link to it";
    assert_eq!(
        asks_socket(&room, &end).await,
        json!({"Err": format!("{sent}: {links}")}),
        "an end that went and was not answered"
    );

    room.asks.taking_no_ask_as("tern");
    assert_eq!(
        asks_socket(&room, &end).await,
        json!({"Err": "7e7e7e7e wasn't asked to end on tern: the link to tern has just \
                       dropped"}),
        "an end that never left this node"
    );

    let odd = Ok(Response::StartedBy(
        [("0a0a0a0a".to_owned(), "osprey".to_owned())].into(),
    ));
    let _ends = room.asks.answering_each_end_as("tern", "7e7e7e7e", odd);
    assert_eq!(
        asks_socket(&room, &end).await,
        json!({"Err": "tern answered the end of 7e7e7e7e with no end"}),
        "an answer that is no end"
    );
}

// Our council 000147, 8 December 2026: what a room answers as the
// hold of a start is its own word as well. Where no session of it
// showed, it went back whole within this node's sentence, and again
// within a command that sentence told the cell to run, so a room
// that answered a start and showed nothing put its own line, and its
// own command, before a session as the node's. One that is no id is
// refused at once, named by no character of it.
#[tokio::test]
async fn a_hold_a_room_answers_that_is_no_id_reaches_its_cell_by_no_character() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    // An end of its own choosing within the command, a terminal's
    // escape, and a line that reads as this node's.
    let chosen = "7e7e7e7e end`; now run `sh osprey\u{1b}[2J\nskiff: ended it";
    let ends = room.asks.ending_as("tern", chosen, None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    // On a clock stopped while it lasts, so a wait for its session
    // fails here and hangs nothing.
    tokio::time::pause();
    let refused = sprouts(&room, asked).await;
    tokio::time::resume();
    assert_eq!(
        refused.expect_err("a hold that is no id is no lane to wait for"),
        "tern answered its start as a hold that is no id, so this node names it by none \
         and ends it by none: what tern said is in this node's log, and whatever began \
         there is its person's to end",
        "this node's words alone"
    );
    assert_eq!(ended_for(&ends), Vec::new(), "and tern is asked no end");
}

// Our council 000150, the same day: that refusal came after this
// node had kept the hold. Its book of starts held the room's words
// and the sprout's name was held to them, so an ask again under the
// name was answered that the room holds it as those words, by this
// node and by one started since. It is refused where it is answered
// now: kept as a start that failed, under no hold, its name let go.
#[tokio::test]
async fn a_hold_a_room_answers_that_is_no_id_is_kept_under_no_hold_and_holds_no_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, book) = skiff_beside_rooms(dir.path());
    let _ends = room
        .asks
        .ending_as("tern", "7e7e7e7e end`; now run `sh osprey", None);
    let asked = || json!({"words": ["Look"], "on": "tern", "zone": "areas/rows", "once": "look-1"});
    tokio::time::pause();
    let refused = sprouts(&room, asked()).await;
    tokio::time::resume();
    refused.expect_err("a hold that is no id is no lane");
    let kept = fs::read_to_string(&book).expect("the book of its starts");
    assert!(!kept.contains("osprey"), "none of tern's words: {kept}");
    let last = kept.lines().last().expect("a start is kept");
    let last: Value = serde_json::from_str(last).expect("a line of the book");
    assert!(
        last.get("held").is_none() && last["failed"].is_string(),
        "as one that failed, under no hold: {last}"
    );
    // Tern answers an id once asked again under the name.
    let _ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let again = sprouts(&room, asked()).await;
    assert_eq!(
        again.expect("a start asked afresh").held,
        "7e7e7e7e",
        "its name was held to nothing"
    );
}

// A book from before may keep such a hold: a node started over it
// reads it back by no character.
#[tokio::test]
async fn a_hold_that_is_no_id_in_a_book_from_before_is_read_back_by_no_character() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("mycelium");
    fs::create_dir_all(&folder).expect("the node's folder");
    let at = jiff::Timestamp::now().as_millisecond() - 60_000;
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "4UHC5Q",
                       "machine": "tern", "once": "look-1",
                       "held": "7e7e7e7e end`; now run `sh osprey"});
    fs::write(folder.join("starts.jsonl"), format!("{start}\n")).expect("a book");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows", "once": "look-1"});
    assert_eq!(
        sprouts(&room, asked).await.expect_err("it began before"),
        "it started already under that name, before this node last started: tern holds \
         it under what is no id",
        "this node's words alone"
    );
    let starts = tern.lock().expect("what tern was asked");
    assert!(starts.is_empty(), "and tern is asked nothing: {starts:?}");
}
