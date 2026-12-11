use disk_guard::holders::{Kind, Offers, Owner, Place, QUEST_BUDGET, holders};
use disk_guard::ledger::Grown;
use disk_guard::ledger::{Entry, Growth, Rested, last, load};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const GIB: u64 = 1 << 30;
const HOUR: f64 = 3600.0;
const DAY: f64 = 24.0 * HOUR;

/// The growth of a measure that rested no place.
fn grown(entries: &[Entry], at: f64, measured: &[(Place, u64)]) -> Grown {
    disk_guard::ledger::grown(entries, at, measured, &Rested::new())
}

/// Keeps a measure that rested no place.
fn record(state: &std::path::Path, at: f64, measured: &[(Place, u64)]) -> std::io::Result<Grown> {
    disk_guard::ledger::record(state, at, measured, &[], &Rested::new())
}

fn sized(sizes: &[(&str, u64)]) -> Vec<(Place, u64)> {
    sizes
        .iter()
        .map(|(path, bytes)| {
            let place = Place {
                path: PathBuf::from(path),
                owner: Owner {
                    kind: Kind::Other,
                    name: (*path).to_owned(),
                },
            };
            (place, *bytes)
        })
        .collect()
}

fn entry(at: f64, sizes: &[(&str, u64)]) -> Entry {
    Entry {
        at,
        sizes: sizes
            .iter()
            .map(|(path, bytes)| (PathBuf::from(path), *bytes))
            .collect(),
        short: BTreeMap::new(),
        rested: BTreeMap::new(),
    }
}

#[test]
fn growth_is_said_against_the_measurement_nearest_a_day_old_of_those_an_hour_old() {
    let now = 10.0 * DAY;
    let entries = [
        entry(now - 30.0 * HOUR, &[("/a", GIB)]),
        entry(now - 20.0 * HOUR, &[("/a", 2 * GIB), ("/b", 5 * GIB)]),
        entry(now - 0.5 * HOUR, &[("/a", 9 * GIB), ("/b", 5 * GIB)]),
    ];
    let measured = sized(&[("/a", 10 * GIB), ("/b", 4 * GIB), ("/c", 3 * GIB)]);
    let mut expected = BTreeMap::new();
    expected.insert(
        PathBuf::from("/a"),
        Growth {
            bytes: 8 * GIB,
            over: 20.0 * HOUR,
        },
    );
    assert_eq!(
        grown(&entries, now, &measured),
        expected,
        "one that shrank grew nothing, and one not measured then has nothing to grow from"
    );
}

// Measures that keep to the night begin at the first step of their
// hours, seconds earlier or later than the night before's. Read from
// one within the day alone, growth was said on the nights that began
// earlier and on none that began later.
#[test]
fn a_nights_measure_says_growth_since_the_night_befores_begun_seconds_past_a_day_ago() {
    let now = 10.0 * DAY;
    let measured = sized(&[("/a", 3 * GIB)]);
    for past in [-3.0, 0.0, 3.0, 1800.0] {
        let entries = [entry(now - DAY - past, &[("/a", GIB)])];
        assert_eq!(
            grown(&entries, now, &measured)
                .get(Path::new("/a"))
                .map(|grew| (grew.bytes, grew.over)),
            Some((2 * GIB, DAY + past)),
            "no growth since the night before, begun {past} s past a day ago"
        );
    }
    // One made by day between them, for a clear asked for, is not the
    // one a night's growth is read from, nor one two nights old.
    let entries = [
        entry(now - 2.0 * DAY + 60.0, &[("/a", 0)]),
        entry(now - DAY - 3.0, &[("/a", GIB)]),
        entry(now - 11.0 * HOUR, &[("/a", 2 * GIB)]),
    ];
    assert_eq!(
        grown(&entries, now, &measured)
            .get(Path::new("/a"))
            .map(|grew| grew.bytes),
        Some(2 * GIB),
        "growth isn't read from the measurement nearest a day old"
    );
    // After a night with no measure the growth is two days', and said
    // as over that long.
    let entries = [entry(now - 2.0 * DAY, &[("/a", GIB)])];
    assert_eq!(
        grown(&entries, now, &measured)
            .get(Path::new("/a"))
            .map(|grew| grew.over),
        Some(2.0 * DAY),
        "growth since a measurement two days old isn't said as over two days"
    );
}

