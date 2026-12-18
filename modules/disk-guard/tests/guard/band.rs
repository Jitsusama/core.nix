use disk_guard::band::{
    Band, BtrfsSpace, DELETE_PAYS, DeleteRest, HEALTHY_DELETES_GATHER, PassDeletes, RestBegun,
    Space, Thresholds,
};
use disk_guard::config::Bands;
use disk_guard::units::Size;

const TOTAL: u64 = 1000;

/// Bands of their own, so what these show of bands holds whatever the
/// defaults are.
fn bands() -> Bands {
    Bands {
        filling: Size::Percent(15.0),
        nearly_full: Size::Percent(8.0),
        critically_full: Size::Percent(3.0),
        target: Size::Percent(20.0),
    }
}

fn thresholds() -> Thresholds {
    Thresholds::new(&bands(), TOTAL)
}

fn space(free: u64) -> Space {
    Space {
        total: TOTAL,
        free,
        btrfs: None,
    }
}

#[test]
fn shares_resolve_against_the_filesystem() {
    let t = thresholds();
    assert_eq!(
        (t.filling, t.nearly_full, t.critically_full, t.target),
        (150, 80, 30, 200)
    );
}

#[test]
fn bytes_resolve_as_they_are() {
    let bands = Bands {
        nearly_full: Size::Bytes(100),
        ..bands()
    };
    assert_eq!(Thresholds::new(&bands, TOTAL).nearly_full, 100);
}

#[test]
fn bands_out_of_order_fold_and_the_target_lies_past_filling() {
    // Bytes against shares can only be ordered on a filesystem: a nearly
    // full line of 500 bytes over a filling line of 15%, and a target
    // under it.
    let bands = Bands {
        nearly_full: Size::Bytes(500),
        critically_full: Size::Bytes(600),
        target: Size::Bytes(10),
        ..bands()
    };
    let t = Thresholds::new(&bands, TOTAL);
    assert_eq!(
        (t.filling, t.nearly_full, t.critically_full),
        (150, 150, 150)
    );
    assert_eq!(
        t.target,
        150 + t.margin,
        "a pass that reaches it leaves filling"
    );
    assert_eq!(t.band(&space(t.target), Band::Filling), Band::Healthy);
}

#[test]
fn free_space_names_the_band() {
    let t = thresholds();
    assert_eq!(t.band(&space(500), Band::Healthy), Band::Healthy);
    assert_eq!(t.band(&space(150), Band::Healthy), Band::Healthy);
    assert_eq!(t.band(&space(149), Band::Healthy), Band::Filling);
    assert_eq!(t.band(&space(79), Band::Healthy), Band::NearlyFull);
    assert_eq!(t.band(&space(29), Band::Healthy), Band::CriticallyFull);
}

#[test]
fn a_band_is_left_only_past_its_threshold_and_a_margin() {
    let t = thresholds();
    assert_eq!(
        t.band(&space(35), Band::CriticallyFull),
        Band::CriticallyFull
    );
    assert_eq!(t.band(&space(40), Band::CriticallyFull), Band::NearlyFull);
    assert_eq!(t.band(&space(155), Band::Filling), Band::Filling);
    assert_eq!(t.band(&space(160), Band::Filling), Band::Healthy);
    assert_eq!(t.band(&space(85), Band::CriticallyFull), Band::NearlyFull);
    assert_eq!(t.band(&space(95), Band::CriticallyFull), Band::Filling);
}

#[test]
fn a_band_is_written_by_its_word_and_still_read_by_the_one_it_once_had() {
    // Journals and status files an older guard wrote carry the old words.
    for (band, word, old) in [
        (Band::Filling, "filling", "pressure"),
        (Band::NearlyFull, "nearly-full", "urgent"),
        (Band::CriticallyFull, "critically-full", "critical"),
    ] {
        assert_eq!(serde_json::to_value(band).unwrap(), word);
        assert_eq!(serde_json::from_value::<Band>(word.into()).unwrap(), band);
        assert_eq!(serde_json::from_value::<Band>(old.into()).unwrap(), band);
    }
}

#[test]
fn falling_deeper_never_waits() {
    let t = thresholds();
    assert_eq!(t.band(&space(29), Band::Filling), Band::CriticallyFull);
}

#[test]
fn btrfs_short_of_metadata_room_is_critically_full_whatever_data_says() {
    let t = thresholds();
    let mut tight = space(500);
    tight.btrfs = Some(BtrfsSpace {
        unallocated: 512,
        metadata_chunk: 1024,
        metadata_free: 100,
        global_reserve: 60,
    });
    assert_eq!(t.band(&tight, Band::Healthy), Band::CriticallyFull);
    let roomy_metadata = BtrfsSpace {
        metadata_free: 200,
        ..tight.btrfs.unwrap()
    };
    tight.btrfs = Some(roomy_metadata);
    assert_eq!(t.band(&tight, Band::Healthy), Band::Healthy);
    let unallocated = BtrfsSpace {
        metadata_free: 100,
        unallocated: 2048,
        ..roomy_metadata
    };
    tight.btrfs = Some(unallocated);
    assert_eq!(t.band(&tight, Band::Healthy), Band::Healthy);
}

