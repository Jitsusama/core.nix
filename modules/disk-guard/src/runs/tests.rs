//! The cases of the stretches a tally gathers that read how many it
//! holds, which no count says.

use super::{GATHERED, Stretches};

// A run a thousand snapshots read the same stretches of: held once for
// each, the tally of a disk snapshotted nightly would take a gigabyte
// for one perforated run, in the guard itself.
#[test]
fn the_stretches_many_places_read_alike_are_held_once_however_many_read_them() {
    let each = GATHERED / 2;
    let mut read = Stretches::default();
    read.clear();
    let mut most = 0;
    for _place in 0..8 {
        for at in 0..each as u64 {
            read.push(at * 8192, 4096);
            most = most.max(read.read.len());
        }
    }
    assert!(
        most <= GATHERED,
        "{most} stretches were held at once, of {each} that differ"
    );
    assert_eq!(
        read.joined().len(),
        each,
        "each stretch that differs is kept, and once"
    );
}

// Stretches that never meet can't be joined: joining them again at
// every one added would sort a hundred thousand of them as many times.
#[test]
fn stretches_that_dont_meet_are_joined_again_only_once_twice_as_many_are_held() {
    let mut read = Stretches::default();
    read.clear();
    let last = 2 * GATHERED as u64 - 1;
    for at in 0..last {
        read.push(at * 8192, 4096);
    }
    assert_eq!(
        read.join_at,
        2 * GATHERED,
        "they were joined once, and not again at any stretch added since: the next joining \
         comes no sooner than twice what the last left"
    );
    read.push(last * 8192, 4096);
    assert_eq!(
        read.join_at,
        4 * GATHERED,
        "and then at twice as many again"
    );
}
