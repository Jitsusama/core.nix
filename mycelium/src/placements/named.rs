//! What a line keeps of a placement whose work needs a machine by
//! name. No other machine could be given that work, whatever weighs
//! them: each is passed for not being the one named, which the work's
//! own need says. A node that runs work where its asker names keeps a
//! line each time; said whole, each would hold every machine's facts,
//! and a day's file would grow with the realm though no line of them
//! holds a choice.

use super::Record;
use crate::placement::{Decision, Miss, Need, Placement};

/// `record` as its line says it where its work needs a machine by
/// name, and none where it needs none so, which is kept whole. Of the
/// machines' facts, their loads and those refused unjudged, the line
/// says the named ones alone, so deciding again over it weighs the
/// only machine that could be drawn. Where it started nothing, how
/// each machine was judged and why each was passed are held to the
/// named ones too. A start's decision stays whole: hindsight reads a
/// machine a start's record didn't judge as one that could have taken
/// the work ([`crate::hindsight`]), and would regret each left out.
pub(super) fn alone(record: &Record) -> Option<Record> {
    let named: Vec<&str> = (record.work.needs.iter())
        .filter_map(|need| match need {
            Need::Machine(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    if named.is_empty() {
        return None;
    }
    let among = |machine: &str| named.contains(&machine);
    let of_named = |misses: &[Miss]| -> Vec<Miss> {
        (misses.iter())
            .filter(|miss| among(&miss.machine))
            .cloned()
            .collect()
    };
    let decision = if record.start {
        record.decision.clone()
    } else {
        let judged = record.decision.judged.iter();
        Decision {
            placement: match &record.decision.placement {
                Placement::Placed { machine, passed } => Placement::Placed {
                    machine: machine.clone(),
                    passed: of_named(passed),
                },
                Placement::Pending { misses } => Placement::Pending {
                    misses: of_named(misses),
                },
                Placement::Refused { misses } => Placement::Refused {
                    misses: of_named(misses),
                },
            },
            judged: judged.filter(|one| among(&one.machine)).cloned().collect(),
            weights: record.decision.weights,
        }
    };
    let machines = record.machines.iter();
    Some(Record {
        at: record.at.clone(),
        start: record.start,
        work: record.work.clone(),
        machines: (machines.filter(|machine| among(&machine.name)))
            .cloned()
            .collect(),
        loads: (record.loads.iter())
            .filter(|(machine, _)| among(machine))
            .map(|(machine, load)| (machine.clone(), *load))
            .collect(),
        refused: of_named(&record.refused),
        decision,
    })
}
