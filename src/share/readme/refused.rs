//! The READMEs of workers' quests that this machine refused where it
//! held none of the quest ([`crate::share::exchange`]), kept while
//! its node runs: a worker that says the same README again, on that
//! link or on one made again, isn't asked to send it once more, since
//! each ask crosses the README whole only for it to be refused again.
//! Kept in memory alone, for every link of this process: a node
//! started again keeps none, and asks once.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::share::exchange::SaysNothing;

/// How many refusals a process keeps, of every worker's together, the
/// oldest let go first, which is then asked for once more as its
/// worker says it: far more than the workers of one machine hold
/// quests they began, and few enough that finding one costs nothing
/// beside a look. Nothing shares them out among workers.
pub const KEPT_MOST: usize = 1_024;

/// One README refused: by the machine whose own folder is `state`, of
/// `quest`, as `worker` held it under `hash`, and why.
struct Refused {
    state: PathBuf,
    worker: String,
    quest: String,
    hash: String,
    why: SaysNothing,
}

impl Refused {
    /// Whether this is what the machine at `state` keeps of `quest`
    /// as `worker` holds it.
    fn is_of(&self, state: &Path, worker: &str, quest: &str) -> bool {
        self.state == state && self.worker == worker && self.quest == quest
    }
}

/// Refusals kept, oldest first: one at most for a machine, a worker
/// and a quest, and [`KEPT_MOST`] in all.
struct Kept(VecDeque<Refused>);

impl Kept {
    /// Keeps `refused` in place of what was kept for its machine,
    /// worker and quest before, letting the oldest go where that
    /// would be more than [`KEPT_MOST`].
    fn keep(&mut self, refused: Refused) {
        let (state, worker, quest) = (&refused.state, &refused.worker, &refused.quest);
        self.0.retain(|one| !one.is_of(state, worker, quest));
        if self.0.len() >= KEPT_MOST {
            self.0.pop_front();
        }
        self.0.push_back(refused);
    }

    /// Why the machine at `state` refused the README of `quest` that
    /// `worker` holds under `hash`, where that is kept.
    fn why(&self, state: &Path, worker: &str, quest: &str, hash: &str) -> Option<SaysNothing> {
        let refused = |one: &&Refused| one.is_of(state, worker, quest) && one.hash == hash;
        self.0.iter().find(refused).map(|one| one.why)
    }
}

/// What this process keeps, for every link of it.
static KEPT: Mutex<Kept> = Mutex::new(Kept(VecDeque::new()));

fn kept() -> MutexGuard<'static, Kept> {
    // Each change is whole: one taken out, one put in.
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Keeps that the machine whose own folder is `state` refused the
/// README of `quest` that `worker` holds under `hash`, for `why`, in
/// place of what it kept of that worker's README of the quest before.
pub fn keep(state: &Path, worker: &str, quest: &str, hash: &str, why: SaysNothing) {
    kept().keep(Refused {
        state: state.to_owned(),
        worker: worker.to_owned(),
        quest: quest.to_owned(),
        hash: hash.to_owned(),
        why,
    });
}

/// Why the machine whose own folder is `state` refused the README of
/// `quest` that `worker` holds under `hash`, where it is kept that it
/// did.
#[must_use]
pub fn why(state: &Path, worker: &str, quest: &str, hash: &str) -> Option<SaysNothing> {
    kept().why(state, worker, quest, hash)
}
