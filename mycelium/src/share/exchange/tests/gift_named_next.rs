//! A quest given or taken back on the machine that made a worker,
//! between two looks of its link to that worker: named to the
//! worker, or named no longer, on the first look after, and the
//! marks read once for however many gifts came between.
//! And a quest a look first says is said with who was given it,
//! though no gift moved since the look before.

use super::passed_by::{FIRST, SECOND};
use super::*;

/// Skiff, where [`FIRST`] is shared and given to kestrel, a worker
/// it made, and osprey was given [`SECOND`]; and what its end of
/// the link to kestrel is made of.
fn made_kestrel() -> (Machine, Machine) {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared(&skiff, FIRST, "# Shared\n");
    for (machine, quest) in [("kestrel", FIRST), ("osprey", SECOND)] {
        let given = skiff.places.give(machine, quest);
        given.expect("the quest given");
    }
    (skiff, kestrel)
}

// A quest this look first says is said with who was given it, so
// the other end never holds the quest for ten looks with none:
// whenever its gifts were made, and though none moved since.
#[test]
fn a_quest_first_said_after_a_look_since_its_gift_is_said_with_who_was_given_it() {
    let (skiff, kestrel) = made_kestrel();
    let mut near = skiff.exchange(&kestrel).judged_by(noting_judge);
    near.made = Made::ByThisEnd;
    near.worker = true;
    let look = |near: &mut Exchange, quests: &[&str]| {
        let said = quests.iter().map(|id| ((*id).to_owned(), Told::default()));
        let mut shares = said.collect();
        near.name_given(&mut shares);
        near.told = shares;
    };
    look(&mut near, &[FIRST]);
    look(&mut near, &[FIRST, SECOND]);

    let given = near.told.get(SECOND).map(|told| &told.given);
    let named: Option<Vec<String>> = given.map(|given| given.iter().cloned().collect());
    assert_eq!(
        named,
        Some(vec!["osprey".to_owned()]),
        "wanted osprey, given the quest before the look before, named as it was first said"
    );
}
