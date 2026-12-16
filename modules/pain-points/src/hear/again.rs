//! The pains he had to say again: one that says the same as a pain told
//! closed before he said it, so the closing didn't hold, or one whose own
//! words say he has said it before. Nothing counted them: a pain alike to
//! others only raised `hits`, whether or not the earlier ones were told
//! mended. A session that read 50 of his corrections relayed to one
//! machine's sessions on 15 December took 21 for a thing already said.
//!
//! It is a floor. Two pains are one thing here by their words, so a rule
//! said again in other words isn't counted, nor is one whose first saying
//! is past the fortnight pains are kept, nor one he said where this
//! listener hears no log. Read over the 122 pains heard at home in the
//! week to 15 December it counted two, both his: a thing told closed that
//! still looked wrong to him, and "i keep saying".
//!
//! Still wrong, each a miss and none a false count: a pain of under four
//! words of meaning is never one said again by a closing, however
//! exactly he repeats it ("launcher slow today"), since that least is
//! what keeps a status ask and a curse out; and a closing is dated by
//! the run that first saw it, so a "still wrong" said between the
//! closing and that run is taken as said before it.
//!
//! A pain its owner said was none counts in none, itself or as a
//! closing: that word is how one counted wrongly is taken back, and it
//! is no fix that didn't hold.
//!
//! The cell whose closing didn't hold is told so as the pain goes to its
//! owner (closer.rs).

use super::heard::Heard;
use super::{DAY_MS, stalled};
use crate::words::{said_before, same, shared};
use std::collections::BTreeMap;

/// How far back a pain said again still counts in the week's figure.
const WEEK_MS: i64 = 7 * DAY_MS;

/// The fewest words of meaning two pains must share to be one thing said
/// again, beside saying the same. With none asked, 27 of that week's 122
/// counted, 26 of them "where are we at?" or a curse, each the same as
/// dozens of closed pains by a word or two.
const SHARED_LEAST: usize = 4;

/// What the hour says of the pains he had to say again.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Again {
    /// Those of the last day.
    pub day: usize,
    /// Those of the last week, the day's among them.
    pub week: usize,
    /// The latest of the week's, in his words.
    pub latest: Option<String>,
    /// How many of the week's each cell answers for, by its address in
    /// capitals: the cell the closed pain went to, whose closing didn't
    /// hold, or with none closed the cell this one went to.
    pub of: BTreeMap<String, usize>,
}

/// Whether the keeper may be told a pain, as the run that counts sees
/// it: false for one the run withholds from the keeper's ledger.
pub(super) type Told<'a> = &'a dyn Fn(&Heard) -> bool;

/// Whether the keeper may hear of a pain as his words: no stall, not
/// one marked as said in a cell kept apart, whose words and address the
/// card never carries, and one the run's `told` lets him hear. The mark
/// alone lags: a pain said while the node didn't name its session, and
/// a void one sent to a cell kept apart, carry none (round 000574).
fn sayable(pain: &Heard, told: Told<'_>) -> bool {
    !stalled::is(pain) && pain.apart_at.is_none() && told(pain)
}

/// Whether a pain was told mended: closed by a landing, or by its
/// owner's word that it was fixed. One said to be none was no fix.
fn mended(pain: &Heard) -> bool {
    pain.closed_by.is_some() || pain.fixed.is_some()
}

/// The latest pain of `kept` that `pain` says again: one saying the same
/// by at least [`SHARED_LEAST`] words, told mended before he said this one.
/// One closed before runs said when counts as closed when it was said,
/// so none here is closed before it was said, and none is its own.
fn told_closed<'a>(pain: &Heard, kept: &'a [Heard], told: Told<'_>) -> Option<&'a Heard> {
    kept.iter()
        .filter(|earlier| sayable(earlier, told) && mended(earlier))
        .filter(|earlier| earlier.closed_at.unwrap_or(earlier.at) < pain.at)
        .filter(|earlier| {
            same(&earlier.words, &pain.words) && shared(&earlier.words, &pain.words) >= SHARED_LEAST
        })
        .max_by_key(|earlier| earlier.at)
}

/// Whether a pain can be one he had to say again: one the keeper may
/// hear of, said out of the void, that its owner hasn't said was none.
fn counts(pain: &Heard, told: Told<'_>) -> bool {
    sayable(pain, told) && !pain.void && pain.none.is_none()
}

/// The pain told mended whose closing `pain` shows didn't hold, where
/// `pain` is one that counts as said again.
pub(super) fn fell<'a>(pain: &Heard, kept: &'a [Heard], told: Told<'_>) -> Option<&'a Heard> {
    counts(pain, told)
        .then(|| told_closed(pain, kept, told))
        .flatten()
}

/// The pains of `kept` he had to say again in the week to `at`. One said
/// to the void counts in none, as in the hour's other counts: no cell was
/// asked of it. Nor does one `told` keeps from the keeper, or one its
/// owner said was none.
pub(super) fn again(kept: &[Heard], at: i64, told: Told<'_>) -> Again {
    let mut again = Again::default();
    let mut latest: Option<&Heard> = None;
    let week = kept
        .iter()
        .filter(|pain| counts(pain, told) && pain.at >= at - WEEK_MS);
    for pain in week {
        let closed = told_closed(pain, kept, told);
        if closed.is_none() && !said_before(&pain.words) {
            continue;
        }
        again.week += 1;
        if pain.at >= at - DAY_MS {
            again.day += 1;
        }
        let answers = closed.and_then(|earlier| earlier.to.as_deref());
        if let Some(cell) = answers.or(pain.to.as_deref()) {
            *again.of.entry(cell.to_uppercase()).or_default() += 1;
        }
        if latest.is_none_or(|last| last.at <= pain.at) {
            latest = Some(pain);
        }
    }
    again.latest = latest.map(|pain| pain.words.clone());
    again
}
