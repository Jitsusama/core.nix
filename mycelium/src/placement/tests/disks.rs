//! What a machine's work disk, where it says one, lays on it: ranked
//! after the machines that read under once 63% of it is used or under
//! 150 GiB of it is free, by the key a home's disk filling goes by,
//! and taking no new work from 70% used, by the key a home's disk
//! critically full goes by, which work that frees it may tolerate.
//! Where every machine reads so a start is refused at once, never
//! left to wait, so a machine is made for it or its asker is told.

use super::{
    DISK_FILLING, DISK_FULL, Machine, Need, Placement, machine, needing, offer, place, placed,
    said, taints, to_make,
};
use crate::declared::Effect;
use crate::disk::Band;
use crate::facts::WorkDisk;
use crate::guarded::Guarded;

/// A GiB, in bytes.
const GIB: u64 = 1 << 30;

/// `machine` saying a work disk of `size` bytes with `free` of them
/// free to write.
fn working_on(mut machine: Machine, size: u64, free: u64) -> Machine {
    machine.work_disk = Some(WorkDisk { size, free });
    machine
}

/// Why `machine` carries the taint keyed `key`, and to what effect,
/// where it carries one.
fn laid(machine: &Machine, key: &str) -> Option<(Effect, String)> {
    taints(machine)
        .into_iter()
        .find(|taint| taint.key == key)
        .map(|taint| (taint.effect, taint.why))
}

/// A cloud machine `name`, idle, whose work disk of 1000 GiB has
/// `free` GiB free.
fn cloud(name: &str, free: u64) -> Machine {
    let mut cloud = machine(name, "linux", 30, &[]);
    cloud.declared.as_mut().expect("declared").costs_money = true;
    working_on(cloud, 1000 * GIB, free * GIB)
}

#[test]
fn a_work_disk_63_hundredths_used_would_rather_not_take_work() {
    let skiff = working_on(machine("skiff", "linux", 30, &[]), 1000 * GIB, 370 * GIB);
    assert_eq!(
        laid(&skiff, DISK_FILLING),
        Some((
            Effect::PreferNot,
            "its work disk is filling, 63% used with 370 GiB free".to_owned()
        )),
        "at 63% used it is filling, by the key a home's disk filling goes by"
    );
    assert_eq!(laid(&skiff, DISK_FULL), None, "and refuses nothing yet");
}

#[test]
fn a_work_disk_with_under_150_gib_free_would_rather_not_take_work() {
    let skiff = working_on(machine("skiff", "linux", 30, &[]), 300 * GIB, 150 * GIB - 1);
    assert_eq!(
        laid(&skiff, DISK_FILLING),
        Some((
            Effect::PreferNot,
            "its work disk is filling, 50% used with 149 GiB free".to_owned()
        )),
        "half used, but a byte under 150 GiB free, it is filling"
    );
    assert_eq!(laid(&skiff, DISK_FULL), None, "and refuses nothing");
}

#[test]
fn a_machine_whose_work_disk_is_filling_is_ranked_after_one_that_reads_under() {
    let filling = working_on(machine("kestrel", "linux", 60, &[]), 1000 * GIB, 370 * GIB);
    let under = working_on(machine("tern", "linux", 30, &[]), 1000 * GIB, 371 * GIB);
    assert_eq!(
        placed(&place(&needing(Vec::new()), &[filling.clone(), under])),
        Some("tern"),
        "though kestrel has twice the memory free"
    );
    assert_eq!(
        placed(&place(&needing(Vec::new()), &[filling])),
        Some("kestrel"),
        "and alone it takes the work still: it is ranked, never refused"
    );
}

#[test]
fn a_work_disk_filling_weighs_whole_where_its_homes_disk_only_fills() {
    let mut both = working_on(machine("kestrel", "linux", 60, &[]), 1000 * GIB, 370 * GIB);
    both.disk_band = Some(Band::Filling);
    let under = machine("tern", "linux", 30, &[]);
    assert_eq!(
        placed(&place(&needing(Vec::new()), &[both, under])),
        Some("tern"),
        "a guard clearing its home's disk lightens nothing of its work disk"
    );
}

#[test]
fn a_work_disk_70_hundredths_used_takes_no_new_work() {
    let skiff = working_on(machine("skiff", "linux", 30, &[]), 1000 * GIB, 300 * GIB);
    assert_eq!(
        laid(&skiff, DISK_FULL),
        Some((
            Effect::Never,
            "its work disk is 70% used and takes no new work from 70% (work that frees it may \
             tolerate disk-full)"
                .to_owned()
        )),
        "at 70% used it refuses, by the key a home's disk critically full goes by"
    );
    assert_eq!(
        laid(&skiff, DISK_FILLING).map(|(effect, _)| effect),
        Some(Effect::PreferNot),
        "and is filling too, so work tolerating the refusal alone still weighs it"
    );
    let lone = [skiff];
    assert_eq!(
        placed(&place(&needing(Vec::new()), &lone)),
        None,
        "so no new work goes there"
    );
    let mut filling = needing(Vec::new());
    filling.tolerates = vec![DISK_FILLING.to_owned()];
    assert_eq!(
        placed(&place(&filling, &lone)),
        None,
        "minding no filling disk isn't minding no full one"
    );
    let mut frees = needing(Vec::new());
    frees.tolerates = vec![DISK_FULL.to_owned()];
    assert_eq!(
        placed(&place(&frees, &lone)),
        Some("skiff"),
        "but work that frees it, tolerating the key, lands"
    );
}

#[test]
fn where_every_work_disk_is_full_a_start_is_refused_at_once_and_a_machine_is_made() {
    let realm = [cloud("kestrel", 300), cloud("tern", 250)];
    let mut work = needing(vec![Need::Cloud]);
    work.may_wait = true;
    let Placement::Refused { misses } = place(&work, &realm) else {
        panic!("work that may wait is refused at once all the same, never left pending")
    };
    assert_eq!(
        said(&misses),
        "kestrel refuses: its work disk is 70% used and takes no new work from 70% (work that \
         frees it may tolerate disk-full); tern refuses: its work disk is 75% used and takes \
         no new work from 70% (work that frees it may tolerate disk-full)",
        "each machine's refusal says its work disk, for the asker to read"
    );
    let mut large = offer("large", "1.0", None, &[]);
    large.facts.declared.as_mut().expect("declared").costs_money = true;
    assert_eq!(
        to_make(&work, false, &[large], &realm, &Guarded::of(&[])).map(|made| made.shape.as_str()),
        Ok("large"),
        "and a machine is made of an offer that would take it"
    );
}
