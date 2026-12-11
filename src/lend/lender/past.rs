//! The lends made of what a lender was handed past the time it stands
//! with a link, which only having no link kept standing: counted,
//! charged as each ends, and said in the log every so often.

use std::time::{Duration, Instant};

use super::answering::spelt;
use super::{Lender, Source};

/// How often the log says that lends are made past [`super::HANDED_LASTS`]
/// with no link reaching their lender, however many are made.
const PAST_SAID_EVERY: Duration = Duration::from_secs(15 * 60);

/// The lends made of what a lender was handed past the time that stands
/// while a link reaches the machine that handed it, which nothing but
/// having no link kept it standing for.
#[derive(Default)]
pub(super) struct Past {
    /// How many were made.
    pub(super) lends: u64,
    /// What those that ended were charged, in millionths of a dollar.
    pub(super) charged: u64,
    /// When the log last said they are made, if it has.
    said: Option<Instant>,
    /// How many were made since.
    unsaid: u64,
}

impl Lender {
    /// Notes a lend made now of what it was handed, where that is past
    /// the time it stands with a link, and answers which hand it was
    /// made of, for [`Self::charged_past`]. While no link reaches the
    /// machine that handed it, the log says so at the first such lend
    /// and each [`PAST_SAID_EVERY`] after, with how long ago it was
    /// handed and, after the first, how many were made since: never a
    /// line a lend. One made while a link reaches that machine again,
    /// in the time [`Self::held_at`] leaves for its word, is noted and
    /// not said.
    pub(super) fn lent_past(&self, now: Instant) -> Option<Instant> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        let apart = !self.reached();
        let (at, ago, since) = {
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held.as_mut()?;
            let ago = held.ago(now);
            if ago < self.lasts {
                return None;
            }
            held.past.lends += 1;
            held.past.unsaid += 1;
            let due = held
                .past
                .said
                .is_none_or(|said| now.saturating_duration_since(said) >= PAST_SAID_EVERY);
            if !(apart && due) {
                return Some(held.at);
            }
            let unsaid = std::mem::take(&mut held.past.unsaid);
            let since = held
                .past
                .said
                .replace(now)
                .map(|_| format!(": {unsaid} such since this was last said"));
            (held.at, ago, since.unwrap_or_default())
        };
        let from = self.from();
        said!(
            "mycelium: no link reaches {from}, so this machine lends on what {from} handed \
             it {} ago, past when that stands with a link and until a day after it was \
             handed{since}",
            spelt(ago)
        );
        Some(at)
    }

    /// Takes back out of what [`Self::lent_past`] noted a lend made of
    /// the hand of `at` that was given back before it was asked whole,
    /// as one whose relay can't be reached is: it was counted in no
    /// day's count, so the log's count leaves it out too.
    pub(super) fn given_back_past(&self, at: Instant) {
        let Source::Handed(held) = &self.source else {
            return;
        };
        if let Some(held) = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
            .filter(|held| held.at == at)
        {
            held.past.lends = held.past.lends.saturating_sub(1);
            held.past.unsaid = held.past.unsaid.saturating_sub(1);
        }
    }

    /// Adds what a lend [`Self::lent_past`] noted, made of the hand of
    /// `at`, was `charged`, where that hand is still the one held.
    pub(super) fn charged_past(&self, at: Instant, charged: u64) {
        let Source::Handed(held) = &self.source else {
            return;
        };
        if let Some(held) = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
            .filter(|held| held.at == at)
        {
            held.past.charged = held.past.charged.saturating_add(charged);
        }
    }
}
