//! What rent says, in a machine's row and at its top, of a rate that
//! leaves out what the table has no rate for.

use super::tests::{NOW, add, renting_at, round};
use super::*;
use crate::rent::tests::{machine, sample};
use std::path::Path;

/// Rent as one pass says it of a list of `machines` read ten minutes
/// ago under `renting`'s table with its samples in a folder of the
/// case's own, as the collection's JSON.
fn said_of(renting: Renting, machines: &[serde_json::Value]) -> serde_json::Value {
    said_at(renting, machines, NOW)
}

/// The same ([`said_of`]) as a pass at `now` says it, the list read
/// ten minutes before [`NOW`].
fn said_at(mut renting: Renting, machines: &[serde_json::Value], now: f64) -> serde_json::Value {
    let dir = tempfile::tempdir().expect("a folder is made");
    renting.samples = dir.path().join("samples.jsonl");
    let (history, zone) = (History::memory(), Zone::utc());
    let listed = sample(&rfc3339(NOW - 600.0), machines, 5000.0);
    let text = serde_json::to_string(&listed).expect("the sample is JSON") + "\n";
    add(&renting.samples, text.as_bytes());
    let rent = pass(&history, Some(&renting), &zone, now).expect("rent is said");
    serde_json::to_value(&rent).expect("rent is JSON")
}

/// A running big machine as the list has it, with one disk of `gb` of
/// `kind` whatever `gb` is, where `machine` writes no disk of nothing.
fn holding(name: &str, kind: &str, gb: f64) -> serde_json::Value {
    let mut listed = machine(name, "RUNNING", "big", (kind, 1.0));
    listed["disks"][0]["gb"] = gb.into();
    listed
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

// A key says a rate short, so it is true only where something is
// left out. A disk of no GB takes nothing from a rate whatever its
// kind's rate, and the rule asked its kind alone: such a disk of a
// kind with no rate marked its row and the top over a rate that was
// whole (round 000463, F1, F8, F12, F17). It marks nothing and its
// kind is named in no note. A disk of a size out of bounds is another
// thing: a line gone wrong, dropped by the price over a disk somebody
// pays for, so the rate is short of it whatever its kind. Taken with
// one of no GB it marked nothing, and the top said `false` over a
// rate short of it (round 000469, F1, F10, F12, F14). It marks its
// row and the top and a note counts it, of a kind with a rate too,
// where the table's own note is said only of a kind with none. The
// top is read as it is said, `false` apart from a key left out (F5).
#[test]
fn a_disk_out_of_bounds_marks_its_rate_short_and_one_of_no_gb_does_not() {
    let read = |machines: &[serde_json::Value]| {
        let rent = said_of(renting_at(Path::new("/none")), machines);
        let rows = rent["machines"].as_object().expect("the rows are listed");
        let marked = rows.iter().filter(|(_, row)| row["unpriced"] == true);
        let marked: Vec<&str> = marked.map(|(name, _)| name.as_str()).collect();
        let notes = rent["notes"].to_string();
        let counted = notes.contains("over a million GB, which count as nothing: 2.");
        let named = notes.contains("The table has no rate for tape, which");
        let rate = rent["rate"].as_f64().map(round);
        let top = rent["unpriced"].as_bool();
        (marked.join(" "), top, (named, counted), rate)
    };
    let of = |kind: &str, sizes: [f64; 2]| {
        let [a, b] = sizes;
        read(&[holding("rent-a", kind, a), holding("rent-b", kind, b)])
    };
    let both = "rent-a rent-b".to_owned();
    let whole = || (String::new(), Some(false), (false, false), Some(4.5));
    assert_eq!(
        [of("tape", [0.0, 0.0]), of("fast", [0.0, 0.0])],
        [whole(), whole()],
        "a disk of no GB marked a rate short that was whole, in its row, at the top \
         or in a note, or the top didn't say `false` of it"
    );
    let out = [2_000_000.0, -5.0];
    assert_eq!(
        [of("tape", out), of("fast", out)],
        [
            (both.clone(), Some(true), (true, true), Some(4.5)),
            (both.clone(), Some(true), (false, true), Some(4.5)),
        ],
        "a disk dropped for a size out of bounds didn't mark its row and the top and \
         be counted in a note, whatever its kind, or a kind with a rate was named \
         as having none"
    );
    assert_eq!(
        of("tape", [1_000_000.0, 1.0]),
        (both, Some(true), (true, false), Some(4.5)),
        "a disk of a true size and a kind with no rate didn't mark its row and the \
         top, or was counted as out of bounds"
    );
}

// A list over an hour old says no rate, and still says each row's
// and the loose disks' as they were listed, so the top says what the
// table has no rate for there too, as the note beside it does. The
// top's key was asked of the last sample and the note's set built
// apart from it, and no case read either past the hour: asked of a
// list still fresh, the key went with the rate and every case passed
// (round 000463, F4, F6).
#[test]
fn rent_says_its_rate_short_at_its_top_of_a_list_too_old_to_say_a_rate() {
    let on_tape = [machine("rent-tape", "RUNNING", "big", ("tape", 1000.0))];
    let rent = said_at(renting_at(Path::new("/none")), &on_tape, NOW + 7200.0);
    let named = rent["notes"]
        .to_string()
        .contains("The table has no rate for");
    assert_eq!(
        (
            rent["rate"].is_null(),
            rent["unpriced"].as_bool(),
            rent["machines"]["rent-tape"]["unpriced"].as_bool(),
            named
        ),
        (true, Some(true), Some(true), true),
        "a list over an hour old said a rate, or didn't say at its top, in its row \
         and in a note what the table has no rate for"
    );
}

// The collection's own `rate` is the first sum of the rows, with the
// loose disks, and Machines' headline shows it as it is said: a
// reader handed that figure had to walk every row to learn it was
// short, and a loose disk of a kind with no rate marked no row at
// all. So rent says `unpriced` at its top wherever the notes name
// anything the table has no rate for (round 000459, F19, F15). Where
// they name nothing it says `false`, and so does rent read before
// any sample: left out there, the key couldn't be told from a build
// that never wrote it, and a reader that took a key left out for a
// rate whole was wrong of every collection an older watch left
// (round 000463, F11, F19). Only rent unread leaves it out, as the
// contract's examples of a hold do.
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
            (Some(false), 0, false),
            (Some(true), 1, true),
            (Some(true), 0, true)
        ],
        "rent didn't say at its top that its rate leaves out what the table has no \
         rate for, a loose disk's kind too, or didn't say that it leaves nothing out \
         where the notes name nothing"
    );
    let dir = tempfile::tempdir().expect("a folder is made");
    let unlisted = renting_at(&dir.path().join("samples.jsonl"));
    let rent = pass(&History::memory(), Some(&unlisted), &Zone::utc(), NOW);
    let rent = serde_json::to_value(rent.expect("rent is said")).expect("rent is JSON");
    assert_eq!(
        (rent["unread"].as_bool(), rent["unpriced"].as_bool()),
        (None, Some(false)),
        "rent read before any sample didn't say at its top that nothing is left out"
    );
}
