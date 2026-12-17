//! A search goes on from a merge it told, while the head counts past
//! that merge.
//!
//! One search names one merge: it aims at every count the head is
//! past its base in at once, and ends at the first merge that meets
//! any of them, which is told of its own counts alone. A round or a
//! look may hold more than one such merge, as one that takes a count
//! over its figure and a later one that raises it, or two that each
//! take a count over. The head is the next round's base, and fails
//! there as its own head does, so no later search reads the later
//! merge's count as anything but what main stood at before its
//! merges: that merge was told to nobody, and its count was said to
//! be from the merge before it.
//!
//! So what a search finds is settled, and where it told a merge and
//! the head counts over a figure that merge isn't over, or higher in
//! one it is, the search is made again from that merge to the same
//! head, until the head counts as the last merge told does. Each
//! merge is settled as it is found; the job is let go in the write
//! that settles the last, as any search's is (`settling.rs`).

use super::{aims, kept};
use crate::state::State;
use crate::watch::settling::Settler;
use crate::watch::{Found, World, ask_before_settling, search, settle};

/// Whether a search for `test` failing at `head` goes on from
/// `merge`, the one it just settled: the merge was told for this
/// head as one that took a count over its figure or raised one,
/// nothing is held on the test, and the head counts past the merge.
fn goes_on_from(state: &State, merge: &str, head: &str, test: &str) -> bool {
    let kept = kept(state);
    let told = |which: &str| {
        let mut told = kept[which].as_object().into_iter().flatten();
        told.any(|(_, one)| one["merge"] == merge && one["at"] == head)
    };
    merge != head
        && state.hold_of(test).is_none()
        && (told("told") || told("rose"))
        && aims(state, (merge, head), test).is_some()
}

/// Search from `base` for the merge `test` fails at `head` by and
/// settle what is found, in `settler`'s turn to write, then again
/// from each merge told while the head counts past it. A search made
/// again that can't tell which merge it was holds as any that can't.
pub(in crate::watch) fn settled(
    settler: &Settler,
    (world, state): (&dyn World, &State),
    (base, head): (&str, &str),
    test: &str,
    splits: &dyn Fn() -> usize,
) -> Result<(), String> {
    let mut base = base.to_owned();
    loop {
        let found = search(world, state, &base, head, test, splits)?;
        if let Some(found) = &found {
            ask_before_settling(world, state, head, found);
        }
        let merge = found.as_ref().and_then(|found| match found {
            // A merge that is the search's own base again would be
            // searched from without end.
            Found::Merge(bad) if bad.commit != base => Some(bad.commit.clone()),
            Found::Merge(_) | Found::Before { .. } | Found::Unsettled { .. } => None,
        });
        // The job is let go in the write that settles the last merge,
        // since a net leaving waits only for the write.
        let on = settler.write(|| {
            if let Some(found) = found {
                settle(world, state, &base, head, found)?;
            }
            let on = merge.filter(|merge| goes_on_from(state, merge, head, test));
            if on.is_none() {
                state.settled(test)?;
            }
            Ok::<_, String>(on)
        })?;
        let Some(merge) = on else {
            return Ok(());
        };
        base = merge;
    }
}
