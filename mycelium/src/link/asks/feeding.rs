//! A stand-in for a fed run's input as it crosses a link: until a
//! link carries one, a run that is fed is asked of no machine.

use tokio::sync::mpsc;

use crate::link::starts::Asks;
use crate::run::fed::Pieces;
use crate::wire::{Ran, Run};

impl Asks {
    /// Asks `machine` to run `run` as [`Self::run`] does, where it
    /// isn't fed; one that is fed is refused here, since no link
    /// carries its input yet.
    pub async fn run_fed(
        &self,
        machine: &str,
        run: Run,
        fed: Option<Pieces>,
    ) -> Result<mpsc::Receiver<Ran>, String> {
        if fed.is_some() {
            return Err(format!(
                "no link carries a run's input yet, so nothing was asked of {machine}"
            ));
        }
        self.run(machine, run).await
    }
}
