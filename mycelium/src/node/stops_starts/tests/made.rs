//! What the cases of a node's look are made of: the times of its
//! looks, the machines its store holds and the readings of the
//! realm's balance.

use jiff::Timestamp;
use serde_json::json;

use crate::balance::{MEASURES, Pack, Reading, Verdict};
use crate::facts::{Heard, Machine, Sources, measure};

/// The time of a look made `minute` minutes after three.
pub(super) fn at(minute: u64) -> String {
    format!("2026-12-15T15:{minute:02}:00Z")
}

/// The instant of a look made `minute` minutes after three.
pub(super) fn when(minute: u64) -> Timestamp {
    at(minute).parse().expect("a time")
}

/// The machine `name` as a store holds it, a link having spoken of
/// it this run, its node saying it last looked at `looked` minutes
/// after three, or saying no such word.
pub(super) fn machine(name: &str, looked: Option<u64>) -> Machine {
    let mut machine = saying(name, looked.map(|minute| json!({"looked": at(minute)})));
    machine.heard = Heard::ThisRun;
    machine
}

/// The machine `name` as a store holds it, no link having spoken of
/// it this run, its node saying `word` of stopping and starting
/// machines as its record says it, or no such word.
pub(super) fn saying(name: &str, word: Option<serde_json::Value>) -> Machine {
    let mut record = serde_json::to_value(measure(name, &Sources::nowhere())).expect("a record");
    if let Some(word) = word {
        record["stops_and_starts"] = word;
    }
    serde_json::from_value(record).expect("a machine")
}

/// The realm's balance read `minute` minutes after three, of a pack
/// that says `verdict`, or of no pack.
pub(super) fn read(verdict: Option<Verdict>, minute: u64) -> Reading {
    Reading {
        measures: MEASURES.to_owned(),
        at: at(minute),
        machines: Vec::new(),
        imbalance: None,
        paid: None,
        pack: verdict.map(|verdict| {
            Box::new(Pack {
                machines: 2,
                verdict: Some(verdict),
                ..Pack::default()
            })
        }),
        flags: Vec::new(),
        held: None,
    }
}
