//! A span between two samples of the cloud's list, priced by the table.

use super::*;
use serde_json::{Value, json};

/// A table where a big machine is two dollars an hour and a small one a
/// dollar, a GB of fast disk a tenth of a cent an hour and of slow a
/// hundredth, and what's rented for the work is named `rent-`.
pub(crate) fn renting() -> Renting {
    serde_json::from_value(json!({
        "samples": "/none", "named": ["rent-"],
        "shapes": {"big": 2.0, "small": 1.0},
        "disks": {"fast": 0.73, "slow": 0.073},
    }))
    .expect("the table reads")
}

/// A machine as the list has it, with one disk of `gb` of `kind`, or
/// none where that's nothing.
pub(crate) fn machine(name: &str, state: &str, shape: &str, (kind, gb): (&str, f64)) -> Value {
    let disks = if gb > 0.0 {
        json!([{"kind": kind, "gb": gb}])
    } else {
        json!([])
    };
    json!({
        "name": name, "state": state, "shape": shape, "zone": "here",
        "made": "2026-10-01T05:00:00.250-07:00", "disks": disks,
    })
}

/// The list as read at `at`, of `machines` and one loose slow disk of
/// `loose` GB, or none.
pub(crate) fn sample(at: &str, machines: &[Value], loose: f64) -> Sample {
    let unattached = if loose > 0.0 {
        json!([{"name": "rent-loose", "kind": "slow", "gb": loose}])
    } else {
        json!([])
    };
    serde_json::from_value(json!({"at": at, "machines": machines, "unattached": unattached}))
        .expect("the sample reads")
}

/// Costs to the tenth of a cent, so sums of halves and tenths compare.
fn cents(costs: &[Cost]) -> Vec<(&str, f64, f64)> {
    let round = |dollars: f64| (dollars * 1000.0).round() / 1000.0;
    costs
        .iter()
        .map(|cost| (cost.machine.as_str(), round(cost.ran), round(cost.disks)))
        .collect()
}

// Half an hour between two samples: a machine running in both ran the
// whole of it, one that stopped or started half; a disk both samples
// list pays the whole and one only the later lists half; and another's
// machine in the same list isn't counted.
#[test]
fn a_span_is_priced_by_what_ran_and_what_was_held() {
    let renting = renting();
    let before = sample(
        "2026-10-14T14:00:00Z",
        &[
            machine("rent-a", "RUNNING", "big", ("fast", 1000.0)),
            machine("rent-b", "RUNNING", "small", ("", 0.0)),
            machine("lab-1", "RUNNING", "big", ("fast", 1000.0)),
        ],
        0.0,
    );
    let after = sample(
        "2026-10-14T14:30:00Z",
        &[
            machine("rent-a", "RUNNING", "big", ("fast", 1000.0)),
            machine("rent-b", "TERMINATED", "small", ("", 0.0)),
            machine("rent-c", "RUNNING", "small", ("slow", 2000.0)),
            machine("lab-1", "RUNNING", "big", ("fast", 1000.0)),
        ],
        10_000.0,
    );
    let costs = renting.between(&renting.of_ours(before), &renting.of_ours(after), 1800.0);
    assert_eq!(
        cents(&costs),
        [
            ("rent-a", 1.0, 0.5),
            ("rent-b", 0.25, 0.0),
            ("rent-c", 0.25, 0.05),
            ("", 0.0, 0.25),
        ],
        "a span wasn't priced by what ran in it and what was held through it"
    );
}

// A machine deleted between two samples, its disk left loose, ran half
// the hour and pays for that disk once: half as the machine's, half as
// the loose one, where each used to pay the whole.
#[test]
fn a_machine_gone_leaves_its_disk_paid_once() {
    let renting = renting();
    let before = sample(
        "2026-10-14T14:00:00Z",
        &[machine("rent-a", "RUNNING", "big", ("slow", 10_000.0))],
        0.0,
    );
    let after = sample("2026-10-14T15:00:00Z", &[], 10_000.0);
    assert_eq!(
        cents(&renting.between(&before, &after, 3600.0)),
        [("rent-a", 1.0, 0.5), ("", 0.0, 0.5)],
        "a machine gone from the later sample didn't run half the span, or its disk paid twice"
    );
}

