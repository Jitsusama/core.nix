//! What an armed node believes of what the machines say: a
//! stand-in that believes every word as said, laid with the cases.

use std::collections::BTreeSet;
use std::time::Duration;

use tokio::time::Instant;

use super::listed_by::Placers;
use crate::facts;

/// For how long after the node last read a machine stopped a boot
/// that machine says is believed.
pub(super) const BORNE_WITHIN: Duration = Duration::from_secs(22 * 60);

/// What an armed node believes, from one look to the next.
#[derive(Debug, Default)]
pub(super) struct Believes;

impl Believes {
    /// Takes what an armed look holds: nothing yet.
    pub(super) fn armed(&mut self, _placers: Placers, _holds: BTreeSet<String>) -> Option<String> {
        let _ = self;
        None
    }

    /// Takes that the node isn't armed at a look.
    pub(super) fn unarmed(&mut self) {
        let _ = self;
    }

    /// `machines` as the node believes them at `now`: as said, yet.
    pub(super) fn read(
        &mut self,
        machines: Vec<facts::Machine>,
        now: Instant,
    ) -> Vec<facts::Machine> {
        self.of(machines, now)
    }

    /// `machines` as the node believes them at `now`: as said, yet.
    pub(super) fn of(&self, machines: Vec<facts::Machine>, _now: Instant) -> Vec<facts::Machine> {
        let _ = self;
        machines
    }
}
