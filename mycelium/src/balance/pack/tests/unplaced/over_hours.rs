//! What a stretch of readings says the machines weighed carried: how
//! many they were and the cores work may use on them, the most they
//! had taken with what asked for one more beside it, and the longest
//! a run was held unplaced. A count of machines the work needed is
//! then said of the machines a verdict is said of, by a verdict's
//! own sums, and never of those that refuse work.

use serde_json::{Value, json};

use super::{Machine, Session, four, hub, listing, now, read};
use crate::balance::{Reading, over};

/// A reading of the four with twenty-one cores taken, `minute`
/// minutes on, `beside` them the machines that cost nothing.
fn minute(minute: i64, beside: Vec<Machine>) -> Reading {
    let no_sessions: [Session; 0] = [];
    let mut reading = read(&four(21, beside), &no_sessions, now());
    reading.at = (now() + jiff::SignedDuration::from_mins(minute)).to_string();
    reading
}

/// What an hour of `readings` says the machines weighed carried.
fn weighed(readings: &[Reading]) -> Value {
    let stretch = over(readings, now(), 1).expect("a stretch");
    serde_json::to_value(&stretch).expect("a stretch")["weighed"].clone()
}

// An hour's count of machines needed was said over every machine
// that cost money, thirteen that refused work among them, while the
// verdict weighed twenty-three: five read as more than needed that
// no reading would stop.
#[test]
fn a_stretch_says_how_many_were_weighed_and_their_cores() {
    let mut part = minute(3, vec![]);
    let pack = part.pack.as_mut().expect("a pack");
    (pack.cores, pack.cores_taken) = (None, None);
    let said = weighed(&[minute(1, vec![]), minute(2, vec![]), part]);
    assert_eq!(
        [&said["readings"], &said["machines"], &said["cores"]],
        [&json!(2), &json!(4.0), &json!(384.0)],
        "the mean of those weighed and of their cores, over the readings that say \
         their sums and no other: {said}"
    );
    let mut silent = minute(1, vec![]);
    let pack = silent.pack.as_mut().expect("a pack");
    pack.unsaid = serde_json::from_value(json!([{"machine": "wren", "lacks": []}]))
        .expect("one that doesn't say its figures");
    pack.cores = Some(288);
    assert_eq!(
        [&weighed(&[silent.clone()])["saying"], &weighed(&[silent])["cores"]],
        [&json!(3.0), &json!(288.0)],
        "those of them whose figures made the sums are counted beside them"
    );
}

#[test]
fn the_most_asked_counts_the_runs_that_ask_for_one_more_alone() {
    let readings = [
        minute(1, vec![hub(4, 76, 60, 0)]),
        minute(2, vec![hub(2, 40, 900, 0)]),
        minute(3, vec![]),
    ];
    assert_eq!(
        weighed(&readings)["asked"],
        json!({"at": readings[1].at, "cores": 61.0, "unplaced": 40}),
        "forty cores held a quarter of an hour ask beside the twenty-one taken, and \
         seventy-six held a minute ask for nothing"
    );
    let listed = minute(2, vec![listing(hub(2, 40, 900, 0), "heron", 0)]);
    let short_of_none = [minute(1, vec![]), listed];
    assert_eq!(
        weighed(&short_of_none)["asked"],
        json!({"at": short_of_none[1].at, "cores": 21.0, "unplaced": 0}),
        "runs held long on a list short of no machine ask for none, as in the verdict, \
         and of two readings that tie the later is said"
    );
}

#[test]
fn the_longest_wait_is_said_with_when_and_the_cores_held_then() {
    let readings = [
        minute(1, vec![hub(4, 76, 60, 0)]),
        minute(2, vec![hub(2, 40, 1922, 0)]),
        minute(3, vec![hub(1, 16, 30, 0)]),
    ];
    assert_eq!(
        weighed(&readings)["waited"],
        json!({"at": readings[1].at, "seconds": 1922, "cores": 40}),
        "the reading in which a run had been held longest, and the cores held in it"
    );
    assert_eq!(
        weighed(&[minute(1, vec![])])["waited"],
        Value::Null,
        "where no reading says a run held, no wait is said"
    );
}