// A disk taken off a machine that stays, and left loose, pays once over
// the span, half as the machine's and half as the loose one, and so
// does one put onto it: where the machine paid by its later listing
// alone, the one paid half and the other one and a half times.
#[test]
fn a_disk_moved_on_or_off_a_machine_that_stays_pays_once() {
    let renting = renting();
    let held = sample(
        "2026-10-14T14:00:00Z",
        &[machine("rent-a", "RUNNING", "big", ("slow", 10_000.0))],
        0.0,
    );
    let bare = sample(
        "2026-10-14T15:00:00Z",
        &[machine("rent-a", "RUNNING", "big", ("", 0.0))],
        10_000.0,
    );
    let once = [("rent-a", 2.0, 0.5), ("", 0.0, 0.5)];
    assert_eq!(
        cents(&renting.between(&held, &bare, 3600.0)),
        once,
        "a disk taken off a machine that stays didn't pay once"
    );
    assert_eq!(
        cents(&renting.between(&bare, &held, 3600.0)),
        once,
        "a disk put onto a machine that stays didn't pay once"
    );
}

// Loose disks are summed and not told apart by their names, so two of
// one name, or of none, are each counted, where they were one disk in a
// span and two in the rate: two in the one sample and one of them in
// the other pay for one and a half over the hour between.
#[test]
fn loose_disks_of_one_name_are_each_counted() {
    let disk = json!({"name": "", "kind": "slow", "gb": 10_000.0});
    let listed = |at: &str, disks: &[&Value]| -> Sample {
        serde_json::from_value(json!({"at": at, "unattached": disks})).expect("the sample reads")
    };
    let two = listed("2026-10-14T14:00:00Z", &[&disk, &disk]);
    let one = listed("2026-10-14T15:00:00Z", &[&disk]);
    assert_eq!(
        cents(&renting().between(&two, &one, 3600.0)),
        [("", 0.0, 1.5)],
        "two loose disks of one name weren't each counted"
    );
}

// A disk whose size is below nothing, or past any the cloud rents, is a
// line gone wrong and counts nothing, where the one took real disks'
// rent away and the other would have filled a month's sum. The limit is
// a million GB: one of just that counts, and one a GB past it doesn't.
#[test]
fn a_disk_of_no_true_size_counts_nothing() {
    let listed: Sample = serde_json::from_value(json!({
        "at": "2026-10-14T14:00:00Z",
        "unattached": [
            {"name": "rent-w", "kind": "slow", "gb": -10_000.0},
            {"name": "rent-x", "kind": "slow", "gb": 1_000_001.0},
            {"name": "rent-y", "kind": "slow", "gb": 1_000_000.0},
            {"name": "rent-z", "kind": "slow", "gb": 10_000.0},
        ],
    }))
    .expect("the sample reads");
    let loose = renting().loose(&listed);
    assert_eq!(
        (loose * 1000.0).round() / 1000.0,
        101.0,
        "a disk of no true size was counted, or the largest true one wasn't"
    );
}

// A shape or a kind of disk the table doesn't price counts as nothing
// and is named, a stopped machine's shape apart, which pays nothing.
#[test]
fn what_the_table_doesn_t_price_counts_nothing_and_is_named() {
    let renting = renting();
    let listed = sample(
        "2026-10-14T14:00:00Z",
        &[
            machine("rent-a", "RUNNING", "odd", ("tape", 1000.0)),
            machine("rent-b", "TERMINATED", "rare", ("slow", 1000.0)),
        ],
        0.0,
    );
    let costs = renting.between(&listed, &listed, 3600.0);
    assert_eq!(
        cents(&costs),
        [("rent-a", 0.0, 0.0), ("rent-b", 0.0, 0.1), ("", 0.0, 0.0)],
        "a thing the table doesn't price was counted"
    );
    assert_eq!(
        renting
            .short(&listed)
            .unpriced
            .into_iter()
            .collect::<Vec<_>>(),
        ["odd", "tape"],
        "what the table doesn't price wasn't named, or a stopped machine's shape was"
    );
}

