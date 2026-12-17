//! The tests of what a node says of the runs it turned away for want
//! of cores, asked as a person's command asks: a run that names no
//! machine, sent nowhere in the words its asker ends 75 by, waits in
//! the node's own machine's facts, once however often it is asked; a
//! run that names its machine, or refused for anything else, waits on
//! nothing; and the run placed waits no more.

use super::super::*;

/// The run its askers ask: one of `true` needing the basin, which
/// osprey alone reaches, so it names no machine and goes to no
/// other, and needing `more` besides.
fn needing_the_basin(more: Vec<Need>) -> Run {
    let mut run = run_of("osprey", "true");
    run.work.needs = vec![Need::Reach("basin".to_owned())];
    run.work.needs.extend(more);
    run
}

/// What `tern` says waited, each part of it, as it measures itself.
fn waited_on(tern: &Shared<Memory>) -> Option<(u32, u32, u32)> {
    let waited = tern.measure().waited?;
    Some((waited.runs, waited.cores, waited.for_memory))
}

// The harm, as the person's machines showed it daily: runs ended 75
// at every full door while the reading that decides whether to make
// a machine saw only the cores in use.
#[tokio::test]
async fn a_run_sent_nowhere_for_cores_taken_now_waits_in_its_machines_facts_until_placed() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_asked_by_the_person(home.path());
    tern.store
        .put_machine(&saying_two_of_eight("osprey"))
        .expect("kept");
    assert_eq!(waited_on(&tern), None, "none turned away");

    // A run that names osprey waits for osprey alone, which one more
    // machine wouldn't mend: it is counted by none.
    let mut named = run_of("osprey", "true");
    named.work.needs.push(cores_free(7));
    let refused = refused_by(&tern, named).await;
    assert!(
        refused.starts_with(CORES_TAKEN_NOW),
        "osprey's cores are taken now: {refused}"
    );
    assert_eq!(waited_on(&tern), None, "it named its machine");

    let before = jiff::Timestamp::now().as_second();
    let refused = refused_by(&tern, needing_the_basin(vec![cores_free(7)])).await;
    assert!(
        refused.starts_with(CORES_TAKEN_NOW),
        "osprey's cores are taken now: {refused}"
    );
    assert_eq!(
        waited_on(&tern),
        Some((1, 7, 0)),
        "one run of seven cores, for cores"
    );
    let since = tern.measure().waited.expect("the run waits").since;
    let now = jiff::Timestamp::now().as_second();
    assert!(
        (before..=now).contains(&since),
        "since the second it was turned away: {since}"
    );

    // Asked again, it is the wait it was.
    refused_by(&tern, needing_the_basin(vec![cores_free(7)])).await;
    let again = tern.measure().waited.expect("the run waits");
    assert_eq!(
        (again.runs, again.cores, again.since),
        (1, 7, since),
        "one wait still, since it was first turned away"
    );

    // Nine cores are more than osprey has in all: no run ending
    // mends that, so the refusal opens with no such words and the
    // run waits on nothing.
    let never = refused_by(&tern, needing_the_basin(vec![cores_free(9)])).await;
    assert!(
        !never.starts_with(CORES_TAKEN_NOW),
        "refused for good: {never}"
    );
    assert_eq!(waited_on(&tern), Some((1, 7, 0)), "no wait more");

    // The same command in the same folder, asked for another machine
    // than osprey as its command asks anew, and placed: it waits no
    // more.
    let mut anew = run_of("tern", "true");
    anew.work.needs = vec![Need::Other("osprey".to_owned())];
    let (machine, _said) = tokio::time::timeout(PATIENCE, tern.run(anew))
        .await
        .expect("the run is answered in time")
        .expect("it runs here");
    assert_eq!(machine, "tern", "placed on the one machine left");
    assert_eq!(waited_on(&tern), None, "placed");
}
