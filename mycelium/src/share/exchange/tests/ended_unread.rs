//! A quest whose ledger is there and can't be read: whether its
//! record waits to move aside for another machine's copy isn't
//! known, so its README is taken to say nothing of the shared quest,
//! as one that waits is.

use super::*;

/// A quest no machine here holds, to name above another.
const ABOVE: &str = "QEST-20261212-ABOVE1";

/// Another, which a README names above its quest.
const OTHER: &str = "QEST-20261212-OTHER1";

/// A README that says its quest concluded.
const ENDED: &str = "---\nstatus: concluded\n---\n# Ended\n";

/// How a ledger that is there fails its read.
#[derive(Debug, Clone, Copy)]
enum Unread {
    /// Text that is no ledger, which fails as it is parsed.
    Text,
    /// A folder at the ledger's name, which fails as it is read.
    Folder,
}

/// Lays `how` where `machine` keeps the ledger of `quest`, in place
/// of any there, and holds that its read fails: as other than
/// absent, and by a kind of `how`'s own.
fn lay_unread(machine: &Machine, quest: &str, how: Unread) {
    let shared = machine.places.state.join("shared");
    fs::create_dir_all(&shared).expect("made");
    let ledger = shared.join(format!("{quest}.json"));
    if ledger.exists() {
        fs::remove_file(&ledger).expect("the ledger there taken away");
    }
    match how {
        Unread::Text => fs::write(&ledger, "not a ledger").expect("written"),
        Unread::Folder => fs::create_dir(&ledger).expect("made"),
    }
    let read = machine.places.ledgers().read(quest);
    let kind = read.map(|_| ()).expect_err("no read").kind();
    assert_ne!(kind, io::ErrorKind::NotFound, "the ledger is there");
    let parsed = kind == io::ErrorKind::InvalidData;
    let text = matches!(how, Unread::Text);
    assert_eq!(parsed, text, "it fails as {how:?} does: {kind:?}");
}

/// Writes a README of `quest` on `machine` that names `above` as
/// the quest above it.
fn names_above(machine: &Machine, quest: &str, above: &str) {
    let record = machine.places.quests.join(quest);
    fs::create_dir_all(&record).expect("the record made");
    let readme = format!("---\nparent: {above}\n---\n# Shared\n");
    fs::write(record.join("README.md"), readme).expect("its README written");
}

#[test]
fn a_quest_whose_ledger_cant_be_read_isnt_taken_as_ended() {
    for how in [Unread::Text, Unread::Folder] {
        let skiff = Machine::new("skiff");
        skiff.write("README.md", ENDED);
        assert!(
            skiff.places.ended(QUEST),
            "the control: with no ledger, its README's end is read"
        );
        lay_unread(&skiff, QUEST, how);
        assert!(
            !skiff.places.ended(QUEST),
            "a README beside a ledger that can't be read says nothing: {how:?}"
        );
    }
}

#[test]
fn a_look_takes_no_end_of_a_quest_whose_ledger_cant_be_read() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", ENDED);
    let mut near = skiff.exchange(&kestrel);
    assert!(
        near.ended_as_looked(QUEST),
        "the control: with no ledger, a look reads its README's end"
    );
    lay_unread(&skiff, QUEST, Unread::Text);
    assert!(
        !near.ended_as_looked(QUEST),
        "a look takes no end from a README beside a ledger that can't be read"
    );
}

#[test]
fn a_quest_whose_ledger_cant_be_read_counts_as_not_arrived_above() {
    let skiff = Machine::new("skiff");
    names_above(&skiff, QUEST, OTHER);
    let sharing = BTreeSet::from([QUEST.to_owned()]);
    assert!(
        !skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "the control: with no ledger, its README names another above it"
    );
    lay_unread(&skiff, QUEST, Unread::Text);
    assert!(
        skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "its README unread, a shared quest may yet name any above it"
    );
}

