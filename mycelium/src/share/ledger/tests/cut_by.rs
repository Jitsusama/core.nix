//! Which file a worker holds cut to nothing, as a ledger keeps it
//! from what the worker says it holds.

use serde_json::Value;

use super::*;
use crate::share::tree::content;

const NOTES: &str = "record/attachments/notes.md";
const TEXT: &str = "the last run's output\n";

/// What an end holding `text` as a file says of it.
fn holding(text: &str) -> State {
    State {
        hash: Some(content(text.as_bytes()).hash),
        version: Version::default(),
    }
}

/// A ledger whose machine holds [`NOTES`] with [`TEXT`].
fn ledger_holding_notes() -> Ledger {
    let mut ledger = Ledger::default();
    let entry = Entry {
        hash: holding(TEXT).hash,
        ..Entry::default()
    };
    ledger.files.insert(NOTES.to_owned(), entry);
    ledger
}

/// Has tern say it holds [`NOTES`] with `text`, answering whether
/// that changed what the ledger keeps of it.
fn says(ledger: &mut Ledger, text: &str) -> bool {
    ledger.read_by("tern", BTreeMap::from([(NOTES.to_owned(), holding(text))]))
}

/// What `ledger` keeps as cut by tern, as it is written: null where
/// it keeps nothing.
fn cut_by_tern(ledger: &Ledger) -> Value {
    let written = serde_json::to_value(ledger).expect("a ledger is written as JSON");
    written["cut_by"]["tern"].clone()
}

// A worker that says a file empty without having held this machine's
// copy cut it from nothing of this machine's: what it writes there
// next isn't built on that copy, so nothing is kept as cut.
#[test]
fn a_file_said_empty_by_a_worker_that_never_held_this_copy_is_kept_as_cut_by_nobody() {
    let mut ledger = ledger_holding_notes();
    says(&mut ledger, "");
    assert_eq!(
        cut_by_tern(&ledger),
        Value::Null,
        "wanted nothing kept as cut where tern never said it held this machine's copy"
    );
    says(&mut ledger, TEXT);
    let newer = Entry {
        hash: holding("what this machine wrote since\n").hash,
        ..Entry::default()
    };
    ledger.files.insert(NOTES.to_owned(), newer);
    says(&mut ledger, "");
    assert_eq!(
        cut_by_tern(&ledger),
        Value::Null,
        "wanted nothing kept as cut where this machine's copy changed since tern held it"
    );
}

// A ledger that keeps nothing as cut names no such key where it is
// written, and one that names none is read whole: a ledger written
// before any was kept so reads as ever.
#[test]
fn a_ledger_that_keeps_nothing_as_cut_is_written_without_the_key_and_read_as_it_was() {
    let ledger = ledger_holding_notes();
    let written = serde_json::to_value(&ledger).expect("a ledger is written as JSON");
    assert_eq!(
        written.get("cut_by"),
        None,
        "wanted no key written by a ledger that keeps nothing as cut"
    );
    let read = serde_json::from_value::<Ledger>(written);
    assert_eq!(
        read.ok().as_ref(),
        Some(&ledger),
        "wanted a ledger that names no such key read as it was written"
    );
}

/// What the ledger keeps as cut where tern cut [`NOTES`] from the
/// copy with [`TEXT`].
fn cut_from_text() -> Value {
    serde_json::json!({ NOTES: holding(TEXT).hash })
}

/// A ledger whose machine holds [`NOTES`] with [`TEXT`], which tern
/// said it held and then said it holds empty.
fn ledger_with_notes_cut() -> Ledger {
    let mut ledger = ledger_holding_notes();
    says(&mut ledger, TEXT);
    says(&mut ledger, "");
    assert_eq!(
        cut_by_tern(&ledger),
        cut_from_text(),
        "wanted the file kept as cut by tern, from the copy tern held"
    );
    ledger
}

// What a worker writes next into a file it cut to nothing is taken
// as built on the copy it held before, so the ledger keeps which
// copy that was for as long as the worker holds the file so.
#[test]
fn a_file_a_worker_says_empty_after_holding_this_copy_is_kept_as_cut_from_it() {
    let ledger = ledger_with_notes_cut();
    assert_eq!(
        ledger.built_on("tern", NOTES),
        holding(TEXT).hash.as_deref(),
        "wanted tern's next write still read as built on the copy it held"
    );
}

// Kept only while the worker holds the file so: gone as it says the
// file under any other hash, this machine's or one of its own, and
// with the worker once it is let go.
#[test]
fn a_file_kept_as_cut_is_kept_so_no_longer_once_its_worker_says_another_hash_or_is_let_go() {
    for text in [TEXT, "what tern wrote next\n"] {
        let mut ledger = ledger_with_notes_cut();
        says(&mut ledger, text);
        assert_eq!(
            cut_by_tern(&ledger),
            Value::Null,
            "wanted nothing kept as cut once tern says it holds {text:?}"
        );
    }
    let mut ledger = ledger_with_notes_cut();
    assert!(
        ledger.let_go(&BTreeSet::from(["tern".to_owned()])),
        "wanted tern, named, let go"
    );
    assert_eq!(
        cut_by_tern(&ledger),
        Value::Null,
        "wanted nothing kept as cut by a worker let go"
    );
}

// The ledger is written only where a word changed what it keeps, so
// a word that changes what is kept as cut and nothing else answers
// that it did.
#[test]
fn a_word_that_changes_only_what_is_kept_as_cut_answers_that_the_ledger_changed() {
    let mut ledger = ledger_holding_notes();
    says(&mut ledger, TEXT);
    says(&mut ledger, "what tern wrote next\n");
    assert!(
        says(&mut ledger, ""),
        "wanted the word that tern holds the file empty to answer that it changed the ledger"
    );
    assert_eq!(
        cut_by_tern(&ledger),
        cut_from_text(),
        "wanted the file kept as cut from the copy tern last held of this machine's"
    );
}
