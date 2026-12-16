//! How often one asker is answered a chemosense
//! ([`super::chemosense`]): [`ASKS_A_MINUTE`] in any minute, counted
//! by a name the node proved for the asker and never by a word it
//! said, so a session asking in a loop costs the node that many
//! readings a minute and no more. The node's own socket counts none:
//! its clients are the person's own programs. A refused ask is not
//! counted, so an asker told when to ask again is answered then.

use std::collections::{BTreeMap, VecDeque};
use std::sync::PoisonError;
use std::time::{Duration, Instant};

use super::Documents;

/// The most asks one asker is answered within a minute.
pub(in crate::node) const ASKS_A_MINUTE: usize = 12;

/// The most askers counted at once. One more is told to ask again,
/// since counting it would let what is kept grow with who asks.
const ASKERS_MOST: usize = 256;

/// The minute an asker's asks are counted over.
const MINUTE: Duration = Duration::from_secs(60);

/// When each asker was answered within the last minute, oldest first.
#[derive(Default)]
pub(super) struct Paces {
    asked: BTreeMap<String, VecDeque<Instant>>,
}

impl Paces {
    /// Counts an ask of `who`'s at `now`, or says how long until one
    /// would be counted.
    fn take(&mut self, who: &str, now: Instant) -> Result<(), Duration> {
        self.asked.retain(|_, at| {
            while (at.front()).is_some_and(|first| now.duration_since(*first) >= MINUTE) {
                at.pop_front();
            }
            !at.is_empty()
        });
        if !self.asked.contains_key(who) && self.asked.len() >= ASKERS_MOST {
            return Err(MINUTE);
        }
        let at = self.asked.entry(who.to_owned()).or_default();
        if let Some(first) = at.front().filter(|_| at.len() >= ASKS_A_MINUTE) {
            return Err(MINUTE.saturating_sub(now.duration_since(*first)));
        }
        at.push_back(now);
        Ok(())
    }
}

impl Documents {
    /// Counts a chemosense of `who`'s, the asker as the node proved
    /// it.
    ///
    /// # Errors
    ///
    /// Where `who` was answered [`ASKS_A_MINUTE`] within the last
    /// minute, in words that name the bound and say when to ask
    /// again.
    pub(in crate::node) fn paced(&self, who: &str) -> Result<(), String> {
        let mut paces = self.paces.lock().unwrap_or_else(PoisonError::into_inner);
        paces.take(who, Instant::now()).map_err(|wait| {
            format!(
                "this node answers one asker {ASKS_A_MINUTE} chemosenses a minute, and this \
                 is one more; ask again in {} s",
                wait.as_secs().max(1)
            )
        })
    }
}
