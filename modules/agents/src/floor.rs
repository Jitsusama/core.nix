//! A floor between makings of the rows for what the fleet does by itself.
//! Every session's step made every row whole, about 2.8 times a second
//! at 60 to 150 ms each with 204 sessions working: a quarter of a core
//! all day, and more with each seat added (perf, 2026-12-07). What the
//! sessions, jobs, talks and the rest of the node's watches say of
//! themselves is now made at most once in [`BETWEEN`], so a row Joel
//! didn't cause can show that much late. An ask of the daemon's own is
//! Joel's: it makes at once as before, and so does everything heard for
//! [`HIS_FOR`] after it, since what his act changes comes back through
//! those same watches. A window, a to-do, a file or an inbox that moved
//! makes at once too, but lifts nothing after it: those are the fleet's
//! as often as his, a session's window retitled or a steer landing in an
//! inbox, and a lift for each would leave the floor seldom down. The
//! launcher opening makes what's owed and lifts nothing after it either:
//! the shell opens it for any program that walks it from outside, an
//! agent's among them, as it does for his chord.
//!
//! The floor runs from when one making began to when the next may, and
//! is told so by the weighing that lets a making run: told apart, as a
//! making ended, a loop that forgot to say so had no floor at all, and
//! no case could see it.

use std::time::{Duration, Instant};

/// The least time from one making to the next that only the fleet asks.
pub const BETWEEN: Duration = Duration::from_secs(1);

/// How long after something of Joel's is heard every move makes at once.
pub const HIS_FOR: Duration = Duration::from_secs(3);

/// Whose doing a thing heard is, as far as the daemon can tell from where
/// it came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The fleet's, said of itself through the node's watches.
    Fleets,
    /// His or the fleet's: the desktop, a file, an inbox.
    Eithers,
    /// His or a program's, looking: the launcher opened, by his chord or
    /// walked from outside.
    Looks,
    /// His: an ask of the daemon's own.
    His,
}

/// How much of the floor what was heard takes away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lift {
    /// None: a making waits for the floor.
    #[default]
    None,
    /// This making alone runs at once.
    Once,
    /// This making runs at once, and each for [`HIS_FOR`] after it.
    His,
}

impl Whose {
    /// What a thing of this doing lifts, `moved` saying whether it
    /// changed anything the rows read.
    #[must_use]
    pub const fn lifts(self, moved: bool) -> Lift {
        match (self, moved) {
            (Self::His, _) => Lift::His,
            (Self::Eithers, true) | (Self::Looks, _) => Lift::Once,
            (Self::Eithers, false) | (Self::Fleets, _) => Lift::None,
        }
    }
}

/// Whether a making is owed, when the last began and until when Joel's
/// last act lifts the floor.
#[derive(Default)]
pub struct Floor {
    owed: bool,
    made: Option<Instant>,
    his_until: Option<Instant>,
}

impl Floor {
    /// Weighs what was heard at `now`, whether it `moved` anything the
    /// rows read and what of the floor it `lift`s, saying whether the
    /// rows are made now, and if so whether ahead of the floor: a move
    /// is owed a making until it's made, at once where the floor is
    /// lifted or once [`BETWEEN`] has passed since the last began. One
    /// that the floor wouldn't have held is not ahead of it, whatever
    /// was lifted, so the count of those ahead says how often the floor
    /// was in the way (makings.rs).
    pub fn makes(&mut self, moved: bool, lift: Lift, now: Instant) -> Option<bool> {
        self.owed |= moved;
        if lift == Lift::His {
            self.his_until = Some(now + HIS_FOR);
        }
        let held = self.wait(now).is_some_and(|wait| !wait.is_zero());
        if !self.owed || (held && lift == Lift::None && !self.lifted(now)) {
            return None;
        }
        self.owed = false;
        self.made = Some(now);
        Some(held)
    }

