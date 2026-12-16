//! Where work asked on a worker goes while that worker is being
//! emptied: to another cloud machine, never to the person's own, and
//! nowhere else than the worker where the work says it tolerates the
//! emptying, where the worker only would rather not, where it costs
//! nothing, or where it refuses by another key; and work that names
//! a worker itself is held to none. Work that needs a machine of the
//! person's own by name goes nowhere, but for the machine that made
//! its worker, which it goes to; one that would only rather that
//! machine stays on the worker.

use super::{CORDONED, Machine, Need, asked_on, machine, needing, now, place, placed};
use crate::declared::{Effect, Taint};
use crate::guarded::Guarded;

/// A cloud machine `name` with `free` GiB of its memory free.
fn cloud(name: &str, free: u64) -> Machine {
    let mut cloud = machine(name, "linux", free, &["internet"]);
    cloud.declared.as_mut().expect("declared").costs_money = true;
    cloud
}

/// `machine` saying of itself the taint `key` with `effect`.
fn saying(mut machine: Machine, key: &str, effect: Effect) -> Machine {
    let declared = machine.declared.as_mut().expect("declared");
    declared.taints.push(Taint {
        key: key.to_owned(),
        effect,
        why: "it is being emptied".to_owned(),
    });
    machine
}

/// The person's own machine, with more memory free than any worker of
/// these cases.
fn skiff() -> Machine {
    machine("skiff", "linux", 60, &["home", "internet"])
}

/// Where work that names nothing and tolerates `tolerates`, asked on
/// `here`, the first of `realm`, is placed.
fn asked_on_first(realm: &[Machine], tolerates: &[&str]) -> Option<String> {
    let mut work = needing(Vec::new());
    work.tolerates = tolerates.iter().map(|&key| key.to_owned()).collect();
    let here = realm.first().expect("a realm of one machine at least");
    let work = asked_on(&work, here, realm, &Guarded::of(&[]));
    placed(&place(&work, realm)).map(str::to_owned)
}

// A session on a cloud machine being emptied asks for a start that
// names no machine. Pinned there it is refused, so the session can
// begin nothing; it goes to another cloud machine instead.
#[test]
fn work_asked_on_a_cloud_worker_being_emptied_goes_to_another_cloud_machine() {
    let tern = saying(cloud("tern", 40), CORDONED, Effect::Never);
    let realm = [tern, skiff(), cloud("heron", 20)];
    assert_eq!(
        asked_on_first(&realm, &[]).as_deref(),
        Some("heron"),
        "work asked on tern while it is emptied goes to heron, the other cloud machine"
    );
}

// The work was lent a worker, never the person's own machines, so
// where no other cloud machine is there to take it, it goes nowhere.
#[test]
fn work_asked_on_a_cloud_worker_being_emptied_never_goes_to_the_persons_own() {
    let tern = saying(cloud("tern", 40), CORDONED, Effect::Never);
    assert_eq!(
        asked_on_first(&[tern, skiff()], &[]),
        None,
        "with no other cloud machine the work goes nowhere, never to the person's own"
    );
}

// Work that says it tolerates the emptying is taken there, so it
// stays where it was asked, though another cloud machine has more
// free.
#[test]
fn work_that_tolerates_the_emptying_stays_on_the_worker_it_was_asked_on() {
    let tern = saying(cloud("tern", 20), CORDONED, Effect::Never);
    let realm = [tern, skiff(), cloud("heron", 40)];
    assert_eq!(
        asked_on_first(&realm, &[CORDONED]).as_deref(),
        Some("tern"),
        "work that tolerates the emptying stays on tern, where it was asked"
    );
}

// A worker that only would rather take no more still takes what is
// asked on it.
#[test]
fn work_asked_on_a_worker_that_would_rather_not_stays_there() {
    let tern = saying(cloud("tern", 20), CORDONED, Effect::PreferNot);
    let realm = [tern, skiff(), cloud("heron", 40)];
    assert_eq!(
        asked_on_first(&realm, &[]).as_deref(),
        Some("tern"),
        "work asked on a worker that only would rather not stays there"
    );
}

// A worker lent for a time costs nothing, and what was lent with it
// may be reached from nowhere else, so its work is not sent to the
// cloud: it is refused there, as it was.
#[test]
fn work_asked_on_a_lent_worker_being_emptied_is_sent_to_no_cloud_machine() {
    let mut lent = machine("kite", "linux", 40, &["internet"]);
    let later = now() + jiff::SignedDuration::from_hours(4);
    lent.declared.as_mut().expect("declared").leaves_at = Some(later);
    let realm = [
        saying(lent, CORDONED, Effect::Never),
        skiff(),
        cloud("heron", 20),
    ];
    assert_eq!(
        asked_on_first(&realm, &[]),
        None,
        "work asked on a worker that costs nothing goes nowhere while it is emptied"
    );
}

