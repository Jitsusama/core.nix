//! The arrivals of quests' own trees this machine starts outside the
//! most sessions it holds ([`super::Counts::Lays`]). A machine such
//! trees are relayed to can't see the carry they are of, so nothing
//! but its load would bound how many a relay stacks on it past that
//! count. So it starts outside the count the trees of no quest whose
//! trees' arrival runs here already, and no more than [`AT_ONCE`] of
//! any quests at once; one past either is weighed as any start is,
//! never refused for this alone. Those running are read off the
//! holds' own records; those beginning are counted here, since a
//! hold's record stands only once its holder answered. A second
//! arrival of one quest's trees asked while the first begins never
//! comes this far: it is refused as a session being reopened is.

use std::sync::{Arc, Mutex, PoisonError};

/// How many trees' arrivals run or begin on one machine at once
/// outside its count.
const AT_ONCE: usize = 4;

/// The quests whose trees' arrival this node is beginning outside its
/// count, each from when it was weighed until its start answered;
/// kept only while the node runs.
#[derive(Debug, Default)]
pub(super) struct Laying(Mutex<Vec<String>>);

/// One trees' arrival beginning outside the count, counted so until
/// this is dropped.
#[derive(Debug)]
pub(super) struct Begins {
    laying: Arc<Laying>,
    quest: String,
}

impl Laying {
    /// Counts the arrival of `quest`'s own trees as beginning here
    /// outside the count, where `running` names the quest of each
    /// trees' arrival this machine holds now; or none, where that
    /// quest's runs here already, or [`AT_ONCE`] of any quests run
    /// or begin, so it is weighed as any start is.
    pub(super) fn begins(self: &Arc<Self>, quest: &str, running: &[String]) -> Option<Begins> {
        if running.iter().any(|one| one == quest) {
            return None;
        }
        let mut beginning = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // One whose record stands before its start answered is in
        // both, and counted once.
        let unrecorded = (beginning.iter())
            .filter(|one| !running.contains(one))
            .count();
        if running.len() + unrecorded >= AT_ONCE {
            return None;
        }
        beginning.push(quest.to_owned());
        Some(Begins {
            laying: Arc::clone(self),
            quest: quest.to_owned(),
        })
    }
}

impl Drop for Begins {
    fn drop(&mut self) {
        let mut beginning = (self.laying.0.lock()).unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = beginning.iter().position(|one| *one == self.quest) {
            beginning.swap_remove(at);
        }
    }
}
