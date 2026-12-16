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

#[test]
fn a_paid_machine_whose_share_is_stale_or_no_number_counts_what_its_runs_said() {
    // Council 000009 of #12755, F41: the fallback was held for a share
    // unsaid alone, and a share is as little use these two ways.
    let mut stale = paid(6, None, Some(0.0));
    stale.measured_at = "2026-10-29T05:57:29Z".to_owned();
    let no_number = paid(6, None, Some(f64::NAN));
    for (machine, which) in [(stale, "three minutes old"), (no_number, "no number")] {
        assert_eq!(
            (cores_taken(&machine, now()), lacks(&machine, 3)),
            (Some((8, 6.0)), short(3)),
            "a share {which} measures nothing, so what its runs said is taken"
        );
    }
}

#[test]
fn a_paid_machine_counted_by_what_its_runs_said_takes_a_wide_run_past_one_waiting() {
    // F34: a run waiting shuts wider runs out only where the machine is
    // counted by its load, as its door then lets none in.
    let waited = paid(2, Some(2), None);
    assert_eq!(
        (lacks(&waited, 4), lacks(&waited, 5)),
        (FITS, short(5)),
        "two said and two waiting of eight leave four, to a run of any width"
    );
}