/// The filesystems the store's rest is judged on: the store's own, and
/// another the guard watches.
const STORE: u64 = 7;
const ELSEWHERE: u64 = 9;

/// A pass on `device`, made `band`, whose last delete took two seconds
/// and garbage the listing sized at `listed`, ending at `ended`.
fn pass_on(device: u64, band: Band, listed: Option<u64>, ended: f64) -> PassDeletes {
    PassDeletes {
        store: Some(STORE),
        device,
        band,
        last: Some(2.0),
        listed,
        left: false,
        ended,
    }
}

#[test]
fn only_a_pass_on_the_stores_disk_judges_its_rest_for_little() {
    // A laptop's store can be a volume of its own beside its data: passes
    // on the data's disk, in another band, would end the store's rest
    // within minutes, and the deletes go back to back again.
    let mut rest = DeleteRest::default();
    assert_eq!(
        rest.after(pass_on(STORE, Band::NearlyFull, Some(4096), 100.0)),
        Some(RestBegun {
            listed: 4096,
            took: 2.0,
            rest: 8.0
        })
    );
    assert!(rest.unpaid(), "a nearly full delete of 4 KiB began no rest");
    for band in [Band::Healthy, Band::Filling, Band::CriticallyFull] {
        rest.after(pass_on(ELSEWHERE, band, None, 101.0));
        assert!(rest.unpaid(), "a pass on another disk, {band:?}, ended it");
    }
    let paid = pass_on(ELSEWHERE, Band::NearlyFull, Some(DELETE_PAYS), 102.0);
    rest.after(paid);
    assert!(rest.unpaid(), "another disk's GiB ended it");
    let unknown = PassDeletes {
        store: None,
        ..pass_on(STORE, Band::Healthy, None, 103.0)
    };
    rest.after(unknown);
    assert!(rest.unpaid(), "a pass with the store unknown ended it");
    rest.after(pass_on(STORE, Band::Filling, None, 104.0));
    assert!(!rest.unpaid(), "the store's disk filling kept it");
}

#[test]
fn a_rest_for_little_is_said_as_it_begins_and_not_again_until_one_pays() {
    let mut rest = DeleteRest::default();
    let little = |rest: &mut DeleteRest, ended| {
        rest.after(pass_on(STORE, Band::NearlyFull, Some(4096), ended))
    };
    assert!(little(&mut rest, 100.0).is_some(), "a rest began unsaid");
    assert_eq!(little(&mut rest, 200.0), None, "said again while it held");
    let paid = rest.after(pass_on(STORE, Band::NearlyFull, Some(DELETE_PAYS), 300.0));
    assert_eq!(paid, None, "said as it ended");
    assert!(!rest.unpaid(), "a GiB delete kept it");
    assert!(little(&mut rest, 400.0).is_some(), "a new rest went unsaid");
    // A pass whose deletes took nothing says nothing either way.
    let nothing = PassDeletes {
        last: None,
        ..pass_on(STORE, Band::NearlyFull, None, 500.0)
    };
    assert_eq!(rest.after(nothing), None);
    assert!(rest.unpaid(), "a pass that took nothing ended it");
}

#[test]
fn a_pass_where_nix_ran_no_delete_begins_no_rest_whatever_went() {
    // What another collection took meanwhile reads as gone, and would turn
    // the rest on with no warning and no end to it.
    let mut rest = DeleteRest::default();
    let unran = PassDeletes {
        last: None,
        ..pass_on(STORE, Band::NearlyFull, Some(4096), 100.0)
    };
    assert_eq!(rest.after(unran), None, "a rest was said");
    assert!(!rest.unpaid(), "a rest for little began unsaid");
    assert!(!rest.resting(100.5), "rested with no delete");
}

#[test]
fn the_rest_runs_from_the_last_deletes_end_and_a_pass_without_one_moves_it_not() {
    let mut rest = DeleteRest::default();
    assert!(!rest.resting(0.0), "rested before any delete");
    rest.after(pass_on(STORE, Band::NearlyFull, Some(4096), 100.0));
    assert!(rest.resting(107.9), "went within four times the last");
    assert!(!rest.resting(108.0), "held past four times the last");
    let none = PassDeletes {
        last: None,
        ..pass_on(ELSEWHERE, Band::Healthy, None, 200.0)
    };
    rest.after(none);
    assert!(rest.resting(107.9), "a pass with no delete cut the rest");
    assert!(!rest.resting(108.0), "a pass with no delete lengthened it");
}

