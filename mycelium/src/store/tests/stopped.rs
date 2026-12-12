//! A machine its way in said is stopped: it stays among the machines,
//! read as stopped since when and on whose word, rather than leaving or
//! reading as lost, until a link to it comes up or its way in says
//! anything else of it.

use super::{carried_by, tern_carrying};
use crate::facts::{Readiness, Stopped};
use crate::store::{
    StopSaid, Store, memory, no_longer_stopped, out_of_reach, stopped, stopped_unheld,
};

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
/// next link puts it back as it describes itself. While a link holds its
/// claim, that link is the machine's, so it stays as that link says.
/// Each guard rides here rather than in a test of its own, since alone it
/// would pass on the code before the stop and so prove nothing of it.
#[test]
fn a_given_machine_said_stopped_stays_stopped_till_its_link_comes_up() {
    let store = memory::Memory::default();
    let linked = tern_carrying(&store, true);
    let at = jiff::Timestamp::from_second(1_796_180_000).expect("a time");

    let claim = store
        .claim("tern")
        .expect("claimed")
        .expect("free to claim");
    assert_eq!(
        stopped_unheld(&store, "tern", at, BY),
        StopSaid::Held,
        "its link holds it"
    );
    assert_eq!(tern(&store).state, Readiness::Ready, "it stands ready");
    assert_eq!(carried_by(&store, "tern"), 1, "and keeps its session");
    drop(claim);

    assert_eq!(
        stopped_unheld(&store, "tern", at, BY),
        StopSaid::Reads(Readiness::Stopped),
        "no link holds it"
    );
    let said = tern(&store);
    assert_eq!(said.state, Readiness::Stopped, "it reads stopped");
    assert_eq!(
        said.stopped,
        Some(Stopped {
            since: 1_796_180_000,
            said: 1_796_180_000,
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

/// Said stopped again, as by a restart or a links file changed, a
/// machine keeps when it first stopped, and only when it was last said
/// so moves: its since is the one a person reads.
#[test]
fn a_machine_said_stopped_again_keeps_when_it_first_stopped() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let first = jiff::Timestamp::from_second(1_796_180_000).expect("a time");
    let again = jiff::Timestamp::from_second(1_796_190_000).expect("a time");

    stopped_unheld(&store, "tern", first, BY);
    stopped_unheld(&store, "tern", again, BY);
    assert_eq!(
        tern(&store).stopped,
        Some(Stopped {
            since: 1_796_180_000,
            said: 1_796_190_000,
            by: BY.to_owned()
        }),
        "since stays, and said moves"
    );
}

/// A link dropping says nothing new of a machine already said stopped,
/// so it stays stopped rather than reading as lost. One that declared
/// nothing, though, stays out of reach when said stopped, as a machine
/// left unheld that declared nothing does; that guard rides here, since
/// alone it would pass on the code before the stop.
#[test]
fn a_stopped_machine_whose_link_drops_stays_stopped() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let at = jiff::Timestamp::now();
    assert_eq!(
        stopped_unheld(&store, "tern", at, BY),
        StopSaid::Reads(Readiness::Stopped)
    );

    out_of_reach(&store, "tern", at.as_millisecond(), None, i64::MAX);
    assert_eq!(tern(&store).state, Readiness::Stopped, "it stays stopped");

    let unsaid = memory::Memory::default();
    tern_carrying(&unsaid, false);
    assert_eq!(
        stopped_unheld(&unsaid, "tern", at, BY),
        StopSaid::Reads(Readiness::Unreachable)
    );
    let said = tern(&unsaid);
    assert_eq!(
        (said.state, said.stopped),
        (Readiness::Unreachable, None),
        "one that declared nothing is out of reach, with nothing said of a stop"
    );
}

/// Once its way in says anything else of a stopped machine, as turning
/// this machine away, it is no longer known to be stopped, so it reads
/// out of reach, and its refusal reads as it would for any machine;
/// unless a link holds its claim, whose word stands.
#[test]
fn a_stopped_machine_its_way_in_says_otherwise_of_reads_out_of_reach() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    stopped_unheld(&store, "tern", jiff::Timestamp::now(), BY);

    let claim = store
        .claim("tern")
        .expect("claimed")
        .expect("free to claim");
    no_longer_stopped(&store, "tern");
    assert_eq!(tern(&store).state, Readiness::Stopped, "its link holds it");
    drop(claim);

    no_longer_stopped(&store, "tern");
    let said = tern(&store);
    assert_eq!(
        (said.state, said.stopped),
        (Readiness::Unreachable, None),
        "it reads out of reach, with nothing said of a stop"
    );
}

/// A made machine said stopped reads stopped too, rather than leaving;
/// one a link holds stays as that link says.
#[test]
fn a_made_machine_said_stopped_stays_stopped() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let at = jiff::Timestamp::now();

    let claim = store
        .claim("tern")
        .expect("claimed")
        .expect("free to claim");
    assert_eq!(
        stopped(&store, "tern", at, BY),
        StopSaid::Held,
        "a link holds it"
    );
    assert_eq!(tern(&store).state, Readiness::Ready, "it stands ready");
    assert_eq!(carried_by(&store, "tern"), 1, "and keeps its session");
    drop(claim);

    assert_eq!(
        stopped(&store, "tern", at, BY),
        StopSaid::Reads(Readiness::Stopped)
    );
    let said = tern(&store);
    assert_eq!(said.state, Readiness::Stopped, "it reads stopped");
    assert_eq!(
        said.declared.and_then(|declared| declared.leaves_at),
        None,
        "and doesn't leave"
    );
    assert_eq!(carried_by(&store, "tern"), 0, "its sessions are let go");
}
