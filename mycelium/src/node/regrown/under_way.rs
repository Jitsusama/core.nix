//! The regrows under way in this process, a session each: a second
//! ask for a session whose regrow is under way is refused before it
//! looks at a hold, so it ends nothing the first just began.
//!
//! A regrow waits minutes for its session to present, and the hold
//! it began runs a program in which nothing presents all that
//! while: the judge would call that hold one to end at its bound,
//! and the second ask would end it under the first.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::{SESSION_SAID, two_ends};

/// The sessions a regrow is under way for, each by the folder its
/// node keeps holds in.
static UNDER_WAY: Mutex<BTreeSet<(PathBuf, String)>> = Mutex::new(BTreeSet::new());

/// A regrow of one session, under way until this is dropped.
pub(super) struct UnderWay(PathBuf, String);

impl UnderWay {
    /// Marks the regrow of `session`, on the node that keeps holds
    /// in `held`, as under way until what this answers is dropped.
    ///
    /// # Errors
    ///
    /// Where one is under way for it already, in its asker's words.
    pub(super) fn of(held: &Path, session: &str) -> Result<Self, String> {
        let key = (held.to_owned(), session.to_owned());
        let mut all = UNDER_WAY.lock().unwrap_or_else(PoisonError::into_inner);
        if !all.insert(key.clone()) {
            return Err(format!(
                "{} is being regrown now, at an ask made before this one, so this one ends \
                 and begins nothing. `mycelium sessions` says once it is present",
                two_ends(&session.escape_debug().to_string(), SESSION_SAID)
            ));
        }
        drop(all);
        Ok(Self(key.0, key.1))
    }
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        let key = (std::mem::take(&mut self.0), std::mem::take(&mut self.1));
        (UNDER_WAY.lock().unwrap_or_else(PoisonError::into_inner)).remove(&key);
    }
}
