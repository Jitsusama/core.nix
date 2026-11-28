//! The realm's networks of ties as the node weaves them: who works with
//! whom now, read from the ties its messages make (`tie`), each tie
//! weighed by what is left of its strength and by the day's messages on
//! it, and woven as `networks::woven` says. A `woven:<name>` record names
//! each network's cells, the most strongly tied first, and its bridges,
//! so a client draws the very networks the node's own `network` records
//! hold.
//!
//! The node keeps where each cell was woven last and starts the next
//! weaving there, so a network keeps its name while its cells come and
//! go. That is held only while the node runs: a node started anew names
//! its networks afresh.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use super::tie::faded;
use crate::daemon;
pub use crate::networks::woven::KIND;
use crate::networks::woven::{self, Kept, Tie, Woven};

/// The fields of a network of ties' record that change as it lives.
pub const LIVE: [&str; 2] = ["cells", "bridges"];

/// A tie record's key's start, before its two cells.
const TIE: &str = "tie:";

/// What a tie record's key puts between its two cells.
const BETWEEN: char = '~';

/// Where each cell was woven last, which the next weaving starts from.
#[derive(Default)]
pub struct Weaving(Mutex<Kept>);

impl Weaving {
    /// The networks of ties the node's `ties` records weave at `now`,
    /// started from where the last weaving left each cell, which this one
    /// then leaves for the next. Two weaving at once take turns, so each
    /// starts from the other's.
    pub fn woven(&self, ties: &BTreeMap<String, daemon::Record>, now: i64) -> Vec<Woven> {
        let weighed: Vec<Tie> = ties
            .values()
            .filter_map(|record| weighed(&record.value(), now))
            .collect();
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (woven, left) = woven::weave(&weighed, &kept);
        *kept = left;
        woven
    }
}

