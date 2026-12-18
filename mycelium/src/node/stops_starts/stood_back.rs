//! The looks a node stood back at, and how seldom its log is told
//! of them: one line for all the looks since the last, whatever
//! machines were unknown at them.

use std::collections::BTreeMap;

use tokio::time::Instant;

use super::{NAMED_AT_MOST, STOOD_BACK_SAID_EVERY};
use crate::facts::HEARD_WITHIN;

/// The looks a node stood back at that its log hasn't been told of
/// yet, and when it was last told.
#[derive(Debug, Default)]
pub(super) struct StoodBack {
    /// How many looks each machine was unknown at since the last
    /// line, by its name.
    unsaid: BTreeMap<String, u32>,
    /// How many looks it stood back at since the last line.
    looks: u32,
    /// When the last line was said.
    said: Option<Instant>,
}

impl StoodBack {
    /// Counts a look at `now` where `unknown` kept the node from
    /// acting, if any did, answering the line to say where there
    /// are looks unsaid and the last line is
    /// [`STOOD_BACK_SAID_EVERY`] old or none was said.
    pub(super) fn say(&mut self, unknown: &[String], now: Instant) -> Option<String> {
        if !unknown.is_empty() {
            self.looks = self.looks.saturating_add(1);
        }
        for name in unknown {
            let looks = self.unsaid.entry(name.clone()).or_default();
            *looks = looks.saturating_add(1);
        }
        let lately = |said: Instant| now.saturating_duration_since(said) < STOOD_BACK_SAID_EVERY;
        if self.looks == 0 || self.said.is_some_and(lately) {
            return None;
        }
        self.said = Some(now);
        let looks = std::mem::take(&mut self.looks);
        let unsaid = std::mem::take(&mut self.unsaid);
        let more = unsaid.len().saturating_sub(NAMED_AT_MOST);
        let mut named: Vec<String> = (unsaid.iter().take(NAMED_AT_MOST))
            .map(|(name, looks)| format!("{name} at {looks}"))
            .collect();
        if more > 0 {
            named.push(format!("{more} more"));
        }
        Some(format!(
            "stood back from stopping and starting machines at {looks} of its looks since \
             it last said so: it had met, and not yet seen change, the word of {}, and is \
             the one to act on nothing while any is so, {} s from meeting it at the most",
            named.join(", "),
            HEARD_WITHIN.as_secs()
        ))
    }
}
