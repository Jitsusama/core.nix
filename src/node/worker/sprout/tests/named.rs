//! Which machine a sprout beside may name: a room by its own node's
//! word that no person works there, or by the word of the machine that
//! made this one, and what the refusal says of one that is neither.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_rooms, sprouts};
use super::*;
use crate::declared::{Accepted, Doors, Kind};
use crate::facts::Attended;
use crate::placement::FenceKind;

/// The fences a machine's record declares.
type Fences = BTreeMap<Kind, Doors>;

/// A change to them, as one record declares them.
type Change<'a> = &'a dyn Fn(&mut Fences);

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
    let refused = sprouts(&room, beside("gull")).await.expect_err("no record");
    assert!(
        refused.contains("it could be tern, wren"),
        "each is among the rooms a refusal says it could be: {refused}"
    );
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
        refused.contains("can't be read now") && refused.contains("says a person works there"),
        "that the record can't be read, and what its node says: {refused}"
    );
    assert!(
        !refused.contains("siblings-unkept") && refused.contains("asking again"),
        "no file of this node's, and what to do: {refused}"
    );
    let log = crate::lines::said();
    assert!(
        (log.iter()).any(|line| line.contains("siblings-unkept") && line.contains("tern")),
        "the log says what voids the record: {log:?}"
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
        ("osprey", "doesn't declare it a worker"),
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

/// The agent fence among `fences`, as a record declares it.
fn agent(fences: &mut Fences) -> &mut Doors {
    fences.get_mut(&Kind::Fence).expect("an agent fence")
}

// KP0L6A, 6 December 2026 (33cf7f74), on the council's F18 and F19:
// the maker's record keeps any machine a quest was given, one lent
// where a person works among them, and a machine that says a person
// works there takes its link's relay as theirs, judging nothing. So
// one that only the record names must also declare, in the record
// this node keeps of it, an agent fence it can launch that opens no
// forge and no secret, there or on a machine it accepts more from:
// the lane then holds nothing of a person's wherever it lands. A room
// its own node tells of judges its own fence, and needs no such word.
#[tokio::test]
async fn a_machine_the_makers_record_names_declares_an_agent_fence_that_opens_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    maker_said(dir.path(), "tern", "given");
    let whole = (room.store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern's record");
    let keeps = |attended: Attended, change: &dyn Fn(&mut Fences)| {
        let mut record = whole.clone();
        record.attended = attended;
        let said = record.declared.as_mut().expect("it declares");
        change(said.fence.as_mut().expect("its fences"));
        room.store.put_machine(&record).expect("its record is kept");
    };
    let more = || Accepted {
        secrets: ["key".to_owned()].into(),
        ..Accepted::default()
    };
    let (none, opens) = ("declares no agent fence it can launch", "opens a forge");
    let each: [(&str, Change<'_>); 5] = [
        (none, &|fences| {
            fences.remove(&Kind::Fence);
        }),
        (none, &|fences| agent(fences).runs.clear()),
        (opens, &|fences| {
            agent(fences).forges.insert("forge".to_owned());
        }),
        (opens, &|fences| {
            agent(fences).secrets.insert("key".to_owned());
        }),
        (opens, &|fences| {
            agent(fences).accepts.insert("wren".to_owned(), more());
        }),
    ];
    for (lacks, change) in each {
        for attended in [Attended::ByAPerson, Attended::Untold] {
            keeps(attended, change);
            let refused = sprouts(&room, beside("tern")).await.expect_err(lacks);
            assert!(
                refused.contains(lacks) && refused.contains("that made this one names it"),
                "named, and what its record's agent fence lacks: {refused}"
            );
        }
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
    // A room its own node tells of is named whatever its record's
    // fence opens: placement, not the naming, weighs that fence against
    // this machine's, and the room asked judges its own.
    keeps(Attended::ByNone, each[2].1);
    let placed = sprouts(&room, beside("tern"))
        .await
        .expect_err("a fence opening more than skiff's");
    assert!(
        placed.contains("would land looser there") && !placed.contains("no room beside"),
        "named a room, and refused where it is placed: {placed}"
    );
    keeps(Attended::ByNone, each[1].1);
    let unplaced = sprouts(&room, beside("tern")).await;
    assert!(
        !unplaced.is_err_and(|why| why.contains("no room beside")),
        "and so is one whose record says no words that launch its agent fence"
    );
}

// Council, 6 December 2026 (F5, F22): the refusal says what the
// machine named lacks, and it was judged before the asking hold's
// fence, so a strict hold, which reads none of the realm's machines,
// learned name by name which this node keeps a record of, which is a
// worker and which made it. A hold that sprouts nothing beside is
// told that alone, whatever it names.
#[tokio::test]
async fn a_hold_that_sprouts_nothing_beside_is_told_nothing_of_the_machine_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    fs::remove_file(room.held.join("5e551011.fenced")).expect("its fence is said no more");
    crate::hold::say_fenced(&room.held, "5e551011", Kind::Strict).expect("said strict");
    for on in ["gull", "osprey", "kestrel", "skiff", "wren", "tern"] {
        let refused = sprouts(&room, beside(on)).await.expect_err("a strict hold");
        assert!(
            refused.contains("strictly fenced") && refused.contains("sprouts nothing beside"),
            "{on}: that its lane would be strict: {refused}"
        );
        for told in ["no room beside", "record", "made skiff", "it could be"] {
            assert!(
                !refused.contains(told),
                "{on}: nothing of {told:?}: {refused}"
            );
        }
    }
    assert!(!given.exists(), "nothing was started on skiff");
}

// Council, 6 December 2026 (F4, F14, F21, F31): a fault reading what
// the maker said went to the asking seat as the system gave it, naming
// files in this node's state and a quest the seat may have nothing to
// do with, and the node's log, where a room's hand looks, said nothing.
// The log says the fault; the seat is told that it can't be read now.
#[tokio::test]
async fn a_makers_record_that_cant_be_read_is_said_in_the_log_and_not_to_its_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    says(&room, "tern", Attended::ByAPerson);
    maker_said(dir.path(), "wren", "given");
    let state = dir.path().join("state");
    std::os::unix::fs::symlink(state.join("siblings/wren"), state.join("siblings/tern"))
        .expect("a link where a machine's folder goes");
    let refused = sprouts(&room, beside("tern"))
        .await
        .expect_err("a link on the way");
    assert!(
        refused.contains("can't be read now") && refused.contains("asking again"),
        "that it can't be read, and what to do: {refused}"
    );
    for kept in ["siblings", "is a link", QUEST] {
        assert!(!refused.contains(kept), "nothing of {kept:?}: {refused}");
    }
    let log = crate::lines::said();
    let said = |fault: &str| {
        log.iter()
            .filter(|line| line.contains(fault) && line.contains("tern"))
            .count()
    };
    assert_eq!(said("is a link"), 1, "the log says the fault once: {log:?}");
    // Which machine made this one is read the same way.
    let made_by = state.join("made-by");
    fs::remove_file(&made_by).expect("the record goes");
    fs::create_dir(&made_by).expect("a folder in its place");
    let refused = sprouts(&room, beside("tern"))
        .await
        .expect_err("no maker read");
    assert!(
        refused.contains("can't be read now") && !refused.contains("made-by"),
        "{refused}"
    );
    let log = crate::lines::said();
    assert!(
        log.iter()
            .any(|line| line.contains("which machine made skiff")),
        "the log says that fault too: {log:?}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}
