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
//!
//! A cell refused a unit goes and comes back: its session starts
//! again on a new harness, or the node starts and gathers before its
//! sessions have said their presence. The gatherings between find no
//! cell refused the unit, and the cell that comes back senses it
//! anew. So a unit stays named as refused ([`Named`]) for
//! [`NAMED_AWAY`] after a cell was last refused it, for as long as it
//! is kept: the cell that comes back is refused as it was and its
//! maker asked at once. The fence it is shut at is the kept one, so a
//! looser cell that comes meanwhile senses it as it always did.

use std::collections::BTreeMap;
use std::sync::PoisonError;
use std::time::Duration;

use tokio::time::Instant;

use super::{Kind, Sensing, Shut};

/// How long a unit stays named as refused after a cell was last
/// refused it: long enough for a session to start again and for a
/// node's sessions to say their presence after its start, and short
/// enough that its maker is asked of a unit no cell here wants a
/// handful of times and no more.
pub(super) const NAMED_AWAY: Duration = Duration::from_secs(60 * 60);

/// A unit as it is named refused to cells here.
#[derive(Debug, Clone, Copy)]
pub(super) struct Named {
    /// The strictest fence of the cells refused it.
    pub(super) fence: Kind,
    /// When a cell was last refused it, or the node took it up from
    /// what rested as it started.
    pub(super) last: Instant,
}

/// Names in `named` each unit of `refused`, which a gathering refused
/// a cell just now, with the strictest fence refused it. One it named
/// before that no cell is refused now stays named, at the fence and
/// the time it was, while `kept` holds it and [`NAMED_AWAY`] hasn't
/// passed since: its cell may only be away.
pub(super) fn named_on(
    named: &mut BTreeMap<String, Named>,
    refused: BTreeMap<String, Kind>,
    kept: &BTreeMap<String, Shut>,
) {
    let now = Instant::now();
    named.retain(|unit, was| kept.contains_key(unit) && now.duration_since(was.last) < NAMED_AWAY);
    let refused = refused.into_iter();
    named.extend(refused.map(|(unit, fence)| (unit, Named { fence, last: now })));
}

/// Lets go of each of `units` that `kept` holds: one `refused` names,
/// which a cell here is refused or was while it is only away
/// ([`Named`]), stays kept and is
/// due to be asked of again now, and any other is forgotten. Whether
/// one stayed, so what asks that machine is to be woken
/// ([`Sensing::shut_said_again`]).
pub(super) fn let_go<'a>(
    kept: &mut BTreeMap<String, Shut>,
    refused: &BTreeMap<String, Kind>,
    units: impl IntoIterator<Item = &'a String>,
) -> bool {
    let now = Instant::now();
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
    /// Each unit named as refused to a cell here as the machine that
    /// made this one shut it ([`Named`]), with the strictest fence of
    /// the cells refused it: one a cell was refused at the last
    /// gathering, or within [`NAMED_AWAY`] before it.
    pub(super) fn refused_last(&self) -> BTreeMap<String, Kind> {
        let now = Instant::now();
        let held = (self.refused_last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let named = held
            .iter()
            .filter(|(_, named)| now.duration_since(named.last) < NAMED_AWAY);
        named
            .map(|(unit, named)| (unit.clone(), named.fence))
            .collect()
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
