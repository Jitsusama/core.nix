//! What making the rows takes of the daemon's one thread, said to the
//! journal each hour it made any, so what it costs on Joel's desktop is
//! read there rather than profiled: the daemon held a quarter of a core
//! for hours before anyone measured it (perf, 2026-12-07).

use std::time::{Duration, Instant};

use crate::served::Tier;

/// How long is counted before it's said.
pub const SAID_EVERY: Duration = Duration::from_secs(3600);

/// The makings since they were last said.
pub struct Makings {
    since: Instant,
    count: u32,
    /// Those after which no record served read otherwise.
    idle: u32,
    /// Those the floor between makings would have held, made ahead of
    /// it (floor.rs).
    ahead: u32,
    /// Those that made every record, and not only what a watch is told
    /// of at once (floor.rs): what the cut of 2026-12-16 keeps few,
    /// read here since the minute's line is silent under its floor.
    whole: u32,
    /// Those that made the rows with what a watch is told of at once,
    /// and no drawer, Recent, Landed or talks: what a row to come is
    /// made by since the cut of 2026-12-17.
    rows: u32,
    took: Duration,
    longest: Duration,
}

impl Makings {
    /// None yet, counted from `now`.
    #[must_use]
    pub fn from(now: Instant) -> Self {
        Self {
            since: now,
            count: 0,
            idle: 0,
            ahead: 0,
            whole: 0,
            rows: 0,
            took: Duration::ZERO,
            longest: Duration::ZERO,
        }
    }

    /// Counts a making that `took` so long, the records served after it
    /// read against those before among it, whether any `moved`,
    /// whether it ran `ahead` of the floor, which would have held it:
    /// for Joel's ask, the launcher opening, or something of his
    /// desktop's, a file's or an inbox's that moved; and how much it
    /// made, its `tier`.
    pub fn made(&mut self, took: Duration, moved: bool, (ahead, tier): (bool, Tier)) {
        self.count += 1;
        self.idle += u32::from(!moved);
        self.ahead += u32::from(ahead);
        self.whole += u32::from(tier == Tier::Whole);
        self.rows += u32::from(tier == Tier::Rows);
        self.took += took;
        self.longest = self.longest.max(took);
    }

    /// What the journal hears at `now`, once [`SAID_EVERY`] has passed
    /// since the last was said and any were made, counting afresh from
    /// then: how many, what share of the thread they took, the longest,
    /// how many moved no record, how many ran ahead of the floor,
    /// which says whether it holds: an hour of the fleet alone is 3,600
    /// makings at most, and each more than that ran ahead; how many
    /// made every record, and how many the rows alone.
    pub fn said(&mut self, now: Instant) -> Option<String> {
        let over = now.saturating_duration_since(self.since);
        if over < SAID_EVERY {
            return None;
        }
        let was = std::mem::replace(self, Self::from(now));
        (was.count > 0).then(|| {
            format!(
                "agents: {} makings of the rows in {} min took {:.1}% of its thread, the longest \
                 {} ms; {} moved no record, {} ran ahead of the floor, {} made every record, \
                 {} the rows alone",
                was.count,
                over.as_secs() / 60,
                100.0 * was.took.as_secs_f64() / over.as_secs_f64(),
                was.longest.as_millis(),
                was.idle,
                was.ahead,
                was.whole,
                was.rows
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hours_makings_are_said_once_it_is_up_and_counted_afresh() {
        let start = Instant::now();
        let mut makings = Makings::from(start);
        let ms = Duration::from_millis;
        makings.made(ms(60), true, (false, Tier::Whole));
        makings.made(ms(150), false, (true, Tier::Light));
        makings.made(ms(90), true, (true, Tier::Whole));
        makings.made(ms(20), true, (false, Tier::Rows));
        let early = makings.said(start + SAID_EVERY / 2);
        let hour = makings.said(start + SAID_EVERY);
        let next = start + SAID_EVERY;
        let none = makings.said(next + SAID_EVERY + SAID_EVERY);
        makings.made(ms(36_000), true, (false, Tier::Light));
        let late = makings.said(next + SAID_EVERY + SAID_EVERY + SAID_EVERY);
        assert_eq!(
            (early, hour, none, late),
            (
                None,
                Some(
                    "agents: 4 makings of the rows in 60 min took 0.0% of its thread, the longest \
                     150 ms; 1 moved no record, 2 ran ahead of the floor, 2 made every record, \
                     1 the rows alone"
                        .to_owned()
                ),
                None,
                Some(
                    "agents: 1 makings of the rows in 60 min took 1.0% of its thread, the longest \
                     36000 ms; 0 moved no record, 0 ran ahead of the floor, 0 made every record, \
                     0 the rows alone"
                        .to_owned()
                ),
            ),
            "before the hour, at it, an hour with none made, the hour after"
        );
    }
}
