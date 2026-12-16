//! A machine whose work disk is nearly full: what the look says of it.
//!
//! A carried session writes on the work disk of the machine it lands
//! on, so a look carries to none that says seven tenths of that disk
//! used: placement refuses new work there, and the look says a byte
//! past it in words of its own. Each case eases skiff, over its limit, and holds
//! where its one session goes, or the whole of why it goes nowhere.

use super::*;
use crate::facts::WorkDisk;

/// Seven tenths of a work disk of 500 GiB, in bytes.
const SEVEN_TENTHS: u64 = 350 << 30;

/// `machine`, saying a work disk of 500 GiB with `used` bytes of it
/// written.
fn having_used(mut machine: Machine, used: u64) -> Machine {
    let size = 500 << 30;
    machine.work_disk = Some(WorkDisk {
        size,
        free: size - used,
    });
    machine
}

/// What skiff's look, eleven minutes over, chooses for its one
/// session beside `others`.
fn beside(others: &[Machine]) -> Choice {
    let mut realm = vec![machine("skiff", 86.0)];
    realm.extend_from_slice(others);
    chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
}

#[test]
fn a_machine_takes_a_carried_session_until_seven_tenths_of_its_work_disk_is_used() {
    let under = having_used(machine("tern", 4.6), SEVEN_TENTHS - 1);
    assert_eq!(
        carries(&beside(&[under])),
        Some(("s1", "tern")),
        "a byte short of seven tenths of its work disk used, tern takes it"
    );
    let at = having_used(machine("tern", 4.6), SEVEN_TENTHS);
    let why = why_not(&beside(&[at])).to_owned();
    assert!(
        why.contains("its work disk is 70% used and takes no new work from 70%"),
        "at seven tenths tern takes none, refused as placement refuses new work there: {why}"
    );
    let past = having_used(machine("tern", 4.6), SEVEN_TENTHS + 1);
    assert_eq!(
        why_not(&beside(&[past])),
        "\"tern's work disk is more than 70% used, so a session carried there may find no \
         space to write\"",
        "a byte past seven tenths, tern takes none, and the look says why of it by name"
    );
}

#[test]
fn a_session_goes_to_a_busier_machine_where_the_idlest_has_a_work_disk_nearly_full() {
    let full = having_used(machine("tern", 4.6), 499 << 30);
    let busier = having_used(machine("osprey", 20.0), 1 << 30);
    assert_eq!(
        carries(&beside(&[full, busier])),
        Some(("s1", "osprey")),
        "tern, idlest, has a GiB of its work disk left, so osprey takes it"
    );
}

#[test]
fn a_machine_whose_work_disk_has_nothing_free_takes_no_carried_session() {
    let full = having_used(machine("tern", 4.6), 500 << 30);
    assert_eq!(
        why_not(&beside(&[full])),
        "\"tern's work disk is more than 70% used, so a session carried there may find no \
         space to write\"",
        "a work disk with nothing free is past seven tenths as any other is"
    );
}