#[test]
fn deletes_that_took_nothing_only_ever_lengthen_the_rest() {
    // Nix refuses a batch come alive whole in moments, and a rest timed
    // from that would let the small garbage go back to back.
    let mut rest = DeleteRest::default();
    rest.after(pass_on(STORE, Band::NearlyFull, Some(4096), 100.0));
    let refused = |ended| PassDeletes {
        last: Some(0.5),
        ..pass_on(STORE, Band::NearlyFull, None, ended)
    };
    rest.after(refused(101.0));
    assert!(rest.resting(107.9), "a delete taking nothing cut it");
    assert!(!rest.resting(108.0), "held past the rest it had");
    rest.after(refused(107.0));
    assert!(rest.resting(108.9), "a later end was cut short");
    assert!(!rest.resting(109.0), "held past four times the last");
    // One that took something times the rest afresh, shorter or not.
    rest.after(PassDeletes {
        last: Some(0.1),
        ..pass_on(STORE, Band::NearlyFull, Some(4096), 107.5)
    });
    assert!(rest.resting(107.8), "a delete that took some rested not");
    assert!(!rest.resting(108.0), "one taking some kept the old end");
}

#[test]
fn the_stores_disk_measured_short_of_nearly_full_ends_a_rest_for_little_between_passes() {
    // A disk freed by hand while its pass rests, then filling again, would
    // otherwise arrive at nearly full already resting.
    let mut rest = DeleteRest::default();
    rest.after(pass_on(STORE, Band::NearlyFull, Some(4096), 100.0));
    rest.measured(Some(STORE), STORE, Band::NearlyFull);
    assert!(rest.unpaid(), "nearly full ended it");
    for band in [Band::Healthy, Band::Filling, Band::CriticallyFull] {
        rest.measured(Some(STORE), ELSEWHERE, band);
        assert!(rest.unpaid(), "another disk measured {band:?} ended it");
        rest.measured(None, STORE, band);
        assert!(rest.unpaid(), "{band:?} with the store unknown ended it");
    }
    rest.measured(Some(STORE), STORE, Band::CriticallyFull);
    assert!(!rest.unpaid(), "critically full kept it");
    rest.after(pass_on(STORE, Band::NearlyFull, Some(4096), 200.0));
    rest.measured(Some(STORE), STORE, Band::Filling);
    assert!(!rest.unpaid(), "filling kept it");
}

// On 18 December a laptop's guard, its disk healthy all day, made five
// passes that ran Nix to delete in one hour, four of them within six
// minutes, each rested only four times a delete of seconds.
#[test]
fn a_healthy_stores_routine_deletes_are_gathered_an_hour_from_the_last() {
    let mut rest = DeleteRest::default();
    assert!(!rest.gathering(0.0), "gathered before any delete");
    rest.after(pass_on(STORE, Band::Healthy, Some(4096), 100.0));
    assert!(!rest.resting(108.0), "the rest itself grew to the hour");
    assert!(rest.gathering(108.0), "went as the rest ended");
    let hour = 100.0 + HEALTHY_DELETES_GATHER;
    assert!(rest.gathering(hour - 0.1), "went within the hour");
    assert!(!rest.gathering(hour), "held past the hour");
    // A pass whose deletes took nothing, as one Nix refused, which read
    // no links, begins none, and leaves one begun to end when it would
    // have, whether or not it left a batch; a pass that deleted and
    // left a batch begins none either.
    let left = |ended| PassDeletes {
        left: true,
        ..pass_on(STORE, Band::Healthy, Some(4096), ended)
    };
    for unbegun in [pass_on(STORE, Band::Healthy, None, 100.0), left(100.0)] {
        let mut none = DeleteRest::default();
        none.after(unbegun);
        assert!(!none.gathering(108.0), "{unbegun:?} began one");
    }
    rest.after(pass_on(STORE, Band::Healthy, None, 200.0));
    let took_none = PassDeletes {
        listed: None,
        ..left(300.0)
    };
    rest.after(took_none);
    assert!(rest.gathering(hour - 0.1), "one that took nothing ended it");
    assert!(!rest.gathering(hour), "one that took nothing began it anew");
    // One that deleted and left a batch ends an hour under way, as an
    // ask's within it does: what it left goes by the rest alone, and
    // the last of it begins the next hour.
    let mut drains = DeleteRest::default();
    drains.after(pass_on(STORE, Band::Healthy, Some(4096), 100.0));
    drains.after(left(300.0));
    assert!(
        drains.resting(307.9),
        "what a pass left went within its rest"
    );
    assert!(
        !drains.gathering(308.0),
        "what a pass left waited out an hour begun before it"
    );
    drains.after(pass_on(STORE, Band::Healthy, Some(4096), 400.0));
    assert!(drains.gathering(408.0), "the last of it began no hour");
    // A delete within the hour, as an ask's, begins the hour anew.
    let mut again = DeleteRest::default();
    again.after(pass_on(STORE, Band::Healthy, Some(4096), 100.0));
    again.after(pass_on(STORE, Band::Healthy, Some(4096), 1900.0));
    assert!(again.gathering(hour + 1000.0), "the hour wasn't begun anew");
    assert!(
        !again.gathering(1900.0 + HEALTHY_DELETES_GATHER),
        "held past it"
    );
    // The next delete, once the hour is out, begins the next hour.
    rest.after(pass_on(STORE, Band::Healthy, Some(4096), hour + 5.0));
    assert!(rest.gathering(hour + 3600.0), "the next began none");
}

