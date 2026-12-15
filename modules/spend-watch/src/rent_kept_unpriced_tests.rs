//! What rent says, in a machine's row and at its top, of a rate that
//! leaves out what the table has no rate for.

use super::tests::{NOW, add, renting_at, round};
use super::*;
use crate::rent::tests::{machine, sample};
use serde_json::json;
use std::path::Path;

/// Rent as one pass says it of a list of `machines` read ten minutes
/// ago under `renting`'s table with its samples in a folder of the
/// case's own, as the collection's JSON.
fn said_of(renting: Renting, machines: &[serde_json::Value]) -> serde_json::Value {
    said_at(renting, machines, NOW)
}

/// The same ([`said_of`]) as a pass at `now` says it, the list read
/// ten minutes before [`NOW`].
fn said_at(renting: Renting, machines: &[serde_json::Value], now: f64) -> serde_json::Value {
    let loose = json!([{"name": "rent-loose", "kind": "slow", "gb": 5000.0}]);
    said_with(renting, (machines, loose), now)
}

/// The same ([`said_at`]) of a list whose loose disks are `loose`,
/// of any kind and size, where `sample` writes one slow disk that
/// counts.
fn said_with(
    mut renting: Renting,
    (machines, loose): (&[serde_json::Value], serde_json::Value),
    now: f64,
) -> serde_json::Value {
    let dir = tempfile::tempdir().expect("a folder is made");
    renting.samples = dir.path().join("samples.jsonl");
    let (history, zone) = (History::memory(), Zone::utc());
    let mut listed = sample(&rfc3339(NOW - 600.0), machines, 0.0);
    listed.unattached = serde_json::from_value(loose).expect("the loose disks read");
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

/// How many disks rent's note of sizes out of bounds counts and what
/// it names as holding them, or none where it says no such note. The
/// note is read whole, from its first word to its full stop, and is
/// said once: read by its middle alone, a note reworded, said twice
/// or left open passed (round 000486, F8).
fn counted(rent: &serde_json::Value) -> Option<(u64, String)> {
    const LEAD: &str = "Disks listed at a size below nothing or over a million GB, which \
                        count as nothing: ";
    let notes = rent["notes"].as_array()?;
    let notes = notes.iter().filter_map(|note| note.as_str());
    let counts: Vec<&str> = notes.filter_map(|note| note.strip_prefix(LEAD)).collect();
    let &[said] = counts.as_slice() else {
        assert!(
            counts.is_empty(),
            "the note was said more than once: {counts:?}"
        );
        return None;
    };
    let said = said
        .strip_suffix('.')
        .expect("the note ends in a full stop");
    let (count, names) = said
        .split_once(", held by ")
        .expect("the note names holders");
    Some((
        count.parse().expect("the note counts disks"),
        names.to_owned(),
    ))
}

/// What [`counted`] answers of `count` disks held by `names`, where
/// the note is there.
fn dropped(count: u64, names: &str) -> (u64, String) {
    (count, names.to_owned())
}

/// The names of the rows of `rent` that say `unpriced`, a space
/// between them.
fn marked(rent: &serde_json::Value) -> String {
    let rows = rent["machines"].as_object().expect("the rows are listed");
    let marked = rows.iter().filter(|(_, row)| row["unpriced"] == true);
    let marked: Vec<&str> = marked.map(|(name, _)| name.as_str()).collect();
    marked.join(" ")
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
        let notes = rent["notes"].to_string();
        let named = notes.contains("The table has no rate for tape, which");
        let rate = rent["rate"].as_f64().map(round);
        let top = rent["unpriced"].as_bool();
        (marked(&rent), top, (named, counted(&rent)), rate)
    };
    let of = |kind: &str, sizes: [f64; 2]| {
        let [a, b] = sizes;
        read(&[holding("rent-a", kind, a), holding("rent-b", kind, b)])
    };
    let both = "rent-a rent-b".to_owned();
    let whole = || (String::new(), Some(false), (false, None), Some(4.5));
    assert_eq!(
        [of("tape", [0.0, 0.0]), of("fast", [0.0, 0.0])],
        [whole(), whole()],
        "a disk of no GB marked a rate short that was whole, in its row, at the top \
         or in a note, or the top didn't say `false` of it"
    );
    let out = [2_000_000.0, -5.0];
    let named = Some(dropped(2, "rent-a, rent-b"));
    assert_eq!(
        [of("tape", out), of("fast", out)],
        [
            (both.clone(), Some(true), (true, named.clone()), Some(4.5)),
            (both.clone(), Some(true), (false, named), Some(4.5)),
        ],
        "a disk dropped for a size out of bounds didn't mark its row and the top and \
         be counted in a note, whatever its kind, or a kind with a rate was named \
         as having none"
    );
    assert_eq!(
        of("tape", [1_000_000.0, 1.0]),
        (both, Some(true), (true, None), Some(4.5)),
        "a disk of a true size and a kind with no rate didn't mark its row and the \
         top, or was counted as out of bounds"
    );
}

