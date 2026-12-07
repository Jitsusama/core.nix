//! A floor between makings of the rows for what the fleet does by itself.
//! Every session's step made every row whole, about 2.8 times a second
//! at 60 to 150 ms each with 204 sessions working: a quarter of a core
//! all day, and more with each seat added (perf, 2026-12-07). What the
//! sessions, jobs, talks and the rest of the node's watches say of
//! themselves is now made at most once in [`BETWEEN`], so a row Joel
//! didn't cause can show that much late. What he does, a window moved, a
//! to-do, an ask of the daemon's own, makes at once as before, and so
//! does everything heard for [`HIS_FOR`] after it, since what his act
//! changes comes back through those same watches.

use std::time::{Duration, Instant};

/// The least time from one making to the next that only the fleet asks.
pub const BETWEEN: Duration = Duration::from_secs(1);

/// How long after something of Joel's is heard every move makes at once.
pub const HIS_FOR: Duration = Duration::from_secs(3);

/// Whether a making is owed, when the last ended and until when Joel's
/// last act lifts the floor.
#[derive(Default)]
pub struct Floor {
    owed: bool,
    made: Option<Instant>,
    his_until: Option<Instant>,
}

impl Floor {
    /// Weighs what was heard at `now`, whether it `moved` anything the
    /// rows read and whether any of it was `his`, saying whether the rows
    /// are made now: a move is owed a making until it's made, at once
    /// while Joel's act lifts the floor or once [`BETWEEN`] has passed
    /// since the last.
    pub fn makes(&mut self, moved: bool, his: bool, now: Instant) -> bool {
        self.owed |= moved;
        if his {
            self.his_until = Some(now + HIS_FOR);
        }
        let lifted = self.his_until.is_some_and(|until| now < until);
        let made = self.owed && (lifted || self.wait(now) == Some(Duration::ZERO));
        self.owed &= !made;
        made
    }

    /// A making ended at `now`.
    pub fn made(&mut self, now: Instant) {
        self.made = Some(now);
    }

    /// How long from `now` until a making owed may run, for the loop to
    /// be woken then though nothing more is said; none while none is owed.
    #[must_use]
    pub fn wait(&self, now: Instant) -> Option<Duration> {
        self.owed.then(|| {
            self.made.map_or(Duration::ZERO, |made| {
                (made + BETWEEN).saturating_duration_since(now)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    // With 204 sessions working each step made every row at once, one
    // making on the heels of the last.
    #[test]
    fn the_fleets_moves_are_made_once_in_the_floor_and_none_is_lost() {
        let start = Instant::now();
        let mut floor = Floor::default();
        let first = floor.makes(true, false, start);
        floor.made(start + ms(90));
        let soon = floor.makes(true, false, start + ms(200));
        let waits = floor.wait(start + ms(200));
        let again = floor.makes(true, false, start + ms(600));
        let nothing_new = floor.makes(false, false, start + ms(1089));
        let due = floor.makes(false, false, start + ms(1090));
        floor.made(start + ms(1180));
        let idle = (
            floor.makes(false, false, start + ms(5000)),
            floor.wait(start + ms(5000)),
        );
        assert_eq!(
            (first, soon, waits, again, nothing_new, due, idle),
            (
                true,
                false,
                Some(ms(890)),
                false,
                false,
                true,
                (false, None)
            ),
            "the first at once, a move 110 ms after a making held and woken for at 890 ms, \
             another held, still held a millisecond early, made once the floor is up though \
             nothing more was said, and nothing owed after"
        );
    }

    // What Joel does must show at once, and what it changes comes back
    // through the node's watches, the fleet's own road.
    #[test]
    fn what_joel_does_makes_at_once_and_so_does_the_fleet_just_after() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, false, start);
        floor.made(start + ms(90));
        let his = floor.makes(true, true, start + ms(100));
        floor.made(start + ms(190));
        let after = floor.makes(true, false, start + ms(400));
        floor.made(start + ms(490));
        // Past his three seconds the floor holds again, and an ask of his
        // that moved nothing lifts it for what's owed.
        let past = floor.makes(true, false, start + ms(3150));
        floor.made(start + ms(3190));
        let owed = floor.makes(true, false, start + ms(3200));
        let asked = floor.makes(false, true, start + ms(3300));
        floor.made(start + ms(3390));
        let unmoved = floor.makes(false, true, start + ms(3400));
        let later = floor.makes(true, false, start + ms(3400) + HIS_FOR);
        assert_eq!(
            (his, after, past, owed, asked, unmoved, later),
            (true, true, true, false, true, false, true),
            "his move at once, the fleet's within three seconds of it too, the fleet's past \
             them made as the floor is up, its next held, his ask making what's owed, his \
             ask with nothing owed making none, the fleet's a floor on made"
        );
    }
}