/// A tie record between two cells as a tie to weave at `now`: what is
/// left of its strength, and each of the day's messages on it as a 24th
/// of one, so two cells that talked all day stay woven through an hour's
/// quiet. None for a cell's own record of its talk, or one it can't read.
fn weighed(record: &Value, now: i64) -> Option<Tie> {
    let (one, other) = record["key"]
        .as_str()?
        .strip_prefix(TIE)?
        .split_once(BETWEEN)?;
    let strength = record["strength"].as_f64().unwrap_or_default();
    let heard = record["heard"].as_i64().unwrap_or(now);
    let today: f64 = record["today"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .map(|count| f64::from(u32::try_from(count).unwrap_or(u32::MAX)))
        .sum();
    Some(Tie {
        ends: [one.to_owned(), other.to_owned()],
        weight: strength * faded(now - heard) + today / 24.0,
    })
}

/// Each of `woven` as its record, by key, heard when the latest of its
/// cells' ties in `ties` was, so one whose cells said nothing since is
/// said again as it was.
pub fn records(
    woven: &[Woven],
    ties: &BTreeMap<String, daemon::Record>,
) -> BTreeMap<String, daemon::Record> {
    let heard = heard(ties);
    woven
        .iter()
        .map(|network| {
            let latest = network
                .cells
                .iter()
                .filter_map(|cell| heard.get(cell))
                .max()
                .copied()
                .unwrap_or_default();
            let fields = json!({
                "name": network.name,
                "cells": network.cells,
                "bridges": network.bridges,
            });
            (
                daemon::key(KIND, &network.name),
                daemon::Record::from(daemon::record(KIND, &network.name, latest, fields)),
            )
        })
        .collect()
}

/// When each cell's latest tie in `ties` was heard, by the cell.
fn heard(ties: &BTreeMap<String, daemon::Record>) -> HashMap<String, i64> {
    let mut heard: HashMap<String, i64> = HashMap::new();
    for record in ties.values() {
        let record = record.value();
        let Some((one, other)) = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix(TIE))
            .and_then(|cells| cells.split_once(BETWEEN))
        else {
            continue;
        };
        let at = record["heard"].as_i64().unwrap_or_default();
        for cell in [one, other] {
            let latest = heard.entry(cell.to_owned()).or_insert(at);
            *latest = (*latest).max(at);
        }
    }
    heard
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An hour, in milliseconds.
    const HOUR: i64 = 60 * 60 * 1000;

    /// A tie record between `one` and `other` as the node makes it, of
    /// `strength` when heard at `heard`, with `today` messages each way.
    fn tie(
        one: &str,
        other: &str,
        strength: f64,
        heard: i64,
        today: u64,
    ) -> (String, daemon::Record) {
        let id = format!("{one}{BETWEEN}{other}");
        let fields = json!({"strength": strength, "today": [today, today], "hour": [0, 0]});
        (
            daemon::key("tie", &id),
            daemon::Record::from(daemon::record("tie", &id, heard, fields)),
        )
    }

    /// Two threes of cells, each tied closely within, and a cell's own
    /// record of its talk, which ties it to nobody.
    fn two_threes(now: i64) -> BTreeMap<String, daemon::Record> {
        let mut ties: BTreeMap<String, daemon::Record> = [
            tie("A", "B", 6.0, now, 4),
            tie("B", "C", 6.0, now, 4),
            tie("A", "C", 5.0, now, 4),
            tie("D", "E", 6.0, now - HOUR, 4),
            tie("E", "F", 6.0, now - HOUR, 4),
            tie("D", "F", 5.0, now - HOUR, 4),
        ]
        .into_iter()
        .collect();
        let talk = json!({"hour": 3, "today": 9, "ties": 2});
        ties.insert(
            daemon::key("tie", "A"),
            daemon::Record::from(daemon::record("tie", "A", now, talk)),
        );
        ties
    }

    #[test]
    fn a_tie_weighs_what_is_left_of_its_strength_and_the_days_messages() {
        let now = 10 * HOUR;
        let (_, record) = tie("A", "B", 8.0, now - super::super::tie::HALF_LIFE, 6);
        let tie = weighed(&record.value(), now).expect("a tie between two");
        assert_eq!(tie.ends, ["A", "B"]);
        assert!(
            (tie.weight - (4.0 + 12.0 / 24.0)).abs() < 1e-9,
            "half its strength left after a half-life, and a 24th of each of the day's 12: {}",
            tie.weight
        );
        let talk = two_threes(now)
            .remove(&daemon::key("tie", "A"))
            .expect("a cell's own talk");
        assert!(
            weighed(&talk.value(), now).is_none(),
            "a cell's own talk ties nobody"
        );
    }

    #[test]
    fn the_node_keeps_each_networks_name_from_one_weaving_to_the_next() {
        let now = 10 * HOUR;
        let weaving = Weaving::default();
        let first = weaving.woven(&two_threes(now), now);
        let names: Vec<&str> = first.iter().map(|network| network.name.as_str()).collect();
        assert_eq!(
            names,
            ["b", "e"],
            "two networks, each named by its strongest"
        );
        // G joins the first three more strongly than any, so a network
        // named afresh would be named after it.
        let mut grown = two_threes(now);
        grown.extend([tie("G", "A", 9.0, now, 9), tie("G", "B", 9.0, now, 9)]);
        let again = weaving.woven(&grown, now);
        let with_g = again
            .iter()
            .find(|network| network.cells.iter().any(|cell| cell == "G"))
            .expect("G woven in");
        assert_eq!(with_g.name, "b", "the network G joined keeps its name");
    }

    #[test]
    fn a_network_of_ties_reads_back_as_its_record_says_it() {
        let now = 10 * HOUR;
        let ties = two_threes(now);
        let woven = Weaving::default().woven(&ties, now);
        let records = records(&woven, &ties);
        let first = records[&daemon::key(KIND, "b")].value();
        assert_eq!(
            first["heard"],
            json!(now),
            "heard when its cells' latest tie was: {first}"
        );
        let second = records[&daemon::key(KIND, "e")].value();
        assert_eq!(second["heard"], json!(now - HOUR), "{second}");
        let read: Vec<Woven> = records
            .values()
            .filter_map(|record| woven::read(&record.value()))
            .collect();
        assert_eq!(read, woven, "each reads back as it was woven");
    }
}