// The count of disks dropped for their size was read by one case,
// of two machines alike within the hour, so three wrongs passed it
// (round 000472, F1, F8, F9, F16, F20). Asked of a list within the
// hour alone, it left a list past it saying no count beside a top
// that said short. Taken from the rows, the top said `false` over
// a loose disk dropped, which is in no row. And a row was never
// read beside one that holds no such disk: marked where any row
// holds one, or only where every disk of a row is one, the case
// passed. A disk of no GB of a kind with no rate, beside one that
// counts, still marks nothing (F2).
#[test]
fn a_disk_out_of_bounds_is_counted_wherever_it_is_and_marks_its_own_row_alone() {
    let table = || renting_at(Path::new("/none"));
    let disk = |name: &str, kind: &str, gb: f64| json!({"name": name, "kind": kind, "gb": gb});
    let read = |rent: &serde_json::Value| {
        let named = rent["notes"].to_string().contains("has no rate for");
        let rates = [&rent["rate"], &rent["loose"]].map(|rate| rate.as_f64().map(round));
        let top = rent["unpriced"].as_bool();
        (marked(rent), top, (named, counted(rent)), rates)
    };
    let below = [holding("rent-a", "fast", -5.0)];
    let over = json!([disk("rent-w", "slow", 2_000_000.0)]);
    let stale = said_with(table(), (&below, over), NOW + 7200.0);
    assert_eq!(
        read(&stale),
        (
            "rent-a".to_owned(),
            Some(true),
            (false, Some(dropped(2, "rent-a, loose rent-w"))),
            [None, Some(0.0)]
        ),
        "a list over an hour old didn't count its disks out of bounds, a machine's \
         and a loose one, or didn't mark the row and the top of them"
    );
    let priced = [machine("rent-a", "RUNNING", "big", ("fast", 1000.0))];
    let loose = json!([disk("rent-w", "fast", -1.0), disk("rent-x", "slow", 5000.0)]);
    assert_eq!(
        read(&said_with(table(), (&priced, loose), NOW)),
        (
            String::new(),
            Some(true),
            (false, Some(dropped(1, "loose rent-w"))),
            [Some(3.5), Some(0.5)]
        ),
        "a loose disk out of bounds beside machines priced whole wasn't counted and \
         said at the top, or marked a row, or took the loose disk that counts with it"
    );
    let mut mixed = holding("rent-a", "fast", 100.0);
    mixed["disks"] = json!([disk("", "fast", 100.0), disk("", "fast", -1.0)]);
    let mut beside = holding("rent-b", "fast", 100.0);
    beside["disks"] = json!([disk("", "fast", 100.0), disk("", "tape", 0.0)]);
    let machines = [mixed, beside];
    assert_eq!(
        read(&said_with(table(), (&machines, json!([])), NOW)),
        (
            "rent-a".to_owned(),
            Some(true),
            (false, Some(dropped(1, "rent-a"))),
            [Some(4.2), Some(0.0)]
        ),
        "a row holding one disk out of bounds beside one that counts wasn't marked, \
         or the row beside it was, or a disk of no GB of a kind with no rate was \
         named, or the disks that count weren't in the rate"
    );
}

// The note that counts the disks dropped for their size named none,
// so a reader had a count and no way to the lines gone wrong but the
// samples file itself (round 000472, F5, F19). It names what holds
// them as the list has them, a machine by its name and a loose disk
// as loose, each once however many of its disks are dropped, the
// first eight and no name past forty characters, as the table's own
// note names what has no rate. The count stays one of disks. The
// table here takes every name, since a loose disk with none is no
// thing rented for the work under a table that marks names.
//
// A holder is named once wherever its disks are listed: a second
// machine of one name after others, as two zones may hold, and two
// loose disks with no name or of one name apart from each other,
// where only neighbours were read and a fold of neighbours alone
// passed (round 000486, F1, F6, F16). A machine with no name has
// words of its own, where the note read «1 ().» (F2, F19). The long
// name is of letters of two bytes each, so a cut by bytes fails
// (F7).
#[test]
fn the_note_of_disks_out_of_bounds_names_what_holds_them() {
    let disk = |name: &str, gb: f64| json!({"name": name, "kind": "fast", "gb": gb});
    let mut twice = holding("rent-twice", "fast", -1.0);
    twice["disks"] = json!([disk("", -1.0), disk("", -2.0)]);
    let long = "rent-".to_owned() + &"é".repeat(60);
    let mut machines = vec![twice, holding(&long, "fast", -1.0)];
    machines.extend((0..3).map(|n| holding(&format!("rent-{n}"), "fast", -1.0)));
    machines.extend(["rent-twice", ""].map(|name| holding(name, "fast", -1.0)));
    let loose = ["rent-w", "", "rent-z", "", "rent-w"].map(|name| disk(name, -1.0));
    let mut table = renting_at(Path::new("/none"));
    table.named.clear();
    let rent = said_with(table, (&machines, json!(loose)), NOW);
    let named = format!(
        "rent-twice, {}, rent-0, rent-1, rent-2, a machine with no name, loose rent-w, \
         a loose disk and 1 more",
        long.chars().take(40).collect::<String>()
    );
    assert_eq!(
        counted(&rent),
        Some(dropped(13, &named)),
        "the note of disks out of bounds didn't count each disk and name what holds \
         them, each once wherever its disks are listed, a loose one as loose and a \
         machine with no name in words, the first eight and none past forty characters"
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
