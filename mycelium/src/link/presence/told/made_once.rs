//! What links make of a session's body, kept once for the links that
//! make the same of it rather than once by each.
//!
//! Every link of a machine is handed the one body its store keeps of
//! a session, and makes of it what its far end is told: what a worker
//! reads of it ([`super::interest::Cuts`]) and what of that far ends
//! take as news ([`crate::link::paced::Pacing`]). Links that read a
//! body alike make the same of it, and each kept its own: a node of
//! forty-one links and five hundred sessions held each cut and each
//! read forty-one times. So what one link made of a body is handed to
//! the next that reads it the same way, and is made once.
//!
//! Only the links hold what is made. This keeps no more than where
//! each stands, so one no link holds is let go as it was.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use serde_json::Value;

/// How many bodies more than twice those last found held are named
/// here before the ones let go are dropped: a body let go is found
/// only by looking at each, which is done as the names double and
/// not at every one made.
const SWEPT_PAST: usize = 64;

/// What was made of one body, each way it was read.
struct Of<K> {
    /// The body. While this names it nothing else is put where it
    /// stands, so a body found by where it stands is this one.
    body: Weak<Value>,
    /// How it was read, and what that made of it.
    made: Vec<(K, Weak<Value>)>,
}

/// What was made of each body, by where the body stands.
struct Kept<K> {
    /// Each body named, by where it stands.
    of: BTreeMap<usize, Of<K>>,
    /// How many were named when those let go were last dropped.
    swept: usize,
}

/// What links made of each body they hold, read each way `K` says,
/// for every link of this process.
pub struct MadeOnce<K> {
    kept: Mutex<Kept<K>>,
}

impl<K> Default for MadeOnce<K> {
    fn default() -> Self {
        let (of, swept) = (BTreeMap::new(), 0);
        Self {
            kept: Mutex::new(Kept { of, swept }),
        }
    }
}

impl<K: Copy + PartialEq> MadeOnce<K> {
    /// What a link made of `body` read as `how`, where one holds it.
    #[must_use]
    pub fn of(&self, body: &Arc<Value>, how: K) -> Option<Arc<Value>> {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let made = &kept.of.get(&place(body))?.made;
        let (_, made) = made.iter().find(|(read, _)| *read == how)?;
        made.upgrade()
    }

    /// Keeps `made` as what `body` read as `how` gives, for the next
    /// link that reads it so, in place of what was kept of it read
    /// that way.
    pub fn keep(&self, body: &Arc<Value>, how: K, made: &Arc<Value>) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.of.len() >= 2 * kept.swept + SWEPT_PAST {
            kept.of.retain(|_, of| of.body.strong_count() > 0);
            kept.swept = kept.of.len();
        }
        let of = kept.of.entry(place(body)).or_insert_with(|| Of {
            body: Arc::downgrade(body),
            made: Vec::new(),
        });
        of.made
            .retain(|(read, made)| *read != how && made.strong_count() > 0);
        of.made.push((how, Arc::downgrade(made)));
    }
}

/// Where `body` stands.
fn place(body: &Arc<Value>) -> usize {
    Arc::as_ptr(body).addr()
}
