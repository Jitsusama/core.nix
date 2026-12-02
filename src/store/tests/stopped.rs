//! A machine its way in said is stopped: it stays among the machines,
//! read as stopped since when and on whose word, rather than leaving or
//! reading as lost, until a link to it comes up.

use super::{carried_by, tern_carrying};
use crate::facts::{Readiness, Stopped};
use crate::store::{Store, memory, out_of_reach, stopped, stopped_unheld};

/// The provider's words every case says a machine is stopped by.
const BY: &str = "TERMINATED";

/// `tern` as `store` holds it.
fn tern(store: &memory::Memory) -> crate::facts::Machine {
    store
        .machines()
        .into_iter()
        .find(|one| one.name == "tern")
        .expect("it stays among the machines")
}

/// A given machine said stopped stays, read as stopped since then on its
/// provider's word, with no leaving said for it; its sessions go, and its
/// next link puts it back as it describes itself.
#[test]
fn a_given_machine_said_stopped_stays_stopped_till_its_link_comes_up() {
    let store = memory::Memory::default();
    let linked = tern_carrying(&store, true);
    let at = jiff::Timestamp::from_second(1_796_180_000).expect("a time");

    assert!(stopped_unheld(&store, "tern", at, BY), "no link holds it");
    let said = tern(&store);
    assert_eq!(said.state, Readiness::Stopped, "it reads stopped");
    assert_eq!(
        said.stopped,
        Some(Stopped {
            since: 1_796_180_000,
            by: BY.to_owned()
        }),
        "since when, and on whose word"
    );
    assert_eq!(
        said.declared.and_then(|declared| declared.leaves_at),
        None,
        "and no leaving is said for it"
    );
    assert_eq!(carried_by(&store, "tern"), 0, "its sessions are let go");
    assert_eq!(store.left_at("tern"), None, "with no mark of the node's");

    store
        .put_machine(&linked)
        .expect("its next link puts it back");
    let back = tern(&store);
    assert_eq!(
        (back.state, back.stopped),
        (Readiness::Ready, None),
        "its link coming up clears it"
    );
}

/// A link dropping says nothing new of a machine already said stopped,
/// so it stays stopped rather than reading as lost.
#[test]
fn a_stopped_machine_whose_link_drops_stays_stopped() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let at = jiff::Timestamp::now();
    assert!(stopped_unheld(&store, "tern", at, BY));

    out_of_reach(&store, "tern", at.as_millisecond(), None);
    assert_eq!(tern(&store).state, Readiness::Stopped, "it stays stopped");
}

/// One that declared nothing stays out of reach, as a machine left
/// unheld that declared nothing does.
#[test]
fn a_given_machine_that_declared_nothing_said_stopped_is_out_of_reach() {
    let store = memory::Memory::default();
    tern_carrying(&store, false);

    assert!(stopped_unheld(&store, "tern", jiff::Timestamp::now(), BY));
    let said = tern(&store);
    assert_eq!(
        (said.state, said.stopped),
        (Readiness::Unreachable, None),
        "out of reach, with nothing said of a stop"
    );
}

/// A link holding the machine's claim is that machine's, so the machine
/// stays as that link says.
#[test]
fn a_given_machine_said_stopped_while_a_link_holds_it_stays_as_that_link_says() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let claim = store
        .claim("tern")
        .expect("claimed")
        .expect("free to claim");

    assert!(
        !stopped_unheld(&store, "tern", jiff::Timestamp::now(), BY),
        "its link holds it"
    );
    assert_eq!(tern(&store).state, Readiness::Ready, "it stands ready");
    assert_eq!(carried_by(&store, "tern"), 1, "and keeps its session");
    drop(claim);
}

/// A made machine said stopped reads stopped too, rather than leaving.
#[test]
fn a_made_machine_said_stopped_stays_stopped() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let at = jiff::Timestamp::now();

    stopped(&store, "tern", at, BY);
    let said = tern(&store);
    assert_eq!(said.state, Readiness::Stopped, "it reads stopped");
    assert_eq!(
        said.declared.and_then(|declared| declared.leaves_at),
        None,
        "and doesn't leave"
    );
    assert_eq!(carried_by(&store, "tern"), 0, "its sessions are let go");
}