// Growth was read before the old measurements were let go, from one
// of any age: the first measure after a week off said a week's growth
// of each place, and listed what grew 5 GiB in it as a leak.
#[test]
fn nothing_has_grown_since_a_measurement_older_than_the_ledger_keeps() {
    let now = 9.0 * DAY;
    let entries = [entry(now - 5.0 * DAY, &[("/a", GIB)])];
    let measured = sized(&[("/a", 10 * GIB)]);
    assert_eq!(grown(&entries, now, &measured), BTreeMap::new());
    let dir = tempfile::tempdir().unwrap();
    record(dir.path(), now - 5.0 * DAY, &sized(&[("/a", GIB)])).unwrap();
    assert_eq!(
        record(dir.path(), now, &measured).unwrap(),
        BTreeMap::new(),
        "the measure itself says growth since one it then lets go"
    );
}

// The guard that measured said growth since the measure two nights
// before, begun seconds earlier, and one started after it said none:
// the first read before the ledger let that measure go, the second
// after.
#[test]
fn a_guard_started_again_says_the_growth_the_one_that_measured_did() {
    for late in [3.0, HOUR + 3.0] {
        let dir = tempfile::tempdir().unwrap();
        record(dir.path(), 0.0, &sized(&[("/a", GIB)])).unwrap();
        let measured = sized(&[("/a", 3 * GIB)]);
        let at = 2.0 * DAY + late;
        let said = record(dir.path(), at, &measured).unwrap();
        let places = measured.iter().map(|(place, _)| place.clone()).collect();
        let (_, _, noted) = last(dir.path(), places).unwrap();
        assert_eq!(
            noted.grew, said,
            "a guard started again says other growth, the last {late} s past two days old"
        );
        assert_eq!(
            said.is_empty(),
            late > HOUR,
            "a night seconds late after a missed one says no growth, or one an hour \
             later says it: {late} s past two days"
        );
    }
}

#[test]
fn nothing_has_grown_until_a_measurement_is_an_hour_old() {
    let now = DAY;
    let entries = [entry(now - 0.5 * HOUR, &[("/a", GIB)])];
    let measured = sized(&[("/a", 10 * GIB)]);
    assert_eq!(grown(&entries, now, &measured), BTreeMap::new());
}

#[test]
fn the_ledger_keeps_two_days_of_measurements() {
    let dir = tempfile::tempdir().unwrap();
    let measured = sized(&[("/a", GIB)]);
    record(dir.path(), 0.0, &measured).unwrap();
    record(dir.path(), 1.5 * DAY, &measured).unwrap();
    let grew = record(dir.path(), 3.0 * DAY, &sized(&[("/a", 3 * GIB)])).unwrap();
    let at: Vec<f64> = load(dir.path()).iter().map(|entry| entry.at).collect();
    assert_eq!(at, [1.5 * DAY, 3.0 * DAY]);
    assert_eq!(
        grew.get(Path::new("/a"))
            .map(|grew| (grew.bytes, grew.over)),
        Some((2 * GIB, 1.5 * DAY)),
        "growth since the measurement a day and a half old isn't said as over that long"
    );
}

