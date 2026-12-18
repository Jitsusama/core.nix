//! What a machine asks the machine that made it to read for it
//! ([`Sensing::asked_of_maker`]), and the telling as that moves.
//!
//! Each unit is asked of at one fence, the strictest of the cells
//! here that sense it, and its maker judges it by that fence. A cell
//! that comes to sense what another senses moves no cover, nor does
//! one that lets go of what another senses still, though either may
//! move the fence a unit is asked at. So whoever asks is told as
//! what is asked moves, its fences among it
//! ([`Sensing::asked_moves`]), and makes the ask again. A stricter
//! cell is told nothing of a unit until its maker answers at its
//! fence ([`crate::node::sensed`]), so it isn't left waiting on an
//! ask that stands at a looser one; nor is a looser cell left
//! waiting on an ask that stands at a fence its unit is shut at.

use std::collections::BTreeMap;

use tokio::sync::watch;

use super::Sensing;
use crate::declared::Kind;
use crate::sense::Unit;

/// What an agents' machine asks its maker to read of one source for it
/// ([`Sensing::asked_of_maker`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::node) struct ToMaker {
    /// Each unit, lowest first.
    pub units: Vec<String>,
    /// The fence each is asked at.
    pub fences: BTreeMap<String, Kind>,
}

impl Sensing {
    /// What an agents' machine asks the machine that made it to read for
    /// it, by source: each unit its cells sense, lowest first, with the
    /// strictest fence of the cells that sense it, which is the
    /// node's own judgement and never a cell's word. At most
    /// [`SENSES_MOST`](crate::link::SENSES_MOST) units a source, the
    /// lowest, since that end takes no more in one ask. Beside them,
    /// each unit asked of again ([`Self::asked_again`]), at the
    /// strictest fence of the cells refused it.
    pub(in crate::node) fn asked_of_maker(&self) -> BTreeMap<String, ToMaker> {
        let mut fences: BTreeMap<Unit, Kind> = BTreeMap::new();
        let mut ask = |unit: &Unit, at: Kind| {
            let fence = fences.entry(unit.clone()).or_insert(at);
            *fence = (*fence).max(at);
        };
        let held = self.lock();
        for cell in held.cells.values() {
            for wanted in &cell.taken {
                ask(wanted.sense.unit(), cell.fence);
            }
        }
        drop(held);
        for (unit, fence) in self.asked_again() {
            ask(&unit, fence);
        }
        let mut asked: BTreeMap<String, ToMaker> = BTreeMap::new();
        for (unit, fence) in fences {
            let to = asked.entry(unit.source().to_owned()).or_default();
            if to.units.len() < crate::link::SENSES_MOST {
                to.units.push(unit.to_string());
                to.fences.insert(unit.to_string(), fence);
            }
        }
        asked
    }

    /// Told as what [`Self::asked_of_maker`] says moves from one
    /// gathering to the next: a unit, or the fence one is asked at.
    pub(in crate::node) fn asked_moves(&self) -> watch::Receiver<BTreeMap<String, ToMaker>> {
        self.asked.subscribe()
    }

    /// Tells whoever watches what is asked of the maker
    /// ([`Self::asked_moves`]) where it is other than it was as a
    /// gathering last told it.
    pub(super) fn tell_asked(&self) {
        let asked = self.asked_of_maker();
        self.asked
            .send_if_modified(|was| std::mem::replace(was, asked) != *was);
    }
}
