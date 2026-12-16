//! What a sprout or a run refused the machine it names is counted as:
//! a difference between a worker's session and one on a machine made
//! for the person ([`crate::unlike`]), in the file of the node's
//! realm.

use std::path::Path;
use std::sync::Arc;

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::*;

/// Has `skiff` keep `state` as mycelium's own folder, as a node's
/// start does, so what it counts is kept there.
pub(in crate::node::worker) fn keeps_in(skiff: &mut Shared<Memory>, state: &Path) {
    let keeps = (*skiff.keeps).clone().expect("the folders its node keeps");
    skiff.keeps = Arc::new(Ok(crate::wire::Keeps {
        state: state.to_owned(),
        ..keeps
    }));
}

/// What the node of `work` whose folder is `state` counted, each kind
/// by its name with how often: the day's, and the day before's where
/// midnight fell between a refusal and this reading.
pub(in crate::node::worker) fn counted(state: &Path) -> Vec<(String, u64)> {
    let kept = crate::unlike::kept_in(state, "work");
    let unlike = crate::unlike::read(&kept, jiff::Timestamp::now().as_second());
    let before = unlike.before.map(|before| before.kinds).unwrap_or_default();
    let mut counted = BTreeMap::new();
    for (name, kind) in unlike.kinds.into_iter().chain(before) {
        *counted.entry(name).or_default() += kind.count;
    }
    counted.into_iter().collect()
}

// A session on a machine made for the person starts a session on any
// machine; a worker's names only a worker machine beside its own, and
// what it was refused for naming another was told to that session
// and counted nowhere. Each such refusal is counted as it is made,
// and a sprout that begins is counted as none.
#[tokio::test]
async fn a_sprout_refused_the_machine_it_names_is_counted_each_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let on = |machine: &str| json!({"words": ["hello"], "on": machine, "zone": "areas/rows"});
    sprouts(&skiff, on("tern"))
        .await
        .expect("it sprouts on tern");
    assert!(counted(&state).is_empty(), "one that begins is no refusal");
    for machine in ["kestrel", "gull", "skiff"] {
        let refused = sprouts(&skiff, on(machine)).await;
        assert!(refused.is_err(), "{machine} is no machine a sprout names");
    }
    assert_eq!(
        counted(&state),
        [("socket:sprout-there".to_owned(), 3)],
        "its maker, a machine unknown here and itself, each as it is refused"
    );
}
