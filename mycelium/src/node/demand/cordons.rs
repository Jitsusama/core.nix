//! The machines this node turns new work from of its own accord, from
//! when its watch would empty one until it is stopped or the watch
//! holds one fewer no longer: held in memory alone and given beside
//! what the taints file gives ([`super::Demand::tainted`]), so
//! placement, a carry and a look read such a machine as one that
//! would rather not, by the cordon's key.
//!
//! It only prefers not, and never refuses: a machine that refuses
//! is weighed in no pack, so a cordon that refused would change the
//! machines its node's watch holds a verdict of, and the verdict
//! that laid it would be held no longer. And work only the machine
//! fits still goes there, so no machine is made for a cordon.
//!
//! A node that starts again has forgotten them, and the machine takes
//! work once more: a cordon no node remembers laying is one no node
//! would lift.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use super::Tainted;
use crate::declared::{Effect, Taint};
use crate::placement::CORDONED;

/// Each machine this node keeps work off, by name, and why.
#[derive(Debug, Default)]
pub(super) struct Cordons(Mutex<BTreeMap<String, String>>);

impl Cordons {
    /// Keeps new work off `machine` from now, for `why`.
    pub(super) fn keep(&self, machine: &str, why: &str) {
        (self.0.lock().unwrap_or_else(PoisonError::into_inner))
            .insert(machine.to_owned(), why.to_owned());
    }

    /// Keeps work off `machine` no longer, answering whether it did.
    pub(super) fn lift(&self, machine: &str) -> bool {
        (self.0.lock().unwrap_or_else(PoisonError::into_inner))
            .remove(machine)
            .is_some()
    }

    /// The machines kept so, in the order of their names.
    pub(super) fn names(&self) -> Vec<String> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.keys().cloned().collect()
    }

    /// Gives each machine kept so, in `tainted`, a taint by the
    /// cordon's key that only prefers not, beside what it holds
    /// there.
    pub(super) fn join(&self, tainted: &mut Tainted) {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for (machine, why) in kept.iter() {
            tainted.entry(machine.clone()).or_default().push(Taint {
                key: CORDONED.to_owned(),
                effect: Effect::PreferNot,
                why: why.clone(),
            });
        }
    }
}
