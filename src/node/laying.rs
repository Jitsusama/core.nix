//! The arrivals of quests' own trees this machine starts outside the
//! most sessions it holds ([`super::Counts::Lays`]). A machine such
//! trees are relayed to can't see the carry they are of, so nothing
//! but its load would bound how many a relay stacks on it past that
//! count. So it starts outside the count the trees of no quest whose
//! trees' arrival runs or begins here already, and no more than
//! [`AT_ONCE`] of any quests at once; one past either is weighed as
//! any start is, never refused for this alone, and the log says so
//! and why ([`Kept`]). Those running are read off the
//! holds' own records, every hold whose words read as a trees'
//! arrival, whoever asked it and however it was weighed: a record
//! keeps no more of a start than its words. Those beginning are
//! counted here, since a hold's record stands only once its holder
//! answered. A second arrival of one quest's trees asked while the
//! first begins most often never comes this far: under the name a
//! carry gives that start it is answered as the first is, and under
//! none it is refused as a session being reopened is.

use std::sync::{Arc, Mutex, PoisonError};

/// How many trees' arrivals run or begin on one machine while it
/// starts another outside its count.
pub(super) const AT_ONCE: usize = 4;

/// The quests whose trees' arrival this node is beginning outside its
/// count, each from when it was weighed until its start answered;
/// kept only while the node runs.
#[derive(Debug, Default)]
pub(super) struct Laying(Mutex<Vec<String>>);

/// What keeps the arrival of a quest's own trees inside the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kept {
    /// A trees' arrival of that quest runs here already.
    Running,
    /// One is beginning here.
    Beginning,
    /// [`AT_ONCE`] trees' arrivals of any quests run or begin here.
    Most,
}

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
    /// trees' arrival this machine holds now; or what keeps it
    /// inside the count, so it is weighed as any start is.
    pub(super) fn begins(
        self: &Arc<Self>,
        quest: &str,
        running: &[String],
    ) -> Result<Begins, Kept> {
        if running.iter().any(|one| one == quest) {
            return Err(Kept::Running);
        }
        let mut beginning = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if beginning.iter().any(|one| one == quest) {
            return Err(Kept::Beginning);
        }
        // One whose record stands before its start answered is in
        // both, and counted once.
        let unrecorded = (beginning.iter())
            .filter(|one| !running.contains(one))
            .count();
        if running.len() + unrecorded >= AT_ONCE {
            return Err(Kept::Most);
        }
        beginning.push(quest.to_owned());
        Ok(Begins {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn quests(named: &[&str]) -> Vec<String> {
        named.iter().map(|one| (*one).to_owned()).collect()
    }

    /// Whether `begun` holds a count taken, however it says one was
    /// not.
    fn taken<Count>(begun: impl IntoIterator<Item = Count>) -> bool {
        begun.into_iter().next().is_some()
    }

    // Four running or beginning are the most: a fifth is counted
    // only once one of them is given back.
    #[test]
    fn four_running_or_beginning_are_the_most_begun_outside_the_count() {
        let laying = Arc::new(Laying::default());
        let running = quests(&["a", "b"]);
        let third = laying.begins("c", &running).expect("a third");
        let _fourth = laying.begins("d", &running).expect("a fourth");
        assert!(!taken(laying.begins("e", &running)), "a fifth is not");
        drop(third);
        assert!(
            taken(laying.begins("e", &running)),
            "with the third's count given back, it is"
        );
    }

    // A hold's record may stand before its start answered: such a
    // one is among those running and those beginning, and counts
    // once.
    #[test]
    fn one_recorded_as_it_begins_is_counted_once() {
        let laying = Arc::new(Laying::default());
        let _first = laying.begins("a", &[]).expect("the first");
        let running = quests(&["a", "b", "c"]);
        assert!(
            taken(laying.begins("d", &running)),
            "three run, one of them beginning still, so a fourth begins"
        );
    }

    // A quest whose trees' arrival runs is begun no second time,
    // whatever else runs.
    #[test]
    fn a_quest_whose_trees_arrival_runs_is_begun_no_second_time() {
        let laying = Arc::new(Laying::default());
        assert!(!taken(laying.begins("a", &quests(&["a"]))));
        assert!(taken(laying.begins("b", &quests(&["a"]))));
    }

    // The node owner's row on the bound: the room asked the quest
    // against those running alone, and left a second arrival of one
    // quest's trees asked as the first begins to another refusal.
    // The bound stands by itself: a quest beginning is begun no
    // second time until its count is given back.
    #[test]
    fn a_quest_beginning_is_begun_no_second_time() {
        let laying = Arc::new(Laying::default());
        let first = laying.begins("a", &[]).expect("the first");
        assert!(!taken(laying.begins("a", &[])), "no second as it begins");
        drop(first);
        assert!(taken(laying.begins("a", &[])), "once it was given back");
    }

    // What our council (000226) found no test held: which of the
    // three keeps an arrival inside the count, since the log's
    // reason is read off it. A quest whose trees run is kept for
    // that before anything else is asked; one beginning, for that;
    // and another quest's, for the most.
    #[test]
    fn what_keeps_trees_inside_the_count_is_told_apart() {
        let laying = Arc::new(Laying::default());
        let running = quests(&["a", "b", "c"]);
        assert_eq!(laying.begins("a", &running).err(), Some(Kept::Running));
        let _fourth = laying.begins("d", &running).expect("a fourth");
        assert_eq!(laying.begins("d", &running).err(), Some(Kept::Beginning));
        assert_eq!(laying.begins("e", &running).err(), Some(Kept::Most));
        let all = quests(&["a", "b", "c", "d"]);
        assert_eq!(
            laying.begins("d", &all).err(),
            Some(Kept::Running),
            "one that runs and begins is said to run"
        );
    }
}
