//! A run that names a worker beside this one no link reaches the
//! moment it is asked: it waits for that link where it is on its
//! way back, is refused where it doesn't come, and is asked of no
//! other machine either way.
//!
//! A node that had started again seconds before was asked a
//! stranger's run needing the worker beside it by name. No link
//! reached that worker yet, so the run went through the machine
//! that made both, which was asked to place it and answered for
//! itself: a need that named one machine was put to another.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;
use crate::node::REDIAL_AWAITED_MOST;

/// The clock now, in milliseconds since the epoch.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// Each way skiff reads tern's link as on its way back: one that
/// dropped lately, and one the store keeps as having stood before
/// this node, begun lately, began.
const ON_ITS_WAY: [&str; 2] = ["dropped lately", "stood before this node began"];

/// Has `skiff` read tern's link as on its way back, `how`.
fn on_its_way(skiff: &Shared<Memory>, how: &str) {
    let marked = if how == "dropped lately" {
        skiff.store.mark_ended("tern", now())
    } else {
        skiff.store.mark_linked("tern", now() - 600_000)
    };
    marked.expect("the store keeps it");
}

/// Why skiff refuses `asking`, or nothing where its first answer
/// is no refusal.
async fn why_refused(asking: &mut Asked) -> String {
    let said = asking.next().await.expect("an answer");
    said["Err"].as_str().unwrap_or_default().to_owned()
}

// Tern is a worker beside skiff that a run here may name, and no
// link reaches it: the run is refused as naming a machine no link
// here reaches, and the machine that made skiff, though a link
// reaches it, is asked nothing.
#[tokio::test]
async fn a_run_that_names_a_worker_beside_no_link_reaches_is_asked_of_no_other_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    let mut asking = asks(&skiff, on("tern"));
    let why = why_refused(&mut asking).await;
    assert!(
        why.contains("\"tern\"") && why.contains("since no link here reaches it now"),
        "refused as naming a machine no link here reaches: {why:?}"
    );
    let asked = asked_of(&kestrel);
    assert!(
        asked.is_empty(),
        "and the machine that made skiff is asked nothing: {asked:?}"
    );
}

// A link on its way back is waited for, as a start waits for one,
// and the run is asked of the machine it names once it comes.
#[tokio::test(start_paused = true)]
async fn a_run_waits_for_the_link_of_the_worker_beside_it_names_where_it_is_on_its_way_back() {
    for how in ON_ITS_WAY {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
        let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
        on_its_way(&skiff, how);
        let began = tokio::time::Instant::now();
        let comes = skiff.clone();
        let tern = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(3)).await;
            comes.asks.running_as("tern", vec![Ran::Exited(0)])
        });
        let mut asking = asks(&skiff, on("tern"));
        assert_eq!(
            asking.next().await,
            Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
            "{how}: it runs on the machine it names"
        );
        assert_eq!(asking.next().await, Some(json!({"Exited": 0})), "{how}");
        let waited = began.elapsed();
        assert!(
            waited >= Duration::from_secs(3) && waited < REDIAL_AWAITED_MOST,
            "{how}: asked as soon as its link came, not the whole wait after: {waited:?}"
        );
        let tern = tern.await.expect("tern's link comes");
        assert_eq!(
            (asked_of(&tern).len(), asked_of(&kestrel).len()),
            (1, 0),
            "{how}: tern is asked it, and the machine that made skiff nothing"
        );
    }
}

// A link that doesn't come in the time a start waits for one leaves
// the run refused, and no other machine asked.
#[tokio::test(start_paused = true)]
async fn a_run_whose_named_workers_link_doesnt_come_is_refused_once_it_waited() {
    for how in ON_ITS_WAY {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
        let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
        on_its_way(&skiff, how);
        let began = tokio::time::Instant::now();
        let mut asking = asks(&skiff, on("tern"));
        let why = why_refused(&mut asking).await;
        assert!(
            why.contains("since no link here reaches it now"),
            "{how}: refused as naming a machine no link here reaches: {why:?}"
        );
        let waited = began.elapsed();
        assert!(
            waited >= REDIAL_AWAITED_MOST,
            "{how}: once it waited as long as a start waits for a link: {waited:?}"
        );
        let asked = asked_of(&kestrel);
        assert!(
            asked.is_empty(),
            "{how}: and the machine that made skiff is asked nothing: {asked:?}"
        );
    }
}
