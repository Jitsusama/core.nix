//! Which of the machines a node links itself it says it would let its
//! link with rest, asked at its socket, and what keeps each other: a
//! session, a program its node holds, its own word gone old, no room
//! beside it naming it, or its place among the few kept as ground.

use super::shown_alone::{Home, home, home_of, runs};
use super::*;

/// What the node answers a client that asks which links it would let
/// rest, once `settled` holds of it: nothing tells a client when a
/// machine's word is heard, so it asks again every few milliseconds.
/// A node that refuses the word fails here at once, saying what it
/// answered.
async fn rests(skiff: &Home, settled: impl Fn(&Value) -> bool) -> Value {
    let asking = async {
        loop {
            let mut reply = skiff.answers("\"Rests\"").await;
            let rests = reply["Ok"]["Rests"].take();
            assert!(
                rests.is_object(),
                "the node says which links it would let rest, not {reply}"
            );
            if settled(&rests) {
                return rests;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the node says so in time")
}

/// The machine `name` as it says itself `ago` before now: that its
/// own link stands with each of `stands`, and that its node holds
/// `holds` programs running, or says nothing of that.
fn itself(name: &str, stands: &[&str], holds: Option<u32>, ago: Duration) -> link::Frame {
    let mut room = facts::measure(name, &facts::Sources::nowhere());
    room.state = Readiness::Ready;
    room.stands = stands.iter().map(|&one| one.to_owned()).collect();
    room.holds = holds;
    let ago = jiff::SignedDuration::try_from(ago).expect("a short while");
    room.measured_at = (jiff::Timestamp::now() - ago).to_string();
    link::Frame::Machine(Box::new(room))
}

/// Each of `names` but `but`.
fn others<'a>(names: &[&'a str], but: &str) -> Vec<&'a str> {
    names.iter().copied().filter(|one| *one != but).collect()
}

// Joel on 8 December 2026: «we should not be relying on my laptop, it
// is heavily loaded». His node held 69 rooms' links that evening, 35 of
// them rooms where no session lived. Which of those it would let rest
// is judged here and said to whoever asks, before any link rests by
// it: a room with nothing on it whose own node holds nothing, that a
// room beside it names as one its own link stands with, but the few
// kept as ground for work to land on.
#[tokio::test]
async fn a_room_with_nothing_on_it_that_a_room_beside_it_names_would_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "osprey", "tern", "wren"];
    let (skiff, mut rooms) = home(dir.path(), &store, &names, &[]);
    for (room, name) in rooms.iter_mut().zip(names) {
        room.opens(&[]).await;
        let said = itself(name, &others(&names, name), Some(0), Duration::ZERO);
        room.says(&[said]).await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 5},
        {"machine": "heron", "keeps": ["ground"], "named_by": 5},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 5},
        {"machine": "osprey", "named_by": 5},
        {"machine": "tern", "named_by": 5},
        {"machine": "wren", "named_by": 5},
    ]);
    let said = rests(&skiff, |said| said["machines"] == whole).await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 6; links it would let rest: 3; kept as ground: \
         3; kept for what is there, or unknown of it: 0; unnamed by any room beside: 0; no \
         worker of its own: 0",
        "and the whole in a line a person reads"
    );
    assert_eq!(
        said["weighs"],
        json!([
            "lasting", "sessions", "parked", "unheard", "holds", "unnamed", "ground"
        ]),
        "with what it weighed, so nothing else is read as weighed"
    );
}

// A link rests only where another road says the room is there: a room
// beside it, a worker of this node's whose own word is fresh, names
// it as one its own link stands with. One no room names is kept.
#[tokio::test]
async fn a_room_no_room_beside_it_names_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut rooms) = home(dir.path(), &store, &["tern", "wren"], &[]);
    rooms[0].opens(&[]).await;
    rooms[1].opens(&[]).await;
    let tern = itself("tern", &[], Some(0), Duration::ZERO);
    rooms[0].says(&[tern]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    rooms[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["ground"], "named_by": 1},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    rests(&skiff, |said| said["machines"] == whole).await;
}

// What is on a room keeps its link: a session living there, and a
// program its own node holds, which may be a fenced session no
// presence counts. A node that hasn't said what it holds may hold
// work, so its room is kept too.
#[tokio::test]
async fn a_room_with_a_session_or_a_program_its_node_holds_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "tern", "wren"];
    let (skiff, mut rooms) = home(dir.path(), &store, &names, &[]);
    for (room, (name, holds)) in
        rooms
            .iter_mut()
            .zip([("gull", None), ("tern", Some(0)), ("wren", Some(2))])
    {
        room.opens(&[]).await;
        let said = itself(name, &others(&names, name), holds, Duration::ZERO);
        room.says(&[said]).await;
    }
    rooms[1].says(&[runs("s-one", "ONEAAA")]).await;

    let whole = json!([
        {"machine": "gull", "keeps": ["holds"], "named_by": 2},
        {"machine": "tern", "keeps": ["sessions"], "named_by": 2},
        {"machine": "wren", "keeps": ["holds"], "named_by": 2},
    ]);
    rests(&skiff, |said| said["machines"] == whole).await;
}

// A machine that is no worker of the node's, as a person's other
// machine, is never one whose link rests, and is kept for that alone.
// Nor is its word of a room taken: home's way in releases no such
// machine, so what it names is named by nobody.
#[tokio::test]
async fn a_machine_that_is_no_worker_is_kept_and_names_no_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machines = [("osprey", false), ("tern", true), ("wren", true)];
    let (skiff, mut rooms) = home_of(dir.path(), &store, &machines, &[]);
    for (room, (name, stands)) in rooms.iter_mut().zip([
        ("osprey", &["tern", "wren"][..]),
        ("tern", &["osprey"][..]),
        ("wren", &[][..]),
    ]) {
        room.opens(&[]).await;
        let said = itself(name, stands, Some(0), Duration::ZERO);
        room.says(&[said]).await;
    }

    let whole = json!([
        {"machine": "osprey", "keeps": ["lasting"]},
        {"machine": "tern", "keeps": ["unnamed"]},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    rests(&skiff, |said| said["machines"] == whole).await;
}

// A room's word decides only while it is fresh. One whose own word
// of itself is minutes old is kept, since what it holds now is
// unknown, and names no room beside it, since its links may have
// dropped since.
#[tokio::test]
async fn a_room_whose_word_of_itself_is_old_is_kept_and_names_no_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut rooms) = home(dir.path(), &store, &["tern", "wren"], &[]);
    rooms[0].opens(&[]).await;
    rooms[1].opens(&[]).await;
    let old = Duration::from_secs(10 * 60);
    let tern = itself("tern", &["wren"], Some(0), old);
    rooms[0].says(&[tern]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    rooms[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["unheard"], "named_by": 1},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    rests(&skiff, |said| said["machines"] == whole).await;
}
