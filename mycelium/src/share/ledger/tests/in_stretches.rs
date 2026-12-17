//! A map by file held in stretches: that it reads as one map does, and
//! what a change of it copies.

use std::collections::BTreeMap;

use super::super::stretches::{MOST, Stretches, copied_keys_here};

/// The key of the file numbered `number`, the numbers' order the
/// keys' own.
fn key(number: u64) -> String {
    format!("record/attachments/note-{number:05}.md")
}

/// A map of the files numbered under `files`, each holding its
/// number, laid in stretches whole.
fn of(files: u64) -> Stretches<u64> {
    (0..files).map(|number| (key(number), number)).collect()
}

/// The next number of a fixed run of them, so a case's changes are
/// the same each time it runs.
fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed >> 33
}

/// Makes one change, chosen by `turn`, in a map in stretches and in the
/// one map beside it.
fn changed(turn: u64, number: u64, held: &mut Stretches<u64>, beside: &mut BTreeMap<String, u64>) {
    let name = key(number);
    match turn % 8 {
        0..=3 => {
            assert_eq!(
                held.insert(name.clone(), turn),
                beside.insert(name, turn),
                "a key given what it holds answers what it held"
            );
        }
        4 | 5 => {
            assert_eq!(
                held.remove(&name),
                beside.remove(&name),
                "a key taken away answers what it held"
            );
        }
        6 => {
            *held.entry(name.clone()).or_default() += 1;
            *beside.entry(name).or_default() += 1;
        }
        _ => {
            if let Some(held) = held.get_mut(&name) {
                *held += 2;
            }
            if let Some(beside) = beside.get_mut(&name) {
                *beside += 2;
            }
        }
    }
}

#[test]
fn a_map_in_stretches_reads_as_one_map_does_through_every_change() {
    let (mut held, mut beside) = (Stretches::new(), BTreeMap::new());
    let mut seed = 7;
    for round in 0..40 {
        for _ in 0..500 {
            let (turn, number) = (next(&mut seed), next(&mut seed) % 3_000);
            changed(turn, number, &mut held, &mut beside);
        }
        if round % 10 == 9 {
            held.retain(|_, held| held % 3 != 0);
            beside.retain(|_, held| *held % 3 != 0);
        }
        let from = key(next(&mut seed) % 3_000);
        assert!(
            held.range(from.clone()..).eq(beside.range(from..)),
            "the keys from one on are the one map's, in its order"
        );
        assert!(held == beside, "it holds what the one map does");
        assert_eq!(held.len(), beside.len(), "and as many keys");
        assert_eq!(
            held.first_key_value().zip(held.last_key_value()),
            beside.first_key_value().zip(beside.last_key_value()),
            "its first and last keys are the one map's"
        );
        let asked = key(next(&mut seed) % 3_000);
        assert_eq!(
            held.get(&asked),
            beside.get(&asked),
            "and a key holds what it holds there"
        );
    }
    assert!(
        held.largest() <= MOST,
        "wanted no stretch past {MOST} keys, and one holds {}",
        held.largest()
    );
    assert!(
        held.stretches() * 8 < held.len(),
        "wanted stretches of more than a few keys each: {} stretches hold {} keys",
        held.stretches(),
        held.len()
    );
}

#[test]
fn a_change_of_one_key_copies_the_stretch_that_holds_it_alone() {
    let mut held = of(2_000);
    let kept = held.clone();
    let before = copied_keys_here();
    held.insert(key(1_000), 7);
    let copied = copied_keys_here() - before;
    assert!(
        (1..=MOST).contains(&copied),
        "wanted one stretch copied, {MOST} keys at most, and {copied} keys were"
    );
    assert_eq!(
        kept.get(&key(1_000)),
        Some(&1_000),
        "the copy kept holds what it held"
    );
    assert_eq!(
        held.get(&key(1_000)),
        Some(&7),
        "and the one changed, the change"
    );
    let apart = (held.apart(&kept).count(), kept.apart(&held).count());
    assert!(
        apart.0 <= MOST && apart.0 == apart.1,
        "wanted the two apart by the one stretch, and they are by {apart:?} keys"
    );
    assert!(held != kept, "and the two are told apart");
}

#[test]
fn a_map_in_stretches_is_written_and_read_as_one_map_is() {
    let beside: BTreeMap<String, u64> = (0..1_000).map(|number| (key(number), number)).collect();
    let held: Stretches<u64> = beside.clone().into();
    let written = serde_json::to_string(&held).expect("written");
    assert_eq!(
        written,
        serde_json::to_string(&beside).expect("written"),
        "it is written as the one map is"
    );
    let read: Stretches<u64> = serde_json::from_str(&written).expect("read");
    assert!(read == beside, "and read back holding what was written");
    assert!(
        read.largest() <= MOST && read.stretches() > 1,
        "wanted it read into stretches of {MOST} keys at most, and {} hold up to {}",
        read.stretches(),
        read.largest()
    );
    assert!(
        read.into_iter().eq(beside),
        "and taken whole, it gives each key with what it held, in order"
    );
}

#[test]
fn keys_taken_away_leave_no_stretch_empty_and_few_small() {
    let mut held = of(2_000);
    assert!(
        held.largest() <= MOST,
        "wanted it laid in stretches of {MOST} keys at most, and one holds {}",
        held.largest()
    );
    for number in (0..2_000).filter(|number| number % 50 != 0) {
        held.remove(&key(number));
    }
    assert_eq!(held.len(), 40, "every fiftieth key is left");
    assert!(
        held.stretches() <= 2,
        "wanted the few keys left joined in a stretch or two, and {} hold them",
        held.stretches()
    );
    assert!(
        held.keys()
            .eq((0..2_000).step_by(50).map(key).collect::<Vec<_>>().iter()),
        "and they read in their order"
    );
    held.retain(|_, _| false);
    assert!(held.is_empty(), "a map that keeps nothing holds no stretch");
}
