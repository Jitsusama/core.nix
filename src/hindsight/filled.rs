//! Starts onto a machine that costs money being filled tightest first
//! ([`crate::placement::Judgement::filled`]), judged apart from the
//! rest. The room placement passed for such a machine was passed on
//! purpose, so the start is no regret and no part of a herd; what can
//! go wrong with it is that the machine was filled past its room, so it
//! is judged by whether its machine was over a minute on, and not at
//! all where its machine wasn't heard since.

use serde::{Deserialize, Serialize};

use crate::balance::Reading;

/// A start onto a machine being filled whose machine, a minute on, was
/// over.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Crowded {
    /// When the work was placed.
    pub at: String,
    /// The machine chosen.
    pub machine: String,
    /// Its load when judged.
    pub load: f64,
}

/// Whether `reading` says anything of `one` since it was placed: not
/// where the facts it holds of its machine are older than the start,
/// as of one filled until its node said nothing more, which would read
/// as filled and fine by what it said before. Facts that don't say
/// their age are taken as said since.
pub(super) fn heard(one: &super::Placed, reading: &Reading) -> bool {
    let Ok(at) = reading.at.parse::<jiff::Timestamp>() else {
        return true;
    };
    let since = at.duration_since(one.at).as_secs();
    reading
        .machines
        .iter()
        .find(|carried| carried.machine == one.machine)
        .and_then(|carried| carried.age)
        .is_none_or(|age| age <= since)
}

