//! The cores a run says it needs, and the taints it tolerates, as
//! they cross a link: the asking end writes the cores beside the
//! run's work as it drops the need, and the end a worker machine
//! beside asks lets a run that says them and tolerates a taint, and
//! hands it to its node saying both.
//!
//! A run's need for cores is met where it is placed and went no
//! further, so the machine it ran on was never told the number; and
//! this end refused a run that tolerated anything, so a session on a
//! worker machine reached no machine that takes only work tolerating
//! its taint.

use std::num::NonZeroU32;

use serde_json::json;

use super::*;
use crate::placement::{Need, Work};

/// What `run` says of its cores beside its work, as a link writes it.
fn cores_said(run: &Run) -> Value {
    let said = serde_json::to_value(run).expect("a run as a link writes it");
    said["cores"].clone()
}

// The need itself still goes no further than the node that placed
// the run, which a node from before it couldn't read; the number
// goes beside the work, where such a node reads past it.
#[tokio::test]
async fn a_run_asked_of_a_machine_says_beside_its_work_the_cores_it_needed() {
    let asks = starts::Asks::default();
    let tern = asks.running_as("tern", vec![Ran::Exited(0)]);
    let on_tern = Need::Machine("tern".to_owned());
    let cores = |cores| Need::Cores(NonZeroU32::new(cores).expect("more than none"));
    // More than a machine has is said as the most a run's two bytes
    // for them hold, so a frame is no larger for the word.
    let asked = [vec![cores(4)], vec![], vec![cores(70_000)]];
    for needs in asked.map(|more| [vec![on_tern.clone()], more].concat()) {
        let work = Work {
            needs,
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        };
        let run = crate::run::asked(work, None, vec!["true".to_owned()]);
        let asked = asks.run("tern", run).await;
        assert!(asked.is_ok(), "tern is asked it: {asked:?}");
    }
    let asked = tern.lock().expect("what tern was asked");
    let said: Vec<_> = (asked.iter())
        .map(|(run, _)| (cores_said(run), run.work.needs.clone()))
        .collect();
    assert_eq!(
        said,
        [
            (json!(4), vec![on_tern.clone()]),
            (Value::Null, vec![on_tern.clone()]),
            (json!(65_535), vec![on_tern]),
        ],
        "the cores one needed beside its work, and none for one that needed none"
    );
}

#[tokio::test]
async fn a_sibling_machines_run_is_let_saying_its_cores_and_what_it_tolerates() {
    let mut said = packed(Some(GIVEN));
    said.work.tolerates.push("stepping".to_owned());
    let mut said = serde_json::to_value(said).expect("a run as a link writes it");
    said["cores"] = json!(4);
    let said: Run = serde_json::from_value(said).expect("a run as a link reads it");
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::ByKey, vec![said]).await;
    assert_eq!(failed, [HANDED], "it goes to the node");
    let [run] = handed.as_slice() else {
        panic!("the node is handed one run: {handed:?}");
    };
    assert_eq!(
        (cores_said(run), run.work.tolerates.as_slice()),
        (json!(4), ["stepping".to_owned()].as_slice()),
        "saying the cores it said and what it tolerates"
    );
    // What it would rather of a machine is still refused: this
    // machine's node alone says where it runs.
    let mut prefers = packed(Some(GIVEN));
    prefers.work.tolerates.push("stepping".to_owned());
    prefers.work.prefers.push(Need::Cloud);
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::ByKey, vec![prefers]).await;
    assert_eq!(
        failed,
        [
            "skiff runs nothing for tern: it prefers something of a machine: ask it again \
          preferring nothing"
        ]
    );
    assert!(handed.is_empty(), "it goes to no node: {handed:?}");
}
