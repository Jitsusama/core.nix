//! A run just placed on a machine that costs money: how long the node
//! that placed it counts what it asked, and what that keeps off the
//! machine while its use hasn't shown.

use super::{Machine, Starts, cores_free, heard_at, lent_whole, now, paid};

/// `seconds` before now.
fn ago(seconds: i64) -> jiff::Timestamp {
    now()
        .checked_sub(jiff::SignedDuration::from_secs(seconds))
        .expect("a time")
}

/// The cores counted on `kestrel`, last heard thirty seconds before
/// now where it wasn't told another time, for a run of four
/// placed there `seconds` ago.
fn counted(kestrel: &Machine, seconds: i64) -> u32 {
    let mut starts = Starts::default();
    starts.ran("kestrel", 4, ago(seconds));
    let realm = std::slice::from_ref(kestrel);
    starts.loads(realm, std::iter::empty(), now())["kestrel"].cores
}

#[test]
fn a_burst_on_a_paid_machine_is_kept_to_what_the_run_before_asked() {
    // Council 000009 of #12755, F36: the burst the 180 s was written
    // for was read no further than the count, which no rule was shown
    // to weigh. A run of four placed ninety seconds ago is in its
    // machine's record, busy on nothing: seven of eight read free.
    let kestrel = paid(4, None, Some(0.0));
    let placed = counted(&kestrel, 90);
    assert_eq!(placed, 4, "its machine showed what it asked a minute ago");
    assert_eq!(
        (
            cores_free(&kestrel, 3, placed, now()),
            cores_free(&kestrel, 4, placed, now())
        ),
        (Some(true), Some(false)),
        "one held and four placed leave three of eight to the next run"
    );
    assert_eq!(
        cores_free(&kestrel, 7, 0, now()),
        Some(true),
        "where the count forgotten would send a run of seven beside it"
    );
}

#[test]
fn a_paid_machine_counted_by_what_its_runs_said_forgets_a_placed_run_as_soon_as_any() {
    // F30: such a machine's record shows what a run asked in thirty
    // seconds, and a run kept 150 s longer was counted twice for them.
    let by_load = paid(0, None, Some(0.0));
    let lent = lent_whole(by_load.clone());
    let mut within = by_load.clone();
    within.declared.as_mut().expect("declared").cores = Some(8);
    let unmeasured = paid(0, None, None);
    let by_asks = [
        (lent, "lent whole"),
        (within, "given a share of its host"),
        (unmeasured, "measuring nothing"),
    ];
    for (machine, which) in by_asks {
        assert_eq!(
            (counted(&machine, 59), counted(&machine, 60)),
            (4, 0),
            "a paid machine {which} shows what a run asked as any other does"
        );
    }
    assert_eq!(
        (counted(&by_load, 209), counted(&by_load, 210)),
        (4, 0),
        "where one counted by its load shows it 180 s after it was placed"
    );
}

#[test]
fn a_placed_run_counts_five_minutes_at_the_most_however_late_its_use_shows() {
    // F32: the 150 s were added to the moment of placing, which moved
    // the five minutes with them, to seven and a half.
    // Heard too long ago to show a run placed since by its use, and
    // within the three minutes a machine's word stands.
    let kestrel = heard_at(paid(0, None, Some(0.0)), ago(170));
    assert_eq!(
        (counted(&kestrel, 299), counted(&kestrel, 300)),
        (4, 0),
        "a run its machine never shows is forgotten five minutes after it was placed"
    );
}