/// What `reading` says of `one`, a start onto a machine being filled
/// that carried `load`: crowded where its machine was over.
pub(super) fn crowded(one: &super::Placed, reading: &Reading, load: f64) -> Option<Crowded> {
    let over = reading
        .machines
        .iter()
        .find(|carried| carried.machine == one.machine)?
        .over;
    over.then(|| Crowded {
        at: one.record.at.clone(),
        machine: one.machine.to_owned(),
        load,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{placed, reading};
    use super::super::{Flag, Herd, MEASURES, Regret, judge};
    use super::*;
    use crate::placement::Placement;
    use crate::placements::Record;

    /// `record`, placed among machines that cost money filled tightest
    /// first, as the judgement of the machine it chose then says.
    fn filling(mut record: Record) -> Record {
        let Placement::Placed { machine, .. } = record.decision.placement.clone() else {
            return record;
        };
        for judged in &mut record.decision.judged {
            judged.filled = judged.machine == machine;
        }
        record
    }

    /// A reading at `at` of tern carrying `tern` and wren a tenth,
    /// tern over where `over`.
    fn read(at: &str, tern: f64, over: bool) -> Reading {
        let mut reading = reading(at, &[("tern", tern), ("wren", 0.1)]);
        reading.machines[0].over = over;
        reading.machines[0].room = !over;
        reading
    }

    /// Three starts within a minute onto tern, wren roomier by far.
    fn bunch() -> Vec<Record> {
        ["03:00:00", "03:00:20", "03:00:50"]
            .iter()
            .map(|at| {
                placed(
                    &format!("2026-11-16T{at}Z"),
                    "tern",
                    &[("tern", 1.5), ("wren", 2.0)],
                )
            })
            .collect()
    }

    /// A reading a minute and ten seconds on from each of [`bunch`].
    fn after_each(tern: f64) -> Vec<Reading> {
        ["03:01:10", "03:01:30", "03:02:00"]
            .iter()
            .map(|at| read(&format!("2026-11-16T{at}Z"), tern, false))
            .collect()
    }

    // On 5 December placement began filling the tightest rented machine
    // that keeps room, and every such start read here as a regret and
    // each burst of them as a herd: the two things weights are tuned
    // against.
    #[test]
    fn starts_onto_a_machine_being_filled_are_no_herd_nor_regret() {
        let readings = after_each(0.7);
        let spread = judge(&bunch(), &readings);
        assert_eq!(
            (spread.regrets.len(), spread.herds.len(), spread.filled),
            (3, 1, 0),
            "drawn as before, the three regret wren's room and are a herd"
        );
        let filled: Vec<Record> = bunch().into_iter().map(filling).collect();
        let hindsight = judge(&filled, &readings);
        assert_eq!(
            (hindsight.judged, hindsight.filled),
            (3, 3),
            "each is judged, as one that filled its machine"
        );
        assert_eq!(
            (hindsight.regrets, hindsight.herds, hindsight.flags),
            (Vec::<Regret>::new(), Vec::<Herd>::new(), Vec::<Flag>::new()),
            "wren's room was passed on purpose"
        );
        assert_eq!(
            (hindsight.regret_share, hindsight.crowded_share),
            (None, Some(0.0)),
            "none was judged for regret, and none of the three crowded tern"
        );
        assert_ne!(
            MEASURES, "hindsight/1",
            "what is counted changed, so the measures changed their name"
        );
    }

    // A herd is of the starts that filled nothing: one that filled the
    // machine among them neither makes three of two nor hides three.
    #[test]
    fn a_filled_start_among_others_neither_makes_nor_hides_a_herd() {
        let mut two = bunch();
        two[1] = filling(two[1].clone());
        assert_eq!(
            judge(&two, &after_each(0.7)).herds,
            [],
            "two that filled nothing are no herd, whatever filled the machine between them"
        );
        let mut four = bunch();
        four.push(filling(placed(
            "2026-11-16T03:00:30Z",
            "tern",
            &[("tern", 1.5), ("wren", 2.0)],
        )));
        let herds = judge(&four, &after_each(0.7)).herds;
        assert_eq!(
            herds.iter().map(|herd| herd.count).collect::<Vec<_>>(),
            [3],
            "three that filled nothing still herd, and the one that filled isn't counted"
        );
    }

    // A machine with no room isn't over: one stalling or short of
    // memory past no limit has been filled, not crowded.
    #[test]
    fn a_filled_machine_without_room_that_is_past_no_limit_is_not_crowded() {
        let record = filling(placed(
            "2026-11-16T03:00:00Z",
            "tern",
            &[("tern", 1.5), ("wren", 2.0)],
        ));
        let mut full = read("2026-11-16T03:01:10Z", 0.95, false);
        full.machines[0].room = false;
        let hindsight = judge(std::slice::from_ref(&record), &[full]);
        assert_eq!(
            (hindsight.filled, hindsight.crowded.len()),
            (1, 0),
            "full, as filling means it to be, and past no limit"
        );
        let mut over = read("2026-11-16T03:01:10Z", 0.95, true);
        over.machines[0].room = true;
        let hindsight = judge(&[record], &[over]);
        assert_eq!(
            (hindsight.filled, hindsight.crowded.len()),
            (1, 1),
            "over is what crowds it, whatever its room says"
        );
    }

    // A machine filled until its node says nothing more would read as
    // filled and fine by the last facts it said before the start.
    #[test]
    fn a_filled_machine_not_heard_since_the_start_is_not_judged() {
        let record = filling(placed(
            "2026-11-16T03:00:00Z",
            "tern",
            &[("tern", 1.5), ("wren", 2.0)],
        ));
        let mut silent = read("2026-11-16T03:01:10Z", 0.2, false);
        silent.machines[0].age = Some(600);
        let hindsight = judge(std::slice::from_ref(&record), &[silent]);
        assert_eq!(
            (hindsight.judged, hindsight.filled, hindsight.crowded_share),
            (0, 0, None),
            "facts ten minutes old say nothing of a start seventy seconds old"
        );
        let mut heard = read("2026-11-16T03:01:10Z", 0.2, false);
        heard.machines[0].age = Some(70);
        let hindsight = judge(&[record], &[heard]);
        assert_eq!(
            (hindsight.judged, hindsight.filled),
            (1, 1),
            "facts said since the start judge it"
        );
    }

    #[test]
    fn a_machine_filled_until_it_is_over_is_crowded() {
        let at = |minute: u32| format!("2026-11-16T03:{minute:02}:00Z");
        let later = |minute: u32| format!("2026-11-16T03:{minute:02}:10Z");
        let mut records = Vec::new();
        let mut readings = Vec::new();
        for minute in (0..10).step_by(2) {
            records.push(filling(placed(
                &at(minute),
                "tern",
                &[("tern", 1.5), ("wren", 2.0)],
            )));
            readings.push(read(&later(minute + 1), 0.9, minute == 0));
        }
        let hindsight = judge(&records, &readings);
        assert_eq!(
            hindsight.crowded,
            [Crowded {
                at: at(0),
                machine: "tern".to_owned(),
                load: 0.9,
            }],
            "only the start whose machine was over a minute on"
        );
        assert_eq!(hindsight.crowded_share, Some(0.2));
        let said = serde_json::to_value(&hindsight).expect("hindsight is said");
        assert_eq!(
            (
                &said["filled"],
                &said["crowded_share"],
                &said["flags"][0]["flag"]
            ),
            (
                &serde_json::json!(5),
                &serde_json::json!(0.2),
                &serde_json::json!("crowding")
            ),
            "what a reader outside is told: {said}"
        );
        assert_eq!(said["crowded"][0]["machine"], "tern");
        assert_eq!(
            hindsight.flags,
            [Flag::Crowding],
            "one in five is past a tenth, and none of them is a regret"
        );
        let four = judge(&records[..4], &readings);
        assert_eq!(
            (four.crowded.len(), four.flags),
            (1, Vec::<Flag>::new()),
            "four filled are too few to flag"
        );
    }

    #[test]
    fn regrets_are_shared_over_the_starts_that_filled_nothing() {
        let records = [
            filling(placed(
                "2026-11-16T03:00:00Z",
                "tern",
                &[("tern", 1.5), ("wren", 2.0)],
            )),
            placed(
                "2026-11-16T03:10:00Z",
                "tern",
                &[("tern", 1.5), ("wren", 2.0)],
            ),
        ];
        let readings = [
            read("2026-11-16T03:01:10Z", 0.7, false),
            read("2026-11-16T03:11:10Z", 0.7, false),
        ];
        let hindsight = judge(&records, &readings);
        assert_eq!((hindsight.judged, hindsight.filled), (2, 1));
        assert_eq!(
            (hindsight.regrets.len(), hindsight.regret_share),
            (1, Some(1.0)),
            "the one drawn as before regrets, out of the one that could"
        );
        // A start kept before filling was said reads as one that filled
        // nothing, so it is judged as every start was before.
        let mut kept = serde_json::to_value(filling(placed(
            "2026-11-16T03:00:00Z",
            "tern",
            &[("tern", 1.5), ("wren", 2.0)],
        )))
        .expect("a record is kept");
        for judged in kept["decision"]["judged"]
            .as_array_mut()
            .expect("its judgements")
        {
            judged
                .as_object_mut()
                .expect("a judgement")
                .remove("filled");
        }
        let record: Record = serde_json::from_value(kept).expect("a record of before reads");
        let before = judge(&[record], &readings);
        assert_eq!(
            (before.filled, before.regrets.len(), before.regret_share),
            (0, 1, Some(1.0)),
            "a record of before says nothing of filling"
        );
    }
}
