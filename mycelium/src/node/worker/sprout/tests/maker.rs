//! A lane sprouted on the machine that made this one: asked of that
//! machine with no repository, strict, and what stays refused.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::named::declares_a_worker;
use super::*;
use crate::declared::Kind;
use crate::facts::Attended;

/// Skiff as a worker that reads kestrel for itself as the machine
/// that made it ([`skiff_beside_machines`]), where kestrel is one of
/// the person's own: its node says a person works there, its record
/// declares no worker and no way to cut a tree, and its agent fence
/// opens a forge skiff's opens none of.
fn skiff_made_by_a_persons(dir: &Path) -> (Shared<Memory>, PathBuf, PathBuf) {
    let (skiff, given, book) = skiff_beside_machines(dir);
    declares_a_worker(&skiff);
    let mut kestrel = (skiff.store.machines().into_iter())
        .find(|one| one.name == "kestrel")
        .expect("kestrel's record");
    kestrel.attended = Attended::ByAPerson;
    let said = kestrel.declared.as_mut().expect("it declares");
    said.costs_money = false;
    said.trees = None;
    let fences = said.fence.as_mut().expect("its fences");
    let agents = fences.get_mut(&Kind::Fence).expect("its agent fence");
    agents.forges.insert("forge".to_owned());
    skiff
        .store
        .put_machine(&kestrel)
        .expect("its record is kept");
    (skiff, given, book)
}

// The machine that made a worker is no worker beside it, whatever
// this node reads of it: a refusal that says which machines a sprout
// could name names it among none, and a run names it never.
#[tokio::test]
async fn the_machine_that_made_this_one_is_among_no_machines_a_sprout_could_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "gull", "zone": "areas/rows"});
    let refused = sprouts(&skiff, asked).await.expect_err("no record of gull");
    assert!(
        refused.contains("it could be tern") && !refused.contains("kestrel"),
        "the machines it could be are tern alone, never the one that made skiff: {refused}"
    );
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// A machine only kept as having made this one, where this node reads
// none for itself as its maker, as one that declares no worker reads
// none, is its home and named by no sprout, with a zone or none.
#[tokio::test]
async fn a_machine_only_kept_as_having_made_this_one_is_refused_as_its_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Skiff as its fixture stands declares no worker.
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    for asked in [
        json!({"words": ["hello"], "on": "kestrel"}),
        json!({"words": ["hello"], "on": "kestrel", "zone": "none"}),
    ] {
        let refused = sprouts(&skiff, asked.clone()).await.expect_err("its home");
        assert!(
            refused.contains("it made skiff, whose home it is"),
            "{asked}: refused as the machine that made skiff, its home: {refused}"
        );
    }
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}
