//! Which machine a sprout beside may name: a room by its own node's
//! word that no person works there, or by the word of the machine that
//! made this one, and what the refusal says of one that is neither.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_rooms, sprouts};
use super::*;
use crate::facts::Attended;
use crate::placement::FenceKind;

/// A quest the machine that made the room gave one beside it.
const QUEST: &str = "QEST-20261204-3FF1KI";

/// Keeps `name`'s record on `room` as its node saying `attended`.
fn says(room: &Shared<Memory>, name: &str, attended: Attended) {
    let mut record = (room.store.machines().into_iter())
        .find(|one| one.name == name)
        .expect("its record");
    record.attended = attended;
    room.store.put_machine(&record).expect("its record is kept");
}

/// Keeps for the room in `dir`, as the machine that made it said so,
/// the mark `word` of `sibling` and [`QUEST`].
fn maker_said(dir: &Path, sibling: &str, word: &str) {
    let pair = dir.join("state").join("siblings").join(sibling).join(QUEST);
    fs::create_dir_all(&pair).expect("the mark's folder");
    fs::write(pair.join(word), "").expect("the mark");
}

/// A sprout on `on`, in a zone a cut may be given.
fn beside(on: &str) -> Value {
    json!({"words": ["hello"], "on": on, "zone": "areas/rows"})
}

// KP0L6A, 6 December 2026 (41e4c7f8): the first sprout a seat asked of
// the room beside it was refused on every room there is, since no
// room's node is started saying no person works there, and one that
// was would take nothing home asks of it today. The machine that made
// a room says which others it gave a quest, or which reach one, and a
// room keeps that word: a machine it names, declaring a worker and a
// way to cut a tree and reached by a link, is a room beside too,
// whatever its node says of who works there. The room asked then
// takes the start as the person's and judges nothing, so every bound
// is the asking node's: the lane is strict and declares the agent
// fence, as on any room.
#[tokio::test]
async fn a_room_the_makers_record_names_is_sprouted_on_whatever_its_node_says_of_a_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let wren = room.asks.starting_as("wren", "3e3e3e3e");
    says(&room, "tern", Attended::ByAPerson);
    says(&room, "wren", Attended::Untold);
    maker_said(dir.path(), "tern", "given");
    maker_said(dir.path(), "wren", "reaches");
    for (on, held, asked) in [("tern", "7e7e7e7e", &tern), ("wren", "3e3e3e3e", &wren)] {
        let sprouted = sprouts(&room, beside(on))
            .await
            .expect("its maker's record names it");
        assert_eq!(
            (sprouted.machine.as_str(), sprouted.held.as_str()),
            (on, held),
            "where {on} says it began"
        );
        let asked = asked.lock().expect("what it was asked").clone();
        let [start] = asked.as_slice() else {
            panic!("{on} is asked one start: {asked:?}");
        };
        assert_eq!(
            start.work.fence.as_ref().map(|fence| fence.kind),
            Some(FenceKind::Fence),
            "declaring the agent fence, a lane's level on a room: {start:?}"
        );
        assert!(
            start.strict && start.folder.is_none() && start.zone.is_some(),
            "strict, in a tree {on} cuts for the zone: {start:?}"
        );
    }
    assert!(!given.exists(), "nothing was started on skiff");
}

// A worker that declares a way to cut a tree may be a machine lent
// where a person does work: only the maker's word, or its own node's,
// tells a room from it. A mark for another machine, a quest's folder
// holding neither word, and a word of some other kind name it not.
#[tokio::test]
async fn a_worker_the_makers_record_doesnt_name_is_no_room_unless_its_node_says_no_person_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    maker_said(dir.path(), "wren", "given");
    maker_said(dir.path(), "tern", "taken");
    for (attended, said) in [
        (Attended::ByAPerson, "says a person works there"),
        (Attended::Untold, "doesn't say whether a person works there"),
    ] {
        says(&room, "tern", attended);
        let refused = sprouts(&room, beside("tern")).await.expect_err(said);
        assert!(
            refused.contains(said) && refused.contains("names it under no quest"),
            "what its node says, and that its maker's record names it not: {refused}"
        );
    }
    // A node that shares nothing keeps no such record at all.
    room.shares = None;
    let refused = sprouts(&room, beside("tern")).await.expect_err("no record");
    assert!(refused.contains("shares nothing"), "{refused}");
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}

