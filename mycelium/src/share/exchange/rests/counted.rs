//! How many looks each link of this process made, and what each
//! was: kept in memory alone, and said to whoever asks
//! ([`Places::looks_counted`], [`Places::looks_linked`]).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use super::super::Places;

/// How many looks were counted under each name.
type Counts = BTreeMap<&'static str, u64>;

/// The looks of each link of this process, by where its machine
/// keeps its state and, under it, by the machine at the link's
/// other end: a node's one state, and each test's own.
static COUNTED: Mutex<BTreeMap<PathBuf, BTreeMap<String, Counts>>> = Mutex::new(BTreeMap::new());

impl Places {
    /// How many looks the links of this process with `machine`
    /// made since it started, of those that share by this state,
    /// by what each was: `rested`, `narrow` and `whole`; of the
    /// whole ones, by the road that made each whole, `by_floor`,
    /// `by_unstood`, `by_word`, `by_bound`, `by_waits`, `by_reach`,
    /// `by_watch`, `by_gifts_elsewhere`, `by_mark` and `by_unsaid`;
    /// and `read_marks`, the whole looks that read the marks of
    /// who was given what. A name no look was counted under is
    /// left out, and all of them where none was made.
    #[must_use]
    pub fn looks_counted(&self, machine: &str) -> BTreeMap<String, u64> {
        let counted = COUNTED.lock().unwrap_or_else(PoisonError::into_inner);
        let counts = counted
            .get(&self.state)
            .and_then(|links| links.get(machine));
        counts.map(said).unwrap_or_default()
    }

    /// The looks counted of each of `linked`, the machines this
    /// process links now, by the machine's name and as
    /// [`Self::looks_counted`] says each: one whose link made no
    /// look is left out. What was counted of any other machine
    /// under this state is forgotten, so a machine linked again
    /// is counted from nothing.
    #[must_use]
    pub fn looks_linked<'name>(
        &self,
        linked: impl IntoIterator<Item = &'name str>,
    ) -> BTreeMap<String, BTreeMap<String, u64>> {
        let mut counted = COUNTED.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(links) = counted.get_mut(&self.state) else {
            return BTreeMap::new();
        };
        let kept = linked
            .into_iter()
            .filter_map(|name| links.remove_entry(name));
        let kept: BTreeMap<String, Counts> = kept.collect();
        *links = kept;
        let looked = links.iter();
        looked
            .map(|(name, counts)| (name.clone(), said(counts)))
            .collect()
    }
}

/// `counts` as they are said: each name with its count.
fn said(counts: &Counts) -> BTreeMap<String, u64> {
    let named = counts.iter();
    named
        .map(|(name, looks)| ((*name).to_owned(), *looks))
        .collect()
}