#[test]
fn a_guard_started_again_has_its_last_measure_of_the_places_still_named() {
    let dir = tempfile::tempdir().unwrap();
    record(dir.path(), DAY, &sized(&[("/a", GIB), ("/gone", GIB)])).unwrap();
    record(
        dir.path(),
        2.0 * DAY,
        &sized(&[("/a", 3 * GIB), ("/gone", GIB)]),
    )
    .unwrap();
    let (at, measured, grew) = last(
        dir.path(),
        sized(&[("/a", 0), ("/new", 0)])
            .into_iter()
            .map(|(place, _)| place)
            .collect(),
    )
    .expect("a ledger with measurements in it gives the newest");
    assert_eq!(at, 2.0 * DAY, "the newest measurement, not the first");
    assert_eq!(
        measured,
        sized(&[("/a", 3 * GIB)]),
        "a place no longer named, or never measured, is left for the next measure"
    );
    assert_eq!(
        grew.grew
            .get(&PathBuf::from("/a"))
            .map(|growth| growth.bytes),
        Some(2 * GIB),
        "its growth is read as it was when measured"
    );
}

// A holder named in another encoding refused the ledger's save, so
// nothing said how much any place grew, and a guard started again named
// no holder until its own measure ended.
#[test]
fn a_place_whose_name_isnt_utf8_is_kept_and_found_again() {
    let dir = tempfile::tempdir().unwrap();
    let odd = Place {
        path: crate::odd(b"/cache/caf\xe9"),
        owner: Owner {
            kind: Kind::Other,
            name: "caf\u{fffd}".to_owned(),
        },
    };
    let measured = |bytes: u64| {
        let mut measured = sized(&[("/a", GIB)]);
        measured.push((odd.clone(), bytes));
        measured
    };
    record(dir.path(), DAY, &measured(GIB))
        .unwrap_or_else(|error| panic!("the ledger was refused: {error}"));
    record(dir.path(), 2.0 * DAY, &measured(4 * GIB)).unwrap();
    let (_, sized, grew) =
        last(dir.path(), vec![odd.clone()]).expect("the ledger kept no measurement");
    assert_eq!(
        sized,
        [(odd.clone(), 4 * GIB)],
        "its size wasn't found again by its name"
    );
    // Short by a folder, it is kept apart under the same name.
    let none = Rested::new();
    disk_guard::ledger::record(
        dir.path(),
        2.5 * DAY,
        &measured(5 * GIB),
        &[&odd.path],
        &none,
    )
    .unwrap_or_else(|error| panic!("the ledger was refused a short size: {error}"));
    let (_, short, _) = last(dir.path(), vec![odd.clone()]).expect("the ledger kept no measure");
    assert_eq!(
        short,
        [(odd.clone(), 5 * GIB)],
        "its size short by a folder wasn't found again by its name"
    );
    assert_eq!(
        grew.grew.get(&odd.path).map(|growth| growth.bytes),
        Some(3 * GIB),
        "its growth wasn't read from the measurement before"
    );
}

// A place that rests takes its last walk's size at each measure, so a
// day's growth is read all at once as the rest ends. Said over the time
// between the two measures, it read as an hour's.
#[test]
fn a_rested_place_s_growth_is_over_the_time_between_the_walks_its_sizes_are_of() {
    let now = 10.0 * DAY;
    let walked = now - 23.0 * HOUR;
    let rested = |at: f64| Entry {
        rested: Rested::from([(PathBuf::from("/a"), walked)]),
        ..entry(at, &[("/a", GIB), ("/b", GIB)])
    };
    let entries = [rested(now - 2.0 * HOUR), rested(now - HOUR)];
    // The rest over, both are walked: what the rested one grew is the
    // day's, and the other's the two hours'.
    let measured = sized(&[("/a", 5 * GIB), ("/b", 2 * GIB)]);
    let over = |grew: &Grown, path: &str| grew.get(&PathBuf::from(path)).map(|grew| grew.over);
    let grew = grown(&entries, now, &measured);
    assert_eq!(
        (over(&grew, "/a"), over(&grew, "/b")),
        (Some(23.0 * HOUR), Some(2.0 * HOUR)),
        "since the walk the earlier size is of, and since the measure: {grew:?}"
    );
    // Rested still, on the same walk, it has grown nothing; rested on a
    // later walk, it grew between the two walks.
    let still = Rested::from([(PathBuf::from("/a"), walked)]);
    let same = disk_guard::ledger::grown(&entries, now, &sized(&[("/a", GIB)]), &still);
    assert_eq!(same, Grown::new(), "the same walk's size twice");
    let later = Rested::from([(PathBuf::from("/a"), now - 0.5 * HOUR)]);
    let grew = disk_guard::ledger::grown(&entries, now, &sized(&[("/a", 3 * GIB)]), &later);
    assert_eq!(
        over(&grew, "/a"),
        Some(22.5 * HOUR),
        "between the walk this size is of and the one the earlier is of: {grew:?}"
    );
}

