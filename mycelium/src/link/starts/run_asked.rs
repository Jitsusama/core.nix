//! The asking of a run of another machine, which `../starts.rs` keeps
//! apart from itself for its length.

use tokio::sync::mpsc;

use super::{ANSWERED_WITHIN, Asked, Asks};
use crate::wire::{Ran, Run};

impl Asks {
    /// Asks `machine` to run `run`, through the link reaching it, answering
    /// what it says as it goes, or why it can't be asked. It goes without
    /// the tools it would rather have, as a start does. A machine kept
    /// as one whose node knows no run ([`Self::runless`]) is sent none
    /// until its wait ends, and its asker is answered so here.
    pub async fn run(&self, machine: &str, mut run: Run) -> Result<mpsc::Receiver<Ran>, String> {
        if self.is_runless(machine) {
            return Err(format!(
                "{machine}'s node was too old to run a command when last asked; none is \
                 sent it for ten minutes after that, unless a link this node keeps to it \
                 says a different hello first, and its node started on a newer build \
                 mends it"
            ));
        }
        run.work = run.work.asked_there();
        let (ran, said) = mpsc::channel(crate::run::BACKLOG);
        self.send(machine, Asked::Run(run, ran), Some(ANSWERED_WITHIN))
            .await??;
        Ok(said)
    }
}