// A disk of no GB takes nothing from a rate whatever the table holds,
// so its kind isn't named as left out for want of a rate: named by
// its kind alone, a rate that was whole was said short (round 000463,
// F1, F8, F12, F17). One of any other size is named, on a machine or
// loose: a size out of bounds is a line gone wrong, dropped by the
// price over a disk somebody pays for, and left unnamed with one of
// no GB the one word of a rate short of it was lost (round 000469,
// F1, F12, F14). Such disks are counted too, whatever their kind.
// The size is asked disk by disk: one of no GB beside one that
// counts names the kind of the one that counts alone (F8).
#[test]
fn a_disk_of_no_gb_is_not_named_as_unpriced_and_one_out_of_bounds_is_counted() {
    let of = |machine: serde_json::Value, loose: serde_json::Value| {
        let listed: Sample = serde_json::from_value(json!({
            "at": "2026-10-14T14:00:00Z",
            "machines": [{
                "name": "rent-a", "state": "TERMINATED", "shape": "big", "zone": "here",
                "made": "2026-10-01T05:00:00.250-07:00", "disks": machine,
            }],
            "unattached": loose,
        }))
        .expect("the sample reads");
        let short = renting().short(&listed);
        let named = short.unpriced.iter().cloned().collect::<Vec<_>>();
        (named.join(" "), short.disks_dropped())
    };
    let sized = |gb: f64| {
        of(
            json!([{"kind": "tape", "gb": gb}]),
            json!([{"name": "rent-w", "kind": "reel", "gb": gb}]),
        )
    };
    assert_eq!(
        sized(0.0),
        (String::new(), 0),
        "a disk of no GB was named as left out for want of a rate, or counted as \
         out of bounds"
    );
    let named = |count: usize| ("reel tape".to_owned(), count);
    assert_eq!(
        [-10_000.0, 1_000_001.0, 1_000_000.0, 1.0].map(sized),
        [named(2), named(2), named(0), named(0)],
        "a disk of a kind with no rate wasn't named whatever its size but none, or \
         one out of bounds wasn't counted, or one within them was"
    );
    let fast = |gb: f64| json!({"kind": "fast", "gb": gb});
    let beside = of(
        json!([fast(100.0), {"kind": "drum", "gb": 0.0}, fast(-1.0)]),
        json!([{"name": "rent-w", "kind": "tape", "gb": 5.0},
               {"name": "rent-x", "kind": "reel", "gb": 0.0}]),
    );
    assert_eq!(
        beside,
        ("tape".to_owned(), 1),
        "the size wasn't asked disk by disk: a disk of no GB was named beside one \
         that counts, or one out of bounds of a kind with a rate wasn't counted"
    );
}

// What holds a dropped disk is kept once with how many of its disks
// are dropped: a machine by its name however many, one with no name
// in words of its own, and each loose disk as loose by its own. Kept
// for every dropped disk, a machine's name was copied once a disk,
// so one line of the samples file cost its longest name times its
// disks in memory, twice a pass, where a count had cost nothing, and
// a watch ended by such a line met it again as it started (round
// 000486, F12, F3). A machine with no name was a holder of no
// letters (F2, F19).
#[test]
fn a_holder_is_kept_once_however_many_of_its_disks_are_dropped() {
    let disk = |name: &str, gb: f64| json!({"name": name, "kind": "fast", "gb": gb});
    let machine = |name: &str, disks: serde_json::Value| {
        json!({
            "name": name, "state": "RUNNING", "shape": "big", "zone": "here",
            "made": "2026-10-01T05:00:00.250-07:00", "disks": disks,
        })
    };
    let out = || disk("", -1.0);
    let listed: Sample = serde_json::from_value(json!({
        "at": "2026-10-14T14:00:00Z",
        "machines": [
            machine("rent-a", json!([out(), disk("", 10.0), out(), out()])),
            machine("rent-b", json!([disk("", 10.0)])),
            machine("", json!([out()])),
            machine("rent-a", json!([out()])),
        ],
        "unattached": [disk("rent-w", -1.0), out(), disk("rent-x", 10.0), disk("rent-w", -1.0)],
    }))
    .expect("the sample reads");
    let short = renting().short(&listed);
    let held = short
        .dropped
        .iter()
        .map(|(holder, disks)| (holder.as_str(), *disks));
    assert_eq!(
        (held.collect::<Vec<_>>(), short.disks_dropped()),
        (
            vec![
                ("rent-a", 3),
                ("a machine with no name", 1),
                ("rent-a", 1),
                ("loose rent-w", 1),
                ("a loose disk", 1),
                ("loose rent-w", 1),
            ],
            8
        ),
        "a machine's name wasn't kept once for all its dropped disks, or one with no \
         name had no words, or a loose disk wasn't said as loose by its own, or the \
         disks weren't all counted"
    );
}

