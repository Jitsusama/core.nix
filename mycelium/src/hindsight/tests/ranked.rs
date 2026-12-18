//! Cases of which machine could have taken a start in the chosen
//! one's place: one that met the work's preferences as well, as
//! placing ranked them, by which each met, earliest most, where the
//! record keeps which, and not by how many.

use serde_json::json;

use super::super::{MEASURES, Regret, judge};
use super::{placed, reading};
use crate::balance::Reading;
use crate::placement::Need;
use crate::placements::{Log, Record};

/// `record` with what each of its machines met of the work's
/// preferences kept as placing keeps it: `met` for each machine in
/// the record's order, and how many of them as its count.
fn meeting(record: &Record, met: &[&[bool]]) -> Record {
    let mut kept = serde_json::to_value(record).expect("a record is said as JSON");
    for (at, met) in met.iter().enumerate() {
        let judged = kept
            .pointer_mut(&format!("/decision/judged/{at}"))
            .expect("a judgement for each machine");
        judged["met"] = json!(met);
        judged["preferred"] = json!(met.iter().filter(|&&met| met).count());
    }
    serde_json::from_value(kept).expect("and reads as a record")
}

/// Three starts within a minute onto `chosen`, skiff far less full
/// than kestrel at each, kestrel having met `kestrel` of the work's
/// three preferences and skiff `skiff`.
fn bunch(chosen: &str, kestrel: &[bool], skiff: &[bool]) -> Vec<Record> {
    ["00", "20", "40"]
        .iter()
        .map(|second| {
            let record = placed(
                &format!("2026-11-16T03:00:{second}Z"),
                chosen,
                &[("kestrel", 1.0), ("skiff", 9.0)],
            );
            meeting(&record, &[kestrel, skiff])
        })
        .collect()
}

/// A reading ten seconds past a minute after the first of a bunch:
/// kestrel carrying most of what it can and skiff a tenth.
fn a_minute_on() -> [Reading; 1] {
    [reading(
        "2026-11-16T03:01:10Z",
        &[("kestrel", 0.9), ("skiff", 0.1)],
    )]
}

// A record that doesn't judge the machine it chose says nothing of
// what that machine met, so a machine it judges as qualifying could
// have taken the start, and its carrying less by far is a regret.
#[test]
fn a_start_whose_record_judges_no_machine_chosen_regrets_against_one_it_judges() {
    let records = [placed("2026-11-16T04:00:00Z", "kestrel", &[("skiff", 9.0)])];
    let readings = [reading(
        "2026-11-16T04:01:10Z",
        &[("kestrel", 0.8), ("skiff", 0.2)],
    )];
    let hindsight = judge(&records, &readings);
    assert_eq!(
        hindsight.regrets,
        [Regret {
            at: "2026-11-16T04:00:00Z".to_owned(),
            machine: "kestrel".to_owned(),
            load: 0.8,
            better: "skiff".to_owned(),
            better_load: 0.2,
        }],
        "skiff qualified and carried less, and nothing says kestrel met more"
    );
}

// Placing puts a machine that meets the first preference before one
// that meets only later ones, however many: a start that went to
// kestrel for the first is neither a regret nor part of a herd,
// though skiff met two and had space by far.
#[test]
fn a_machine_meeting_the_first_preference_alone_is_no_regret_against_one_meeting_two_later() {
    let records = bunch("kestrel", &[true, false, false], &[false, true, true]);
    let hindsight = judge(&records, &a_minute_on());
    assert_eq!(hindsight.judged, 1, "the first, a minute before it");
    assert_eq!(
        hindsight.regrets,
        [],
        "placed where the first preference was met, on purpose"
    );
    assert_eq!(
        hindsight.herds,
        [],
        "and no herd: skiff was never as good a choice"
    );
}

// The other way about, the machine that meets the first preference
// could have taken a start that went to one meeting two later ones:
// by count it met fewer, and as placing ranks them it met more.
#[test]
fn a_machine_meeting_two_later_preferences_regrets_against_one_meeting_the_first() {
    let records = bunch("kestrel", &[false, true, true], &[true, false, false]);
    let hindsight = judge(&records, &a_minute_on());
    assert_eq!(
        hindsight.regrets,
        [Regret {
            at: "2026-11-16T03:00:00Z".to_owned(),
            machine: "kestrel".to_owned(),
            load: 0.9,
            better: "skiff".to_owned(),
            better_load: 0.1,
        }],
        "skiff met the first preference and carried less, so kestrel is a regret"
    );
}

// Placing orders a machine whose work disk is filling after every
// machine heard with room whose isn't, whatever its headroom: a start
// that passed it went where it was meant to, so it is neither a
// regret nor part of a herd, though skiff had space by far. Only a
// line that says a machine was ordered so reads so, and no line
// kept before the key holds it.
#[test]
fn a_machine_passed_for_its_work_disk_filling_is_no_regret_nor_herd() {
    let records: Vec<Record> = (bunch("kestrel", &[], &[]).iter())
        .map(|record| {
            let mut kept = serde_json::to_value(record).expect("a record is said as JSON");
            kept["decision"]["judged"][1]["work_disk_filling"] = json!(true);
            serde_json::from_value(kept).expect("and reads as a record")
        })
        .collect();
    let hindsight = judge(&records, &a_minute_on());
    assert_eq!(hindsight.judged, 1, "the first, a minute before it");
    assert_eq!(
        (hindsight.regrets.len(), hindsight.herds.len()),
        (0, 0),
        "skiff was passed for its work disk, on purpose: {:?} {:?}",
        hindsight.regrets,
        hindsight.herds
    );
}

// What counts as a regret or a herd changed with what a choice for a
// preference is judged by, so lines kept under the name before are
// never read as these.
#[test]
fn the_measures_are_named_anew_since_a_preference_is_judged_by_which_were_met() {
    assert_eq!(
        MEASURES, "hindsight/3",
        "what is counted changed, so the measures are named anew, hindsight/3"
    );
}

// The placements' log keeps of work that names its machine what was
// read of that machine alone, yet of a start how every machine was
// judged: a machine a start's record doesn't judge could have taken
// it, so a line without skiff's judgement would regret kestrel.
#[test]
fn a_start_kept_naming_its_machine_regrets_no_machine_that_could_not_take_it() {
    let mut made = placed(
        "2026-11-16T03:00:00Z",
        "kestrel",
        &[("kestrel", 1.0), ("skiff", 9.0)],
    );
    made.work.needs = vec![Need::Machine("kestrel".to_owned())];
    made.decision.judged[1].qualifies = false;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().join("placements"));
    log.keep_each(&made, jiff::civil::date(2026, 11, 16))
        .expect("kept");
    let said = std::fs::read_to_string(folder.path().join("placements/2026-11-16.jsonl"))
        .expect("the day's file");
    let kept: Record =
        serde_json::from_str(said.lines().next().expect("a line")).expect("a record");
    let as_made = judge(std::slice::from_ref(&made), &a_minute_on());
    assert_eq!(
        (as_made.judged, as_made.regrets.len()),
        (1, 0),
        "as it was made it is judged, and skiff, which is not the machine named, is no regret"
    );
    assert_eq!(
        judge(&[kept], &a_minute_on()),
        as_made,
        "read back from its line hindsight says of it what it said of it as made"
    );
}
