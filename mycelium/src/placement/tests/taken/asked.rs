//! Where a machine that costs money is still counted by what its runs
//! said: lent whole, given a share of its host, or measuring nothing.
//! Each held before such a machine was counted by its use, and holds.

use super::{FITS, cores_taken, lacks, now, paid, short};
use crate::room::Lent;

#[test]
fn a_paid_machine_lent_whole_or_given_a_share_of_its_host_counts_what_its_runs_said() {
    let mut lent = paid(8, None, Some(0.25));
    lent.room.as_mut().expect("a room").lent = Some(Lent {
        to: "bench".to_owned(),
        until: "2026-10-29T07:00:00Z".to_owned(),
    });
    assert_eq!(
        (cores_taken(&lent, now()), lacks(&lent, 1)),
        (Some((8, 8.0)), short(1)),
        "its queue turns every other run away, however little the one there uses"
    );

    let mut within = paid(6, None, Some(0.5));
    within.declared.as_mut().expect("declared").cores = Some(8);
    assert_eq!(
        (
            cores_taken(&within, now()),
            lacks(&within, 2),
            lacks(&within, 3)
        ),
        (Some((8, 6.0)), FITS, short(3)),
        "its busy share is of its host's processors, so it has no count of its own and no line"
    );
}

#[test]
fn a_paid_machine_that_says_no_busy_share_counts_what_its_runs_said() {
    let unmeasured = paid(6, None, None);
    assert_eq!(
        cores_taken(&unmeasured, now()),
        Some((8, 6.0)),
        "nothing measured, so what its runs said is all there is to count"
    );
    assert_eq!(
        (lacks(&unmeasured, 2), lacks(&unmeasured, 3)),
        (FITS, short(3)),
        "and no line turns a run away that nothing measured"
    );
}
