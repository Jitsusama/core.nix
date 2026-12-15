//! A sprout asked on a cloud machine being emptied, one that says
//! `cordoned` as a taint it never takes work past. A lane asked on a
//! machine beside begins there as asked; one that tolerates the mark,
//! one on a machine that would only rather not, and one on a worker
//! that costs nothing are left to the judge that places every start.

use super::super::super::super::Shared;
use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::*;
use crate::declared::{Effect, Taint};
use crate::placement::CORDONED;

/// Has `machine` declare whether it is a `cloud` machine, one that
/// costs money, and the mark of a machine being emptied as `effect`.
fn marked(machine: &Shared<Memory>, cloud: bool, effect: Effect) {
    let mut said = crate::declared::read(&machine.declared).expect("it declares");
    said.costs_money = cloud;
    said.taints.push(Taint {
        key: CORDONED.to_owned(),
        effect,
        why: "it is being emptied".to_owned(),
    });
    let said = serde_json::to_vec(&said).expect("JSON");
    fs::write(&machine.declared, said).expect("written");
}

/// A lane with no repository, naming no machine.
fn with_no_repository() -> Value {
    json!({"words": ["plan the trip"], "folder": "none"})
}

// A lane asked on a machine beside begins nowhere near the one being
// emptied, so it begins there as asked: in a tree cut for its zone,
// or with no repository.
#[tokio::test]
async fn a_lane_asked_on_a_machine_beside_one_being_emptied_begins_there_as_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    marked(&skiff, true, Effect::Never);
    let asked = json!({"words": ["plan the trip"], "on": "tern", "zone": "areas/rows"});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts on tern");
    assert_eq!(sprouted.machine, "tern", "in a tree tern cuts for the zone");
    let asked = json!({"words": ["plan the trip"], "on": "wren", "zone": "none"});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts on wren");
    assert_eq!(sprouted.machine, "wren", "with no repository, on wren");
    let starts = |asks: &Mutex<Vec<_>>| asks.lock().expect("what it was asked").len();
    assert_eq!(
        (starts(&tern), starts(&wren)),
        (1, 1),
        "each machine named is asked its one start"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A lane that says it tolerates the mark, and one on a machine that
// would only rather take no work, begin where they were asked: the
// judge that places every start weighs both, and neither is sent on.
#[tokio::test]
async fn a_lane_that_tolerates_the_mark_or_meets_one_only_preferred_begins_where_asked() {
    for tolerates in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _) = a_machine(dir.path(), "skiff");
        let mut asked = with_no_repository();
        if tolerates {
            marked(&skiff, true, Effect::Never);
            asked["tolerates"] = json!([CORDONED]);
        } else {
            marked(&skiff, true, Effect::PreferNot);
        }
        let sprouted = match sprouts(&skiff, asked).await {
            Ok(sprouted) => sprouted,
            Err(why) => panic!("tolerating the mark ({tolerates}), it begins on skiff: {why}"),
        };
        assert_eq!(
            sprouted.machine, "skiff",
            "tolerating the mark ({tolerates}), it begins where it was asked"
        );
        assert!(
            given.exists(),
            "tolerating the mark ({tolerates}), its start is made on skiff"
        );
        let log = crate::lines::said();
        assert!(
            !log.iter()
                .any(|said| said.contains("since skiff is being emptied")),
            "tolerating the mark ({tolerates}), the log says of no lane sent on: {log:?}"
        );
    }
}

// A worker that costs nothing keeps what was lent with it, which no
// cloud machine may reach, so its lanes are sent nowhere: the judge
// that places every start refuses one while it is emptied.
#[tokio::test]
async fn a_lane_on_a_worker_that_costs_nothing_is_sent_nowhere_while_it_is_emptied() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    marked(&skiff, false, Effect::Never);
    let refused = sprouts(&skiff, with_no_repository())
        .await
        .expect_err("skiff takes no work while it is emptied");
    assert!(
        refused.starts_with("nowhere: skiff "),
        "refused by the judge that places every start: {refused}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "wren is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}