// The walk asks it of each quest it climbs to, not of the one it
// starts at alone.
#[test]
fn a_quest_above_whose_ledger_cant_be_read_counts_as_not_arrived_too() {
    const THIRD: &str = "QEST-20261212-THIRD1";
    let skiff = Machine::new("skiff");
    names_above(&skiff, QUEST, OTHER);
    names_above(&skiff, OTHER, THIRD);
    let sharing = BTreeSet::from([QUEST.to_owned(), OTHER.to_owned()]);
    assert!(
        !skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "the control: with no ledger, the quest above names a third above it"
    );
    lay_unread(&skiff, OTHER, Unread::Text);
    assert!(
        skiff.places.may_name_above(QUEST, ABOVE, &sharing),
        "its README unread, the shared quest above may yet name any above it"
    );
}

// A worker's word is kept only on the link of a worker given the
// quest to write, which is waited on for what it holds. Its hearing
// reads the ledger and failed there at each look, saying so each
// time, the word kept all the while.
#[test]
fn what_a_worker_holds_of_a_quest_whose_ledger_cant_be_read_is_kept_unheard() {
    const PLAN: &str = "record/plans/PLAN-20261212-KEPT01.md";
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    shared(&skiff, QUEST, "# Shared\n");
    skiff
        .places
        .give_to_write("kestrel", QUEST)
        .expect("the quest given to write");
    let mut near = skiff.exchange(&kestrel).for_worker();
    let theirs = State {
        hash: Some(content(b"kestrel's plan\n").hash),
        version: Version::default().changed_on("kestrel"),
    };
    let kept = BTreeMap::from([(PLAN.to_owned(), theirs)]);
    near.ungiven_holds.insert(QUEST.to_owned(), kept.clone());
    near.hear_ungiven_holds();
    assert!(
        !near.ungiven_holds.contains_key(QUEST),
        "the control: its ledger read, what the worker holds is heard"
    );
    lay_unread(&skiff, QUEST, Unread::Text);
    near.ungiven_holds.insert(QUEST.to_owned(), kept.clone());
    let before = crate::lines::said().len();
    let wants = near.hear_ungiven_holds();
    assert!(wants.is_empty(), "nothing is asked of it: {wants:?}");
    assert_eq!(
        near.ungiven_holds.get(QUEST),
        Some(&kept),
        "what the worker holds is kept for a later look"
    );
    assert_eq!(near.waiting(), 1, "and the worker is waited on for it");
    let said = said_since(before, "hearing what");
    assert!(said.is_empty(), "with no hearing tried: {said:?}");
}

// No ledger is kept under an id that is no quest's, and the read of
// one refuses the id before it looks: that is no ledger that is
// there and can't be read, and a README under such an id is read as
// it was.
#[test]
fn an_id_that_is_no_quests_has_no_ledger_to_wait_on() {
    let skiff = Machine::new("skiff");
    let record = skiff.places.quests.join("notes");
    fs::create_dir_all(&record).expect("the folder made");
    fs::write(record.join("README.md"), ENDED).expect("its README written");
    let read = skiff.places.ledgers().read("notes");
    let kind = read.map(|_| ()).expect_err("no read").kind();
    assert_eq!(kind, io::ErrorKind::InvalidInput, "the id is refused");
    assert!(skiff.places.ended("notes"), "and its README's end is read");
}

// A look of a quest holds or reads its ledger before it acts on the
// quest, so it fails there by the read's own kind, whichever way the
// README beside the ledger was taken.
#[test]
fn a_look_of_a_quest_whose_ledger_cant_be_read_fails_at_the_ledger() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", ENDED);
    let mut near = skiff.exchange(&kestrel);
    lay_unread(&skiff, QUEST, Unread::Text);
    let failed = near.look().map(|_| ()).expect_err("the look fails");
    assert_eq!(failed.kind(), io::ErrorKind::InvalidData, "{failed}");
}
