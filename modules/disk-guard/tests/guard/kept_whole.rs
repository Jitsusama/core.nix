//! The last whole count of a disk, kept beside a count of it that
//! isn't whole: a part never leaves a disk with no whole count that
//! had one.

use disk_guard::accounting::{Counted, KEPT_WHOLE, keep, kept, kept_whole};
use std::path::Path;

const AT: f64 = 1_797_500_000.0;
const DAY: f64 = 86_400.0;

/// A count of the disk numbered `disk`, ended `days` after the first,
/// whole or not.
fn counted(disk: u64, days: f64, whole: bool) -> Counted {
    let mut counted = super::accounting::counted(disk, AT + days * DAY);
    counted.whole = whole;
    counted
}

/// Each count kept in `state` and each last whole one beside them, as
/// its disk, the day it ended and whether it is whole.
fn held(state: &Path) -> [Vec<(u64, f64, bool)>; 2] {
    [kept(state), kept_whole(state)].map(|counts| {
        let said = |count: &Counted| (count.disk, (count.at - AT) / DAY, count.whole);
        let mut said: Vec<_> = counts.iter().map(said).collect();
        said.sort_by(|one, other| one.partial_cmp(other).unwrap());
        said
    })
}

#[test]
fn a_count_that_isnt_whole_leaves_the_disk_s_last_whole_one_beside_it() {
    let state = tempfile::tempdir().unwrap();
    let state = state.path();
    keep(state, counted(7, 0.0, true)).unwrap();
    keep(state, counted(8, 0.0, true)).unwrap();
    assert_eq!(
        (held(state), state.join(KEPT_WHOLE).exists()),
        ([vec![(7, 0.0, true), (8, 0.0, true)], vec![]], false),
        "whole counts alone kept a last whole one aside, or wrote a file for none"
    );
    keep(state, counted(7, 1.0, false)).unwrap();
    assert_eq!(
        held(state),
        [vec![(7, 1.0, false), (8, 0.0, true)], vec![(7, 0.0, true)]],
        "a part didn't take the whole count's place, or the whole one it took the \
         place of wasn't kept beside it"
    );
    keep(state, counted(7, 2.0, false)).unwrap();
    keep(state, counted(8, 2.0, false)).unwrap();
    assert_eq!(
        held(state),
        [
            vec![(7, 2.0, false), (8, 2.0, false)],
            vec![(7, 0.0, true), (8, 0.0, true)]
        ],
        "a second part lost the disk's last whole count, or a part of one disk \
         lost another's"
    );
}

#[test]
fn a_whole_count_kept_again_lets_the_one_kept_aside_go() {
    let state = tempfile::tempdir().unwrap();
    let state = state.path();
    for (disk, days, whole) in [(7, 0.0, true), (8, 0.0, true), (7, 1.0, false)] {
        keep(state, counted(disk, days, whole)).unwrap();
    }
    keep(state, counted(8, 1.0, false)).unwrap();
    keep(state, counted(7, 2.0, true)).unwrap();
    assert_eq!(
        held(state),
        [vec![(7, 2.0, true), (8, 1.0, false)], vec![(8, 0.0, true)]],
        "a whole count kept again left the older whole one aside, or took another \
         disk's with it"
    );
    keep(state, counted(8, 2.0, true)).unwrap();
    assert_eq!(
        (held(state), state.join(KEPT_WHOLE).exists()),
        ([vec![(7, 2.0, true), (8, 2.0, true)], vec![]], false),
        "the file of last whole counts stayed once every disk's count was whole"
    );
}

#[test]
fn a_last_whole_count_goes_thirty_days_on_as_any_count_does() {
    let state = tempfile::tempdir().unwrap();
    let state = state.path();
    keep(state, counted(7, 0.0, true)).unwrap();
    keep(state, counted(7, 1.0, false)).unwrap();
    keep(state, counted(7, 29.5, false)).unwrap();
    assert_eq!(
        held(state),
        [vec![(7, 29.5, false)], vec![(7, 0.0, true)]],
        "a last whole count went before thirty days were out"
    );
    keep(state, counted(7, 30.5, false)).unwrap();
    assert_eq!(
        (held(state), state.join(KEPT_WHOLE).exists()),
        ([vec![(7, 30.5, false)], vec![]], false),
        "a last whole count made thirty days before the one kept stayed"
    );
}
