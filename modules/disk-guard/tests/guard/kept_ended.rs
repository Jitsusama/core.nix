//! What a count told to end had read of a disk, kept apart from the
//! counts that ran to their end: a part never takes a count's place,
//! and goes once a count of its disk is kept again.

use disk_guard::accounting::{Counted, KEPT, KEPT_ENDED, keep, kept, kept_ended};
use std::path::Path;

const AT: f64 = 1_797_500_000.0;
const DAY: f64 = 86_400.0;

/// A count of the disk numbered `disk`, ended `days` after the first:
/// one told to end, which isn't whole, or one that ran to its end.
fn counted(disk: u64, days: f64, ended: bool) -> Counted {
    let mut counted = super::accounting::counted(disk, AT + days * DAY);
    counted.whole = !ended;
    counted.ended = ended;
    counted
}

/// Each count kept in `state` and each part beside them, as its disk
/// and the day it ended.
fn held(state: &Path) -> [Vec<(u64, f64)>; 2] {
    [kept(state), kept_ended(state)].map(|counts| {
        let said = |count: &Counted| (count.disk, (count.at - AT) / DAY);
        let mut said: Vec<_> = counts.iter().map(said).collect();
        said.sort_by(|one, other| one.partial_cmp(other).unwrap());
        said
    })
}

#[test]
fn a_count_told_to_end_is_kept_apart_and_never_in_a_count_s_place() {
    let state = tempfile::tempdir().unwrap();
    let state = state.path();
    keep(state, counted(9, 0.0, true)).unwrap();
    assert_eq!(
        (held(state), state.join(KEPT).exists()),
        ([vec![], vec![(9, 0.0)]], false),
        "a part of a disk never counted was kept as its count, or wrote the counts' \
         file for none"
    );
    keep(state, counted(7, 0.0, false)).unwrap();
    keep(state, counted(8, 0.0, false)).unwrap();
    keep(state, counted(7, 1.0, true)).unwrap();
    assert_eq!(
        held(state),
        [vec![(7, 0.0), (8, 0.0)], vec![(7, 1.0), (9, 0.0)]],
        "a part took the place of the count kept of its disk, or wasn't kept beside it"
    );
    keep(state, counted(7, 2.0, true)).unwrap();
    keep(state, counted(8, 2.0, true)).unwrap();
    assert_eq!(
        held(state),
        [vec![(7, 0.0), (8, 0.0)], vec![(7, 2.0), (8, 2.0), (9, 0.0)]],
        "a second part of a disk didn't take the first's place, or a part of one \
         disk lost another's, or a count"
    );
}

#[test]
fn a_count_that_ran_to_its_end_lets_its_disk_s_part_go() {
    let state = tempfile::tempdir().unwrap();
    let state = state.path();
    for (disk, days, ended) in [(7, 0.0, false), (7, 1.0, true), (8, 1.0, true)] {
        keep(state, counted(disk, days, ended)).unwrap();
    }
    keep(state, counted(7, 2.0, false)).unwrap();
    assert_eq!(
        held(state),
        [vec![(7, 2.0)], vec![(8, 1.0)]],
        "a count kept of a disk left the older part of it beside it, or took \
         another disk's part with it"
    );
    // Short of a root it couldn't read, and run to its end all the same.
    let mut short = counted(8, 2.0, false);
    short.whole = false;
    keep(state, short).unwrap();
    assert_eq!(
        (held(state), state.join(KEPT_ENDED).exists()),
        ([vec![(7, 2.0), (8, 2.0)], vec![]], false),
        "a count that isn't whole for a reason of its own, and ran to its end, was \
         kept as a part; or the parts' file stayed with no part in it"
    );
}

#[test]
fn a_part_goes_thirty_days_on_as_any_count_does_and_ages_no_count() {
    let state = tempfile::tempdir().unwrap();
    let state = state.path();
    keep(state, counted(6, 0.0, false)).unwrap();
    keep(state, counted(7, 0.0, true)).unwrap();
    keep(state, counted(8, 29.5, true)).unwrap();
    assert_eq!(
        held(state),
        [vec![(6, 0.0)], vec![(7, 0.0), (8, 29.5)]],
        "a part went before thirty days were out"
    );
    keep(state, counted(8, 30.5, true)).unwrap();
    assert_eq!(
        held(state),
        [vec![(6, 0.0)], vec![(8, 30.5)]],
        "a part made thirty days before the one kept stayed, or a part let a count \
         go, which only a count kept does"
    );
}

// The folder of the case stands for a disk: a part is of it, of the
// disk numbered next, or walked of a path found on another disk, as
// one kept under a number a restart handed on is.
#[cfg(target_os = "linux")]
#[test]
fn an_account_says_a_part_of_its_disk_kept_since_the_count_it_says() {
    use disk_guard::accounting::{Account, apart};
    let dir = tempfile::tempdir().unwrap();
    let dir = std::fs::canonicalize(dir.path()).unwrap();
    let here = disk_guard::pool::pool(&dir).unwrap();
    let said = || {
        let account = Account::read(&dir, &dir.join("no-swaps"), &dir).unwrap();
        (account.counted_at.map(|at| (at - AT) / DAY), account.notes)
    };
    let mut found = Vec::new();
    keep(&dir, counted(here, 0.0, true)).unwrap();
    found.push(said());
    keep(&dir, counted(here, 1.0, false)).unwrap();
    found.push(said());
    keep(&dir, counted(here, 2.0, true)).unwrap();
    found.push(said());
    keep(&dir, counted(here, 3.0, false)).unwrap();
    keep(&dir, counted(here ^ 1, 4.0, true)).unwrap();
    found.push(said());
    let mut elsewhere = counted(here, 5.0, true);
    elsewhere.walked_of = Some("/dev".into());
    keep(&dir, elsewhere).unwrap();
    found.push(said());
    assert_eq!(
        found,
        [
            (None, vec![apart()]),
            (Some(1.0), vec![]),
            (Some(1.0), vec![apart()]),
            (Some(3.0), vec![]),
            (Some(3.0), vec![]),
        ],
        "an account of a disk with a part and no count, with a count alone, with a \
         part newer than its count, with another disk's part alone and with a part \
         walked of a path on another disk: it says the count kept, never a part's \
         figures, and that a part is kept only of its own disk"
    );
}
