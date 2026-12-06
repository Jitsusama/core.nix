//! One sense's record: how the sense stands, taken or refused, and
//! what its cell was last told of each unit beneath it. A record is
//! told of a change only where its sense takes it, cut to the fields
//! the sense is shown, and is read as its cell reads it or, by a
//! reader only named, as any cell may.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::source::{shown, told_of};
use super::{Kept, MOST_TOLD};
use crate::node::asker::Proof;
use crate::sense::changes::Fields;
use crate::sense::{Event, Refused, Sense, Unit};

/// How a sense stands: taken, as the sense it is, or refused, and why,
/// as its cell reads it and as a reader only named does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Stands {
    Taken(Sense),
    Refused(Refused),
}

/// What a cell was told of one unit, last.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Told {
    /// The count it was told at.
    seq: u64,
    /// When, to the second.
    at: String,
    /// The fields that moved, none where it is how the unit stood as
    /// the sense was taken.
    changed: BTreeSet<String>,
    /// What the unit holds, as much as this sense is shown.
    fields: Fields,
}

/// One sense's record: what its cell is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Record {
    /// The cell's address, as its presence says it.
    pub(super) cell: String,
    /// The sense as its cell said it, or nothing where it couldn't be
    /// read as one.
    said: String,
    pub(super) stands: Stands,
    /// Whether the very change it is of is over.
    ended: bool,
    /// The count it last moved at.
    pub(super) seq: u64,
    told: BTreeMap<Unit, Told>,
}

impl Record {
    /// A sense newly taken at `seq`, told how each of `units` beneath
    /// it stands `at` that time.
    pub(super) fn taken(
        cell: &str,
        sense: &Sense,
        units: &BTreeMap<Unit, Kept>,
        seq: u64,
        at: &str,
    ) -> Self {
        let mut record = Self {
            cell: cell.to_owned(),
            said: sense.said().to_owned(),
            stands: Stands::Taken(sense.clone()),
            ended: false,
            seq,
            told: BTreeMap::new(),
        };
        // How a change stands is judged by the sense's terms for what
        // it holds alone: `on` asks what moves, and nothing has.
        let moved: BTreeSet<String> = sense.fields().map(str::to_owned).collect();
        for (unit, kept) in units {
            if !sense.unit().holds(unit) || record.told.len() >= MOST_TOLD {
                continue;
            }
            let stood = Event {
                unit: Some(unit.clone()),
                changed: moved.clone(),
                fields: kept.fields.clone(),
            };
            if sense.takes(&stood) {
                let told = Told {
                    seq,
                    at: at.to_owned(),
                    changed: BTreeSet::new(),
                    fields: told_of(unit, &kept.fields, sense),
                };
                record.told.insert(unit.clone(), told);
            }
            record.ended |= kept.ended && unit == sense.unit();
        }
        record
    }

    /// A sense `refused` at `seq`.
    pub(super) fn refused(cell: &str, refused: &Refused, seq: u64) -> Self {
        Self {
            cell: cell.to_owned(),
            said: String::new(),
            stands: Stands::Refused(refused.clone()),
            ended: false,
            seq,
            told: BTreeMap::new(),
        }
    }

    /// Whether this is a sense taken of `unit`, or of one above it.
    pub(super) fn senses(&self, unit: &Unit) -> bool {
        matches!(&self.stands, Stands::Taken(sense) if sense.unit().holds(unit))
    }

    /// Tells this record of `event`, a change that moved, and whether
    /// it `ends`, where its sense takes it; whether the record moved,
    /// which it then did at `seq`.
    pub(super) fn take(&mut self, event: &Event, ends: bool, at: &str, seq: u64) -> bool {
        let (Stands::Taken(sense), Some(unit)) = (&self.stands, &event.unit) else {
            return false;
        };
        if !sense.unit().holds(unit) {
            return false;
        }
        let mut moved = false;
        // What a cell is told changed is cut to the fields it is shown,
        // so a change of names it isn't shown is no word to it.
        let fields = told_of(unit, &event.fields, sense);
        let changed: BTreeSet<String> = event
            .changed
            .iter()
            .filter(|field| fields.contains_key(*field))
            .cloned()
            .collect();
        if !changed.is_empty() && sense.takes(event) {
            let told = Told {
                seq,
                at: at.to_owned(),
                changed,
                fields,
            };
            self.told.insert(unit.clone(), told);
            if self.told.len() > MOST_TOLD {
                let oldest = self.told.iter().min_by_key(|(_, told)| told.seq);
                if let Some(oldest) = oldest.map(|(unit, _)| unit.clone()) {
                    self.told.remove(&oldest);
                }
            }
            moved = true;
        }
        if sense.unit() == unit && self.ended != ends {
            self.ended = ends;
            moved = true;
        }
        if moved {
            self.seq = seq;
        }
        moved
    }

    /// The record as its cell reads it, the sense going by `want`; or,
    /// where `proof` is only a name, as any reader may: a refusal then
    /// says no row of the table its cell alone may read.
    pub(super) fn shown(&self, want: &str, proof: Proof) -> Value {
        let (state, why) = match (&self.stands, self.ended) {
            (Stands::Refused(refused), _) => {
                let named = refused.named.as_ref().filter(|_| proof == Proof::Named);
                ("refused", Some(named.unwrap_or(&refused.why)))
            }
            (Stands::Taken(_), true) => ("ended", None),
            (Stands::Taken(_), false) => ("taken", None),
        };
        let told: Vec<Value> = self
            .told
            .iter()
            .map(|(unit, told)| {
                json!({
                    "unit": unit.to_string(),
                    "seq": told.seq,
                    "at": told.at,
                    "changed": told.changed,
                    "fields": shown(unit, &told.fields),
                })
            })
            .collect();
        json!({
            "cell": self.cell,
            "want": want,
            "said": self.said,
            "state": state,
            "why": why,
            "seq": self.seq,
            "told": told,
        })
    }
}
