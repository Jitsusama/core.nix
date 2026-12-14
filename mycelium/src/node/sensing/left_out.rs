//! A gathering whose reading of presence is whole but read a file
//! still there as none: the cells it holds that such a reading
//! lacks sense as they did.

use std::collections::BTreeMap;

use super::{Cell, Sensing};
use crate::store::Reading;

impl Sensing {
    /// Adds to `cells`, judged of `reading`, each cell held that they
    /// lack, as it is held, where the reading read a presence file
    /// still there as none (`store::Reading::left_out`): it can't
    /// tell the cell of that file from one that ended, and one taken
    /// for ended has all it senses lowered. Every cell is held so,
    /// since the reading doesn't say which file it left out, and a
    /// cell that ends meanwhile is lowered at the first reading that
    /// leaves none out. A reading that leaves none out adds none.
    pub(super) fn held_where_left_out(
        &self,
        reading: &Reading,
        cells: &mut BTreeMap<String, Cell>,
    ) {
        if !reading.left_out {
            return;
        }
        for (session, cell) in &self.lock().cells {
            cells.entry(session.clone()).or_insert_with(|| cell.clone());
        }
    }
}