#[test]
fn only_a_delete_on_the_stores_own_healthy_disk_begins_the_gathering() {
    let begun = |pass: PassDeletes| {
        let mut rest = DeleteRest::default();
        rest.after(pass);
        rest.gathering(pass.ended + 60.0)
    };
    for band in [Band::Filling, Band::NearlyFull, Band::CriticallyFull] {
        let pass = pass_on(STORE, band, Some(4096), 100.0);
        assert!(!begun(pass), "a delete made {band:?} was gathered after");
    }
    let elsewhere = pass_on(ELSEWHERE, Band::Healthy, Some(4096), 100.0);
    assert!(!begun(elsewhere), "another disk's delete began it");
    let unknown = PassDeletes {
        store: None,
        ..pass_on(STORE, Band::Healthy, Some(4096), 100.0)
    };
    assert!(!begun(unknown), "a pass with the store unknown began it");
    let unran = PassDeletes {
        last: None,
        ..pass_on(STORE, Band::Healthy, Some(4096), 100.0)
    };
    assert!(!begun(unran), "a pass in which Nix ran no delete began it");
}

#[test]
fn a_store_no_longer_healthy_gathers_nothing_between_passes_or_after_one() {
    // A disk past its line has its next delete by the rest alone, as it
    // had before the gathering, however lately the last healthy one ran.
    let healthy = || {
        let mut rest = DeleteRest::default();
        rest.after(pass_on(STORE, Band::Healthy, Some(4096), 100.0));
        rest
    };
    let mut rest = healthy();
    for band in [Band::Filling, Band::NearlyFull, Band::CriticallyFull] {
        rest.measured(Some(STORE), ELSEWHERE, band);
        assert!(rest.gathering(200.0), "another disk {band:?} ended it");
        rest.measured(None, STORE, band);
        assert!(rest.gathering(200.0), "{band:?}, store unknown, ended it");
    }
    rest.measured(Some(STORE), STORE, Band::Healthy);
    assert!(rest.gathering(200.0), "the store measured healthy ended it");
    for band in [Band::Filling, Band::NearlyFull, Band::CriticallyFull] {
        let mut rest = healthy();
        rest.measured(Some(STORE), STORE, band);
        assert!(!rest.gathering(200.0), "the store {band:?} was gathered");
        // Healthy again, nothing is gathered until the next delete.
        rest.measured(Some(STORE), STORE, Band::Healthy);
        assert!(!rest.gathering(200.0), "gathered again with no delete");
        let mut rest = healthy();
        rest.after(pass_on(STORE, band, Some(4096), 150.0));
        assert!(!rest.gathering(200.0), "a delete made {band:?} kept it");
    }
    // A pass elsewhere, or one in which Nix ran no delete, leaves it.
    let mut rest = healthy();
    rest.after(pass_on(ELSEWHERE, Band::Filling, Some(4096), 150.0));
    let unran = PassDeletes {
        last: None,
        ..pass_on(STORE, Band::Filling, None, 160.0)
    };
    rest.after(unran);
    assert!(rest.gathering(200.0), "a pass that judged nothing ended it");
}

// A disk's upkeep can't wait for the charger only where its healthy
// band lets it past 70% used and it's at 68% used or more: a band that
// ends at 70% used or before answers the disk there itself.
#[test]
fn only_a_disk_its_bands_let_past_seventy_percent_used_cant_wait_for_the_charger() {
    let ending_at = |filling: f64| {
        let bands = Bands {
            filling: Size::Percent(filling),
            ..bands()
        };
        Thresholds::new(&bands, TOTAL)
    };
    let rows = [
        (15.0, 320),
        (15.0, 321),
        (29.0, 320),
        (30.0, 320),
        (40.0, 100),
    ];
    assert_eq!(
        rows.map(|(filling, free)| ending_at(filling).upkeep_cant_wait(&space(free))),
        [true, false, true, false, false],
        "by the share free its healthy band ends at and what is free of a thousand: \
         one at 68% used under a band ending at 85% or at 71% used could wait; or one \
         at 67.9% used couldn't, or one under a band ending at 70% or at 60% used"
    );
}
