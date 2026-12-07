//! The marks the walk that says which quests an end reaches weighs,
//! each read off this machine's disk: whether a machine was given a
//! quest, whether a person stopped sharing a quest here, and whether
//! a worker began it. How they are asked is the asker's. An end's
//! own ask reads each as it weighs it ([`Live`]), so no answer to an
//! ask is made from a mark kept, and a gift taken back, a share
//! stopped or a quest begun is weighed by the very next ask. One
//! look's judging, whose verdicts stand for the looks that follow,
//! asks each once for all it judges, through a reader of its own
//! (`judged.rs`).

use std::io;

use crate::share::exchange::Places;
use crate::share::ledger::Ledgers;

/// How a walk asks for this machine's marks.
pub(super) trait Marks {
    /// Whether `machine` was given the quest `id` ([`Places::given`]).
    fn given(&self, places: &Places, machine: &str, id: &str) -> bool;

    /// Whether a person stopped sharing the quest `id` here
    /// ([`Ledgers::unshared`]).
    fn unshared(&self, ledgers: &Ledgers, id: &str) -> bool;

    /// Whether a worker began the quest `id` ([`Places::begun_read`]).
    ///
    /// # Errors
    ///
    /// When a worker's mark of it can't be looked at.
    fn begun(&self, places: &Places, id: &str) -> io::Result<bool>;
}

/// Each mark asked of the disk as it is weighed, every time.
pub(super) struct Live;

impl Marks for Live {
    fn given(&self, places: &Places, machine: &str, id: &str) -> bool {
        #[cfg(test)]
        super::counted::mark(format!("given {machine} {id}"));
        places.given(machine, id)
    }

    fn unshared(&self, ledgers: &Ledgers, id: &str) -> bool {
        #[cfg(test)]
        super::counted::mark(format!("unshared {id}"));
        ledgers.unshared(id)
    }

    fn begun(&self, places: &Places, id: &str) -> io::Result<bool> {
        #[cfg(test)]
        super::counted::mark(format!("begun {id}"));
        places.begun_read(id)
    }
}
