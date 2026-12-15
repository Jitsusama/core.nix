//! What rent says, in a machine's row and at its top, of a rate that
//! leaves out what the table has no rate for.

use super::tests::{NOW, add, renting_at, round};
use super::*;
use crate::rent::tests::{machine, sample};
use std::path::Path;

/// Rent as one pass says it of a list of `machines` read ten minutes
/// ago under `renting`'s table with its samples in a folder of the
/// case's own, as the collection's JSON.
fn said_of(mut renting: Renting, machines: &[serde_json::Value]) -> serde_json::Value {
    let dir = tempfile::tempdir().expect("a folder is made");
    renting.samples = dir.path().join("samples.jsonl");
    let (history, zone) = (History::memory(), Zone::utc());
    let listed = sample(&rfc3339(NOW - 600.0), machines, 5000.0);
    let text = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
    add(&renting.samples, text.as_bytes());
    let rent = pass(&history, Some(&renting), &zone, NOW).expect("rent is said");
    serde_json::to_value(&rent).expect("rent is JSON")
}

// A machine whose rate leaves out what the table has no rate for read
// as any other's: a reader that sums the rows took that for the
// machine's rent, the notes alone saying otherwise. So its row says
// `unpriced`, by a key left out of every other row (VQWU3R, council
// 000013). It is said by the notes' own rule: of a machine that runs
// on a shape with no rate, and of one that holds a disk of a kind
// with none, running or not. Said of the shape alone, a row short of
// its disks read as whole (round 000459, F1, F8, F11, F15). A stopped
// machine's shape costs nothing and marks nothing. Machines of one
// name are one row, which says it where either does, whichever is
// listed first, and not for a stopped twin's shape (F2, F6, F12).
#[test]
fn a_machine_the_table_has_no_rate_for_part_of_says_so_in_its_row() {
    let fast = ("fast", 1000.0);
    let machines = [
        machine("rent-priced", "RUNNING", "big", fast),
        machine("rent-unpriced", "RUNNING", "odd", fast),
        machine("rent-stopped", "TERMINATED", "odd", fast),
        machine("rent-twice", "RUNNING", "big", fast),
        machine("rent-twice", "RUNNING", "odd", fast),
        machine("rent-twice-b", "RUNNING", "odd", fast),
        machine("rent-twice-b", "RUNNING", "big", fast),
        machine("rent-pair", "RUNNING", "big", fast),
        machine("rent-pair", "TERMINATED", "odd", fast),
        machine("rent-tape", "RUNNING", "big", ("tape", 1000.0)),
        machine("rent-tape-off", "TERMINATED", "big", ("tape", 1000.0)),
    ];
    let rent = said_of(renting_at(Path::new("/none")), &machines);
    let said = |name: &str| {
        let row = &rent["machines"][name];
        (row["unpriced"].as_bool(), row["rate"].as_f64().map(round))
    };
    let names = [
        "rent-priced",
        "rent-unpriced",
        "rent-stopped",
        "rent-twice",
        "rent-twice-b",
        "rent-pair",
        "rent-tape",
        "rent-tape-off",
    ];
    assert_eq!(
        names.map(said),
        [
            (None, Some(3.0)),
            (Some(true), Some(1.0)),
            (None, Some(1.0)),
            (Some(true), Some(4.0)),
            (Some(true), Some(4.0)),
            (None, Some(4.0)),
            (Some(true), Some(2.0)),
            (Some(true), Some(0.0)),
        ],
        "a machine whose rate leaves out a shape or a disk kind the table has no rate \
         for didn't say so in its row, or a row priced whole, or one whose stopped \
         machine alone is on such a shape, said it, or two of one name didn't say it \
         as one row whichever came first"
    );
}

// The collection's own `rate` is the first sum of the rows, with the
// loose disks, and Machines' headline shows it as it is said: a
// reader handed that figure had to walk every row to learn it was
// short, and a loose disk of a kind with no rate marked no row at
// all. So rent says `unpriced` at its top wherever the notes name
// anything the table has no rate for, and leaves the key out where
// they name nothing (round 000459, F19, F15).
#[test]
fn rent_says_at_its_top_that_its_rate_leaves_out_what_has_no_rate() {
    let priced = [machine("rent-priced", "RUNNING", "big", ("fast", 1000.0))];
    let on_tape = [machine("rent-tape", "TERMINATED", "big", ("tape", 1000.0))];
    let mut no_slow = renting_at(Path::new("/none"));
    no_slow.disks.remove("slow");
    let top = |renting: Renting, machines: &[serde_json::Value]| {
        let rent = said_of(renting, machines);
        let rows = rent["machines"].as_object().expect("the rows are listed");
        let marked = rows.values().filter(|row| row["unpriced"] == true).count();
        let named = rent["notes"]
            .to_string()
            .contains("The table has no rate for");
        (rent["unpriced"].as_bool(), marked, named)
    };
    assert_eq!(
        [
            top(renting_at(Path::new("/none")), &priced),
            top(renting_at(Path::new("/none")), &on_tape),
            top(no_slow, &priced),
        ],
        [
            (None, 0, false),
            (Some(true), 1, true),
            (Some(true), 0, true)
        ],
        "rent didn't say at its top that its rate leaves out what the table has no \
         rate for, a loose disk's kind too, or said it where the notes name nothing"
    );
}