// A place a fault left short by a folder is kept apart from those
// sized whole. A guard started again says it at what was counted, as
// the guard that measured it did; no growth is read up to a short size
// or from one, since the folder hidden would read as growth once it's
// counted; and a measure that sized nothing whole still says its
// places.
#[test]
fn a_size_short_by_a_folder_is_said_by_a_guard_started_again_and_read_for_no_growth() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path();
    let none = Rested::new();
    let places = || {
        sized(&[("/a", 0), ("/b", 0)])
            .into_iter()
            .map(|(place, _)| place)
    };
    record(state, DAY, &sized(&[("/a", GIB), ("/b", GIB)])).unwrap();
    let at = DAY + 2.0 * HOUR;
    let both = sized(&[("/a", 3 * GIB), ("/b", 9 * GIB)]);
    let grew = disk_guard::ledger::record(state, at, &both, &[Path::new("/b")], &none).unwrap();
    let grown = Growth {
        bytes: 2 * GIB,
        over: 2.0 * HOUR,
    };
    let only_a = Grown::from([(PathBuf::from("/a"), grown)]);
    assert_eq!(
        grew, only_a,
        "growth was read up to a size short by a folder"
    );
    let (_, said, noted) = last(state, places().collect()).expect("the ledger kept the measure");
    assert_eq!(
        (said, noted.grew),
        (both, only_a),
        "a guard started again doesn't say a short size, or says it grew"
    );
    // The short one is the earliest of its day: nothing grows from it.
    let fresh = tempfile::tempdir().unwrap();
    let state = fresh.path();
    let short = sized(&[("/a", GIB), ("/b", GIB)]);
    let each = [Path::new("/a"), Path::new("/b")];
    disk_guard::ledger::record(state, DAY, &short, &each, &none).unwrap();
    // As both guards read it: an entry that sized nothing whole still
    // holds its `sizes`, without which neither reads the ledger at all.
    let kept = fs::read_to_string(state.join(disk_guard::ledger::FILE)).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    assert_eq!(
        (&kept[0]["sizes"], &kept[0]["short"]),
        (
            &serde_json::json!({}),
            &serde_json::json!({ "/a": GIB, "/b": GIB })
        ),
        "an entry that sized nothing whole isn't kept as both guards read one: {kept}"
    );
    let (_, said, _) = last(state, places().collect()).expect("the ledger kept the measure");
    assert_eq!(
        said, short,
        "a measure that sized nothing whole says no place"
    );
    let grew = record(
        state,
        DAY + 2.0 * HOUR,
        &sized(&[("/a", 5 * GIB), ("/b", 5 * GIB)]),
    );
    assert_eq!(
        grew.unwrap(),
        Grown::new(),
        "growth was read from a size short by a folder"
    );
}

