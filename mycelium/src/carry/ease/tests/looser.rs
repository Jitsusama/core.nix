//! Where a session would land looser: what the look says of it.
//!
//! The look judges ground as the machine it eases, by that machine's
//! name and what it declares, in three places: of each machine before
//! any session is asked, of the start that would bring a session back,
//! and of the carry itself. Each case eases osprey with tern alone
//! beside it, tern's fenced session opening a builder osprey's
//! doesn't, and holds whole why the look carries its one session
//! nowhere.

use super::*;

/// Tern, lightly loaded, declaring `kinds`, its fenced session opening the
/// builder `cloud` too, which osprey's doesn't.
fn tern_opening_cloud(kinds: &[Kind]) -> Machine {
    let mut tern = machine("tern", 4.6);
    let mut declared = declaring(kinds);
    let fenced = declared
        .fence
        .as_mut()
        .and_then(|fences| fences.get_mut(&Kind::Fence))
        .expect("a fenced session's doors");
    fenced.builders.insert("cloud".to_owned());
    tern.declared = Some(declared);
    tern
}

/// A session of osprey's, as [`cell`] makes skiff's, running in `fence`.
pub(super) fn on_osprey(fence: Kind) -> Cell {
    let mut cell = cell("s1");
    cell.session.machine = "osprey".to_owned();
    cell.fence = Some(fence);
    cell
}

/// What osprey's node remembers, eleven minutes over in `realm`, its
/// record of carries not read.
pub(super) fn over_on_osprey(realm: &[Machine]) -> History {
    let mut history = History::default();
    history.read("osprey", &reading(realm, ago(11)));
    history.read("osprey", &reading(realm, now()));
    history
}

/// Why osprey's look, in `realm` and remembering `history`, carries
/// `cell` nowhere.
pub(super) fn osprey_keeps(realm: &[Machine], cell: Cell, history: &History) -> String {
    let declared = declaring(&[Kind::None, Kind::Fence]);
    let here = Here {
        name: "osprey",
        declared: Some(&declared),
        machines: realm,
        loads: &Loads::new(),
        workers: &["tern".to_owned()].into(),
        guarded: &Guarded::of(&["moorage"]),
    };
    let stays = choose(&here, &[cell], &reading(realm, now()), history, now());
    why_not(&stays).to_owned()
}

/// Why osprey's look, eleven minutes over with `tern` alone beside it
/// and having carried none within the day, carries `cell` nowhere.
fn kept_on_osprey(tern: Machine, cell: Cell) -> String {
    let realm = [machine("osprey", 86.0), tern];
    let mut history = over_on_osprey(&realm);
    history.kept_eases(Ok(0));
    osprey_keeps(&realm, cell, &history)
}

#[test]
fn a_carry_to_looser_ground_is_refused_in_the_easing_machines_name() {
    assert_eq!(
        kept_on_osprey(tern_opening_cloud(&[Kind::Fence]), on_osprey(Kind::Fence)),
        "S1: \"tern's fenced session opens builders cloud, which osprey's doesn't, so the \
         session would land looser\"",
        "a fenced session's carry is judged as osprey, which its refusal names"
    );
}

// An unfenced session's own carry lands no looser, since tern's
// unfenced doors are osprey's: it is the start bringing it back, which
// the node asks fenced, that would.
#[test]
fn a_start_back_on_looser_ground_is_refused_in_the_easing_machines_name() {
    let tern = tern_opening_cloud(&[Kind::None, Kind::Fence]);
    assert_eq!(
        kept_on_osprey(tern, on_osprey(Kind::None)),
        "S1: \"tern's fenced session opens builders cloud, which osprey's doesn't, so the \
         session would land looser: this node, which asks its start, shows no session \
         unfenced, and starts it fenced at the least\"",
        "the start that brings an unfenced session back is judged as osprey, which its \
         refusal names"
    );
}

// A Mac whose node fences no held start has no fenced session brought
// back to it, so only an unfenced one might go, and its start would
// land looser: no session at all goes there, and the look says why of
// the machine, ahead of any session.
#[test]
fn a_machine_left_out_as_looser_ground_is_left_out_in_the_easing_machines_name() {
    let mut tern = tern_opening_cloud(&[Kind::None, Kind::Fence]);
    tern.system = Some("macos".to_owned());
    assert_eq!(
        kept_on_osprey(tern, on_osprey(Kind::Fence)),
        "\"tern's fenced session opens builders cloud, which osprey's doesn't, so the \
         session would land looser: this node, which asks its start, shows no session \
         unfenced, and starts it fenced at the least\"",
        "a machine no session goes to is judged as osprey, which the why it is left out \
         for names"
    );
}
