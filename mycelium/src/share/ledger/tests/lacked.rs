//! What a look says of a file of the record that is named for a
//! machine, as the harness names what each machine's sessions write:
//! `attachments/journey/2026-12-18-from-tern.md` is tern's day of
//! the journey. Skiff is this machine in each case.

use super::*;
use crate::share::tree::content;

/// A day of tern's journey, as tern's harness names it.
const TERNS: &str = "attachments/journey/2026-12-18-from-tern.md";
/// The same day of skiff's own.
const SKIFFS: &str = "attachments/journey/2026-12-18-from-skiff.md";
const WHOLE: &str = "- 09:14 a line of the day\n- 09:20 and one more\n";

/// The key of the record's file at `path`.
fn key(path: &str) -> String {
    format!("record/{path}")
}

/// What an end holding `text` holds it under.
fn hash_of(text: &str) -> String {
    content(text.as_bytes()).hash
}

/// One change of each of `counted`.
fn changed_by(counted: &[&str]) -> Version {
    let none = Version::default();
    counted
        .iter()
        .fold(none, |version, machine| version.changed_on(machine))
}

/// A ledger of skiff's that holds the file at `path` of `quest` as
/// [`WHOLE`], written so there, at one change of each of `counted`.
fn holding(quest: &Quest, path: &str, counted: &[&str]) -> Ledger {
    write(quest, path, WHOLE);
    let entry = Entry {
        hash: Some(hash_of(WHOLE)),
        version: changed_by(counted),
        seen: None,
    };
    let mut ledger = Ledger::default();
    ledger.files.insert(key(path), entry);
    ledger
}

/// What skiff's look at `quest` says changed, with what `ledger`
/// holds of the file at `path` after it.
fn looked(ledger: &mut Ledger, quest: &Quest, path: &str) -> (Vec<String>, Option<State>) {
    let scan = ledger.scan(quest, "skiff").expect("scanned");
    let held = ledger.files.get(&key(path)).map(Entry::state);
    (scan.changed, held)
}

/// What skiff's look says changed of the file at `path`, held at one
/// change of each of `counted` and written as `found` since, with
/// whether its ledger then holds it as `found` at one more change
/// of skiff's.
fn said_of(path: &str, counted: &[&str], found: &str) -> (Vec<String>, bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let quest = quest(dir.path());
    let mut ledger = holding(&quest, path, counted);
    write(&quest, path, found);
    let (changed, held) = looked(&mut ledger, &quest, path);
    let wanted = State {
        hash: Some(hash_of(found)),
        version: changed_by(counted).changed_on("skiff"),
    };
    (changed, held == Some(wanted))
}

// What skiff's own sessions write is skiff's change, whatever stood
// there before: a day of its own journey emptied is said emptied.
#[test]
fn this_machines_own_file_found_empty_is_said_changed() {
    assert_eq!(
        said_of(SKIFFS, &["skiff"], ""),
        (vec![key(SKIFFS)], true),
        "wanted the file named for skiff said changed, held empty at one more change \
         of skiff's"
    );
}

// A machine's sessions may name their files otherwise than its node
// is named. A file named for a machine the ledger counts no change
// of was written by no other machine, so it is said as any is: read
// by the name alone, such a machine would say none of its own files.
#[test]
fn a_file_named_for_a_machine_that_never_changed_it_is_said_changed() {
    assert_eq!(
        said_of(TERNS, &["skiff"], ""),
        (vec![key(TERNS)], true),
        "wanted the file said changed where the ledger counts no change of tern's for it"
    );
}

// A name that only ends as a machine's does names another: tern
// changed this file, and it is named for big-tern.
#[test]
fn a_file_named_for_a_machine_whose_name_ends_as_its_makers_is_said_changed() {
    const BIG_TERNS: &str = "attachments/journey/2026-12-18-from-big-tern.md";
    assert_eq!(
        said_of(BIG_TERNS, &["tern", "skiff"], ""),
        (vec![key(BIG_TERNS)], true),
        "wanted the file named for big-tern said changed, though tern changed it"
    );
}

// A file tern changed that is named for no machine is one any
// machine may write, so what skiff finds there is skiff's change.
#[test]
fn a_file_another_machine_changed_that_is_named_for_none_is_said_changed() {
    const NOTES: &str = "attachments/notes.md";
    assert_eq!(
        said_of(NOTES, &["tern", "skiff"], ""),
        (vec![key(NOTES)], true),
        "wanted the file named for no machine said changed"
    );
}

// A stop leaves a name laid over one that stood with its old bytes,
// its new ones or none, and never takes the name away: a file gone
// was removed here, and is said so.
#[test]
fn another_machines_file_found_gone_is_said_deleted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let quest = quest(dir.path());
    let mut ledger = holding(&quest, TERNS, &["tern", "skiff"]);
    fs::remove_file(quest.record.join(TERNS)).expect("the file removed");
    let (changed, held) = looked(&mut ledger, &quest, TERNS);
    assert_eq!(
        (changed, held.map(|held| held.hash)),
        (vec![key(TERNS)], Some(None)),
        "wanted the file named for tern said changed and held deleted once it is gone"
    );
}

// Only a record's attachments are named for the machine that writes
// them. A file of the scratch is any machine's to write, whatever it
// is named.
#[test]
fn a_file_of_the_scratch_named_as_another_machines_is_said_changed() {
    const KEY: &str = "scratch/notes/2026-12-18-from-tern.md";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = dir.path().join("scratch");
    let folders = BTreeSet::from(["notes".to_owned()]);
    let quest = quest(dir.path()).sharing(scratch.clone(), folders);
    let at = scratch.join("notes/2026-12-18-from-tern.md");
    fs::create_dir_all(&quest.record).expect("the record's folder made");
    fs::create_dir_all(scratch.join("notes")).expect("its folder made");
    fs::write(&at, WHOLE).expect("the file written");
    let entry = Entry {
        hash: Some(hash_of(WHOLE)),
        version: changed_by(&["tern", "skiff"]),
        seen: None,
    };
    let mut ledger = Ledger::default();
    ledger.files.insert(KEY.to_owned(), entry);
    fs::write(&at, "").expect("the file emptied");
    let scan = ledger.scan(&quest, "skiff").expect("scanned");
    let wanted = State {
        hash: Some(hash_of("")),
        version: changed_by(&["tern", "skiff", "skiff"]),
    };
    assert_eq!(
        (scan.changed, ledger.files.get(KEY).map(Entry::state)),
        (vec![KEY.to_owned()], Some(wanted)),
        "wanted the scratch's file said changed, held empty at one more change of skiff's"
    );
}
