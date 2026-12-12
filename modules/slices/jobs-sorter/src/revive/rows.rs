//! A group left alone after an ask of it for idle cache: for how long,
//! and for what its answer or its count of floors taken from said.
//! `src/revive.rs` says why a group is left so; `src/revive/each.rs`
//! and `src/revive/asks.rs` keep the rows.

use super::{AGAIN, ALONE};
use std::time::{Duration, Instant};

/// What a group's count of floors taken from said across an ask of
/// it that leaves the group alone.
#[derive(Clone, Copy)]
pub(super) enum Floor {
    /// It rose: a floor in the group was taken from.
    Taken,
    /// It couldn't be read after the write, the group being there
    /// still, so the one test of the floors inside it didn't pass.
    Unread,
}

/// A group left alone after an ask of it.
pub(super) struct Row {
    /// When the kernel answered.
    pub(super) then: Instant,
    /// How long from then its cache is left alone.
    pub(super) alone: Duration,
    /// What its count of floors taken from said, where it wasn't a
    /// short answer alone that left it so.
    pub(super) floor: Option<Floor>,
    /// Whether the answer was short. That leaves the jobs slice's
    /// cache alone whichever way it is asked, as a group or by its
    /// own count; a floor in it taken from across an ask it met
    /// leaves it unasked as a group alone.
    pub(super) short: bool,
}

impl Row {
    /// How long a group is left alone after the row `before` it,
    /// where it was left alone as the ask was made, however long ago
    /// that ran out: each in a row doubles the time alone, from
    /// [`AGAIN`] up to [`ALONE`].
    pub(super) fn after(before: Option<&Row>) -> Duration {
        before.map_or(AGAIN, |row| (row.alone * 2).min(ALONE))
    }

    /// A row begun by a short answer that came at `then`, with
    /// nothing read of a floor, after the row `before` it. Only a
    /// row that was itself of a short answer is doubled by this
    /// one: a floor taken from across an ask the group met says
    /// nothing of how often its answers fall short, and the jobs
    /// slice's cache is left alone by its own count for no longer
    /// than its short answers alone would leave it.
    pub(super) fn short(then: Instant, before: Option<&Row>) -> Row {
        Row {
            then,
            alone: Row::after(before.filter(|row| row.short)),
            floor: None,
            short: true,
        }
    }

    /// What a line says at `now` of the cache of the group it calls
    /// `name` being left alone since a short answer, begun «and»,
    /// where it still is.
    pub(super) fn gave_less(&self, name: &str, now: Instant) -> Option<String> {
        let since = now.saturating_duration_since(self.then);
        (since < self.alone).then(|| {
            format!(
                "and {name}'s idle cache gave less {} s ago and is left alone for {} s \
                 from then",
                since.as_secs(),
                self.alone.as_secs()
            )
        })
    }
}
