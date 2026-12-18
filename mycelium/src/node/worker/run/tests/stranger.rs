//! A stranger's run a worker machine's session asks through its
//! worker socket: the session's own mark that the code it runs is
//! not the person's, which the machine asked runs only through the
//! words it declares for one.
//!
//! WCJQSG's outcome names "a run its asker marks another person's":
//! a session that builds a stranger's change knows what it runs,
//! and without the mark its run got the person's own grants.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;
use crate::run::stranger;

/// A stranger's run of `true` on `machine`, as the worker socket
/// reads one.
fn strangers(machine: &str) -> Value {
    json!({"on": machine, "command": ["true"], "stranger": true})
}

/// Has `skiff` keep `machine` as saying words for a stranger's run.
fn says_it_runs_one(skiff: &Shared<Memory>, machine: &str) {
    let kept = skiff
        .store
        .machines()
        .into_iter()
        .find(|one| one.name == machine);
    let mut said = serde_json::to_value(kept.expect("skiff keeps it")).expect("it writes");
    said["declared"]["fence"]["strict"]["runs_stranger"] = json!(["/nix/store/0-run", "--"]);
    let says = serde_json::from_value(said).expect("it reads back");
    skiff
        .store
        .put_machine(&says)
        .expect("what it said is kept");
}

// A session marks its run a stranger's, and the machine beside is
// asked it so, only where that machine says the words for one: a
// node there from before the word would run it as the person's own.
#[tokio::test]
async fn a_session_asks_a_strangers_run_only_of_a_machine_that_says_it_runs_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_to_work(dir.path());
    let tern = skiff.asks.running_as("tern", vec![Ran::Exited(0)]);
    assert_eq!(
        refused(&skiff, strangers("tern")).await,
        stranger::says_none("tern"),
        "tern says no words for one"
    );
    assert!(asked_of(&tern).is_empty(), "and is asked nothing");
    says_it_runs_one(&skiff, "tern");
    let mut asking = asks(&skiff, strangers("tern"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "where it runs, as the node's own socket answers a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    let asked = asked_of(&tern);
    let [run] = asked.as_slice() else {
        panic!("tern is asked one run: {asked:?}");
    };
    let said = serde_json::to_value(run).expect("a run writes");
    assert_eq!(
        (&said["stranger"], &said["command"]),
        (&json!(true), &json!(["true"])),
        "the command as it was asked, said a stranger's: {said}"
    );
}

// Through the machine that made this one a run reaches a machine
// this node keeps no record of, so it is that machine's own words
// this node reads: one from before the word would hand the run on
// as the person's own.
#[tokio::test]
async fn a_strangers_run_goes_through_the_machine_that_made_this_one_only_where_it_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    assert_eq!(
        refused(&skiff, strangers("gull")).await,
        stranger::says_none("kestrel"),
        "the machine that made skiff says no words for one"
    );
    assert!(asked_of(&kestrel).is_empty(), "and is asked nothing");
    says_it_runs_one(&skiff, "kestrel");
    let mut asking = asks(&skiff, strangers("gull"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "gull"}}})),
        "the machine it is asked to run on"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    let asked = asked_of(&kestrel);
    let [run] = asked.as_slice() else {
        panic!("kestrel is asked one run: {asked:?}");
    };
    let said = serde_json::to_value(run).expect("a run writes");
    assert_eq!(said["stranger"], json!(true), "said a stranger's: {said}");
}

// A stranger's run a session asks is cut each time the session's
// own node starts again, so a long one never ended. One laid is
// held by the machine that runs it. The session says it under a
// key of its own, which a node from before this refuses unread,
// and the machine beside is asked it under that key, only where it
// says the words for a stranger's run.
#[tokio::test]
async fn a_session_lays_a_strangers_run_under_a_key_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_to_work(dir.path());
    let tern = skiff.asks.running_as("tern", vec![Ran::Exited(0)]);
    let lays = json!({"on": "tern", "laid_stranger": {"command": ["true"], "life": 900}});
    let read = serde_json::from_value::<Running>(lays.clone());
    assert!(
        read.is_ok(),
        "the worker socket reads a stranger's laying: {:?}",
        read.err().map(|error| error.to_string())
    );
    assert_eq!(
        refused(&skiff, lays.clone()).await,
        stranger::says_none("tern"),
        "tern says no words for one"
    );
    assert!(asked_of(&tern).is_empty(), "and is asked nothing");
    says_it_runs_one(&skiff, "tern");
    let mut asking = asks(&skiff, lays.clone());
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "where it is laid, as the node's own socket answers a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    let asked = asked_of(&tern);
    let [run] = asked.as_slice() else {
        panic!("tern is asked one run: {asked:?}");
    };
    let said = serde_json::to_value(run).expect("a run writes");
    assert_eq!(
        (&said["stranger"], said.get("laid"), &said["command"]),
        (&json!(true), None, &json!([])),
        "a stranger's, under no key a node from before this lays by: {said}"
    );
    assert_eq!(
        said["laid_stranger"], lays["laid_stranger"],
        "its laying as it was asked, under its own key: {said}"
    );
    let mut both = lays;
    both["laid"] = both["laid_stranger"].clone();
    let why = refused(&skiff, both).await;
    assert_eq!(
        why,
        "a run lays one command, under `laid` or under `laid_stranger`, and this ask says \
         both, so nothing is asked: ask again with one of them alone",
        "one that says both is refused, in words that end on a way"
    );
    let null = json!({"on": "tern", "laid_stranger": null, "command": ["true"]});
    assert!(
        serde_json::from_value::<Running>(null).is_err(),
        "its key said as no laying is no ask, and never one that lays nothing"
    );
    assert_eq!(asked_of(&tern).len(), 1, "with nothing more asked");
}

// An act runs its machine's own words, so it is no stranger's code,
// and one marked so is refused before any machine is asked.
#[tokio::test]
async fn a_session_marks_no_act_a_strangers_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_to_work(dir.path());
    let tern = skiff.asks.running_as("tern", Vec::new());
    let asked = json!({"on": "tern", "act": "wake-watcher", "stranger": true});
    assert_eq!(refused(&skiff, asked).await, stranger::no_act("tern"));
    assert!(asked_of(&tern).is_empty(), "and tern is asked nothing");
}
