//! The person's table of open units taken again as its file is
//! rewritten, so a unit or source opened there is served with no
//! restart of the node.

use std::sync::{Arc, PoisonError};

use super::Tray;
use crate::sense::{Open, Unit};

impl Tray {
    /// The person's table of open units as the node last read it;
    /// none until it has read it.
    pub(in crate::node) fn open(&self) -> Option<Arc<Open>> {
        let table = self.open.read().unwrap_or_else(PoisonError::into_inner);
        table.clone()
    }

    /// What says whether a unit holds a name, by that table as it
    /// stands now, read before the tray is locked: a sense newly taken
    /// is told such a unit only where it is the sense's very unit. No
    /// unit holds one until the node has read its table.
    pub(super) fn names(&self) -> impl Fn(&Unit) -> bool {
        let open = self.open();
        move |unit| {
            open.as_deref()
                .is_some_and(|open| open.sources().named(unit))
        }
    }

    /// Takes `open` in place of the table the node read before, as its
    /// file was rewritten, and says whether it differs. What is held
    /// of a unit is kept where `open` would take it and let go where
    /// it wouldn't, as at the first opening: a source it no longer
    /// says holds nothing. Before the first opening it is that
    /// opening ([`Self::opened`]).
    pub(in crate::node) fn opened_again(&self, open: &Open) -> bool {
        {
            let mut table = self.open.write().unwrap_or_else(PoisonError::into_inner);
            match table.as_deref() {
                None => {
                    drop(table);
                    self.opened(open);
                    return true;
                }
                Some(before) if before == open => return false,
                Some(_) => *table = Some(Arc::new(open.clone())),
            }
        }
        let mut held = self.lock();
        let known = held.units.len();
        held.units
            .retain(|unit, kept| open.sources().keeps(unit, &kept.fields));
        held.unrested |= held.units.len() != known;
        true
    }
}