#[test]
fn a_guard_started_again_reads_when_each_rested_size_is_of_from_the_measure_itself() {
    let dir = tempfile::tempdir().unwrap();
    let rested = Rested::from([(PathBuf::from("/a"), 0.5 * DAY)]);
    let measured = sized(&[("/a", GIB), ("/b", GIB)]);
    record(dir.path(), DAY, &measured).unwrap();
    disk_guard::ledger::record(dir.path(), 2.0 * DAY, &measured, &[], &rested).unwrap();
    let places = || measured.iter().map(|(place, _)| place.clone()).collect();
    let (at, _, noted) = last(dir.path(), places()).expect("the ledger kept no measurement");
    assert_eq!(
        (at, &noted.sized_at),
        (2.0 * DAY, &rested),
        "the newest measure, and the day of the size it rested"
    );
    let kept = fs::read_to_string(dir.path().join(disk_guard::ledger::FILE)).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    assert_eq!(
        (&kept[0].get("rested"), &kept[1]["rested"]),
        (&None, &serde_json::json!({ "/a": 0.5 * DAY })),
        "a measure that rested none keeps no such key: {kept}"
    );
    assert_eq!(
        (kept[0].get("short"), kept[1].get("short")),
        (None, None),
        "a measure that left no place short keeps no such key: {kept}"
    );
    // A measure after it that rested none says no day, whatever the
    // one before it rested.
    record(dir.path(), 2.5 * DAY, &measured).unwrap();
    let (_, _, noted) = last(dir.path(), places()).expect("the ledger kept no measurement");
    assert_eq!(noted.sized_at, Rested::new(), "an earlier measure's rest");
    // A ledger kept before places rested reads as one that rested none.
    let old = format!(r#"[{{"at": {DAY}, "sizes": {{"/a": 5}}}}]"#);
    fs::write(dir.path().join(disk_guard::ledger::FILE), old).unwrap();
    let (_, sized, noted) = last(dir.path(), places()).expect("an old ledger read as none");
    assert_eq!(
        (sized.len(), noted.sized_at),
        (1, Rested::new()),
        "a ledger kept before places rested"
    );
}

#[test]
fn a_guard_with_no_ledger_has_no_last_measure() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(last(dir.path(), Vec::new()), None);
}

#[test]
fn a_ledger_that_will_not_read_starts_afresh() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(disk_guard::ledger::FILE), "not json").unwrap();
    record(dir.path(), DAY, &sized(&[("/a", GIB)])).unwrap();
    let at: Vec<f64> = load(dir.path()).iter().map(|entry| entry.at).collect();
    assert_eq!(at, [DAY]);
}

#[test]
fn a_quests_scratch_past_its_budget_says_so_and_is_listed_whatever_its_rank() {
    let quest = |name: &str| Place {
        path: PathBuf::from(format!("/home/u/.cache/quests/{name}")),
        owner: Owner {
            kind: Kind::Quest,
            name: name.to_owned(),
        },
    };
    // Ten folders bigger than any quest's scratch, and none of them a quest's.
    let mut measured = sized(&[
        ("/x/20", 20 * GIB),
        ("/x/19", 19 * GIB),
        ("/x/18", 18 * GIB),
        ("/x/17", 17 * GIB),
        ("/x/16", 16 * GIB),
        ("/x/15", 15 * GIB),
        ("/x/14", 14 * GIB),
        ("/x/13", 13 * GIB),
        ("/x/12", 12 * GIB),
        ("/x/11", 11 * GIB),
        ("/x/6", 6 * GIB),
    ]);
    measured.push((quest("QEST-20261026-OVERIT"), QUEST_BUDGET + 1));
    measured.push((quest("QEST-20261026-WITHIN"), QUEST_BUDGET));
    let said = holders(
        &measured,
        Some(&Offers::default()),
        &[],
        &Grown::new().into(),
        None,
    );
    let listed: Vec<&str> = said.iter().map(|holder| holder.name.as_str()).collect();
    assert_eq!(
        listed.len(),
        11,
        "the ten biggest and the one quest past its budget: {listed:?}"
    );
    let over = said.last().unwrap();
    assert_eq!(over.name, "QEST-20261026-OVERIT");
    assert_eq!(over.over, Some(QUEST_BUDGET));
    assert_eq!(
        over.says,
        "QEST-20261026-OVERIT's workspace holds 5.0 GiB; its quest is still open, or only \
         just finished. That's past the 5.0 GiB a quest's scratch is meant to stay under."
    );
    assert!(
        said.iter().take(10).all(|holder| holder.over.is_none()),
        "a folder that is no quest's has no budget to be past, whatever it holds"
    );
}
