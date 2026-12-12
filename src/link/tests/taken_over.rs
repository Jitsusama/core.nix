//! What a link a newer one takes over leaves of its machine, and
//! what the newer link owes it.
//!
//! On 12 December 2026 ten links to rooms ended inside a quarter of
//! an hour, each as the tunnel under it reached its twelfth hour,
//! and each was made anew within seconds. Every one read meanwhile
//! as a room lost: its sessions out of reach, its record unready, a
//! drop counted against its link. A link made anew while the old
//! one stands takes it over, which is how a link is to move to a
//! fresh tunnel before the old one ends; and until that day a link
//! taken over laid every mark of a drop as it left, for the newer
//! link to take off a moment on. This holds a takeover to laying
//! none, at either machine.

use std::sync::atomic::{AtomicBool, Ordering};

use super::*;

/// The ends of one link, skiff's first.
type Ends = (
    tokio::task::JoinHandle<io::Result<()>>,
    tokio::task::JoinHandle<io::Result<()>>,
);

/// Whether `store` holds `session` as one `machine` carries, in reach.
fn carries(store: &Memory, session: &str, machine: &str) -> bool {
    store.presences().iter().any(|one| {
        one.session == session
            && one.elsewhere.as_deref() == Some(machine)
            && one.unreachable_since.is_none()
    })
}

/// Whether `store` reads `machine` as out of reach: a session it
/// carries marked so, or its record unready.
fn out_of_reach(store: &Memory, machine: &str) -> bool {
    let marked = store
        .presences()
        .iter()
        .any(|one| one.elsewhere.as_deref() == Some(machine) && one.unreachable_since.is_some());
    let unready = (store.machines().iter())
        .any(|one| one.name == machine && one.state == Readiness::Unreachable);
    marked || unready
}

/// Skiff and kestrel, each with a session of its own, and the ends
/// of a link between them that stands: each carries the other's
/// session.
async fn standing() -> (Memory, Memory, Ends) {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    skiff.start_here("harbor", json!({"session": "harbor"}), true);
    kestrel.start_here("walgit", json!({"session": "walgit"}), true);
    let first = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| carries(store, "walgit", "kestrel")).await;
    until(&kestrel, |store| carries(store, "harbor", "skiff")).await;
    (skiff, kestrel, first)
}

/// Looks at `store` at each change it tells from now on, and keeps
/// whether any look read `machine` as out of reach: a mark laid and
/// taken off a moment on is seen at the change that laid it.
fn watched(store: &Memory, machine: &'static str) -> Arc<AtomicBool> {
    let seen = Arc::new(AtomicBool::new(false));
    let (store, saw) = (store.clone(), Arc::clone(&seen));
    let mut changes = store.changes().expect("a memory store tells its changes");
    tokio::spawn(async move {
        while changes.changes.recv().await.is_some() {
            if out_of_reach(&store, machine) {
                saw.store(true, Ordering::Relaxed);
            }
        }
    });
    seen
}

/// Waits for `older`, an end of a link with `machine`, to end as one
/// a newer link with it took over.
async fn taken_over(older: tokio::task::JoinHandle<io::Result<()>>, machine: &str) {
    let ended = tokio::time::timeout(PATIENCE, older)
        .await
        .expect("the older end lets its claim go in time")
        .expect("the older end runs to its end");
    assert!(
        ended
            .as_ref()
            .is_err_and(|why| taken_over_by(why) == Some(machine)),
        "the older end leaves as one a newer link with {machine} took over: {ended:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_a_newer_one_takes_over_lays_no_mark_of_a_drop() {
    let (skiff, kestrel, (first, first_far)) = standing().await;
    let at_skiff = watched(&skiff, "kestrel");
    let at_kestrel = watched(&kestrel, "skiff");

    let _second = linked(&skiff, &kestrel, 1 << 16);
    taken_over(first, "kestrel").await;
    taken_over(first_far, "skiff").await;
    // A session begun since crosses only by the newer link, so once
    // skiff holds it that link stands and every mark is as it stays.
    kestrel.start_here("gannet", json!({"session": "gannet"}), true);
    until(&skiff, |store| carries(store, "gannet", "kestrel")).await;

    assert!(
        !at_skiff.load(Ordering::Relaxed),
        "skiff read kestrel out of reach while its newer link took over"
    );
    assert!(
        !at_kestrel.load(Ordering::Relaxed),
        "kestrel read skiff out of reach while its newer link took over"
    );
    assert_eq!(
        (skiff.endings("kestrel", 0), kestrel.endings("skiff", 0)),
        (0, 0),
        "a takeover counted as a drop of the link, at skiff and at kestrel"
    );
    assert!(
        carries(&skiff, "walgit", "kestrel") && carries(&kestrel, "harbor", "skiff"),
        "each still carries the other's session, in reach: {:?} and {:?}",
        skiff.presences(),
        kestrel.presences()
    );
}
