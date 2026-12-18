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

use super::super::runs_beside::{GOES_ON, heard, refused, says_beside, taken};
use super::super::runs_dialled::{WORKER, a_machine_that_dialled, asked_from, saying_asked_on};
use super::*;

/// The act these cases ask.
pub(super) const ACT: &str = "says-so";

/// The address of the session that asks it, as its worker's node
/// proved it.
pub(super) const ASKER: &str = "4UHC5Q";

/// A strictly fenced agent, as skiff's end of a link says asks all a
/// worker it dialled asks.
const STRICT: By = By::Agent(crate::declared::Kind::Strict);

/// The act [`ACT`] on the machine `on` as skiff's link's end hands
/// on one that `machine` asked for the session at [`ASKER`].
pub(super) fn act_from(machine: &str, on: &str) -> Run {
    let mut run = act_as_a_run(ACT, on);
    run.by = Some(STRICT);
    run.from = Some(machine.to_owned());
    run.act = Some(Box::new(crate::wire::Acting {
        name: ACT.to_owned(),
        asker: Some(ASKER.to_owned()),
        with: None,
    }));
    run
}

/// The lines of skiff's record of runs that say an act began: none
/// where it keeps no record yet.
pub(super) fn acts_begun(link: &Shared<Memory>) -> Vec<Value> {
    let kept = fs::read_to_string(&link.runs.journal).unwrap_or_default();
    let lines = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    lines.filter(|line| line["act"].is_string()).collect()
}

/// Has skiff declare [`ACT`] as words that say skiff ran.
pub(super) fn declares_the_act(link: &Shared<Memory>) {
    let said = fs::read(&link.declared).expect("skiff declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["acts"] = json!({ACT: {"runs": [stored("printf"), "skiff ran"]}});
    fs::write(&link.declared, said.to_string()).expect("its acts are declared");
}

// A worker's act that names the machine that dialled it runs there,
// as that machine declares it, and no other machine is asked.
#[tokio::test]
async fn a_dialled_workers_act_naming_the_machine_that_dialled_it_runs_what_that_declares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_the_act(&link);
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

// The person's words, 11 December 2026, above: the act was declared
// by a machine the cell's worker had no link to. Its one link is to
// the machine that dialled it, so that machine hands the act on to
// the one machine it names, as its name, its machine and the address
// the worker's node proved, a strictly fenced agent's whatever the
// ask said of who asks, and keeps it from the worker. It says which
// worker it hands the act on for, since the machine named hears it
// over this machine's link and would keep it as this machine's.
#[tokio::test]
async fn a_dialled_workers_act_naming_another_machine_is_handed_on_to_it_strictly_fenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let wren = link.asks.running_as("wren", vec![Ran::Exited(0)]);
    let mut asked = act_from(WORKER, "wren");
    asked.by = None;
    asked.asked_by = Some(By::Person);
    asked.quest = Some("QEST-20261115-HARBOR".to_owned());
    let (on, mut says) = (link.run(asked).await).expect("skiff hands it on to wren");
    assert_eq!(on, "wren", "it runs on the machine it names");
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Exited(0)),
        "what wren says of it comes back"
    );
    let crossed = wren.lock().expect("what wren was asked");
    let [(crossed, _)] = crossed.as_slice() else {
        panic!("wren is asked one run: {}", crossed.len());
    };
    let mut only = act_as_a_run(ACT, "wren");
    only.by = Some(STRICT);
    only.act = Some(Box::new(crate::wire::Acting {
        name: ACT.to_owned(),
        asker: Some(ASKER.to_owned()),
        with: None,
    }));
    let mut only = serde_json::to_value(only).expect("a run writes");
    only["asked_on"] = json!(WORKER);
    assert_eq!(
        serde_json::to_value(crossed).expect("a run writes"),
        only,
        "what crosses is the act's name and machine, as a strictly fenced agent's, with \
         the address its worker's node proved and the worker it was asked on: no quest \
         and no system"
    );
    let kept = acts_begun(&link);
    let [began] = kept.as_slice() else {
        panic!("the record of runs keeps the one act: {kept:?}");
    };
    assert_eq!(
        (&began["from"], &began["on"], &began["act"], &began["asker"]),
        (&json!(WORKER), &json!("wren"), &json!(ACT), &json!(ASKER)),
        "kept from the worker, on the machine named, by its name and who asked: {began}"
    );
    assert_eq!(
        began["by"],
        serde_json::to_value(STRICT).expect("a fence writes"),
        "as a strictly fenced agent's: {began}"
    );
    let run = began["run"].as_str().expect("its id");
    assert!(run.starts_with("skiff."), "under an id of skiff's: {run}");
}

/// How many runs skiff says go for [`WORKER`].
fn going(link: &Shared<Memory>) -> Value {
    says_beside(link)["going"][WORKER].clone()
}

// KP0L6A's yes (000a54c7), 16 December 2026, on a worker's runs:
// four at once for one machine it made and eight for all. An act
// handed on for a worker is one of them from before its machine
// answers until it says how it ended, so a worker fills no more of
// the machine that dialled it by acts than by runs.
#[tokio::test]
async fn a_dialled_workers_act_handed_on_counts_among_its_runs_until_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let wren = link.asks.running_as("wren", Vec::new());
    let (_, mut says) = (link.run(act_from(WORKER, "wren")).await).expect("skiff hands it on");
    assert_eq!(going(&link), json!(1), "it is one run going for the worker");
    let mut runs = Vec::new();
    for _ in 0..3 {
        runs.push(taken(&link, asked_from(WORKER, GOES_ON)).await);
    }
    let fifth = refused(&link, act_from(WORKER, "wren")).await;
    assert_eq!(
        fifth,
        "a run \"osprey\" asked of skiff, which dialled it, isn't taken: skiff runs 4 for it \
         already, the most it runs at once for one machine it dialled: ask it again once one \
         of them ends",
        "an act past the four is refused as a run is"
    );
    let ends = {
        let asked = wren.lock().expect("what wren was asked");
        let [(_, ends)] = asked.as_slice() else {
            panic!("wren is asked the one act: {}", asked.len());
        };
        ends.clone()
    };
    (ends.send(Ran::Exited(0)).await).expect("wren says how it ended");
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Exited(0)),
        "how it ended comes back"
    );
    let freed = async {
        while going(&link) != json!(3) {
            tokio::task::yield_now().await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, freed).await.is_ok(),
        "once it ended it counts no more: {}",
        says_beside(&link)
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

// The machine an act runs on keeps where the machine that handed it
// on says it was asked, beside the machine its link proved: 16
// December 2026, the act a worker's session asked through the
// machine that made its worker was kept on the machine that ran it
// as that machine's alone.
#[tokio::test]
async fn an_act_from_another_machine_is_kept_with_where_that_machine_says_it_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_the_act(&link);
    let asked = saying_asked_on(&act_from("kestrel", "skiff"), WORKER);
    let (_, said) = (link.run(asked).await).expect("skiff runs it");
    assert_eq!(heard(said).await.1, Ran::Exited(0), "and it ends");
    let kept = acts_begun(&link);
    let [began] = kept.as_slice() else {
        panic!("the record of runs keeps the one act: {kept:?}");
    };
    assert_eq!(
        (&began["from"], &began["asked_on"], &began["asker"]),
        (&json!("kestrel"), &json!(WORKER), &json!(ASKER)),
        "from the machine its link proved, asked on the one that machine says: {began}"
    );
}
