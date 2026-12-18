//! The cores a run says it needs and the taints it tolerates, asked
//! through a worker socket beside the machine it names: said on
//! with the run, its cores for the launcher it goes through there
//! and its taints in its work, by each road a session's run goes,
//! and refused where the ask is no run's.
//!
//! A session on a worker machine could say neither. So a one-line
//! read was counted at the machine it ran on as the eight cores its
//! launcher takes a run for that says none, and waited behind
//! builds; and a machine that takes only work tolerating its taint
//! took none of a session's.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;

/// A run of `true` on `machine` that says it needs four cores and
/// tolerates the taint `stepping`, as the worker socket reads one.
fn saying_cores(machine: &str) -> Value {
    json!({"on": machine, "command": ["true"], "cores": 4, "tolerates": ["stepping"]})
}

/// What `run` says of how it is counted as it is asked of a machine:
/// the cores it says beside its work, as the link writes them, what
/// it needs of a machine and what it tolerates.
fn counted_as(run: &Run) -> (Value, Vec<Need>, Vec<String>) {
    let said = serde_json::to_value(run).expect("a run as a link writes it");
    let (needs, tolerates) = (run.work.needs.clone(), run.work.tolerates.clone());
    (said["cores"].clone(), needs, tolerates)
}

/// What a run [`saying_cores`] is counted as on `machine`
/// ([`counted_as`]): four cores, needing that machine alone, since
/// its door and not this node weighs its cores, and tolerating what
/// it said.
fn its_count(machine: &str) -> (Value, Vec<Need>, Vec<String>) {
    let needs = vec![Need::Machine(machine.to_owned())];
    (json!(4), needs, vec!["stepping".to_owned()])
}

// Asked of a worker machine beside this one, the run goes on saying
// the cores it said, for that machine's launcher to count it by,
// and tolerating what it said. It needs that machine alone: this
// node holds no fresh word of another's queue to weigh its cores by.
#[tokio::test]
async fn a_session_says_the_cores_its_run_needs_and_what_it_tolerates() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_to_work(dir.path());
    let tern = skiff.asks.running_as("tern", vec![Ran::Exited(0)]);
    let mut asking = asks(&skiff, saying_cores("tern"));
    let (runs, ends) = (asking.next().await, asking.next().await);
    assert_eq!(
        (runs, ends),
        (
            Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
            Some(json!({"Exited": 0}))
        ),
        "where it runs, then how it ended, as the node's own socket answers a run"
    );
    let asked = asked_of(&tern);
    let [run] = asked.as_slice() else {
        panic!("tern is asked one run: {asked:?}");
    };
    assert_eq!(
        counted_as(run),
        its_count("tern"),
        "saying four cores, needing tern, and tolerating what it said"
    );
    // One that says neither is asked as before.
    let mut asking = asks(&skiff, on("tern"));
    assert!(
        asking
            .next()
            .await
            .is_some_and(|said| said["Ok"].is_object()),
        "a run that says neither is taken as one was before"
    );
    let asked = asked_of(&tern);
    let plain = asked.last().expect("a second run");
    assert_eq!(
        counted_as(plain),
        (
            Value::Null,
            vec![Need::Machine("tern".to_owned())],
            Vec::new()
        ),
        "a run that says no cores names none, and tolerates nothing"
    );
}

// Asked through the machine that made this one, which places it,
// the run says the same of the machine it names.
#[tokio::test]
async fn a_run_asked_through_the_machine_that_made_this_one_says_them_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    let mut asking = asks(&skiff, saying_cores("gull"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "gull"}}})),
        "the machine it is asked to run on"
    );
    let asked = asked_of(&kestrel);
    let [run] = asked.as_slice() else {
        panic!("kestrel is asked one run: {asked:?}");
    };
    assert_eq!(
        counted_as(run),
        its_count("gull"),
        "saying four cores, needing gull, and tolerating what it said"
    );
}

// An act runs the words its machine declares and an ask of a run
// laid before starts nothing, so neither says cores or a taint:
// said with either, nothing is asked, and neither is dropped.
#[tokio::test]
async fn cores_and_taints_are_a_runs_to_say_and_no_acts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_to_work(dir.path());
    let tern = skiff.asks.running_as("tern", Vec::new());
    let no_runs = "only a run says the cores it needs or what it tolerates, and this ask \
                   names an act or a run laid before, so nothing is asked: ask it without them";
    for said in [json!({"cores": 4}), json!({"tolerates": ["stepping"]})] {
        let mut act = json!({"on": "tern", "act": "wake-watcher"});
        let mut of_laid = json!({"on": "tern", "ran": {"name": "tern:qwertyuiopasdfgh"}});
        for (key, value) in said.as_object().expect("an object") {
            act[key] = value.clone();
            of_laid[key] = value.clone();
        }
        for ask in [act, of_laid] {
            assert_eq!(refused(&skiff, ask.clone()).await, no_runs, "{ask}");
        }
    }
    assert!(asked_of(&tern).is_empty(), "tern is asked nothing");
    let none: Result<Running, _> = serde_json::from_value(json!({
        "on": "tern", "command": ["true"], "cores": 0
    }));
    assert!(none.is_err(), "no cores at all is no number of them");
}
