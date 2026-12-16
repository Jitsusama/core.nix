//! The power's own tests, kept beside it so `power.rs` reads as the
//! rest's steps alone.

use super::*;
use std::cell::Cell;

/// A stand-in root under the temp folder, empty, named for its case.
fn stand_in(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cul-power-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

/// A supply named `name` under `root` whose files say `files`.
fn supply(root: &Path, name: &str, files: &[(&str, &str)]) {
    let at = root.join(SUPPLIES).join(name);
    fs::create_dir_all(&at).unwrap();
    for (file, says) in files {
        fs::write(at.join(file), format!("{says}\n")).unwrap();
    }
}

const BATTERY: [(&str, &str); 2] = [("type", "Battery"), ("status", "Discharging")];

/// A charger that says whether it's `online`.
fn charger(online: &str) -> [(&str, &str); 2] {
    [("type", "Mains"), ("online", online)]
}

/// 23:46:40 UTC on 14 November 2026.
const NOW: u64 = 1_794_700_000;

#[test]
fn a_machine_rests_only_on_a_battery_of_its_own_with_nothing_else_online() {
    let root = stand_in("rests");
    assert_eq!(on_battery(&root), None, "no supplies listed rested it");
    supply(&root, "BAT1", &BATTERY);
    supply(&root, "BAT0", &BATTERY);
    supply(&root, "AC", &charger("0"));
    // A folder lists its supplies in no order a case can choose, so
    // each order is given here.
    for order in [["BAT0", "BAT1"], ["BAT1", "BAT0"]] {
        let listed = order.map(|name| root.join(SUPPLIES).join(name));
        assert_eq!(
            among(listed.into_iter()).as_deref(),
            Some("BAT0"),
            "listed as {order:?}, the battery named isn't the first by name"
        );
    }
    // A mouse's battery drains and says it's online, beside the
    // machine's own: it's no battery of the machine's and no charger.
    let mouse = [
        ("type", "Battery"),
        ("status", "Discharging"),
        ("scope", "Device"),
        ("online", "1"),
    ];
    supply(&root, "hidpp_battery_0", &mouse);
    assert_eq!(
        on_battery(&root).as_deref(),
        Some("BAT0"),
        "a draining battery with the charger off and a mouse's online isn't the one named"
    );
    supply(
        &root,
        "ucsi-source-psy",
        &[("type", "USB"), ("online", "1")],
    );
    assert_eq!(
        on_battery(&root),
        None,
        "a supply online beside a draining battery still rested it"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_battery_charging_full_or_of_a_device_plugged_in_rests_nothing() {
    for (case, files) in [
        (
            "charging",
            vec![("type", "Battery"), ("status", "Charging")],
        ),
        ("full", vec![("type", "Battery"), ("status", "Full")]),
        ("unsaid", vec![("type", "Battery")]),
        (
            "mouse",
            vec![
                ("type", "Battery"),
                ("status", "Discharging"),
                ("scope", "Device"),
            ],
        ),
        ("typeless", vec![("status", "Discharging")]),
    ] {
        let root = stand_in(case);
        supply(&root, "BAT0", &files);
        let rests = on_battery(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(rests, None, "a battery {case} rested the call");
    }
}

#[test]
fn a_rest_is_moved_in_whole_with_its_second_and_says_which_battery() {
    let root = stand_in("kept");
    let folder = root.join("apps-under-load");
    keep(&folder, NOW, true).unwrap();
    // A second name for the file as a reader that opened it holds it:
    // a rest written into that file, not moved in over it, shows here.
    let held = folder.join("held-open");
    fs::hard_link(folder.join("on-battery.json"), &held).unwrap();
    keep(&folder, NOW + 3600, true).unwrap();
    let kept = fs::read_to_string(folder.join("on-battery.json")).unwrap();
    let first = fs::read_to_string(&held).unwrap();
    let mut left: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        kept, r#"{"at":1794703600,"read":1794703600,"unrested":0}"#,
        "the later rest isn't what's kept"
    );
    assert_eq!(
        first, r#"{"at":1794700000,"read":1794700000,"unrested":0}"#,
        "the later rest was written into the file a reader held, not moved in whole over it"
    );
    assert_eq!(
        left,
        ["held-open", "on-battery.json"],
        "a part was left beside it"
    );
    assert_eq!(
        why("BAT0"),
        "this machine runs on its battery, BAT0, and a test call each hour isn't worth the \
         charge; it runs again on mains power",
        "the line of a rest doesn't name its battery"
    );
}

/// What's kept, said as how long before [`NOW`] the last rest and the
/// last read were, and the seconds unrested.
fn ago([at, read, unrested]: [u64; 3]) -> Kept {
    Kept {
        at: NOW - at,
        read: NOW - read,
        unrested,
    }
}

/// A row of the count's table: its case, what was kept and how long ago
/// the last hour was written, each as [`ago`] takes it, whether the run
/// rests, and what it keeps.
type Row<'a> = (
    &'a str,
    Option<[u64; 3]>,
    Option<u64>,
    bool,
    Option<[u64; 3]>,
);

/// What a run at [`NOW`] keeps, by each row, against what its row says.
fn each_keeps(rows: &[Row]) {
    for &(case, kept, hour, resting, keeps) in rows {
        assert_eq!(
            next(kept.map(ago), hour.map(|since| NOW - since), NOW, resting),
            keeps.map(ago),
            "{case}: what it keeps"
        );
    }
}

const NIGHT: u64 = 8 * HOUR;

#[test]
fn only_a_run_off_the_battery_adds_its_gap_and_never_more_than_the_hour() {
    let (first, rested) = (Some([0, 0, 0]), Some([0, 0, 900]));
    let hour_more = Some([NIGHT, 0, 900 + HOUR]);
    each_keeps(&[
        ("a first rest with no hour ever", None, None, true, first),
        (
            "a first rest long after the last hour",
            None,
            Some(NIGHT),
            true,
            first,
        ),
        (
            "a rest an hour after the last",
            Some([HOUR, HOUR, 900]),
            Some(NIGHT + HOUR),
            true,
            rested,
        ),
        (
            "a rest as the lid opens after a night asleep",
            Some([NIGHT, NIGHT, 900]),
            Some(NIGHT + HOUR),
            true,
            rested,
        ),
        (
            "a run off the battery an hour after a rest",
            Some([HOUR, HOUR, 900]),
            Some(NIGHT),
            false,
            Some([HOUR, 0, 900 + HOUR]),
        ),
        (
            "a run off the battery 61 minutes after the last",
            Some([NIGHT, 61 * 60, 900]),
            None,
            false,
            hour_more,
        ),
        (
            "a run off the battery after a night asleep",
            Some([NIGHT, NIGHT, 900]),
            None,
            false,
            hour_more,
        ),
        (
            "a run by hand twenty minutes after the last",
            Some([NIGHT, 1200, 900]),
            None,
            false,
            Some([NIGHT, 0, 2100]),
        ),
        (
            "a run off the battery on a machine that never rested",
            None,
            Some(HOUR),
            false,
            None,
        ),
    ]);
    let ahead = Kept {
        at: NOW - HOUR,
        read: NOW + 60,
        unrested: 900,
    };
    assert_eq!(
        next(Some(ahead), None, NOW, false),
        Some(ago([HOUR, 0, 900])),
        "a run off the battery whose last read is ahead of the clock added a gap"
    );
}

#[test]
fn an_hour_written_since_the_last_run_starts_the_count_again() {
    let kept = Some([3 * HOUR, HOUR, 7200]);
    each_keeps(&[
        (
            "a rest after an hour written since",
            kept,
            Some(3400),
            true,
            Some([0, 0, 0]),
        ),
        (
            "a run off the battery after an hour written since",
            kept,
            Some(3400),
            false,
            Some([3 * HOUR, 0, 3400]),
        ),
        (
            "a run off the battery long after an hour written since",
            Some([3 * HOUR, 3 * HOUR, 7200]),
            Some(2 * HOUR),
            false,
            Some([3 * HOUR, 0, HOUR]),
        ),
        (
            "an hour written the second of the last run",
            kept,
            Some(HOUR),
            false,
            Some([3 * HOUR, 0, HOUR]),
        ),
        (
            "an hour written before the last run",
            kept,
            Some(HOUR + 1),
            false,
            Some([3 * HOUR, 0, 7200 + HOUR]),
        ),
    ]);
    assert_eq!(
        next(kept.map(ago), Some(NOW + 600), NOW, false),
        Some(ago([3 * HOUR, 0, 7200 + HOUR])),
        "an hour dated after the clock ended the count"
    );
}

#[test]
fn a_rest_as_it_was_first_written_is_read_and_one_torn_or_missing_is_none() {
    let root = stand_in("first");
    let folder = root.join("apps-under-load");
    assert_eq!(kept(&folder), None, "a rest was read from no file");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("on-battery.json"), "{").unwrap();
    assert_eq!(kept(&folder), None, "a rest torn was taken as one");
    fs::write(folder.join("on-battery.json"), r#"{"at":1794700000}"#).unwrap();
    assert_eq!(
        kept(&folder),
        Some(ago([0, 0, 0])),
        "a rest written before the count was kept isn't read as read at its rest"
    );
    // An hour torn is none, so the count runs on from the rest.
    fs::write(folder.join("hour.json"), "{").unwrap();
    keep(&folder, NOW + 1800, false).unwrap();
    let after = fs::read_to_string(folder.join("on-battery.json")).unwrap();
    assert_eq!(
        after, r#"{"at":1794700000,"read":1794701800,"unrested":1800}"#,
        "a run off the battery half an hour after such a rest"
    );
    fs::write(folder.join("hour.json"), r#"{"at":1794702000}"#).unwrap();
    keep(&folder, NOW + 2400, false).unwrap();
    let after = fs::read_to_string(folder.join("on-battery.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        after, r#"{"at":1794700000,"read":1794702400,"unrested":400}"#,
        "the hour written beside the rests didn't start the count again"
    );
}

#[test]
fn a_run_on_battery_rests_before_its_tick_is_asked_of() {
    let root = stand_in("gates");
    let folder = root.join("apps-under-load");
    supply(&root, "BAT0", &BATTERY);
    let asked = Cell::new(false);
    let late = || {
        asked.set(true);
        Some("its timer ticked at :48, not at :35".to_owned())
    };
    let stopped = stops(&root, &folder, NOW, late).unwrap();
    assert_eq!(
        stopped,
        Some(why("BAT0")),
        "a run on battery its timer started off its minute isn't stopped for the battery"
    );
    assert!(!asked.get(), "a run on battery asked of its tick");
    assert_eq!(
        kept(&folder),
        Some(ago([0, 0, 0])),
        "a run on battery its timer started off its minute kept no rest"
    );
    supply(&root, "AC", &charger("1"));
    let stopped = stops(&root, &folder, NOW + HOUR, late).unwrap();
    assert_eq!(
        stopped.as_deref(),
        Some("its timer ticked at :48, not at :35"),
        "a run off the battery wasn't judged by its tick"
    );
    assert!(asked.get(), "a run off the battery didn't ask of its tick");
    let unrested = Kept {
        at: NOW,
        read: NOW + HOUR,
        unrested: HOUR,
    };
    assert_eq!(
        kept(&folder),
        Some(unrested),
        "a run off the battery and off its tick kept nothing of its hour"
    );
    let stopped = stops(&root, &folder, NOW + HOUR, || None).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        stopped, None,
        "a run off the battery on its tick was stopped"
    );
}

#[test]
fn a_machine_that_never_rested_keeps_nothing_and_a_rest_unkept_fails_the_run() {
    let root = stand_in("unkept");
    let folder = root.join("apps-under-load");
    supply(&root, "BAT0", &BATTERY);
    supply(&root, "AC", &charger("1"));
    let stopped = stops(&root, &folder, NOW, || None).unwrap();
    assert_eq!(stopped, None, "a run on mains power was stopped");
    assert!(
        !folder.exists(),
        "a machine that never rested wrote of its rests"
    );
    // A file where the folder goes, so nothing can be kept in it.
    fs::write(&folder, "").unwrap();
    supply(&root, "AC", &charger("0"));
    let unkept = stops(&root, &folder, NOW, || None);
    fs::remove_dir_all(&root).unwrap();
    assert!(
        unkept.is_err(),
        "a rest that couldn't be kept was passed over: {unkept:?}"
    );
}
