//! A lane sprouted beside, once its room began it: its asker is
//! answered when a session of it is present there, one never present
//! is ended there for the cell that asked, and that cell ends it
//! through the worker socket, which ends nothing else it names.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

use super::super::super::super::Shared;
use super::beside::{lane_present, skiff_beside_rooms, sprouts};
use super::*;
use crate::hold::end::Asker;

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
    own["owner"] = json!({"pid": 4242});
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
// present, as the person's sprout is, and one that never is is ended
// there for the cell that asked it.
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

    // A lane no session of which is ever present is ended on its room,
    // for the cell that sprouted it, and its asker told so, after the
    // two minutes a session has to be present and the three a cut has.
    let wren = room.asks.ending_as("wren", "3a3a3a3a", None);
    let began = tokio::time::Instant::now();
    let asked = json!({"words": ["Look"], "on": "wren", "zone": "areas/rows"});
    let refused = sprouts(&room, asked)
        .await
        .expect_err("no session of it is ever present");
    assert_eq!(
        refused,
        "it started on wren as 3a3a3a3a, but no session of it was present within 300 \
         seconds, so it was ended there"
    );
    let waited = began.elapsed();
    assert!(
        (300..301).contains(&waited.as_secs()),
        "after its patience and no sooner: {waited:?}"
    );
    assert_eq!(
        ended_for(&wren),
        vec![("3a3a3a3a".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "ended on wren, as its starter"
    );

    // An end its room refuses is said as that, with how to ask again.
    let kestrel = room
        .asks
        .ending_as("kestrel", "0a0a0a0a", Some("0a0a0a0a isn't held here"));
    fs::remove_file(dir.path().join("state").join("made-by")).expect("the record goes");
    let asked = json!({"words": ["Look"], "on": "kestrel", "zone": "areas/rows"});
    let refused = sprouts(&room, asked)
        .await
        .expect_err("no session of it is ever present");
    assert_eq!(
        refused,
        "it started on kestrel as 0a0a0a0a, but no session of it was present within 300 \
         seconds, so its end was asked of kestrel, which didn't end it: 0a0a0a0a isn't \
         held here; `mycelium holds 0a0a0a0a end` asks again"
    );
    assert_eq!(ended_for(&kestrel).len(), 1, "asked once");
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
    let none = |address: &str, held: &str| {
        json!({"Err": format!(
            "this node's book names {address} the starter of no lane held as {held} on a \
             room beside skiff, so 5e551011 ends nothing: a cell ends here the lane it \
             sprouted beside, and its own hold by holds self end"
        )})
    };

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
        "the cell that sprouted it ends it, as tern answered"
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
