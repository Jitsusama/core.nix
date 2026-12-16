//! What moved of a ledger since it was last written whole, kept as
//! lines in a file beside it: what a keep writes, what a read takes
//! of the two files, and where the ledger is written whole again.

use std::path::PathBuf;

use super::*;
use crate::share::tree::content;
use crate::stand_in::ledgers::on_disk;

const QUEST: &str = "QEST-20261216-SINCE1";

/// A file of the quest's record.
const NOTES: &str = "record/attachments/notes.md";

/// Where the ledger's whole stands under `dir`.
fn whole_at(dir: &Path) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.json"))
}

/// Where the ledger's lines stand under `dir`.
fn lines_at(dir: &Path) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.since"))
}

/// A file held with `text`.
fn holding(text: &str) -> Entry {
    Entry {
        hash: Some(content(text.as_bytes()).hash),
        ..Entry::default()
    }
}

/// Holds the quest's ledger, has `change` change it, and keeps it.
fn kept(ledgers: &Ledgers, change: impl FnOnce(&mut Ledger)) {
    let mut held = ledgers.hold(QUEST).expect("held");
    change(&mut held.ledger);
    held.keep().expect("kept");
}

/// Keeps [`NOTES`] in the quest's ledger as holding `text`.
fn kept_notes(ledgers: &Ledgers, text: &str) {
    kept(ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), holding(text));
    });
}

/// A map holding one key under every tag, at `tag`'s own value, and
/// one key of `tag`'s own.
fn keyed<V>(tag: &str, held: impl Fn(&str) -> V) -> BTreeMap<String, V> {
    let both = ("both".to_owned(), held(tag));
    BTreeMap::from([both, (format!("of-{tag}"), held("own"))])
}

/// A map by machine: tern under every tag, and under `tag` alone a
/// machine holding as much and one holding nothing.
fn by_machine<V>(
    tag: &str,
    held: impl Fn(&str) -> V + Copy,
) -> BTreeMap<String, BTreeMap<String, V>> {
    BTreeMap::from([
        ("tern".to_owned(), keyed(tag, held)),
        (format!("wren-{tag}"), keyed(tag, held)),
        (format!("gull-{tag}"), BTreeMap::new()),
    ])
}

/// A ledger whose every map holds something under `tag` that it
/// holds under no other, and something it holds otherwise, all of it
/// changed by one machine and held by tern, so no machine is first
/// named between two of them. Each part of a ledger is named, so one
/// added to it is given a value here before this builds.
fn every_map(tag: &str) -> Ledger {
    let version = |held: &str| {
        let once = Version::default().changed_on("skiff");
        if held == "second" {
            once.changed_on("skiff")
        } else {
            once
        }
    };
    let state = |held: &str| State {
        hash: Some(held.to_owned()),
        version: version(held),
    };
    let count = |held: &str| u64::from(held.as_bytes().first().copied().unwrap_or(0));
    Ledger {
        files: keyed(tag, |held| Entry {
            hash: Some(held.to_owned()),
            version: version(held),
            seen: Some(Seen {
                len: count(held),
                modified: 9,
            }),
        }),
        journey: None,
        apart: None,
        scratch: BTreeSet::new(),
        clones: keyed(tag, |held| Clone {
            remote: held.to_owned(),
            branch: Some(format!("{held}-branch")),
        }),
        theirs: BTreeMap::from([("tern".to_owned(), keyed(tag, state))]),
        forgotten: keyed(tag, version),
        away: keyed(tag, state),
        readme_alone: BTreeSet::new(),
        read: by_machine(tag, state),
        held_by: by_machine(tag, str::to_owned),
        cut_by: by_machine(tag, |held| format!("cut-{held}")),
        sent: by_machine(tag, |held| vec![held.to_owned(), "older".to_owned()]),
        written: by_machine(tag, count),
        above: false,
        aside: false,
        waits_for: None,
        ended_by: None,
        landed: keyed(tag, |held| Landed {
            hash: held.to_owned(),
            named: vec![held.len()],
        }),
        weighed: keyed(tag, count),
    }
}

#[test]
fn what_a_keep_wrote_is_read_by_a_process_that_never_read_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    kept_notes(&ledgers, "two");
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("two")),
        "the second keep's change is read from the disk"
    );
}

#[test]
fn a_change_of_the_shared_folders_stands_in_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    kept_notes(&ledgers, "two");
    kept(&ledgers, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains(r#""scratch":["handover"]"#),
        "a program that reads the whole alone finds the folder shared: {whole}"
    );
}

#[test]
fn every_part_of_a_ledger_comes_back_as_it_was_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let (first, second) = (every_map("first"), every_map("second"));
    kept(&ledgers, |ledger| *ledger = first.clone());
    assert_eq!(on_disk(dir.path(), QUEST), first, "the first, kept whole");
    kept(&ledgers, |ledger| *ledger = second.clone());
    assert_eq!(
        on_disk(dir.path(), QUEST),
        second,
        "each map holds what the second keep left in it, and no more"
    );
    let parts: [fn(&mut Ledger); 7] = [
        |ledger| ledger.journey = Some("# Journey\n".to_owned()),
        |ledger| {
            ledger.scratch.insert("handover".to_owned());
        },
        |ledger| {
            ledger.readme_alone.insert("tern".to_owned());
        },
        |ledger| ledger.above = true,
        |ledger| ledger.aside = true,
        |ledger| ledger.waits_for = Some("tern".to_owned()),
        |ledger| ledger.ended_by = Some("wren".to_owned()),
    ];
    let mut whole = second;
    for (n, part) in parts.into_iter().enumerate() {
        part(&mut whole);
        kept(&ledgers, |ledger| *ledger = whole.clone());
        assert_eq!(
            on_disk(dir.path(), QUEST),
            whole,
            "the part that is no map, {n} of the seven, holds what its keep left in it"
        );
    }
}

#[test]
fn a_machine_first_named_stands_in_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let by = |machine: &str| Entry {
        version: Version::default().changed_on(machine),
        ..holding("one")
    };
    kept(&ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), by("skiff"));
        let bundle = "scratch/handover/a.bundle".to_owned();
        ledger.files.insert(bundle, by("skiff"));
    });
    kept_notes(&ledgers, "two");
    // A program that reads the whole alone tells the machines that
    // hold a quest's scratch by who changed a file of it, and those
    // that hold some of a quest by who is said to.
    kept(&ledgers, |ledger| {
        let bundle = "scratch/handover/b.bundle".to_owned();
        ledger.files.insert(bundle, by("tern"));
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains(r#""tern""#),
        "the whole names a machine that first changed a file of the scratch: {whole}"
    );
    kept(&ledgers, |ledger| {
        let held = BTreeMap::from([(NOTES.to_owned(), by("skiff").state())]);
        ledger.theirs.insert("wren".to_owned(), held);
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains(r#""wren""#),
        "the whole names a machine first said to hold some of the quest: {whole}"
    );
}
