//! What a look says of a file of the record that is named for a
//! machine, as the harness names what each machine's sessions write:
//! `attachments/journey/2026-12-18-from-tern.md` is tern's day of
//! the journey. Skiff is this machine in each case.
//!
//! One named for another machine, which the ledger counts a change
//! of, that the look finds other than the ledger holds it is no
//! change of this machine's: nothing is said of it and its entry
//! stands. Every other file is said as any file changed is.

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

/// What skiff's look says changed, and what its ledger holds after
/// it, of tern's day taken here as [`WHOLE`] and found as `found`
/// on the disk; with what the ledger held of it before the look.
fn terns_found_as(found: &str) -> ((Vec<String>, Option<State>), Option<State>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let quest = quest(dir.path());
    let mut ledger = holding(&quest, TERNS, &["tern", "skiff"]);
    let held = ledger.files.get(&key(TERNS)).map(Entry::state);
    write(&quest, TERNS, found);
    (looked(&mut ledger, &quest, TERNS), held)
}

// A machine stopped dead between the laying of a taken file and the
// writing of its bytes comes back holding the name with none of
// them. Said as skiff's change, the empty file is newer than tern's
// own on every machine, tern among them, and nothing brings the
// day's lines back.
#[test]
fn another_machines_file_found_empty_is_no_change_of_this_machines() {
    let (looked, held) = terns_found_as("");
    assert_eq!(
        looked,
        (Vec::new(), held),
        "wanted nothing said changed and the entry as it was held, of a file named for \
         tern that skiff finds empty"
    );
}

// The same stop, some of the bytes written.
#[test]
fn another_machines_file_found_cut_short_is_no_change_of_this_machines() {
    let (looked, held) = terns_found_as("- 09:14 a line of th");
    assert_eq!(
        looked,
        (Vec::new(), held),
        "wanted nothing said changed and the entry as it was held, of a file named for \
         tern that skiff finds cut short"
    );
}

// A machine stopped dead after a taken file was laid whole and
// before the ledger's line of it was written comes back holding
// tern's newer copy under the entry of the older. Said as skiff's
// change, it stands apart from what tern writes next.
#[test]
fn another_machines_file_found_whole_and_newer_is_no_change_of_this_machines() {
    let (looked, held) = terns_found_as(&format!("{WHOLE}- 09:31 and a third\n"));
    assert_eq!(
        looked,
        (Vec::new(), held),
        "wanted nothing said changed and the entry as it was held, of a file named for \
         tern that skiff finds holding more than it took"
    );
}

// Judged by the hash the ledger holds, not by the length: bytes of
// the length held that are not the bytes held are no change either.
#[test]
fn another_machines_file_found_at_its_length_with_other_bytes_is_no_change() {
    let other = WHOLE.replace("09:20", "09:21");
    assert_eq!(
        other.len(),
        WHOLE.len(),
        "wanted the other bytes as long as those held, for the case to mean anything"
    );
    let (looked, held) = terns_found_as(&other);
    assert_eq!(
        looked,
        (Vec::new(), held),
        "wanted nothing said changed and the entry as it was held, of a file named for \
         tern that skiff finds at its length with other bytes"
    );
}

// A file standing where the ledger holds tern's deleted was written
// by no change of skiff's either: said, it would be a file skiff
// wrote over tern's deletion.
#[test]
fn another_machines_file_standing_where_it_is_held_deleted_is_no_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let quest = quest(dir.path());
    let mut ledger = holding(&quest, TERNS, &["tern", "skiff"]);
    let deleted = Entry {
        hash: None,
        ..ledger.files.get(&key(TERNS)).cloned().unwrap_or_default()
    };
    ledger.files.insert(key(TERNS), deleted.clone());
    assert_eq!(
        looked(&mut ledger, &quest, TERNS),
        (Vec::new(), Some(deleted.state())),
        "wanted nothing said changed and the file held deleted as before, of a file \
         named for tern standing where skiff holds it deleted"
    );
}

// What stands is left as it is and read as no change at each look,
// however many: the entry never moves to what the disk holds.
#[test]
fn another_machines_file_found_empty_is_no_change_at_the_next_look_either() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let quest = quest(dir.path());
    let mut ledger = holding(&quest, TERNS, &["tern", "skiff"]);
    let held = ledger.files.get(&key(TERNS)).map(Entry::state);
    write(&quest, TERNS, "");
    let first = looked(&mut ledger, &quest, TERNS);
    let second = looked(&mut ledger, &quest, TERNS);
    assert_eq!(
        (first, second),
        ((Vec::new(), held.clone()), (Vec::new(), held)),
        "wanted nothing said changed at either look and the entry as it was held"
    );
    let stands = fs::read_to_string(quest.record.join(TERNS)).expect("the file read");
    assert_eq!(
        stands, "",
        "wanted the file left on the disk as the looks found it"
    );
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

// A day of a machine's journey may be kept in parts, the later ones
// numbered after the day: `2026-12-18.2-from-tern.md`. A part ends in
// its machine's name as the day's first file does, so what skiff
// finds of tern's is no change of skiff's, and what it finds of its
// own is. A number a part never bears, as `.1` and `.02`, changes
// nothing here: the file is still named for tern.
#[test]
fn a_later_part_of_another_machines_day_is_no_change_of_this_machines() {
    const SKIFFS_SECOND: &str = "attachments/journey/2026-12-18.2-from-skiff.md";
    for terns in [
        "attachments/journey/2026-12-18.2-from-tern.md",
        "attachments/journey/2026-12-18.10-from-tern.md",
        "attachments/journey/2026-12-18.1-from-tern.md",
        "attachments/journey/2026-12-18.02-from-tern.md",
    ] {
        assert_eq!(
            said_of(terns, &["tern", "skiff"], ""),
            (Vec::new(), false),
            "wanted nothing said changed and the entry as it was held, of {terns} that \
             skiff finds empty"
        );
    }
    assert_eq!(
        said_of(SKIFFS_SECOND, &["tern", "skiff"], ""),
        (vec![key(SKIFFS_SECOND)], true),
        "wanted the later part named for skiff said changed, held empty at one more \
         change of skiff's"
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
