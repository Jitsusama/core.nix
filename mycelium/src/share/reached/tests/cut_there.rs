//! A wait for a quest to reach a worker that holds a file of its
//! record cut to nothing.

use serde_json::{Value, json};

use super::*;
use crate::share::tree::content;

/// A file of the quest's record, by its key.
const NOTES: &str = "record/attachments/notes.md";

/// Kestrel sharing the quest with [`NOTES`], which `worker` said it
/// held as kestrel does and then said it holds empty.
fn kestrel_with_notes_cut(dir: &std::path::Path, worker: &str) -> Places {
    let places = places(dir);
    put(places.record(QUEST).join("README.md"), "# Shared\n");
    put(
        places.record(QUEST).join("attachments/notes.md"),
        "the last run's output\n",
    );
    places.offer(QUEST, &[]).expect("shared");
    heard_cutting(&places, worker, &[NOTES]);
    places
}

/// Enters in the ledger of the quest kestrel shares each file it
/// holds, as its link's look would, then that `worker` said it held
/// each as kestrel does, then that it said it holds each of
/// `emptied` empty.
fn heard_cutting(places: &Places, worker: &str, emptied: &[&str]) {
    let cut = State {
        hash: Some(content(b"").hash),
        ..State::default()
    };
    let emptied = emptied.iter().map(|key| ((*key).to_owned(), cut.clone()));
    let mut held = places.ledgers().hold(QUEST).expect("held");
    let shared = places.quest(QUEST, &held.ledger);
    held.ledger.scan(&shared, "kestrel").expect("looked");
    let here = held.ledger.files.iter();
    let here = here.map(|(key, entry)| (key.clone(), entry.state()));
    let here: BTreeMap<String, State> = here.collect();
    assert!(
        held.ledger.read_by(worker, here),
        "wanted {worker} heard holding each file as kestrel does"
    );
    assert!(
        held.ledger.read_by(worker, emptied.collect()),
        "wanted {worker} heard holding each of those files empty"
    );
    held.keep().expect("kept");
}

/// What a wait of ten seconds for the quest to reach skiff, a
/// worker, answers, as the line it prints.
fn waited_for_skiff(places: &Places) -> Value {
    let mut clock = clock(true);
    clock.worker = true;
    let within = Duration::from_secs(10);
    let reached = reach(places, QUEST, ("kestrel", "skiff"), within, &mut clock);
    serde_json::to_value(reached.expect("waited")).expect("a wait's answer is written as JSON")
}

// A worker that cut its copy from one this machine has changed since
// holds nothing of what this machine holds now: what it writes there
// goes beside, so the file is lacked as any file behind is.
#[test]
fn a_file_cut_from_a_copy_this_machine_changed_since_is_lacked_and_the_wait_ends_behind() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_notes_cut(dir.path(), "skiff");
    put(
        places.record(QUEST).join("attachments/notes.md"),
        "what kestrel wrote since\n",
    );
    let reached = waited_for_skiff(&places);
    assert_eq!(
        (
            &reached["reason"],
            &reached["lacking"],
            reached.get("cut_there"),
            reached.get("cut_there_in_all")
        ),
        (&json!("behind"), &json!([NOTES]), None, None),
        "wanted the wait ended behind, lacking the file and naming none as cut: {reached}"
    );
}

// What another worker holds cut says nothing of this one: a file
// this worker never held is lacked, whoever else emptied a copy.
#[test]
fn a_file_another_worker_holds_cut_is_lacked_by_a_worker_that_never_held_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_notes_cut(dir.path(), "wren");
    {
        let mut held = places.ledgers().hold(QUEST).expect("held");
        assert!(
            held.ledger.read_by("skiff", BTreeMap::new()),
            "wanted skiff heard holding none of the quest's files"
        );
        held.keep().expect("kept");
    }
    let reached = waited_for_skiff(&places);
    assert_eq!(
        (
            &reached["reason"],
            &reached["lacking"],
            reached.get("cut_there")
        ),
        (&json!("behind"), &json!(["record/README.md", NOTES]), None),
        "wanted the wait ended behind, lacking both files and naming none as cut: {reached}"
    );
}

// The worker's own writer emptied the file, and what it writes there
// next is taken, so the worker lacks nothing a wait could bring it:
// the file counts as held, and the answer names it.
#[test]
fn a_wait_for_a_worker_holding_a_file_cut_from_this_copy_ends_held_and_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_notes_cut(dir.path(), "skiff");
    let reached = waited_for_skiff(&places);
    assert_eq!(
        (
            &reached["held"],
            reached.get("lacking"),
            &reached["files"],
            &reached["holding"]
        ),
        (&json!(true), None, &json!(2), &json!(2)),
        "wanted the wait ended held, lacking none and holding both files: {reached}"
    );
    assert_eq!(
        (&reached["cut_there"], &reached["cut_there_in_all"]),
        (&json!([NOTES]), &json!(1)),
        "wanted the file named as cut there, and counted: {reached}"
    );
}

// The answer is one line, so it names twenty at the most and says
// how many there are.
#[test]
fn a_wait_names_twenty_of_the_files_cut_there_and_says_how_many_there_are() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = places(dir.path());
    put(places.record(QUEST).join("README.md"), "# Shared\n");
    let keys: Vec<String> = (10..31)
        .map(|nth| format!("record/attachments/{nth}.md"))
        .collect();
    for key in &keys {
        let path = key.strip_prefix("record/").expect("a key of the record");
        put(places.record(QUEST).join(path), "the last run's output\n");
    }
    places.offer(QUEST, &[]).expect("shared");
    let emptied: Vec<&str> = keys.iter().map(String::as_str).collect();
    heard_cutting(&places, "skiff", &emptied);
    let reached = waited_for_skiff(&places);
    let [first @ .., _] = keys.as_slice() else {
        panic!("wanted the twenty-one keys the case made");
    };
    assert_eq!(
        (
            &reached["held"],
            &reached["cut_there"],
            &reached["cut_there_in_all"]
        ),
        (&json!(true), &json!(first), &json!(21)),
        "wanted the wait held, the first twenty named and all twenty-one counted: {reached}"
    );
}
