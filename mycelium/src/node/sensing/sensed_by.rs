//! What a receptor's record says its node counted of the cells it
//! reads for ([`Sensing::counted_of`]): how many units of the cover
//! and of what machines ask beside it are of its source (`wanted`), how
//! many cells of this machine hold a taken sense of it (`sensed_by`),
//! and how often a moved unit of it was passed to one (`fed`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::{Cell, Sensing, changes};
use crate::receptor::{self, fed};

impl Sensing {
    /// The words the node alone says in the record of `source`'s
    /// receptor as of `now`: none where the node knows no count, which
    /// isn't that no cell wants it: of a source no sense is read for,
    /// being neither `changes` nor one the table read as the node
    /// started says, as most of the seven that count for a person are;
    /// before a gathering is kept; and once gatherings have stopped for
    /// a [`super::STOOD_AT_MOST`]. `fed` is what the receptor's ties
    /// say ([`super::Tied::fed_of`]), each cell once a minute.
    pub(in crate::node) fn counted_of(
        &self,
        source: &receptor::Source,
        now: i64,
    ) -> Map<String, Value> {
        let name = source.name();
        if name != changes::SOURCE && !self.tray.says(name) {
            return Map::new();
        }
        let held = self.lock();
        if !held.gathered {
            return Map::new();
        }
        let wanted = held
            .read()
            .filter(|(unit, _)| unit.source() == name)
            .count();
        let sensed_by = sensing_each(&held.cells).get(name).copied().unwrap_or(0);
        drop(held);
        let (hour, today) = self.tied.fed_of(name, now);
        [
            ("wanted".to_owned(), json!(wanted)),
            (fed::SENSED_BY.to_owned(), json!(sensed_by)),
            (fed::FED.to_owned(), json!({"hour": hour, "today": today})),
        ]
        .into_iter()
        .collect()
    }
}

/// How many of `cells` hold a taken sense of each source, by its name:
/// each counted once by its address, however many of its senses or
/// its sessions are of it.
pub(super) fn sensing_each(cells: &BTreeMap<String, Cell>) -> BTreeMap<&str, usize> {
    let mut by: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for cell in cells.values() {
        for wanted in &cell.taken {
            let source = wanted.sense.unit().source();
            by.entry(source).or_default().insert(&cell.address);
        }
    }
    by.into_iter()
        .map(|(source, cells)| (source, cells.len()))
        .collect()
}

/// Whether what [`sensing_each`] says moved from `was` to `is`, with
/// no count made where no cell's senses moved at all.
pub(super) fn moved(was: &BTreeMap<String, Cell>, is: &BTreeMap<String, Cell>) -> bool {
    was != is && sensing_each(was) != sensing_each(is)
}
