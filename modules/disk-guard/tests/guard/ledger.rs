use disk_guard::holders::{Kind, Offers, Owner, Place, QUEST_BUDGET, holders};
use disk_guard::ledger::Grown;
use disk_guard::ledger::{Entry, Growth, grown, last, load, record};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const GIB: u64 = 1 << 30;
const HOUR: f64 = 3600.0;
const DAY: f64 = 24.0 * HOUR;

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
    }
}

#[test]
fn growth_is_said_against_the_earliest_measurement_within_a_day_at_least_an_hour_old() {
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
        grew,
        BTreeMap::new(),
        "the measurement a day and a half old is past a day, so it says no growth"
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
    assert_eq!(
        grew.grew.get(&odd.path).map(|growth| growth.bytes),
        Some(3 * GIB),
        "its growth wasn't read from the measurement before"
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
