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

#[cfg(test)]
mod tests {
    use super::*;

    const STATE: &str = "/state/skiff";

    /// A refusal by the machine at [`STATE`] of `quest` as tern holds
    /// it under `hash`, for `why`.
    fn refused(quest: &str, hash: &str, why: SaysNothing) -> Refused {
        Refused {
            state: PathBuf::from(STATE),
            worker: "tern".to_owned(),
            quest: quest.to_owned(),
            hash: hash.to_owned(),
            why,
        }
    }

    /// `found` in a word a red case can show, the reason itself
    /// having no `Debug`.
    fn word(found: Option<SaysNothing>) -> Option<&'static str> {
        found.map(|why| match why {
            SaysNothing::Open => "open",
            SaysNothing::Long => "long",
        })
    }

    /// Why `kept` holds that the machine at [`STATE`] refused `quest`
    /// as tern holds it under `hash`, where it does.
    fn why(kept: &Kept, quest: &str, hash: &str) -> Option<&'static str> {
        word(kept.why(Path::new(STATE), "tern", quest, hash))
    }

    /// Whether `kept` holds that refusal.
    fn holds(kept: &Kept, quest: &str, hash: &str) -> bool {
        why(kept, quest, hash).is_some()
    }

    /// The `n`th of the quests [`full`] keeps tern's refusals of.
    fn quest(n: usize) -> String {
        format!("QEST-{n}")
    }

    /// A keeping at the most by the number PROTOCOL.md names, never
    /// read from [`KEPT_MOST`]: heron's refusal of one quest kept
    /// first, then tern's of 1,023, from `quest(0)` on.
    fn full() -> Kept {
        let mut kept = Kept(VecDeque::new());
        kept.keep(Refused {
            worker: "heron".to_owned(),
            ..refused("QEST-H", "one", SaysNothing::Open)
        });
        for n in 0..1_023 {
            kept.keep(refused(&quest(n), "one", SaysNothing::Open));
        }
        kept
    }

    /// Whether `kept` holds heron's refusal that [`full`] kept first.
    fn holds_herons(kept: &Kept) -> bool {
        let herons = kept.why(Path::new(STATE), "heron", "QEST-H", "one");
        herons.is_some()
    }

    // A refusal answers only for the machine that made it, the worker
    // it was made of, the quest and the README refused: one part off
    // and a README never judged would go unasked for.
    #[test]
    fn a_refusal_is_found_by_its_machine_worker_quest_and_hash_and_by_no_other() {
        let mut kept = Kept(VecDeque::new());
        kept.keep(refused("QEST-A", "one", SaysNothing::Long));
        let why = |state: &str, worker: &str, quest: &str, hash: &str| {
            word(kept.why(Path::new(state), worker, quest, hash))
        };
        assert_eq!(
            why(STATE, "tern", "QEST-A", "one"),
            Some("long"),
            "the control: found, with why"
        );
        for (off, found) in [
            (
                "another machine",
                why("/state/wren", "tern", "QEST-A", "one"),
            ),
            ("another worker", why(STATE, "heron", "QEST-A", "one")),
            ("another quest", why(STATE, "tern", "QEST-B", "one")),
            ("another README", why(STATE, "tern", "QEST-A", "two")),
        ] {
            assert_eq!(found, None, "{off} is not what was refused");
        }
    }

    // One is kept of a worker's quest: the README refused last, with
    // why that one was. The one before it, if its worker says it
    // again, is judged anew. What is kept of another quest, of that
    // quest as another worker holds it, and of it by another machine
    // each stands.
    #[test]
    fn a_refusal_kept_of_a_quest_again_takes_the_place_of_the_one_before_and_of_no_other() {
        let mut kept = Kept(VecDeque::new());
        kept.keep(refused("QEST-A", "one", SaysNothing::Open));
        kept.keep(refused("QEST-B", "one", SaysNothing::Open));
        kept.keep(Refused {
            worker: "heron".to_owned(),
            ..refused("QEST-A", "one", SaysNothing::Open)
        });
        kept.keep(Refused {
            state: PathBuf::from("/state/wren"),
            ..refused("QEST-A", "one", SaysNothing::Open)
        });
        assert_eq!(
            (holds(&kept, "QEST-A", "one"), kept.0.len()),
            (true, 4),
            "the control: four kept, the first among them"
        );
        kept.keep(refused("QEST-A", "two", SaysNothing::Long));
        assert_eq!(
            (why(&kept, "QEST-A", "one"), why(&kept, "QEST-A", "two")),
            (None, Some("long")),
            "the older is gone and the newer stands for the quest, with its own why"
        );
        let found = |state: &str, worker: &str, quest: &str| {
            kept.why(Path::new(state), worker, quest, "one").is_some()
        };
        for (other, stands) in [
            ("another quest's", found(STATE, "tern", "QEST-B")),
            ("another worker's", found(STATE, "heron", "QEST-A")),
            ("another machine's", found("/state/wren", "tern", "QEST-A")),
        ] {
            assert!(stands, "{other} stands");
        }
        assert_eq!(kept.0.len(), 4, "and four are kept in all");
    }

    // Past the 1,024 kept at most, the number PROTOCOL.md names, the
    // oldest goes and no other, and its README is asked for once
    // more: the bound on what a process holds for workers that keep
    // writing READMEs refused. The oldest is the oldest of all,
    // whichever worker's: nothing shares the 1,024 out among workers,
    // so one worker's refusals push another's out.
    #[test]
    fn past_the_most_kept_the_oldest_of_any_worker_is_let_go_and_no_other() {
        let mut kept = full();
        assert_eq!(
            (holds_herons(&kept), kept.0.len()),
            (true, 1_024),
            "the control: at the most, the oldest stands"
        );
        kept.keep(refused(&quest(1_023), "one", SaysNothing::Open));
        assert!(
            !holds_herons(&kept),
            "one more and the oldest is gone, another worker's"
        );
        assert_eq!(
            (
                holds(&kept, &quest(0), "one"),
                holds(&kept, &quest(1_023), "one")
            ),
            (true, true),
            "the next oldest and the newest stand"
        );
        assert_eq!(kept.0.len(), 1_024, "and no more are kept than the most");
    }

    // One kept again at the most takes the place of its own older one
    // and lets no other go: nothing is past the most by it. Kept
    // again, it is the newest, so those kept past the most after it
    // let go the oldest of the rest and not it.
    #[test]
    fn a_refusal_kept_again_at_the_most_lets_no_other_go_and_is_the_newest() {
        let mut kept = full();
        kept.keep(refused(&quest(5), "two", SaysNothing::Long));
        assert_eq!(
            (
                holds_herons(&kept),
                why(&kept, &quest(5), "two"),
                kept.0.len()
            ),
            (true, Some("long"), 1_024),
            "kept again at the most: the oldest stands still, and the most are kept"
        );
        // Seven more let go heron's and tern's first seven but the
        // one kept again: its place is the newest's, not its old one.
        for n in 1_023..1_030 {
            kept.keep(refused(&quest(n), "one", SaysNothing::Open));
        }
        let stand =
            [(5, "two"), (6, "one"), (7, "one")].map(|(n, hash)| holds(&kept, &quest(n), hash));
        assert_eq!(
            (stand, kept.0.len()),
            ([true, false, true], 1_024),
            "the one kept again stands, the seventh oldest of the rest is gone, the next stands"
        );
    }
}
