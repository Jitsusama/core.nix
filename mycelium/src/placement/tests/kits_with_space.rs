//! A kit's newness orders machines only where they have space: one
//! short of spare processors or memory, or carrying as many starts
//! its record doesn't yet show as a machine to fill may, is weighed as
//! a machine whose kit is unheard.

use super::{
    Kits, Loads, Machine, Need, Weights, Work, carrying, decide_at, first, heard_in_turn, needing,
    now,
};

/// The kit heard first, and the one heard two days on.
const OLDER: &str = "/nix/store/aaaa-kit-1";
const NEWER: &str = "/nix/store/bbbb-kit-2";

/// `one` with `share` of its processors busy, as its node says it.
fn busy(mut one: Machine, share: f64) -> Machine {
    one.cpu.busy = Some(share);
    one
}

/// Which of `realm` may take `work` as `weights` weigh it, each with
/// a chance of it, where the kit of its first machine was heard two
/// days before the others' and each machine carries its `loads`.
fn drawn(work: &Work, realm: &[Machine], loads: &Loads, weights: &Weights) -> Vec<String> {
    let (older, _) = realm.split_first().expect("a realm of machines");
    let kits: Kits = heard_in_turn(std::slice::from_ref(older), realm);
    let heard = (&[][..], &kits);
    let decision = decide_at(work, realm, loads, heard, now(), &mut first, weights);
    (decision.judged.into_iter())
        .filter(|one| one.chance > 0.0)
        .map(|one| one.machine)
        .collect()
}

// A machine without space is weighed as one naming no kit, so beside
// a machine that names none neither goes first by a kit and the two
// go by headroom.
#[test]
fn a_kit_with_no_space_counts_for_nothing_beside_a_machine_naming_no_kit() {
    let mut bare = busy(carrying("osprey", 17, OLDER), 0.5);
    bare.kit = None;
    let realm = [bare, busy(carrying("tern", 60, NEWER), 0.8)];
    assert_eq!(
        drawn(
            &needing(vec![Need::Cloud]),
            &realm,
            &Loads::new(),
            &Weights::STARTING
        ),
        ["tern"],
        "the machine with the more headroom, though its processors are short of a quarter \
         spare and the other names no kit"
    );
}

// A kit refused goes last still where its machine has no space: it
// is weighed as refused, after a kit unheard, whatever its headroom.
#[test]
fn a_refused_kit_with_no_space_goes_after_another_with_none() {
    let mut refused = busy(carrying("kestrel", 60, "/srv/kit"), 0.8);
    refused.kit.as_mut().expect("a kit").refused = Some("it isn't in the store".to_owned());
    let realm = [busy(carrying("osprey", 17, OLDER), 0.8), refused];
    assert_eq!(
        drawn(
            &needing(vec![Need::Cloud]),
            &realm,
            &Loads::new(),
            &Weights::STARTING
        ),
        ["osprey"],
        "the machine whose kit is not refused, though the refused one has the more headroom"
    );
}
