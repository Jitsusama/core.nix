//! A run just placed on a machine that costs money: how long the node
//! that placed it counts what it asked, and what that keeps off the
//! machine while its use hasn't shown.

use super::{Machine, Starts, cores_free, now, paid};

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
