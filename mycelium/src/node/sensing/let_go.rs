//! Units the machine that made an agents' machine shut, let go so it
//! is asked of them once more.
//!
//! A unit is let go as a cell here comes to sense it anew, as that
//! machine answers again after asks of it failed and as a new link
//! reaches it: it may have started again and read its table anew. That
//! is a reason to ask it, and no word of its own that the unit is
//! open. So a unit a cell here is refused stays kept, due to be asked
//! of now, and its cells stay refused till that machine answers an ask
//! of it without saying it is shut
//! ([`Sensing::opened_by_maker`]): a cell whose harness keeps a
//! refused sense said is told its unit is open only on that word. A
//! unit no cell is refused is forgotten, and asked of as cells sense
//! it.

use std::collections::BTreeMap;
use std::sync::PoisonError;

use super::{Kind, Sensing, Shut};

/// Lets go of each of `units` that `kept` holds: one `refused` names,
/// which a cell was refused at the last gathering, stays kept and is
/// due to be asked of again now, and any other is forgotten. Whether
/// one stayed, so what asks that machine is to be woken
/// ([`Sensing::shut_said_again`]).
pub(super) fn let_go<'a>(
    kept: &mut BTreeMap<String, Shut>,
    refused: &BTreeMap<String, Kind>,
    units: impl IntoIterator<Item = &'a String>,
) -> bool {
    let now = tokio::time::Instant::now();
    let mut stayed = false;
    for unit in units {
        if !refused.contains_key(unit) {
            kept.remove(unit);
        } else if let Some(held) = kept.get_mut(unit) {
            held.due = now;
            stayed = true;
        }
    }
    stayed
}

impl Sensing {
    /// Each unit a cell was refused at the last gathering as the
    /// machine that made this one shut it, with the strictest fence of
    /// the cells refused it.
    pub(super) fn refused_last(&self) -> BTreeMap<String, Kind> {
        (self.refused_last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Lets go of each unit `maker` was kept as saying is shut
    /// ([`Self::shut_by_maker`]), as it answers again after asks of it
    /// failed or a new link reaches it, since it may have read its
    /// table anew as it started, or judge this machine's fences anew:
    /// how many were let go, each to be asked of once more. One a cell
    /// here is refused is asked of at once, with no gathering, and its
    /// cells stay refused till the answer ([`let_go`]).
    pub(in crate::node) fn let_go_of_maker(&self, maker: &str) -> usize {
        let refused = self.refused_last();
        let mut kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let makers = kept.iter().filter(|(_, held)| held.maker == maker);
        let units: Vec<String> = makers.map(|(unit, _)| unit.clone()).collect();
        let stayed = let_go(&mut kept, &refused, &units);
        drop(kept);
        if stayed {
            self.shut_said.notify_one();
        }
        units.len()
    }
}
