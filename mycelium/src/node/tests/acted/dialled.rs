//! An act a worker this node dialled asks of it: run here as this
//! machine declares it where it names this machine, and handed on
//! to the one other machine it names, counted among that worker's
//! runs; and an act from any other machine, which runs here or
//! nowhere.
//!
//! The person's words, 11 December 2026: "we need to support running
//! commands across machines connected to the mycelium. not being
//! able to keeps important shit from happening. just had to manually
//! run a command on my macbook as root to unblock a cell from being
//! able to use it". The cell stood on a worker machine, whose one
//! link is to the machine that made it, and the act that would have
//! unblocked it is declared by a third.

use super::super::runs_beside::{heard, refused};
use super::super::runs_dialled::{WORKER, a_machine_that_dialled};
use super::*;

/// The act these cases ask.
const ACT: &str = "says-so";

/// The address of the session that asks it, as its worker's node
/// proved it.
const ASKER: &str = "4UHC5Q";

/// A strictly fenced agent, as skiff's end of a link says asks all a
/// worker it dialled asks.
const STRICT: By = By::Agent(crate::declared::Kind::Strict);

/// The act [`ACT`] on the machine `on` as skiff's link's end hands
/// on one that `machine` asked for the session at [`ASKER`].
fn act_from(machine: &str, on: &str) -> Run {
    let mut run = act_as_a_run(ACT, on);
    run.by = Some(STRICT);
    run.from = Some(machine.to_owned());
    run.act = Some(Box::new(crate::wire::Acting {
        name: ACT.to_owned(),
        asker: Some(ASKER.to_owned()),
    }));
    run
}

/// The lines of skiff's record of runs that say an act began: none
/// where it keeps no record yet.
fn acts_begun(link: &Shared<Memory>) -> Vec<Value> {
    let kept = fs::read_to_string(&link.runs.journal).unwrap_or_default();
    let lines = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    lines.filter(|line| line["act"].is_string()).collect()
}

// A worker's act that names the machine that dialled it runs there,
// as that machine declares it, and no other machine is asked.
#[tokio::test]
async fn a_dialled_workers_act_naming_the_machine_that_dialled_it_runs_what_that_declares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let said = fs::read(&link.declared).expect("skiff declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["acts"] = json!({ACT: {"runs": [stored("printf"), "skiff ran"]}});
    fs::write(&link.declared, said.to_string()).expect("its acts are declared");
    let wren = link.asks.running_as("wren", Vec::new());
    let (on, said) = (link.run(act_from(WORKER, "skiff")).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "skiff ran", Ran::Exited(0)),
        "it runs on skiff the words skiff declares"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "and no other machine is asked"
    );
    let kept = acts_begun(&link);
    let [began] = kept.as_slice() else {
        panic!("the record of runs keeps the one act: {kept:?}");
    };
    assert_eq!(
        (&began["from"], &began["on"], &began["act"], &began["asker"]),
        (&json!(WORKER), &json!("skiff"), &json!(ACT), &json!(ASKER)),
        "kept by its name, from the worker, with the address that asked: {began}"
    );
}

// Only a worker this machine dialled has an act of its handed on:
// one that came over any other link runs on this machine, where its
// link's end pinned it, whatever machine it names, so no machine
// reaches a third through this one by an act.
#[tokio::test]
async fn an_act_from_a_machine_this_one_did_not_dial_is_handed_on_to_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let wren = link.asks.running_as("wren", Vec::new());
    let unrun = refused(&link, act_from("kestrel", "wren")).await;
    assert!(
        unrun.starts_with("skiff declares no acts, so none named says-so"),
        "it is judged as skiff's own to run, which declares none: {unrun}"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "and the machine it names is asked nothing"
    );
    assert!(acts_begun(&link).is_empty(), "nor is anything kept as run");
}
