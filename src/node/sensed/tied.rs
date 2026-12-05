//! The ties a find makes, from a source's receptor to each cell a
//! record of whose it moved: held here only as far as its cases need
//! to be written against, each counting nothing yet.

use std::collections::BTreeMap;

use crate::daemon;

/// Which cells each source's receptor fed in the last day.
#[derive(Debug, Default)]
pub(in crate::node) struct Tied;

impl Tied {
    /// Whether a feeding of any of `cells` by `source`'s receptor at
    /// `now` counted: none does yet.
    pub(in crate::node) fn fed<'a>(
        &self,
        source: &str,
        cells: impl IntoIterator<Item = &'a str>,
        now: i64,
    ) -> bool {
        let _ = (source, cells.into_iter().count(), now);
        false
    }

    /// The records of what each receptor on `machine` fed in the day
    /// before `now`: none yet.
    pub(in crate::node) fn records(
        &self,
        machine: &str,
        now: i64,
    ) -> BTreeMap<String, daemon::Record> {
        let _ = (machine, now);
        BTreeMap::new()
    }
}
