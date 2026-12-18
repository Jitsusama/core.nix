//! How many looks each link of this process made, and what each
//! was: kept in memory alone, and said to whoever asks
//! ([`Places::looks_counted`]).
//!
//! Nearly every look of a link should rest. A node with 47 links
//! made 4.8 whole looks a link each minute, at rest, and nothing
//! it kept said what made each one whole: a line a look in the
//! log would be more than a node may write. So each
//! look is counted here as it is made, under the machine at its
//! link's other end: one that rested, one that looked at the
//! hyphae named alone, and a whole one, by the road that made it
//! whole ([`Road`]) and by whether it read the marks of who was
//! given what. The counts are this process's since it started; a
//! link made anew counts on under its machine's name, and nothing
//! of them is written or logged. A node links new machines by the
//! hour, so what is counted of a machine no link holds is
//! forgotten whenever the linked ones' counts are asked for
//! ([`Places::looks_linked`]): the counts never grow by every
//! machine a node once linked.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::super::Places;

/// The most machines of one state whose looks are counted between
/// two asks that forget the unlinked ([`Places::looks_linked`]):
/// the other end names itself, so the names are kept only so far,
/// and the looks of a machine past them are counted under none.
const MOST: usize = 4096;

/// What made a look whole: the first of these a look met, asked
/// in the order a look asks them, and the floor only where none
/// of the others did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Road {
    /// Nothing but the time since the link's last whole look.
    Floor,
    /// No whole look of the link has stood, or its last failed.
    Unstood,
    /// A word heard named no hypha, or one more than are kept.
    Word,
    /// A file ahead was bound to the other end since the last.
    Bound,
    /// Something waits that is no one hypha's.
    Waits,
    /// The machines this node's links reach changed.
    Reach,
    /// A watch can't say what moved.
    Watch,
    /// Marks moved, each a gift to another machine than the one at
    /// the link's other end.
    GiftsElsewhere,
    /// A mark moved that is no such gift: one to the link's other
    /// end, or a mark of another kind.
    Mark,
    /// A hypha named is one the link has stopped saying.
    Unsaid,
}

impl Road {
    /// The name its count is said under.
    const fn name(self) -> &'static str {
        match self {
            Self::Floor => "by_floor",
            Self::Unstood => "by_unstood",
            Self::Word => "by_word",
            Self::Bound => "by_bound",
            Self::Waits => "by_waits",
            Self::Reach => "by_reach",
            Self::Watch => "by_watch",
            Self::GiftsElsewhere => "by_gifts_elsewhere",
            Self::Mark => "by_mark",
            Self::Unsaid => "by_unsaid",
        }
    }
}

/// What a look was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Looked {
    /// It rested: nothing was asked of the disk and nothing said.
    Rest,
    /// It looked at the hyphae something named, and no other.
    Narrow,
    /// It was whole.
    Whole {
        /// What made it whole.
        by: Road,
        /// Whether it read the marks of who was given what.
        read: bool,
    },
}

impl Looked {
    /// Counts it in `counts` under each of its names: its kind,
    /// and of a whole look its road and that it read the marks.
    fn counted_in(self, counts: &mut Counts) {
        let names = match self {
            Self::Rest => [Some("rested"), None, None],
            Self::Narrow => [Some("narrow"), None, None],
            Self::Whole { by, read } => {
                let read = read.then_some("read_marks");
                [Some("whole"), Some(by.name()), read]
            }
        };
        for name in names.into_iter().flatten() {
            *counts.entry(name).or_default() += 1;
        }
    }
}

/// How many looks were counted under each name.
type Counts = BTreeMap<&'static str, u64>;

/// The looks of each link of this process, by where its machine
/// keeps its state and, under it, by the machine at the link's
/// other end: a node's one state, and each test's own.
static COUNTED: Mutex<BTreeMap<PathBuf, BTreeMap<String, Counts>>> = Mutex::new(BTreeMap::new());

/// Counts one look of the link with `other` of the machine whose
/// state is `state`, as what it `looked`.
pub(super) fn count(state: &Path, other: &str, looked: Looked) {
    let mut counted = COUNTED.lock().unwrap_or_else(PoisonError::into_inner);
    // Found by names borrowed, so a look counted before copies none.
    let kept = counted.get_mut(state);
    if let Some(counts) = kept.and_then(|links| links.get_mut(other)) {
        looked.counted_in(counts);
        return;
    }
    let links = counted.entry(state.to_owned()).or_default();
    if links.len() < MOST {
        looked.counted_in(links.entry(other.to_owned()).or_default());
    }
}

impl Places {
    /// How many looks the links of this process with `machine`
    /// made since it started, of those that share by this state,
    /// by what each was: `rested`, `narrow` and `whole`; of the
    /// whole ones, by the road that made each whole, `by_floor`,
    /// `by_unstood`, `by_word`, `by_bound`, `by_waits`, `by_reach`,
    /// `by_watch`, `by_gifts_elsewhere`, `by_mark` and `by_unsaid`
    /// ([`Road`]); and `read_marks`, the whole looks that read the
    /// marks of who was given what. A name no look was counted
    /// under is left out, and all of them where none was made.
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
