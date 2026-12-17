//! What a watch has sent of each record, and what it holds back.
//!
//! A watch asked `when` sends a record's change only where it moves a
//! field named, and holds the rest back: the record stands, for that
//! watch, as it was last sent, so its next change that is sent says all
//! that moved since. Every ask after it then finds the record differing
//! from what was sent still, and working that change out again, only to
//! hold it back again, was most of what a node at rest did: each end of
//! a link another machine dialled watches every session of the realm
//! for two fields, and a session's step moves neither.
//!
//! So the watch keeps each record as it stood when its change was held
//! back, and an ask passes over one that stands so still: it works out
//! the changes of the records moved since its last ask and no others.
//! What was held back is held against the record as last sent and the
//! fields asked for, so it is forgotten as either moves.
//!
//! What that saves is counted for the one process a node is, and the
//! node's count of itself says it each minute ([`held_back_said`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::records::{Build, Change, Shared};

/// How many changes this process's watches worked out and held back
/// since [`held_back_said`] last took the count.
static HELD_BACK: AtomicU64 = AtomicU64::new(0);

/// How many records they passed over meanwhile, each standing as it did
/// when its change was held back.
static PASSED_OVER: AtomicU64 = AtomicU64::new(0);

/// The one line that says what the process's watches held back since
/// this was last asked and how many records they passed over, or none
/// where they did neither. Asking takes the count, so the node's count
/// of itself, which asks each minute, says each minute's own.
#[must_use]
pub fn held_back_said() -> Option<String> {
    let held = HELD_BACK.swap(0, Ordering::Relaxed);
    let passed = PASSED_OVER.swap(0, Ordering::Relaxed);
    (held > 0 || passed > 0).then(|| {
        format!(
            "watches' changes held back in the last minute: {held}, and records passed over \
             as held back before: {passed}"
        )
    })
}

/// Counts `held` changes held back and `passed` records passed over.
fn count(held: usize, passed: u64) {
    let held = u64::try_from(held).unwrap_or(u64::MAX);
    if held > 0 {
        HELD_BACK.fetch_add(held, Ordering::Relaxed);
    }
    if passed > 0 {
        PASSED_OVER.fetch_add(passed, Ordering::Relaxed);
    }
    #[cfg(test)]
    {
        use super::tests::held_back::PASSED_OVER as PASSED_HERE;
        PASSED_HERE.set(PASSED_HERE.get() + passed);
    }
}

/// What a watch has sent, and what it holds back.
pub(super) struct Sent {
    /// Each record as the watch last sent it, by key.
    records: Shared,
    /// Each record whose change is held back, as it stood when that
    /// change was worked out, by key: held against the record of that
    /// key in `records` and the fields in `when`.
    held: Shared,
    /// The fields the watch was asked `when` of as it held those back.
    when: Option<Vec<String>>,
}

impl Sent {
    /// A watch that has sent `records` whole and holds nothing back.
    pub(super) fn of(records: Shared) -> Self {
        Self {
            records,
            held: Shared::new(),
            when: None,
        }
    }

    /// Each record as the watch last sent it, by key.
    pub(super) fn records(&self) -> &Shared {
        &self.records
    }

    /// What the watch answers now that the records stand as `now` built
    /// them, asked `when` of those `keys` names or all: the records
    /// changed it sends and the keys gone, with what it sent moved to
    /// match. Nothing, when there is nothing to send.
    ///
    /// A record standing as it did when its change was held back is
    /// passed over, unsplit, while the watch is asked `when` of the
    /// same fields; asked of others, every record is held against them
    /// anew, so what they let through goes at once. A record sent, or
    /// gone, is held back no more.
    pub(super) fn answer(
        &mut self,
        (when, keys): (Option<&[String]>, Option<&[String]>),
        deep: &[String],
        now: &Build,
    ) -> Option<(Vec<Arc<Change>>, Vec<String>)> {
        if self.when.as_deref() != when {
            self.held.clear();
            self.when = when.map(<[String]>::to_vec);
        }
        let (held, mut passed) = (&self.held, 0_u64);
        let (changed, gone) = now.changes(&self.records, keys, deep, |key, record| {
            let stands = held
                .get(key)
                .is_some_and(|was| Arc::ptr_eq(was, record) || was == record);
            passed += u64::from(stands);
            stands
        });
        let (changed, back) = parted(when, &self.records, changed);
        count(back.len(), passed);
        let now = now.records();
        for change in &back {
            if let Some((key, record)) = now.get_key_value(change.key()) {
                self.held.insert(key.clone(), Arc::clone(record));
            }
        }
        if changed.is_empty() && gone.is_empty() {
            return None;
        }
        for change in &changed {
            if let Some((key, record)) = now.get_key_value(change.key()) {
                self.records.insert(key.clone(), Arc::clone(record));
                self.held.remove(key);
            }
        }
        for key in &gone {
            self.records.remove(key);
            self.held.remove(key);
        }
        Some((changed, gone))
    }
}

/// A change's records, those a watch sends apart from those it holds
/// back: it sends every one while `when` names nothing; else each
/// record come, and each moving a field `when` names, such as a
/// session's `told`, which moves only with what a shut launcher reads.
/// The rest are held back, so one session's `told` moving sends that
/// session alone, not every other's step beside it.
pub(super) fn parted(
    when: Option<&[String]>,
    sent: &Shared,
    changed: Vec<Arc<Change>>,
) -> (Vec<Arc<Change>>, Vec<Arc<Change>>) {
    let Some(when) = when else {
        return (changed, Vec::new());
    };
    changed.into_iter().partition(|change| {
        !sent.contains_key(change.key()) || when.iter().any(|field| change.carries(field))
    })
}
