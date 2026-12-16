//! Looks under a held pause lock that couldn't list every machine,
//! as where a realm's node is down while Joel's stop on everything
//! is kept from a machine: which of them count toward the three
//! looks on end that are told of, and what time they span.

use std::fs;

use pineapple::pause::carry::Carrier;

use super::super::locked::held;
use super::super::{FORKS, machine, scratch};
use super::naming;
use super::pressing::pressed_so_far;

/// When looks under a held lock, each at a time and listing the
/// machines running sessions or failing to, told that the stop
/// pressed under the scratch folder `name` with `machines` named
/// was left alone. A look that fails to list asks the lock `late`
/// milliseconds after it began.
fn told_through(name: &str, machines: &[&str], looks: &[(u64, bool)], late: u64) -> Vec<u64> {
    let state = scratch(name);
    pressed_so_far(&state, 5_000);
    let named = naming(machines);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let _holder = held(&state);
    let mut told = Vec::new();
    for &(at, lists) in looks {
        here.refusing = (!lists).then_some("sessions");
        (here.clock, here.tick) = ((!lists).then_some(at), late);
        let _forks = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (_, listing) = carrier.carry(&named, &state, "here", at, &mut here);
        assert_eq!(listing.is_empty(), lists, "{name}: what was listed at {at}");
        if !carrier.take_passed_over().is_empty() {
            told.push(at);
        }
    }
    let _ = fs::remove_dir_all(&state);
    told
}

#[test]
fn a_look_under_the_held_lock_that_couldnt_list_every_machine_counts_only_one_it_finds_owed() {
    let once = [
        (1_000, true),
        (31_000, false),
        (61_000, true),
        (62_000, true),
    ];
    let never = [(1_000, false), (31_000, false), (61_000, false)];
    let by_turns: Vec<(u64, bool)> = (0..=24)
        .map(|look| (1_000 + look * 30_000, look % 12 == 0))
        .collect();
    let slow = [
        (1_000, true),
        (31_000, false),
        (360_000, true),
        (361_000, true),
    ];

    let told = (
        told_through("node-pressing-passed-unlisted", &[], &once, 0),
        told_through("node-pressing-passed-unlisted-owed", &["room"], &never, 0),
        told_through("node-pressing-passed-unlisted-long", &[], &by_turns, 0),
        told_through("node-pressing-passed-unlisted-slow", &[], &slow, 269_000),
    );

    assert_eq!(
        told,
        (vec![62_000], vec![61_000], vec![721_000], vec![361_000]),
        "a look under the held lock that couldn't list the machines running sessions \
         and finds none owed can't say none is, so it neither counts toward the \
         three looks on end nor ends them, and the Mac is told of at the third look \
         that lists it; one that still finds a machine owed, as the room the plan \
         names, counts; looks that list once in six minutes count the time \
         between, the looks that couldn't list having met the holder too; and \
         one that began half a minute after the first and asked the lock at five \
         minutes is stamped as the lock was asked, a minute before the next, so \
         none of the six minutes is left out"
    );
}
