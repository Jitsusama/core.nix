//! Which machine a sprout beside may name: a worker by its own node's word
//! that no person works there, by the word of the machine that made this
//! one, or by its own node's word that the same machine made it, and what
//! the refusal says of one that is none of them.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::*;
use crate::declared::{Accepted, Doors, Kind};
use crate::facts::Attended;
use crate::placement::FenceKind;

/// The fences a machine's record declares.
type Fences = BTreeMap<Kind, Doors>;

/// A change to them, as one record declares them.
type Change<'a> = &'a dyn Fn(&mut Fences);

/// A quest the machine that made the worker gave one beside it.
const QUEST: &str = "QEST-20261204-3FF1KI";

/// Keeps `name`'s record on `machine` as its node saying `attended`.
pub(in crate::node::worker) fn says(machine: &Shared<Memory>, name: &str, attended: Attended) {
    let mut record = (machine.store.machines().into_iter())
        .find(|one| one.name == name)
        .expect("its record");
    record.attended = attended;
    machine
        .store
        .put_machine(&record)
        .expect("its record is kept");
}

/// Keeps for the machine in `dir`, as the machine that made it said so, the
/// mark `word` of `sibling` and [`QUEST`].
pub(in crate::node::worker) fn maker_said(dir: &Path, sibling: &str, word: &str) {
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
async fn a_machine_the_makers_record_names_is_sprouted_on_whatever_its_node_says_of_a_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    says(&skiff, "tern", Attended::ByAPerson);
    says(&skiff, "wren", Attended::Untold);
    maker_said(dir.path(), "tern", "given");
    maker_said(dir.path(), "wren", "reaches");
    for (on, held, asked) in [("tern", "7e7e7e7e", &tern), ("wren", "3e3e3e3e", &wren)] {
        let sprouted = sprouts(&skiff, beside(on))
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
    let refused = sprouts(&skiff, beside("gull"))
        .await
        .expect_err("no record");
    assert!(
        refused.contains("it could be tern, wren"),
        "each is among the rooms a refusal says it could be: {refused}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// A worker that declares a way to cut a tree may be a machine lent
// where a person does work: only the maker's word, or its own node's,
// tells a worker from it. A mark for another machine, a quest's folder
// holding neither word, and a word of some other kind name it not.
#[tokio::test]
async fn a_worker_the_maker_doesnt_name_is_no_made_machine_unless_its_node_says_no_person_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    maker_said(dir.path(), "wren", "given");
    maker_said(dir.path(), "tern", "taken");
    for (attended, said) in [
        (Attended::ByAPerson, "says a person works there"),
        (Attended::Untold, "doesn't say whether a person works there"),
    ] {
        says(&machine, "tern", attended);
        let refused = sprouts(&machine, beside("tern")).await.expect_err(said);
        assert!(
            refused.contains(said) && refused.contains("names it under no hypha"),
            "what its node says, and that its maker's record names it not: {refused}"
        );
    }
    // A node that shares nothing keeps no such record at all.
    machine.shares = None;
    let refused = sprouts(&machine, beside("tern"))
        .await
        .expect_err("no record");
    assert!(refused.contains("shares nothing"), "{refused}");
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}

// A record last kept with a fault may name a machine its maker no
// longer names, so it names none until it is kept whole again; a worker
// whose own node says no person works there needs no record.
#[tokio::test]
async fn a_makers_record_last_kept_with_a_fault_names_no_worker_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    says(&machine, "tern", Attended::ByAPerson);
    maker_said(dir.path(), "tern", "given");
    let unkept = dir.path().join("state").join("siblings-unkept");
    fs::write(&unkept, "").expect("the last keep's fault");
    let refused = sprouts(&machine, beside("tern"))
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
    says(&machine, "tern", Attended::ByNone);
    let sprouted = sprouts(&machine, beside("tern"))
        .await
        .expect("its own node's word needs no record");
    assert_eq!(sprouted.held, "7e7e7e7e", "where tern says it began");
}

// The record names machines beside this one, so a mark a hand left
// under this machine's name, or under its maker's, names no worker: its
// maker is its home whatever is kept of it.
#[tokio::test]
async fn the_makers_record_names_neither_this_machine_nor_the_one_that_made_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, given, _book) = skiff_beside_machines(dir.path());
    let kestrel = shared.asks.starting_as("kestrel", "0f0f0f0f");
    let skiff = shared.asks.starting_as("skiff", "5c5c5c5c");
    for (on, said) in [
        ("kestrel", "made skiff"),
        ("skiff", "declares no way to cut a tree"),
    ] {
        says(&shared, on, Attended::ByAPerson);
        maker_said(dir.path(), on, "given");
        let refused = sprouts(&shared, beside(on)).await.expect_err(said);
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
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let osprey = skiff.asks.starting_as("osprey", "05050505");
    for (on, lacks) in [
        ("gull", "keeps no record of"),
        ("osprey", "doesn't declare it a worker"),
        ("wren", "no link here reaches it"),
    ] {
        let refused = sprouts(&skiff, beside(on)).await.expect_err(lacks);
        assert!(
            refused.contains(lacks) && refused.contains("it could be tern"),
            "{on}: what it lacks, and the rooms it could be: {refused}"
        );
    }
    let mut record = (skiff.store.machines().into_iter())
        .find(|one| one.name == "wren")
        .expect("wren's record");
    record.declared.as_mut().expect("it declares").trees = None;
    skiff
        .store
        .put_machine(&record)
        .expect("its record is kept");
    let refused = sprouts(&skiff, beside("wren")).await.expect_err("no cut");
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
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    maker_said(dir.path(), "tern", "given");
    let whole = (machine.store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern's record");
    let keeps = |attended: Attended, change: &dyn Fn(&mut Fences)| {
        let mut record = whole.clone();
        record.attended = attended;
        let said = record.declared.as_mut().expect("it declares");
        change(said.fence.as_mut().expect("its fences"));
        machine
            .store
            .put_machine(&record)
            .expect("its record is kept");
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
            let refused = sprouts(&machine, beside("tern")).await.expect_err(lacks);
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
    // A worker its own node tells of is named whatever its record's fence
    // opens: placement, not the naming, weighs that fence against this
    // machine's, and the machine asked judges its own.
    keeps(Attended::ByNone, each[2].1);
    let placed = sprouts(&machine, beside("tern"))
        .await
        .expect_err("a fence opening more than skiff's");
    assert!(
        placed.ends_with("which skiff's doesn't, so the session would land looser"),
        "named a room, and refused where it is placed: {placed}"
    );
    assert!(
        !placed.contains("no room beside"),
        "and not as a machine none stands beside: {placed}"
    );
    keeps(Attended::ByNone, each[1].1);
    let unplaced = sprouts(&machine, beside("tern")).await;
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
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    fs::remove_file(machine.held.join("5e551011.fenced")).expect("its fence is said no more");
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Strict).expect("said strict");
    for on in ["gull", "osprey", "kestrel", "skiff", "wren", "tern"] {
        let refused = sprouts(&machine, beside(on))
            .await
            .expect_err("a strict hold");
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
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    says(&machine, "tern", Attended::ByAPerson);
    maker_said(dir.path(), "wren", "given");
    let state = dir.path().join("state");
    std::os::unix::fs::symlink(state.join("siblings/wren"), state.join("siblings/tern"))
        .expect("a link where a machine's folder goes");
    let refused = sprouts(&machine, beside("tern"))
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
    let refused = sprouts(&machine, beside("tern"))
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

/// Keeps `name`'s record on `machine` as its node saying `maker` made
/// it, read as a link's end reads what crosses.
pub(in crate::node::worker) fn says_made_by(machine: &Shared<Memory>, name: &str, maker: &Value) {
    let record = (machine.store.machines().into_iter())
        .find(|one| one.name == name)
        .expect("its record");
    let mut said = serde_json::to_value(&record).expect("its record writes");
    said["made_by"] = maker.clone();
    let record = serde_json::from_value(said).expect("it costs the record only the word");
    machine
        .store
        .put_machine(&record)
        .expect("its record is kept");
}

/// Has `machine` declare itself a worker, as a worker's image does, so it
/// reads its own record of which machine made it.
pub(in crate::node::worker) fn declares_a_worker(machine: &Shared<Memory>) {
    let said = fs::read(&machine.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["costs_money"] = json!(true);
    let said = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&machine.declared, said).expect("this machine's declaration is written");
}

// KP0L6A, 7 December 2026 (f47a9cdd): a room asked a run of the room
// beside it and was refused, since the machine that made both had
// said nothing of the one to the other under a quest, and no room's
// node is started saying no person works there. Two rooms one machine
// made are rooms beside each other whatever that maker said of quests:
// a worker's node says which machine made it, as it reads that for
// itself, and a room that reads the same machine as its own maker
// names it a room beside, on the bars a room its maker names is held
// to.
#[tokio::test]
async fn a_machine_whose_node_says_this_ones_maker_made_it_is_sprouted_on_unnamed_by_that_maker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    declares_a_worker(&skiff);
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    says(&skiff, "tern", Attended::ByAPerson);
    says(&skiff, "wren", Attended::Untold);
    says_made_by(&skiff, "tern", &json!("kestrel"));
    says_made_by(&skiff, "wren", &json!("kestrel"));
    for (on, held, asked) in [("tern", "7e7e7e7e", &tern), ("wren", "3e3e3e3e", &wren)] {
        let sprouted = sprouts(&skiff, beside(on))
            .await
            .expect("its node says the machine that made skiff made it");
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
    let refused = sprouts(&skiff, beside("gull"))
        .await
        .expect_err("no record");
    assert!(
        refused.contains("it could be tern, wren"),
        "each is among the rooms a refusal says it could be: {refused}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// The word is the far machine's own, so it names a worker only where it is
// the very machine this node reads as its own maker: one that says another
// made it, and one whose node says none, as a node too old to say does, are
// told from a worker by the other two words alone, and the refusal says
// which bar the word failed beside what the maker's record lacked.
#[tokio::test]
async fn a_worker_whose_node_says_another_maker_or_none_is_no_worker_machine_and_is_told_which() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    declares_a_worker(&machine);
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    says(&machine, "tern", Attended::ByAPerson);
    says_made_by(&machine, "tern", &json!("heron"));
    let refused = sprouts(&machine, beside("tern"))
        .await
        .expect_err("another");
    assert!(
        refused.contains("its node says \"heron\" made it, where \"kestrel\" made this one")
            && refused.contains("names it under no hypha"),
        "which machine it says, beside what the maker's record lacks: {refused}"
    );
    // A word that is no machine's name is no word.
    for no_name in [json!(""), json!("kestrel/"), json!(7), json!(null)] {
        says_made_by(&machine, "tern", &no_name);
        let refused = sprouts(&machine, beside("tern"))
            .await
            .expect_err("no word");
        assert!(
            refused.contains("nor does its node say which machine made it")
                && refused.contains("names it under no hypha"),
            "{no_name}: that its node says none: {refused}"
        );
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}

/// Asserts that a sprout on tern, whose node says kestrel made it, is
/// refused on `machine` as one this node reads no maker to hold that
/// word against, for `why`, which the log alone says.
async fn reads_no_maker(machine: &Shared<Memory>, why: &str) {
    let before = crate::lines::said().len();
    let refused = sprouts(machine, beside("tern")).await.expect_err(why);
    assert!(
        refused.contains("its node says \"kestrel\" made it")
            && refused.contains("reads no machine for itself"),
        "{why}: that this node reads none: {refused}"
    );
    for kept in ["said-made-by", "declares"] {
        assert!(!refused.contains(kept), "nothing of {kept:?}: {refused}");
    }
    let log = crate::lines::said();
    assert!(
        (log[before..].iter()).any(|line| line.contains(why) && line.contains("tern")),
        "{why}: the log says it: {:?}",
        &log[before..]
    );
}

// What a node holds the word against is its own maker as it reads it
// for itself, on the reading it grants its maker's relay by: a record
// kept on the first word of an end that said it made this machine, and
// a machine that declares no worker, read no maker, so a machine that
// said that first word to a worker is not thereby a worker beside every
// machine it names. Why goes to the log, as it names this node's files.
#[tokio::test]
async fn a_machine_that_reads_no_maker_for_itself_names_none_on_a_nodes_word_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    says(&machine, "tern", Attended::ByAPerson);
    says_made_by(&machine, "tern", &json!("kestrel"));
    // Skiff as its fixture stands declares no worker.
    reads_no_maker(&machine, "wasn't read as a worker's").await;
    declares_a_worker(&machine);
    let said_first = dir.path().join("state").join("said-made-by");
    fs::write(&said_first, "kestrel").expect("the mark of a first word");
    reads_no_maker(&machine, "kept on the first word of an end").await;
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
    fs::remove_file(&said_first).expect("the mark is taken away");
    let sprouted = sprouts(&machine, beside("tern"))
        .await
        .expect("a record laid as skiff was made, read by a worker");
    assert_eq!(sprouted.held, "7e7e7e7e", "where tern says it began");
}

// The word buys what the maker's does and no more: the record this
// node keeps of the machine must declare an agent fence it can launch
// that opens no forge and no secret, a way to cut a tree, and a link
// here must reach it now.
#[tokio::test]
async fn a_machine_its_nodes_word_of_its_maker_names_is_held_to_every_bar_a_named_machine_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    declares_a_worker(&machine);
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    says(&machine, "tern", Attended::Untold);
    says(&machine, "wren", Attended::Untold);
    says_made_by(&machine, "tern", &json!("kestrel"));
    says_made_by(&machine, "wren", &json!("kestrel"));
    let whole = (machine.store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern's record");
    let (none, opens) = ("declares no agent fence it can launch", "opens a forge");
    let each: [(&str, Change<'_>); 3] = [
        (none, &|fences| {
            fences.remove(&Kind::Fence);
        }),
        (opens, &|fences| {
            agent(fences).forges.insert("forge".to_owned());
        }),
        (opens, &|fences| {
            agent(fences).secrets.insert("key".to_owned());
        }),
    ];
    for (lacks, change) in each {
        let mut record = whole.clone();
        let said = record.declared.as_mut().expect("it declares");
        change(said.fence.as_mut().expect("its fences"));
        machine
            .store
            .put_machine(&record)
            .expect("its record is kept");
        let refused = sprouts(&machine, beside("tern")).await.expect_err(lacks);
        assert!(
            refused.contains(lacks)
                && refused.contains("it says the machine that made this one made it too"),
            "its own word of its maker, and what its record's agent fence lacks: {refused}"
        );
    }
    let mut record = whole.clone();
    record.declared.as_mut().expect("it declares").trees = None;
    machine
        .store
        .put_machine(&record)
        .expect("its record is kept");
    let refused = sprouts(&machine, beside("tern")).await.expect_err("no cut");
    assert!(
        refused.contains("declares no way to cut a tree"),
        "{refused}"
    );
    let refused = sprouts(&machine, beside("wren"))
        .await
        .expect_err("no link");
    assert!(refused.contains("no link here reaches it"), "{refused}");
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}
