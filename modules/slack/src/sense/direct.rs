//! What a cell sensing a direct message is told: the unit's `sort`,
//! `direct`, the one word the machine's table gives it, so a sense of
//! one learns what it is rather than lying taken with nothing ever told.
//! The sort is what Slack already said of the conversation, in its lists
//! or asked of it (`sorts.rs`), and it is handed on each round, as the
//! node takes a reading said the same again as no move.
//!
//! Read with the person's own sign-in, which no cell holds, a direct
//! message is asked nothing and told only so. Read with what is lent to
//! the machine, as a cloud machine's token for a tool gateway, which its
//! cells read Slack with themselves, a unit of one is read as a
//! channel's or a thread's is, stamps and counts alone, and told with
//! its sort: a cell there learns no more than it could read.

use sense_reader::unit::Unit;
use serde_json::{Map, Value};

use super::{Listed, Sense, Sort, Wanted};

/// The word a unit's `sort` is told as: its conversation is a direct
/// message.
const DIRECT: &str = "direct";

impl Sense {
    /// This sense, reading what it reads with what is lent to the
    /// machine, so a unit of a direct message is read for the cell that
    /// names it.
    #[must_use]
    pub fn lent(self) -> Self {
        Self { lent: true, ..self }
    }

    /// Whether `wanted` is of a conversation Slack says is a direct
    /// message, by `listed` or as it answered.
    fn of_direct(&self, wanted: &Wanted, listed: &Listed) -> bool {
        wanted
            .conversation()
            .is_some_and(|id| self.sorts.of(id, listed) == Some(Sort::Direct))
    }

    /// Those of `shaped`, the units of a shape read here, that are read
    /// for cells: every one but a unit of a direct message, unless what
    /// it is read with is lent.
    pub(super) fn read_for_cells(
        &self,
        shaped: &[(Unit, Wanted)],
        listed: &Listed,
    ) -> Vec<(Unit, Wanted)> {
        shaped
            .iter()
            .filter(|(_, wanted)| self.lent || !self.of_direct(wanted, listed))
            .cloned()
            .collect()
    }

    /// Those of `shaped` whose conversation Slack says is a direct
    /// message, by `listed` or as it answered, each with its `sort`
    /// alone.
    pub(super) fn direct(
        &self,
        shaped: &[(Unit, Wanted)],
        listed: &Listed,
    ) -> Vec<(Unit, Map<String, Value>)> {
        shaped
            .iter()
            .filter(|(_, wanted)| self.of_direct(wanted, listed))
            .map(|(unit, _)| {
                let mut fields = Map::new();
                fields.insert("sort".to_owned(), DIRECT.into());
                (unit.clone(), fields)
            })
            .collect()
    }

    /// `handed`, what a round read, with each unit of a direct message
    /// among `shaped` told its sort: beside what was read of it, where
    /// it was, and alone where it wasn't, so the node is told each unit
    /// once a round.
    pub(super) fn tell_direct(
        &self,
        handed: &mut Vec<(Unit, Map<String, Value>)>,
        shaped: &[(Unit, Wanted)],
        listed: &Listed,
    ) {
        for (unit, sort) in self.direct(shaped, listed) {
            match handed.iter_mut().find(|(read, _)| *read == unit) {
                Some((_, fields)) => fields.extend(sort),
                None => handed.push((unit, sort)),
            }
        }
    }
}
