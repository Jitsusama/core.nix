//! A run at a commit a worker machine's session asks through its
//! worker socket: asked of the machine it names by the roads any
//! run of a session's goes, as the run the node's own socket takes,
//! and what is refused before any machine is asked.
//!
//! The person's words: "cloud machines and non
//! cloud machines need to be treated the same". A session on the
//! laptop asked another machine to lay a pushed commit and run a
//! command there, and a session on a worker machine, where nearly
//! every session works, could not: its worker socket took a machine
//! and a command, or an act, and no more.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;
use crate::run::at_commit::{Commit, unshaped};

/// A commit's id, whole.
const ID: &str = "0123456789abcdef0123456789abcdef01234567";

/// A run of `make check` on `machine` at the commit [`ID`] of the
/// repository it declares as `nest`, as the worker socket reads one.
fn at_commit(machine: &str) -> Value {
    json!({
        "on": machine,
        "commit": {"repository": "nest", "id": ID},
        "command": ["make", "check"],
    })
}

/// The one run `runs` holds, which is asked as the node's own socket
/// takes a run at a commit: its command beside its commit and none
/// of its own, in no folder, for the quest its session's presence
/// says, as a strictly fenced agent's.
fn the_one_asked(runs: &Mutex<Vec<(Run, mpsc::Sender<Ran>)>>) -> Run {
    let asked = asked_of(runs);
    let [run] = asked.as_slice() else {
        panic!("one run is asked: {asked:?}");
    };
    let commit = Commit {
        repository: "nest".to_owned(),
        id: ID.to_owned(),
        command: vec!["make".to_owned(), "check".to_owned()],
    };
    assert_eq!(
        (run.commit.as_deref(), &run.command, run.folder.as_ref()),
        (Some(&commit), &Vec::new(), None),
        "its command beside its commit, none of its own, and no folder: {run:?}"
    );
    assert_eq!(
        (run.quest.as_deref(), run.by, run.asked_by),
        (Some(QUEST), Some(By::Agent(Kind::Strict)), None),
        "for its session's quest, as a strictly fenced agent's: {run:?}"
    );
    run.clone()
}

/// The line of `machine`'s record of runs that says a run began.
fn begun(machine: &Shared<Memory>) -> Value {
    let kept = fs::read_to_string(&machine.runs.journal).expect("the record of runs");
    let mut lines = kept
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok());
    lines
        .find(|line: &Value| line["command"].is_array())
        .expect("the record of runs keeps it")
}

// A worker machine beside this one took a session's run and no run
// at a commit. It is asked one as any machine is: the commit, and
// the command beside it, so a node there from before the word runs
// nothing.
#[tokio::test]
async fn a_session_asks_a_run_at_a_commit_of_a_worker_machine_beside_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_to_work(dir.path());
    let tern = skiff.asks.running_as("tern", vec![Ran::Exited(0)]);
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    let mut asking = asks(&skiff, at_commit("tern"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "where it runs, as the node's own socket answers a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asking.next().await, None, "the connection ends with it");
    let run = the_one_asked(&tern);
    assert_eq!(
        run.work.needs,
        [Need::Machine("tern".to_owned())],
        "needing tern and nothing else of a machine"
    );
    assert!(
        asked_of(&kestrel).is_empty(),
        "the machine that made skiff is asked nothing"
    );
    let begun = begun(&skiff);
    assert_eq!(
        (&begun["commit"], &begun["command"], &begun["on"]),
        (
            &json!({"repository": "nest", "id": ID}),
            &json!(["make", "check"]),
            &json!("tern")
        ),
        "kept with the commit it runs at and the command it runs there: {begun}"
    );
}

// The machine that made this one, and through it a machine no link
// here reaches, are asked a run at a commit as they are asked any
// run of a session's: needing the machine named and nothing else.
// The record of runs keeps the commit beside the command.
#[tokio::test]
async fn a_session_asks_a_run_at_a_commit_of_the_machine_that_made_its_own_and_through_it() {
    for (named, through) in [("kestrel", Value::Null), ("gull", json!("kestrel"))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
        let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
        let tern = skiff.asks.running_as("tern", Vec::new());
        let mut asking = asks(&skiff, at_commit(named));
        assert_eq!(
            asking.next().await,
            Some(json!({"Ok": {"Running": {"machine": named}}})),
            "the machine it is asked to run on"
        );
        assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
        let run = the_one_asked(&kestrel);
        assert_eq!(
            run.work.needs,
            [Need::Machine(named.to_owned())],
            "needing {named} and nothing else of a machine"
        );
        assert!(asked_of(&tern).is_empty(), "no machine beside is asked");
        let begun = begun(&skiff);
        assert_eq!(
            (&begun["commit"], &begun["command"]),
            (
                &json!({"repository": "nest", "id": ID}),
                &json!(["make", "check"])
            ),
            "kept with the commit it runs at and the command it runs there: {begun}"
        );
        assert_eq!(
            (&begun["on"], &begun["through"]),
            (&json!(named), &through),
            "and where it was asked to run, through which machine: {begun}"
        );
    }
}

// What a session adds beside the commit names nothing else: an act
// runs at no commit, a commit says its repository and its id and no
// other word, each in the shape a machine lays one by, and a run
// names its command. Each is refused before any machine is asked.
#[tokio::test]
async fn a_run_at_a_commit_no_machine_would_lay_asks_nothing_of_any_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.running_as("tern", Vec::new());
    let commit = json!({"repository": "nest", "id": ID});
    let an_act = json!({"on": "tern", "act": "restarts", "commit": commit});
    let why = refused(&skiff, an_act).await;
    assert!(
        why.starts_with("an act runs the words its machine declares, at no commit"),
        "an act beside a commit is refused as that: {why}"
    );
    for (repository, id) in [
        ("a nest", ID),
        ("../nest", ID),
        ("nest", "0123abc"),
        ("", ID),
    ] {
        let mut asked = at_commit("tern");
        asked["commit"] = json!({"repository": repository, "id": id});
        assert_eq!(
            refused(&skiff, asked).await,
            unshaped("tern"),
            "{repository:?} at {id:?} is no commit a machine lays"
        );
    }
    let mut unnamed = at_commit("tern");
    unnamed["command"] = json!([]);
    assert_eq!(
        refused(&skiff, unnamed).await,
        "nothing to run: name a command"
    );
    for more in ["command", "folder", "source"] {
        let mut asked = at_commit("tern");
        asked["commit"][more] = json!(["true"]);
        assert!(
            serde_json::from_value::<Running>(asked).is_err(),
            "a commit that says {more:?} too is no ask of the worker socket"
        );
    }
    assert!(asked_of(&tern).is_empty(), "tern is asked no run");
    assert!(
        !skiff.runs.journal.exists(),
        "nor placed: the record of runs keeps none"
    );
}