// A record last kept with a fault may name a machine its maker no
// longer names, so it names none until it is kept whole again; a room
// whose own node says no person works there needs no record.
#[tokio::test]
async fn a_makers_record_last_kept_with_a_fault_names_no_room_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    says(&room, "tern", Attended::ByAPerson);
    maker_said(dir.path(), "tern", "given");
    let unkept = dir.path().join("state").join("siblings-unkept");
    fs::write(&unkept, "").expect("the last keep's fault");
    let refused = sprouts(&room, beside("tern"))
        .await
        .expect_err("a record not kept as last said");
    assert!(
        refused.contains("siblings-unkept") && refused.contains("says a person works there"),
        "what voids the record is said: {refused}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
    says(&room, "tern", Attended::ByNone);
    let sprouted = sprouts(&room, beside("tern"))
        .await
        .expect("its own node's word needs no record");
    assert_eq!(sprouted.held, "7e7e7e7e", "where tern says it began");
}

// The record names machines beside this one, so a mark a hand left
// under this machine's name, or under its maker's, names no room: its
// maker is its home whatever is kept of it.
#[tokio::test]
async fn the_makers_record_names_neither_this_machine_nor_the_one_that_made_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let kestrel = room.asks.starting_as("kestrel", "0f0f0f0f");
    let skiff = room.asks.starting_as("skiff", "5c5c5c5c");
    for (on, said) in [("kestrel", "made skiff"), ("skiff", "is this machine")] {
        says(&room, on, Attended::ByAPerson);
        maker_said(dir.path(), on, "given");
        let refused = sprouts(&room, beside(on)).await.expect_err(said);
        assert!(refused.contains(said), "{on}: {refused}");
    }
    for (machine, asked) in [("kestrel", kestrel), ("skiff", skiff)] {
        assert!(
            asked.lock().expect("what it was asked").is_empty(),
            "{machine} is asked nothing"
        );
    }
    assert!(!given.exists(), "nothing was started on skiff");
}

// The first live refusal (6 December 2026) read alike for every cause
// and named none, so a room's hand had to read three machines to find
// which word was missing. It says what the machine named lacks, the
// first of them, and still the rooms it could be.
#[tokio::test]
async fn a_sprout_beside_is_told_what_the_machine_it_names_lacks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let osprey = room.asks.starting_as("osprey", "05050505");
    for (on, lacks) in [
        ("gull", "keeps no record of"),
        ("osprey", "declares no worker"),
        ("wren", "no link here reaches it"),
    ] {
        let refused = sprouts(&room, beside(on)).await.expect_err(lacks);
        assert!(
            refused.contains(lacks) && refused.contains("it could be tern"),
            "{on}: what it lacks, and the rooms it could be: {refused}"
        );
    }
    let mut record = (room.store.machines().into_iter())
        .find(|one| one.name == "wren")
        .expect("wren's record");
    record.declared.as_mut().expect("it declares").trees = None;
    room.store.put_machine(&record).expect("its record is kept");
    let refused = sprouts(&room, beside("wren")).await.expect_err("no cut");
    assert!(
        refused.contains("declares no way to cut a tree"),
        "{refused}"
    );
    for (machine, asked) in [("tern", tern), ("osprey", osprey)] {
        assert!(
            asked.lock().expect("what it was asked").is_empty(),
            "{machine} is asked nothing"
        );
    }
    assert!(!given.exists(), "nothing was started on skiff");
}
