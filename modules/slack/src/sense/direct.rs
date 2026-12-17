//! What a cell sensing a direct message is told in place of a reading:
//! the unit's `sort`, `direct`, the one word the machine's table gives
//! it, so a sense of one learns that nothing more of it will come rather
//! than lying taken with nothing ever told. Slack is asked nothing for
//! it: the sort is what Slack already said of the conversation, in its
//! lists or asked of it (`sorts.rs`), and it is handed on each round,
//! as the node takes a reading said the same again as no move.

use sense_reader::unit::Unit;
use serde_json::{Map, Value};

use super::{Listed, Sense, Sort, Wanted};

/// The word a unit's `sort` is told as: its conversation is a direct
/// message, which is read for no cell.
const DIRECT: &str = "direct";

impl Sense {
    /// Those of `shaped` whose conversation Slack says is a direct
    /// message, by `listed` or as it answered, each with its `sort`
    /// alone.
    pub(super) fn direct(
        &self,
        shaped: &[(Unit, Wanted)],
        listed: &Listed,
    ) -> Vec<(Unit, Map<String, Value>)> {
        let direct = |wanted: &Wanted| {
            wanted
                .conversation()
                .is_some_and(|id| self.sorts.of(id, listed) == Some(Sort::Direct))
        };
        shaped
            .iter()
            .filter(|(_, wanted)| direct(wanted))
            .map(|(unit, _)| {
                let mut fields = Map::new();
                fields.insert("sort".to_owned(), DIRECT.into());
                (unit.clone(), fields)
            })
            .collect()
    }
}
