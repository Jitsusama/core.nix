//! A work disk filling as a tier of the order and no weight of it: a
//! machine heard with room whose work disk is past its first line
//! goes after every machine heard with room whose isn't, whatever its
//! kit, the preferences it meets and its headroom; where each machine
//! heard with room is so, the one with the most of its work disk free
//! takes the work, by no draw; and each machine's judgement says
//! whether it went after so.

use serde_json::{Value, json};

use super::{
    DISK_FILLING, Decision, Judgement, Kits, Limit, Loads, Machine, Need, Weights, Work, decide_at,
    first, heard_in_turn, machine, made_carrying, needing, now, over, place, placed,
};
use crate::facts::WorkDisk;

/// A GiB, in bytes.
const GIB: u64 = 1 << 30;

/// The kit heard first, and the one heard two days on.
const OLDER: &str = "/nix/store/aaaa-kit-1";
const NEWER: &str = "/nix/store/bbbb-kit-2";

/// `machine` saying a work disk of 1000 GiB with `free` GiB of it
/// free: filling from 370 down, and under both lines from 371 up.
fn with_work_free(mut machine: Machine, free: u64) -> Machine {
    machine.work_disk = Some(WorkDisk {
        size: 1000 * GIB,
        free: free * GIB,
    });
    machine
}

/// How `work` is decided among `realm` with `kits` heard, the first
/// of those the draw is among chosen.
fn decided(work: &Work, realm: &[Machine], kits: &Kits) -> Decision {
    let (loads, heard) = (Loads::new(), (&[][..], kits));
    decide_at(
        work,
        realm,
        &loads,
        heard,
        now(),
        &mut first,
        &Weights::STARTING,
    )
}

/// Each machine of `decision` with a chance of the work, and its
/// chance.
fn drawn(decision: &Decision) -> Vec<(&str, f64)> {
    (decision.judged.iter())
        .filter(|one| one.chance > 0.0)
        .map(|one| (one.machine.as_str(), one.chance))
        .collect()
}

// What a node did: work needing a cloud machine went to the one whose
// kit was newest, its work disk 63% used, past two of an older kit
// with four times its headroom whose work disks read under. A kit's
// newness is weighed ahead of headroom, where a disk filling was only
// a weight.
#[test]
fn a_newest_kit_whose_work_disk_is_filling_goes_after_older_kits_that_read_under() {
    let older = [
        with_work_free(made_carrying("kestrel", 30, OLDER), 430),
        with_work_free(made_carrying("osprey", 30, OLDER), 400),
    ];
    let newest = with_work_free(made_carrying("tern", 60, NEWER), 370);
    let realm = [older[0].clone(), older[1].clone(), newest];
    let kits = heard_in_turn(&older, &realm);
    let decision = decided(&needing(vec![Need::Cloud]), &realm, &kits);
    assert_eq!(
        drawn(&decision),
        [("kestrel", 0.5), ("osprey", 0.5)],
        "the two that read under, drawn among as they were, and never tern, though its kit \
         is the newest and it has twice their memory free"
    );
}

#[test]
fn a_preference_only_a_filling_machine_meets_brings_it_ahead_of_none_that_reads_under() {
    let filling = with_work_free(machine("kestrel", "linux", 60, &["basin"]), 370);
    let under = with_work_free(machine("tern", "linux", 30, &[]), 371);
    let mut work = needing(Vec::new());
    work.prefers = vec![Need::Reach("basin".to_owned())];
    assert_eq!(
        placed(&place(&work, &[filling.clone(), under])),
        Some("tern"),
        "the one that reads under, though kestrel alone reaches what the work prefers"
    );
    assert_eq!(
        placed(&place(&work, &[filling])),
        Some("kestrel"),
        "and alone the filling one takes it still: a tier refuses nothing"
    );
}

// Among machines that are all filling the worry is the disk, so the
// one with the most of it free takes the work whatever else it has,
// and takes it surely: a draw would send some of a burst to a fuller
// disk.
#[test]
fn where_each_machine_heard_with_room_is_filling_the_most_free_takes_the_work_by_no_draw() {
    let mut hot = with_work_free(machine("skiff", "linux", 60, &[]), 900);
    hot.room.as_mut().expect("a room").saturated = Some(true);
    let realm = [
        with_work_free(machine("kestrel", "linux", 60, &[]), 200),
        with_work_free(machine("osprey", "linux", 30, &[]), 369),
        with_work_free(machine("tern", "linux", 30, &[]), 368),
        hot,
    ];
    let decision = decided(&needing(Vec::new()), &realm, &Kits::default());
    assert_eq!(
        drawn(&decision),
        [("osprey", 1.0)],
        "osprey, with the most of its work disk free of the three heard with room: not \
         kestrel, with twice its memory free, nor tern, as good but for a GiB of disk, nor \
         skiff, under both lines but saturated"
    );
}