// Another rule of a machine is its own: only the emptying sends work
// asked there to another.
#[test]
fn work_asked_on_a_worker_refusing_by_another_key_is_sent_nowhere_else() {
    let tern = saying(cloud("tern", 40), "stepping", Effect::Never);
    let realm = [tern, skiff(), cloud("heron", 20)];
    assert_eq!(
        asked_on_first(&realm, &[]),
        None,
        "work asked on a worker that refuses by a rule of its own goes to no other"
    );
}

// Work that needs a cloud machine names a worker itself, so it is
// held to none: though it tolerates the emptying, it goes to the
// cloud machine with more free and not to the one it was asked on.
#[test]
fn work_needing_a_cloud_machine_is_held_to_no_worker_it_was_asked_on() {
    let tern = saying(cloud("tern", 20), CORDONED, Effect::Never);
    let realm = [tern.clone(), skiff(), cloud("heron", 40)];
    let mut work = needing(vec![Need::Cloud]);
    work.tolerates = vec![CORDONED.to_owned()];
    let work = asked_on(&work, &tern, &realm, &Guarded::of(&[]));
    assert_eq!(
        placed(&place(&work, &realm)),
        Some("heron"),
        "work needing a cloud machine goes to the one with more free, held to no worker"
    );
}

// Work that needs another worker by name goes to the one it names,
// where held to the one it was asked on as well it would go nowhere.
#[test]
fn work_needing_another_worker_by_name_goes_to_the_one_it_names() {
    let tern = saying(cloud("tern", 40), CORDONED, Effect::Never);
    let realm = [tern.clone(), skiff(), cloud("heron", 20)];
    let mut work = needing(vec![Need::Machine("heron".to_owned())]);
    work.tolerates = vec![CORDONED.to_owned()];
    let work = asked_on(&work, &tern, &realm, &Guarded::of(&[]));
    assert_eq!(
        placed(&place(&work, &realm)),
        Some("heron"),
        "work needing another worker by name goes to the one it names"
    );
}

/// The cloud machine tern, its node saying `maker` made it.
fn made_by(maker: Option<&str>) -> Machine {
    let mut tern = cloud("tern", 40);
    tern.made_by = maker.map(str::to_owned);
    tern
}

// Work asked on a worker was lent that worker, so one that needs a
// machine of the person's own by name, where the worker's node says
// another machine made it or says none, is held to the worker as
// well and goes nowhere.
#[test]
fn work_needing_a_machine_of_the_persons_that_didnt_make_its_worker_goes_nowhere() {
    for maker in [Some("heron"), None] {
        let tern = made_by(maker);
        let realm = [tern.clone(), skiff(), cloud("heron", 20)];
        let work = needing(vec![Need::Machine("skiff".to_owned())]);
        let work = asked_on(&work, &tern, &realm, &Guarded::of(&[]));
        assert_eq!(
            placed(&place(&work, &realm)),
            None,
            "work needing skiff, asked on tern, which says {maker:?} made it, goes nowhere"
        );
    }
}

// A preference only ranks, so work that would rather the machine
// that made its worker is held to the worker still.
#[test]
fn work_that_would_rather_the_machine_that_made_its_worker_stays_on_the_worker() {
    let tern = made_by(Some("skiff"));
    let realm = [tern.clone(), skiff(), cloud("heron", 20)];
    let mut work = needing(Vec::new());
    work.prefers = vec![Need::Machine("skiff".to_owned())];
    let work = asked_on(&work, &tern, &realm, &Guarded::of(&[]));
    assert_eq!(
        placed(&place(&work, &realm)),
        Some("tern"),
        "work that would rather skiff, which made tern, stays on tern where it was asked"
    );
}

// A session on a worker sprouts a lane on the machine that made the
// worker, which is no worker: held to the worker as well, the work
// would need both and go nowhere. So work whose need names the
// machine its worker's node says made it is held to no worker.
#[test]
fn work_needing_the_machine_that_made_its_worker_goes_to_that_machine() {
    let tern = made_by(Some("skiff"));
    let realm = [tern.clone(), skiff(), cloud("heron", 20)];
    let work = needing(vec![Need::Machine("skiff".to_owned())]);
    let work = asked_on(&work, &tern, &realm, &Guarded::of(&[]));
    assert_eq!(
        placed(&place(&work, &realm)),
        Some("skiff"),
        "work needing skiff, which made tern, asked on tern, goes to skiff"
    );
}
