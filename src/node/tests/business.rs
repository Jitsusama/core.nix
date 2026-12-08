//! What a node says it has on each machine it links itself, asked at
//! its socket: how many sessions it holds there, how many parked ones
//! that stand though they ended, whether it is no worker of the
//! node's, and none of these where the node weighed none.

use super::shown_alone::{Home, home, home_of, runs, told};
use super::*;

/// What the node answers a client that asks what it has on the
/// machines it links, once `settled` holds of it: nothing tells a
/// client when a link comes or a session is heard, so it asks again
/// every few milliseconds. A node that refuses the word fails here at
/// once, saying what it answered.
async fn business(skiff: &Home, settled: impl Fn(&Value) -> bool) -> Value {
    let asking = async {
        loop {
            let mut reply = skiff.answers("\"Business\"").await;
            let business = reply["Ok"]["Business"].take();
            assert!(
                business.is_object(),
                "the node says what it has on the machines it links, not {reply}"
            );
            if settled(&business) {
                return business;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the node says so in time")
}

// Joel on 8 December 2026: «we should not be relying on my laptop, it
// is heavily loaded». His node held 69 rooms' links that evening, 35 of
// them rooms where no session lived (K205V7's read of 23:05Z). Before
// any link is ended, the node says of each machine it links what it
// has there, so the number is read at home and not guessed.
#[tokio::test]
async fn a_room_is_said_with_its_living_sessions_and_an_empty_one_with_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut rooms) = home(dir.path(), &store, &["tern", "wren"], &[]);
    rooms[0].opens(&[]).await;
    rooms[1].opens(&[]).await;
    let lives = [runs("s-one", "ONEAAA"), runs("s-two", "TWOAAA")];
    rooms[0].says(&lives).await;

    let whole = json!([
        {"machine": "tern", "sessions": 2},
        {"machine": "wren"},
    ]);
    let said = business(&skiff, |said| said["linked"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 2; with sessions living there: 1, 2 in all; \
         with parked sessions alone: 0; no worker of its own: 0; with nothing weighed \
         here: 1",
        "and the whole in a line a person reads"
    );
    assert_eq!(
        said["weighs"],
        json!(["sessions", "parked", "lasting"]),
        "with what it weighed, so none of these isn't read as nothing at all"
    );
}

// A parked session reads as ended and stands still for its address: a
// line to that address wakes it, so the room that holds one is none
// with nothing on it. Council 000002 (F1, F7) read that the count let
// such a room read as empty, the number a link would be ended on.
#[tokio::test]
async fn a_parked_session_is_said_apart_and_its_room_is_none_with_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut rooms) = home(dir.path(), &store, &["tern", "wren"], &[]);
    rooms[0].opens(&[]).await;
    rooms[1].opens(&[]).await;
    let parked = |session: &str, address: &str| {
        told(json!({
            "session": session, "addresses": [address], "groups": [], "state": "parked",
            "at": jiff::Timestamp::now().to_string(),
        }))
    };
    let lives = [runs("s-one", "ONEAAA"), parked("s-two", "TWOAAA")];
    rooms[0].says(&lives).await;
    rooms[1].says(&[parked("s-three", "THREEA")]).await;

    let whole = json!([
        {"machine": "tern", "sessions": 1, "parked": 1},
        {"machine": "wren", "parked": 1},
    ]);
    let said = business(&skiff, |said| said["linked"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 2; with sessions living there: 1, 1 in all; \
         with parked sessions alone: 1; no worker of its own: 0; with nothing weighed \
         here: 0",
    );
}

// A session whose end the room said is held no more, so it is counted
// no more: a room whose last session ended so reads as one with none.
#[tokio::test]
async fn a_session_whose_end_was_heard_is_counted_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut rooms) = home(dir.path(), &store, &["tern"], &[]);
    let tern = &mut rooms[0];
    tern.opens(&[]).await;
    tern.says(&[runs("s-one", "ONEAAA")]).await;
    let lived = json!([{"machine": "tern", "sessions": 1}]);
    business(&skiff, |said| said["linked"] == lived).await;

    let ended = link::Frame::Ended {
        session: "s-one".to_owned(),
    };
    tern.says(&[ended]).await;

    let empty = json!([{"machine": "tern"}]);
    business(&skiff, |said| said["linked"] == empty).await;
}

// Only a link this node's own process holds is one it could end, so a
// machine whose link ended is no row, whatever the node still holds of
// its sessions.
#[tokio::test]
async fn a_machine_whose_link_ended_is_none_this_node_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut rooms) = home(dir.path(), &store, &["tern", "wren"], &[]);
    rooms[0].opens(&[]).await;
    rooms[1].opens(&[]).await;
    rooms[0].says(&[runs("s-one", "ONEAAA")]).await;
    let both = json!([
        {"machine": "tern", "sessions": 1},
        {"machine": "wren"},
    ]);
    business(&skiff, |said| said["linked"] == both).await;

    rooms[0].stops().await;

    let one = json!([{"machine": "wren"}]);
    let said = business(&skiff, |said| said["linked"] == one).await;
    assert_eq!(
        said["says"],
        "machines this node links itself: 1; with sessions living there: 0, 0 in all; \
         with parked sessions alone: 0; no worker of its own: 0; with nothing weighed \
         here: 1",
        "the line counts the machines linked alone"
    );
}

// A machine that is no worker of this node's, as a person's other
// machine, is none its link would ever be ended for, so it is said as
// one, with a session or with none, and is never among those with
// nothing: only a worker is. They are said in the order of their
// names, whichever was dialled first.
#[tokio::test]
async fn a_machine_that_is_no_worker_is_said_as_one_and_never_as_with_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machines = [("osprey", false), ("tern", true), ("gull", false)];
    let (skiff, mut rooms) = home_of(dir.path(), &store, &machines, &[]);
    rooms[0].opens(&[]).await;
    rooms[1].opens(&[]).await;
    rooms[2].opens(&[]).await;
    rooms[0].says(&[runs("s-one", "ONEAAA")]).await;

    let whole = json!([
        {"machine": "gull", "lasting": true},
        {"machine": "osprey", "sessions": 1, "lasting": true},
        {"machine": "tern"},
    ]);
    let said = business(&skiff, |said| said["linked"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 3; with sessions living there: 1, 1 in all; \
         with parked sessions alone: 0; no worker of its own: 2; with nothing weighed \
         here: 1",
    );
}

// A view asks this over and over, and it only reads what the node
// keeps: answered on the node's one thread, every link's hearing and
// sending would wait behind it.
#[test]
fn what_a_node_has_on_its_links_is_answered_apart_from_its_one_thread() {
    let asked: Request = serde_json::from_str("\"Business\"").expect("a node takes the word");
    assert!(
        read_apart(&asked),
        "it is read apart, as the sessions held are"
    );
}
