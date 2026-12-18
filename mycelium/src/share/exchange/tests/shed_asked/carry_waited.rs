//! An ended quest's scratch on a machine a session of it was carried
//! from: it holds that carry's done file, which the machine's node
//! lets the trees the carry left go by, so it stays, held as a
//! scratch in use is, until the node has kept its answer; only where
//! a person's end would take it, and where the node's lines can't be
//! read it stays too. Kestrel is the machine left, skiff the one the
//! session went to.

use serde_json::json;

use super::*;
use crate::carry::settle::ended;
use crate::carry::{ordered, through};

/// The session kestrel carried to skiff.
const SESSION: &str = "s-harbour";

/// Where `machine` keeps its mark that its scratch of the quest waits
/// on a carry.
fn mark(machine: &Machine) -> PathBuf {
    let marks = machine.places.state.join("settles-ended");
    marks.join(format!("{QUEST}.jsonl"))
}

/// Lays in `machine`'s scratch of the quest the done file of
/// [`SESSION`], as a session leaving `machine` on a carry does, and
/// answers where it lies.
fn left(machine: &Machine) -> PathBuf {
    let handover = through::handover(&machine.places.scratch, QUEST, machine.name);
    fs::create_dir_all(&handover).expect("the handover is made");
    let done = handover.join(format!("{SESSION}{}", through::DONE));
    fs::write(&done, json!({"session": SESSION}).to_string()).expect("the done file is laid");
    done
}

/// Has `machine` have carried [`SESSION`] to `to` a minute ago, its
/// done file in the scratch: the carry's id and where the done file
/// lies.
fn carried_off(machine: &Machine, to: &str) -> (String, PathBuf) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(1);
    let carry = json!({"at": at.to_string(), "session": SESSION, "address": "HARBOR",
                       "quest": QUEST, "from": machine.name, "to": to});
    let carries = machine.places.state.join(ended::CARRIES);
    ordered::keep(&carries, &carry).expect("the carry is kept");
    (format!("{SESSION}:{at}"), left(machine))
}

/// Skiff and kestrel sharing the quest, live, and each one's end of
/// their link, having talked.
fn sharing() -> (Machine, Machine, Exchange, Exchange) {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    talk(&mut near, &mut far);
    (skiff, kestrel, near, far)
}

/// The quest ended at skiff while kestrel's scratch of it holds the
/// done file of a carry no settling has answered: the two machines,
/// kestrel's end of their link, held, the carry's id and where its
/// done file lies.
fn ended_with_a_carry_waited() -> (Machine, Machine, Exchange, Exchange, String, PathBuf) {
    let (skiff, kestrel, mut near, mut far) = sharing();
    let (carry, done) = carried_off(&kestrel, "skiff");
    skiff.write("README.md", &shared_readme("concluded"));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert!(
        done.exists(),
        "the scratch stays, the done file in it, while the carry's settling is unanswered"
    );
    assert!(
        far.sweep_again.contains_key(QUEST) && kestrel.places.ledgers().shares(QUEST),
        "held as a scratch in use is: tried again a minute on, the quest shared meanwhile"
    );
    assert!(
        mark(&kestrel).exists(),
        "and kestrel's node is left a mark to settle the carry by"
    );
    (skiff, kestrel, near, far, carry, done)
}

// Seen on three machines of the person's, 68 worktrees in all: a
// session carried on from a machine, its hypha ended within the day,
// left its trees there for good, since the hypha's scratch went the
// minute it ended at both ends and the done file a settling reads went
// with it. The sweep now waits for the settling's answer.
#[test]
fn an_ended_quests_scratch_stays_until_the_settling_of_a_carry_from_here_is_answered() {
    let (skiff, kestrel, mut near, mut far, carry, done) = ended_with_a_carry_waited();
    let answer = json!({"carry": carry, "did": "settled", "let": 1,
                        "at": jiff::Timestamp::now().to_string()});
    let settles = kestrel.places.state.join(ended::SETTLES);
    fs::write(settles, format!("{answer}\n")).expect("the node keeps its answer");
    talk(&mut near, &mut far);
    assert!(done.exists(), "it isn't tried again within the minute");

    far.sweep_again.clear();
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    assert!(
        !kestrel.places.scratch.join(QUEST).exists() && !mark(&kestrel).exists(),
        "once the answer is kept the next try takes the scratch away, and the mark"
    );
    let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
    assert!(
        !shares(&skiff) && !shares(&kestrel),
        "and neither end shares the quest"
    );
}

// A quest a worker's writing ended stops with none of this machine's
// scratch taken at that worker's word, so nothing there waits on a
// carry: no mark is laid for it, and no settling is hurried by a
// worker's README.
#[test]
fn a_quest_a_workers_writing_ended_waits_on_no_carry() {
    drop(ended_with_a_carry_waited());
    let (skiff, tern, notes) = written_by_tern();
    let (_, done) = carried_off(&skiff, "tern");
    tern.write("README.md", &shared_readme("concluded"));
    taken_unlooked(
        &mut skiff.exchange(&tern).for_worker(),
        &mut tern.exchange(&skiff),
    );
    let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    assert!(
        !skiff.places.ledgers().shares(QUEST) && notes.exists() && done.exists(),
        "the quest is shared no longer and its scratch here is kept, as a worker's end leaves it"
    );
    assert!(
        !mark(&skiff).exists() && !near.sweep_again.contains_key(QUEST),
        "with no mark laid and no sweep tried again: the carry keeps its day"
    );
}

// Where the node's record of its carries can't be read, whether one
// waits can't be told, and the done file may be all its trees can be
// let go by: the scratch stays, and the log says so once.
#[test]
fn an_ended_quests_scratch_stays_where_the_nodes_carries_cant_be_read() {
    let (skiff, kestrel, mut near, mut far) = sharing();
    let done = left(&kestrel);
    let carries = kestrel.places.state.join(ended::CARRIES);
    fs::create_dir_all(carries).expect("a folder where the carries are read");
    let before = crate::lines::said().len();
    skiff.write("README.md", &shared_readme("concluded"));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    let held = done.exists() && far.sweep_again.contains_key(QUEST);
    far.sweep_again.clear();
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    let said: Vec<String> = crate::lines::said().split_off(before);
    let said: Vec<&String> = (said.iter())
        .filter(|line| line.contains("can't be read"))
        .collect();
    assert_eq!(
        (held, done.exists(), said.len()),
        (true, true, 1),
        "kept at the first try and at the one after, the log saying why once: {said:?}"
    );
}
