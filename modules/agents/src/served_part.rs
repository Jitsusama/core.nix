//! Taking a making that makes only part of what is served (served.rs's
//! `Tier`): a light one, or one of the rows. What it makes is taken in
//! place of the last's records of those kinds, and every other record
//! stays as the last whole making served it, unread.

use std::collections::{BTreeMap, HashSet};

use serde_json::{Map, Value, json};

use super::{LIGHT, Made, Moved, Served, Tier, key_as_laid, key_of};
use crate::spacing::spaced;

impl Served {
    /// Whether the rows a whole making would lay, named as the rows
    /// name themselves (row.rs's `laid`), are other than the rows
    /// served: one to come ([`Served::lacks`]), or one served that is
    /// laid no more. Either is told a watch at once whatever its pace,
    /// so an opening a moment later holds each row in its place; how a
    /// row reads waits for the pace, so where the rows are the same
    /// ones a making of them tells a paced watch nothing sooner.
    pub fn differs(&self, rows: &[String]) -> bool {
        let laid: HashSet<String> = rows.iter().map(|row| key_as_laid(row)).collect();
        let ours = key_of("");
        let served = self.records.range(ours.clone()..);
        let mut served = served.take_while(|(key, _)| key.starts_with(&ours));
        self.lacks(rows) || served.any(|(key, _)| !laid.contains(key))
    }

    /// The rows of a making as records by key, each given its `order`
    /// against what it had before.
    pub(super) fn ordered(&self, rows: Vec<Value>) -> BTreeMap<String, Value> {
        let was: Vec<Option<i64>> = rows
            .iter()
            .map(|row| {
                let key = row["key"].as_str().unwrap_or("");
                self.records
                    .get(key)
                    .and_then(|was| was["row"]["order"].as_i64())
            })
            .collect();
        let mut records = BTreeMap::new();
        for (mut row, order) in rows.into_iter().zip(spaced(&was)) {
            row["order"] = json!(order);
            let key = row["key"].as_str().unwrap_or("").to_owned();
            // Built by hand, since `json!` would write the row out anew
            // rather than move it: 7% of the daemon's work (perf,
            // 2026-11-16).
            let record = Map::from_iter([
                ("key".to_owned(), json!(key)),
                ("kind".to_owned(), json!("row")),
                ("row".to_owned(), row),
            ]);
            records.insert(key, Value::Object(record));
        }
        records
    }

    /// Takes a making of the rows or a light one in place of the last's
    /// records of the kinds it makes: those every making makes
    /// ([`LIGHT`]), and the rows where it is of the rows. It answers
    /// what moved among them, the records that read otherwise first and
    /// by key. Every other record stays as served, unread: a drawer
    /// whose row went stays until the whole making owed takes it.
    pub(super) fn take_part(&mut self, made: Made) -> Moved {
        let rows = made.tier == Tier::Rows;
        let parts = [
            made.reopens,
            made.windows,
            made.cells,
            made.wants,
            made.starts,
        ];
        let keyed = |whole: Value| Some((whole["key"].as_str()?.to_owned(), whole));
        let mut now: BTreeMap<String, Value> =
            parts.into_iter().flatten().filter_map(keyed).collect();
        if rows {
            now.extend(self.ordered(made.rows));
        }
        let taken = |record: &Value| {
            let kind = record["kind"].as_str();
            kind.is_some_and(|kind| LIGHT.contains(&kind) || (rows && kind == "row"))
        };
        let was = self.records.iter().filter(|(_, record)| taken(record));
        let gone = was.filter(|(key, _)| !now.contains_key(*key));
        let gone: Vec<String> = gone.map(|(key, _)| key.clone()).collect();
        for key in &gone {
            self.records.remove(key);
        }
        let mut changed = Vec::new();
        for (key, record) in now {
            if self.records.get(&key) != Some(&record) {
                changed.push(record.clone());
                self.records.insert(key, record);
            }
        }
        Moved { changed, gone }
    }
}
