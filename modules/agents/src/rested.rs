//! The rest between makings of what is watched at a pace alone.
//!
//! The shell watches one record of the mycelium's places whatever it
//! shows: Home's row for the whole (`summary:mycelium`). While the
//! launcher is shut its watch says a pace (`every`, ten seconds), and
//! daemon-serve tells it what moved no oftener. The loop still made
//! the record at every making of the rows, as often as once a second
//! while cells work, and each making reads every cell and every part
//! of the whole: a quarter of what the daemon took of a processor at
//! rest on the laptop (`Places::serve`, 24.9% of 16.2% of a core,
//! profiled 2026-12-16), for a record nobody was told.
//!
//! So a making rests where every record watched is watched at a pace
//! and the last making was less than the shortest of their paces ago. A place on screen, a record watched by
//! its key or by a watch told at once, as Home's is while the launcher
//! is open, has no pace, so nothing he looks at rests; and a watch
//! beginning or ending and an ask of his own are made for at once
//! (watching.rs). What rested is owed: the loop is told how long until
//! it is due and makes it then, though nothing more is heard.

use std::time::{Duration, Instant};

use crate::ready::Watched;

/// How far apart `watched` is made at the most: the shortest pace
/// any of its keys is told at. None where a place is watched, a key
/// says no `pace`, or nothing is watched at all.
fn apart(watched: &Watched, pace: impl Fn(&str) -> Option<Duration>) -> Option<Duration> {
    if !watched.places.is_empty() {
        return None;
    }
    let paces: Option<Vec<Duration>> = watched.keys.iter().map(|key| pace(key)).collect();
    paces?.into_iter().min()
}

/// When what is watched was last made, and the pace a making that
/// rested since is owed at. Which records were made is not kept: one
/// more is watched only as a watch begins, which is made for at once.
#[derive(Debug, Default)]
pub struct Rested {
    at: Option<Instant>,
    owed: Option<Duration>,
}

impl Rested {
    /// Whether a making of `watched` at `now` rests, which is then
    /// owed: no place is watched, each key is told at a `pace`, and
    /// the last making was less than the shortest of those paces ago.
    pub fn rests(
        &mut self,
        watched: &Watched,
        pace: impl Fn(&str) -> Option<Duration>,
        now: Instant,
    ) -> bool {
        let Some(apart) = apart(watched, pace) else {
            return false;
        };
        let lately = |at: Instant| now.saturating_duration_since(at) < apart;
        let rests = self.at.is_some_and(lately);
        if rests {
            self.owed = Some(apart);
        }
        rests
    }

    /// How long from `now` until a making that rested is due, and none
    /// where none did.
    #[must_use]
    pub fn due(&self, now: Instant) -> Option<Duration> {
        let (at, apart) = (self.at?, self.owed?);
        Some(apart.saturating_sub(now.saturating_duration_since(at)))
    }

    /// What is watched was made at `now`, so nothing is owed.
    pub fn made(&mut self, now: Instant) {
        self.at = Some(now);
        self.owed = None;
    }
}