// A disk short of full is a softer line than a machine that can't
// run the work well: a machine heard with room takes work before one
// over a limit, saturated or unheard, its work disk filling or not,
// so no work piles on a machine that stalls it while disks short of
// the line that refuses stand idle.
#[test]
fn a_filling_machine_heard_with_room_goes_before_one_over_saturated_or_unheard() {
    let filling = with_work_free(machine("kestrel", "linux", 30, &[]), 370);
    let under = || with_work_free(machine("tern", "linux", 60, &[]), 900);
    let mut hot = under();
    hot.room.as_mut().expect("a room").saturated = Some(true);
    let mut silent = under();
    silent.room.as_mut().expect("a room").said_at = "2026-10-29T05:50:00Z".to_owned();
    let rest = [
        (over(under(), &[Limit::Cpu]), "over a limit of its queue's"),
        (hot, "saturated"),
        (silent, "unheard"),
    ];
    for (other, how) in rest {
        assert_eq!(
            placed(&place(&needing(Vec::new()), &[other, filling.clone()])),
            Some("kestrel"),
            "kestrel, its work disk filling, before tern, under both lines but {how}"
        );
    }
}

// The tier is a work disk's alone. A home's disk its guard says is
// filling lays the same key, and its guard clears what has waited a
// while, so it only weighs, and lightly.
#[test]
fn a_homes_disk_its_guard_says_is_filling_only_weighs() {
    let mut guarded = machine("kestrel", "linux", 60, &[]);
    guarded.disk_band = Some(crate::disk::Band::Filling);
    let plain = machine("tern", "linux", 30, &[]);
    assert_eq!(
        placed(&place(&needing(Vec::new()), &[guarded, plain])),
        Some("kestrel"),
        "with twice the memory free it goes first, though its guard says its disk is filling"
    );
}

#[test]
fn work_that_tolerates_a_disk_filling_goes_where_it_would_with_none() {
    let filling = with_work_free(machine("kestrel", "linux", 60, &[]), 370);
    let under = with_work_free(machine("tern", "linux", 30, &[]), 371);
    let mut tolerant = needing(Vec::new());
    tolerant.tolerates = vec![DISK_FILLING.to_owned()];
    assert_eq!(
        placed(&place(&tolerant, &[filling, under])),
        Some("kestrel"),
        "the machine with the more headroom, its work disk filling: the key is the work's to \
         tolerate, and tolerating it lifts the tier with the weight"
    );
}

/// What the log keeps of how `realm` was judged for `work`.
fn kept(work: &Work, realm: &[Machine]) -> Value {
    let decision = decided(work, realm, &Kits::default());
    serde_json::to_value(&decision.judged).expect("judgements are said as JSON")
}

// The line says which machines were ordered after for their work
// disks, so a reader counts a start that went to one while another
// stood without it from the line alone. Only a machine the tier
// ordered says so: not one saturated, ordered as it was, nor one
// whose home's disk its guard says is filling, which only weighs,
// nor any where the work tolerates the key.
#[test]
fn a_judgement_says_its_machine_went_after_for_its_work_disk() {
    let mut hot = with_work_free(machine("skiff", "linux", 30, &[]), 370);
    hot.room.as_mut().expect("a room").saturated = Some(true);
    let mut guarded = machine("osprey", "linux", 30, &[]);
    guarded.disk_band = Some(crate::disk::Band::Filling);
    let realm = [
        with_work_free(machine("kestrel", "linux", 30, &[]), 370),
        with_work_free(machine("tern", "linux", 30, &[]), 371),
        hot,
        guarded,
    ];
    let judged = kept(&needing(Vec::new()), &realm);
    let says =
        |judged: &Value, at: usize| judged.pointer(&format!("/{at}/work_disk_filling")).cloned();
    assert_eq!(
        [0, 1, 2, 3].map(|at| says(&judged, at)),
        [Some(json!(true)), None, None, None],
        "kestrel alone, heard with room and past its work disk's first line: {judged}"
    );
    let mut tolerant = needing(Vec::new());
    tolerant.tolerates = vec![DISK_FILLING.to_owned()];
    let judged = kept(&tolerant, &realm);
    assert_eq!(
        says(&judged, 0),
        None,
        "nor kestrel, for work that minds no disk filling: {judged}"
    );
    let read: Vec<Judgement> = serde_json::from_value(judged).expect("a line without the key");
    assert_eq!(
        says(&serde_json::to_value(&read).expect("said again"), 0),
        None,
        "and a line kept without the key reads as not ordered so, and says none again"
    );
}
