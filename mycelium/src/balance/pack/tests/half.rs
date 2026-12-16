//! Where the verdict turns once two machines' worth is set aside
//! and work may fill a half of the others: the two largest are the
//! ones kept spare, and the others fill to a half between them.

use serde_json::{Value, json};

use super::{Machine, Reading, Session, machine, now, pack, read, sized, verdict};

/// Four machines of ninety-six cores, osprey taking `taken` of its
/// own and tern one, skiff holding the fewest sessions.
fn four(taken: u32) -> [Machine; 4] {
    [
        machine("osprey", taken, 0.0, 40, 2),
        machine("skiff", 0, 0.0, 40, 1),
        machine("tern", 1, 0.0, 40, 2),
        machine("wren", 0, 0.0, 40, 3),
    ]
}

/// With two of four set aside, work may take a half of the other
/// two, ninety-six cores; with one gone, a half of the one left.
#[test]
fn the_verdict_turns_exactly_where_a_half_of_the_others_is_taken() {
    assert_eq!(
        [47, 48, 95, 96].map(|taken| verdict(&four(taken))),
        [
            json!("one_fewer"),
            json!("as_is"),
            json!("as_is"),
            json!("one_more")
        ],
        "forty-eight taken fill a half of the one left with skiff gone and forty-nine \
         don't; ninety-six fill a half of two and ninety-seven don't"
    );
    // The emptiest by sessions has the work: it still counts.
    let its_own = [
        machine("osprey", 1, 0.0, 40, 2),
        machine("skiff", 48, 0.0, 40, 1),
        machine("tern", 0, 0.0, 40, 2),
        machine("wren", 0, 0.0, 40, 3),
    ];
    assert_eq!(
        (
            verdict(&its_own),
            pack(&its_own)["emptiest"]["machine"].clone()
        ),
        (json!("as_is"), json!("skiff")),
        "the work of the one that would go moves to the others, so it is counted"
    );
}

/// Two machines are the two kept spare, so neither goes, and nothing
/// may be taken of them before one more is wanted.
#[test]
fn fewer_than_three_stay_idle_and_want_one_more_once_work_is_taken() {
    let two = |taken| {
        [
            machine("osprey", taken, 0.0, 40, 2),
            machine("skiff", 0, 0.0, 40, 1),
        ]
    };
    let idle = pack(&two(0));
    assert_eq!(
        (
            idle["verdict"].clone(),
            idle.get("emptiest_first"),
            idle["overhead_cores"].clone()
        ),
        (json!("as_is"), None, json!(192)),
        "two idle machines are the two set aside, so they stay two"
    );
    assert_eq!(
        verdict(&two(1)),
        json!("one_more"),
        "one core taken of them leaves the two no longer spare"
    );
    assert_eq!(
        verdict(&[machine("osprey", 0, 0.02, 40, 1)]),
        json!("one_more"),
        "one machine alone wants another once any of it is busy, run or none"
    );
    let three = pack(&[
        machine("osprey", 0, 0.0, 40, 2),
        machine("skiff", 0, 0.0, 40, 1),
        machine("tern", 0, 0.0, 40, 3),
    ]);
    assert_eq!(
        (three["verdict"].clone(), three["fewer"].clone()),
        (json!("one_fewer"), json!(1)),
        "a third idle machine may go, and no second with it"
    );
}

/// One machine of ninety-six cores beside four of sixteen: the two
/// largest of those left are set aside, whatever their size.
#[test]
fn machines_of_unlike_size_set_aside_the_two_largest_of_those_left() {
    let said = |taken: [u32; 3]| {
        let small = |name, taken| sized(machine(name, taken, 0.0, 0, 1), 16, 2);
        let pack = pack(&[
            machine("osprey", 0, 0.0, 0, 0),
            small("heron", taken[0]),
            small("skiff", taken[1]),
            small("tern", taken[2]),
            small("wren", 0),
        ]);
        let named: [Value; 3] = ["verdict", "fewer", "overhead_cores"].map(|key| pack[key].clone());
        (pack["emptiest"]["machine"].clone(), named)
    };
    let goes = |fewer: u32| {
        (
            json!("osprey"),
            [json!("one_fewer"), json!(fewer), json!(112)],
        )
    };
    assert_eq!(
        said([4, 4, 0]),
        goes(2),
        "the largest and one more gone, eight taken fill a half of the one small \
         machine left once two are set aside"
    );
    assert_eq!(
        said([5, 4, 0]),
        goes(1),
        "nine don't, and fit in a half of two with the largest alone gone"
    );
    assert_eq!(
        said([6, 6, 4]),
        goes(1),
        "sixteen fill a half of the two small machines not set aside"
    );
    assert_eq!(
        said([6, 6, 5]),
        (json!("osprey"), [json!("as_is"), Value::Null, json!(112)]),
        "and seventeen don't, though they fit in a half of what all five leave"
    );
}

/// A line kept before this rule says the cores of one machine as
/// its overhead, by a word this build doesn't read.
#[test]
fn a_line_kept_with_one_machine_set_aside_reads_back_with_no_pack() {
    let no_sessions: [Session; 0] = [];
    let reading = read(&four(0), &no_sessions, now());
    let mut line = serde_json::to_value(reading).expect("a reading");
    assert_eq!(
        line["pack"]["overhead_by"],
        json!("two_largest"),
        "what this build says its overhead is by"
    );
    let kept: Reading = serde_json::from_value(line.clone()).expect("its own line reads back");
    assert!(kept.pack.is_some(), "its own line holds a pack");
    line["pack"]["overhead_by"] = json!("largest");
    let older: Reading = serde_json::from_value(line).expect("an older line still reads");
    assert!(
        older.pack.is_none(),
        "an overhead of one machine's worth is no pack of this rule"
    );
}