// A size that is no number answered false both ways: neither counted
// nor out of bounds, so a disk of it would have been dropped by the
// price and marked nothing, as one of no GB is, though only none is
// no rent (round 000472, F14). No list read from JSON holds such a
// size today. Out of bounds is whatever isn't from nothing to the
// most a disk is taken to hold.
#[test]
fn a_size_that_is_no_number_is_out_of_bounds() {
    let sized = |gb: f64| {
        let disk = Disk {
            name: String::new(),
            kind: "fast".into(),
            gb,
        };
        (disk.counts(), disk.out_of_bounds())
    };
    let listed = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -0.0,
        0.0,
        MOST_GB,
    ];
    assert_eq!(
        listed.map(sized),
        [
            (false, true),
            (false, true),
            (false, true),
            (false, false),
            (false, false),
            (true, false)
        ],
        "a size that is no number, or one without end, wasn't out of bounds, or \
         none was, or the most a disk may hold didn't count"
    );
}

// A machine's name says who asked for it where it's the mark, the asker
// and when it was made; under two marks the longer is the one it begins
// with.
#[test]
fn a_machine_s_name_says_who_asked() {
    let mut renting = renting();
    renting.named.push("rent-cloud-".into());
    let asked: Vec<String> = [
        "rent-pur3w9-1796490109",
        "rent-cloud-ab12-1796490109",
        "rent-gateway",
        "rent-cloud-gateway",
        "lab-x-1",
    ]
    .into_iter()
    .map(|name| renting.asker(name))
    .collect();
    assert_eq!(
        asked,
        ["PUR3W9", "AB12", "", "", ""],
        "a name didn't say who asked, or one that says nobody named someone"
    );
}

// A list with no disk in it costs nothing an hour, written as nothing:
// a sum of no numbers is a zero below nothing, which a file would show
// as `-0.0`.
#[test]
fn no_disk_costs_nothing_and_is_written_so() {
    let renting = renting();
    let bare = sample(
        "2026-10-14T14:00:00Z",
        &[machine("rent-a", "STOPPED", "big", ("fast", 0.0))],
        0.0,
    );
    let written = |dollars: f64| json!(dollars).to_string();
    assert_eq!(
        (
            written(renting.loose(&bare)),
            written(renting.rate(&bare.machines[0]))
        ),
        ("0.0".to_owned(), "0.0".to_owned()),
        "what no disk costs wasn't written as nothing"
    );
}

// A config says where the samples are and what each thing costs, and a
// key the watch doesn't know is refused, so a table misnamed isn't
// taken for one that prices nothing.
#[test]
fn a_config_says_where_the_samples_are_and_what_things_cost() {
    let with = |rent: Value| {
        serde_json::from_value::<crate::config::Config>(json!({
            "sessions": "/s", "runs": "/r", "registry": "/g", "quests": "/q",
            "state": "/t", "rent": rent,
        }))
    };
    let config = with(json!({
        "samples": "/x/samples.jsonl", "named": ["rent-"],
        "shapes": {"big": 2.0}, "disks": {"slow": 0.073},
    }))
    .expect("a rent with its table reads");
    let rent = config.rent.unwrap_or_default();
    assert_eq!(
        (
            rent.samples.to_str(),
            rent.named.len(),
            rent.shapes.get("big"),
            rent.disks.get("slow")
        ),
        (Some("/x/samples.jsonl"), 1, Some(&2.0), Some(&0.073)),
        "a config's rent didn't read as it was written"
    );
    with(json!({"samples": "/x/samples.jsonl", "rates": {"big": 2.0}}))
        .expect_err("a rent with a key the watch doesn't know was taken");
}

// A span is shared among the clock hours it lies in by its seconds in
// each, and one ending on the hour gives the next hour none.
#[test]
fn a_span_lies_in_each_clock_hour_it_crosses() {
    let ten = 10.0 * HOUR;
    assert_eq!(
        hours(ten - 600.0, ten + 300.0),
        [(9, 600.0), (10, 300.0)],
        "a span across the hour wasn't shared by its seconds in each"
    );
    assert_eq!(
        hours(ten - 600.0, ten),
        [(9, 600.0)],
        "a span ending on the hour gave the next hour some"
    );
    assert_eq!(
        hours(ten - 600.0, ten + 2.0 * HOUR),
        [(9, 600.0), (10, HOUR), (11, HOUR)],
        "a span over whole hours didn't give each its whole"
    );
}
