//! The asking of a run of another machine, which `../starts.rs` keeps
//! apart from itself for its length.

use tokio::sync::mpsc;

use super::{ANSWERED_WITHIN, Asked, Asks};
use crate::placement::Need;
use crate::run::fed::Pieces;
use crate::wire::{Ran, Run};

impl Asks {
    /// Asks `machine` to run `run`, through the link reaching it, answering
    /// what it says as it goes, or why it can't be asked. It goes without
    /// the tools it would rather have, as a start does. A machine kept
    /// as one whose node knows no run ([`Self::runless`]) is sent none
    /// until its wait ends, and its asker is answered so here.
    pub async fn run(&self, machine: &str, run: Run) -> Result<mpsc::Receiver<Ran>, String> {
        self.run_fed(machine, run, None).await
    }

    /// Asks `machine` to run `run` as [`Self::run`] does, with `fed`,
    /// its asker's input, where it is fed: the link says each piece
    /// to the other end as that end takes it. A run that says it is
    /// fed and comes with none is answered here and sent nowhere:
    /// the end that ran it would wait on input that never came. So
    /// is one that doesn't say it is fed and comes with input, and
    /// the log says either ([`crate::run::fed::Unmatched::refused`]).
    /// The cores it needs go beside its work ([`Run::cores`]), where
    /// it says none there already, as the need itself is dropped: the
    /// machine asked is told the number and weighs nothing by it.
    pub async fn run_fed(
        &self,
        machine: &str,
        mut run: Run,
        fed: Option<Pieces>,
    ) -> Result<mpsc::Receiver<Ran>, String> {
        if self.is_runless(machine) {
            return Err(format!(
                "{machine}'s node was too old to run a command when last asked; none is \
                 sent it for ten minutes after that, unless a link this node keeps to it \
                 says a different hello first, and its node started on a newer build \
                 mends it"
            ));
        }
        if let Some(unmatched) = crate::run::fed::Unmatched::of(run.fed.is_some(), fed.is_some()) {
            return Err(unmatched.refused(machine));
        }
        let needed = |need: &Need| match need {
            Need::Cores(cores) => Some((*cores).into()),
            _ => None,
        };
        run.cores = run.cores.or_else(|| run.work.needs.iter().find_map(needed));
        run.work = run.work.asked_there();
        let (ran, said) = mpsc::channel(crate::run::BACKLOG);
        self.send(machine, Asked::Run(run, ran, fed), Some(ANSWERED_WITHIN))
            .await??;
        Ok(said)
    }
}
