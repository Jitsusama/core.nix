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
//! inbox, and a lift for each would leave the floor seldom down.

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
            (Self::Eithers, true) => Lift::Once,
            (Self::Eithers, false) | (Self::Fleets, _) => Lift::None,
        }
    }
}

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
    /// rows read and what of the floor it `lift`s, saying whether the
    /// rows are made now: a move is owed a making until it's made, at
    /// once where the floor is lifted or once [`BETWEEN`] has passed
    /// since the last.
    pub fn makes(&mut self, moved: bool, lift: Lift, now: Instant) -> bool {
        self.owed |= moved;
        if lift == Lift::His {
            self.his_until = Some(now + HIS_FOR);
        }
        let ahead = lift != Lift::None || self.lifted(now);
        let made = self.owed && (ahead || self.wait(now) == Some(Duration::ZERO));
        self.owed &= !made;
        made
    }

    /// Whether Joel's last act still lifts the floor at `now`.
    #[must_use]
    pub fn lifted(&self, now: Instant) -> bool {
        self.his_until.is_some_and(|until| now < until)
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
        let first = floor.makes(true, Lift::None, start);
        floor.made(start + ms(90));
        let soon = floor.makes(true, Lift::None, start + ms(200));
        let waits = floor.wait(start + ms(200));
        let again = floor.makes(true, Lift::None, start + ms(600));
        let nothing_new = floor.makes(false, Lift::None, start + ms(1089));
        let due = floor.makes(false, Lift::None, start + ms(1090));
        floor.made(start + ms(1180));
        let idle = (
            floor.makes(false, Lift::None, start + ms(5000)),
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
    fn what_joel_asks_makes_at_once_and_so_does_the_fleet_for_three_seconds() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, Lift::None, start);
        floor.made(start + ms(90));
        let his = floor.makes(true, Lift::His, start + ms(100));
        floor.made(start + ms(190));
        let after = floor.makes(true, Lift::None, start + ms(400));
        floor.made(start + ms(490));
        // A millisecond short of his three seconds it's lifted still,
        // though a making ended nine before, and at them the floor holds.
        floor.makes(true, Lift::None, start + ms(3000));
        floor.made(start + ms(3090));
        let within = floor.makes(true, Lift::None, start + ms(3099));
        floor.made(start + ms(3100));
        let past = floor.makes(true, Lift::None, start + ms(3110));
        // An ask of his that moved nothing makes what's owed, and none
        // where nothing is.
        let asked = floor.makes(false, Lift::His, start + ms(3200));
        floor.made(start + ms(3290));
        let unmoved = floor.makes(false, Lift::His, start + ms(3300));
        assert_eq!(
            (his, after, within, past, asked, unmoved),
            (true, true, true, false, true, false),
            "his move at once, the fleet's within three seconds of it too, to the last \
             millisecond of them, the fleet's held once they're over, his ask making what's \
             owed, his ask with nothing owed making none"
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
        floor.made(start + ms(90));
        let moved = floor.makes(true, Whose::Eithers.lifts(true), start + ms(100));
        floor.made(start + ms(190));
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
            (true, false, false, false, Lift::None, Lift::His),
            "a window that moved made at once, the fleet's step after it held, an inbox \
             listed as it was making nothing of what's owed, the floor never lifted, the \
             fleet's own move lifting none and his ask lifting it though it moved nothing"
        );
    }
}