    /// Whether Joel's last act still lifts the floor at `now`.
    #[must_use]
    pub fn lifted(&self, now: Instant) -> bool {
        self.his_until.is_some_and(|until| now < until)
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
        let first = floor.makes(true, Lift::None, start);
        let soon = floor.makes(true, Lift::None, start + ms(200));
        let waits = floor.wait(start + ms(200));
        let again = floor.makes(true, Lift::None, start + ms(600));
        let nothing_new = floor.makes(false, Lift::None, start + ms(999));
        let due = floor.makes(false, Lift::None, start + ms(1000));
        let idle = (
            floor.makes(false, Lift::None, start + ms(5000)),
            floor.wait(start + ms(5000)),
        );
        assert_eq!(
            (first, soon, waits, again, nothing_new, due, idle),
            (
                Some(false),
                None,
                Some(ms(800)),
                None,
                None,
                Some(false),
                (None, None)
            ),
            "the first at once, a move 200 ms after a making began held and woken for in \
             800 ms, another held, still held a millisecond early, made once the floor is \
             up though nothing more was said, neither ahead of it, and nothing owed after"
        );
    }

    // What Joel does must show at once, and what it changes comes back
    // through the node's watches, the fleet's own road.
    #[test]
    fn what_joel_asks_makes_at_once_and_so_does_the_fleet_for_three_seconds() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, Lift::None, start);
        let his = floor.makes(true, Lift::His, start + ms(100));
        let after = floor.makes(true, Lift::None, start + ms(400));
        // A millisecond short of his three seconds it's lifted still,
        // though a making began ninety-nine before, and at them the
        // floor holds.
        let late = floor.makes(true, Lift::None, start + ms(3000));
        let within = floor.makes(true, Lift::None, start + ms(3099));
        let past = floor.makes(true, Lift::None, start + ms(3110));
        // An ask of his that moved nothing makes what's owed, and none
        // where nothing is.
        let asked = floor.makes(false, Lift::His, start + ms(3200));
        let unmoved = floor.makes(false, Lift::His, start + ms(3300));
        // His ask ten seconds on, the floor long up, is not ahead of it.
        let idle = floor.makes(true, Lift::His, start + ms(13_000));
        assert_eq!(
            (his, after, late, within, past, asked, unmoved, idle),
            (
                Some(true),
                Some(true),
                Some(false),
                Some(true),
                None,
                Some(true),
                None,
                Some(false)
            ),
            "his move at once and ahead of the floor, the fleet's within three seconds of \
             it too, one of those the floor wouldn't have held not ahead of it, to the last \
             millisecond of them, the fleet's held once they're over, his ask making what's \
             owed, his ask with nothing owed making none, and one the floor wasn't in the \
             way of made and not ahead"
        );
    }

    // A session's window retitled, a steer landing in an inbox or
    // spend-watch's pass are the fleet's as often as Joel's: lifting the
    // floor for three seconds at each left it seldom down.
    #[test]
    fn what_may_be_the_fleets_makes_at_once_where_it_moved_and_lifts_nothing_after() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, Lift::None, start);
        let moved = floor.makes(true, Whose::Eithers.lifts(true), start + ms(100));
        let after = floor.makes(true, Lift::None, start + ms(300));
        let unmoved = floor.makes(false, Whose::Eithers.lifts(false), start + ms(400));
        assert_eq!(
            (
                moved,
                after,
                unmoved,
                floor.lifted(start + ms(400)),
                Whose::Fleets.lifts(true),
                Whose::His.lifts(false)
            ),
            (Some(true), None, None, false, Lift::None, Lift::His),
            "a window that moved made at once, the fleet's step after it held, an inbox \
             listed as it was making nothing of what's owed, the floor never lifted, the \
             fleet's own move lifting none and his ask lifting it though it moved nothing"
        );
    }

    // The shell opens the launcher for any program that walks it from
    // outside as for Joel's chord, and tells the daemon the same of
    // both: lifting the floor for three seconds at each let an agent's
    // walk hold it up.
    #[test]
    fn the_launcher_opening_makes_what_is_owed_and_lifts_nothing_after() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, Lift::None, start);
        let owed = floor.makes(true, Lift::None, start + ms(100));
        let opened = floor.makes(false, Whose::Looks.lifts(false), start + ms(200));
        let after = floor.makes(true, Lift::None, start + ms(300));
        let again = floor.makes(false, Whose::Looks.lifts(false), start + ms(400));
        let nothing = floor.makes(false, Whose::Looks.lifts(false), start + ms(500));
        assert_eq!(
            (
                owed,
                opened,
                after,
                again,
                nothing,
                floor.lifted(start + ms(500))
            ),
            (None, Some(true), None, Some(true), None, false),
            "the fleet's move held, made as the launcher opens, the fleet's next held \
             again, made as it opens once more, an opening with nothing owed making none, \
             and the floor never lifted"
        );
    }
}
