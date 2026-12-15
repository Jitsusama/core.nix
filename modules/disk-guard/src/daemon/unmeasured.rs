//! A disk a step can't measure: held as it was last measured, said in
//! the journal for as long as it lasts, and in the status.

use super::Watched;
use super::outage::{Outage, Told, lasted};
use crate::WARNING_LEVEL;
use crate::band::{Band, Space};
use crate::clock::Tick;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

/// A measure the guard made of a disk, a step's, a beat's or a
/// pass's: its place among all the guard has made, and when by the
/// wall. A status row keeps the one that read its room, and an
/// outage its first and its last that failed, and a step's word is
/// weighed against the beats' by their places and not by clocks: a
/// step's clock is its tick's and a beat's the wall's, and a pass
/// measures hours after its step's tick. Only an outage's moments
/// are said by their wall, as when it began; a read's is kept for
/// its place alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    pub turn: u64,
    pub wall: f64,
}

/// How many measures this process has made, for the next one's place.
static MEASURES: AtomicU64 = AtomicU64::new(0);

impl Moment {
    /// The moment of a measure that just ended, at `wall`: after
    /// every one numbered before it, on whichever thread. A measure
    /// is numbered by its caller once it returns, under no lock the
    /// threads share, so two that end within an instant of each
    /// other may be numbered either way round; the wrong word then
    /// stands until the next measure, a step or a beat on.
    pub(super) fn now(wall: f64) -> Moment {
        let turn = MEASURES.fetch_add(1, Ordering::SeqCst) + 1;
        Moment { turn, wall }
    }

    /// Whether it came after `other`.
    pub(super) fn after(self, other: Moment) -> bool {
        self.turn > other.turn
    }
}

/// A disk as unmeasured, as the status file says it while no measure
/// of it reads, a step's or a beat's: since when, in wall seconds, and
/// why its last measure failed. Its room and its band are as last
/// measured before then, or as a pass asked for since left them.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Unmeasured {
    pub since: f64,
    pub why: String,
    /// What a beat that couldn't measure it set aside of how it
    /// filled, for the beat that measures it again to say. No step
    /// sets any aside: each works its own out afresh.
    #[serde(skip)]
    pub aside: Option<Aside>,
    /// Its first measure that failed and its last, which a read
    /// since either outlives.
    #[serde(skip)]
    pub began: Moment,
    #[serde(skip)]
    pub last: Moment,
}

impl Unmeasured {
    /// It with the moments `was` holds, where that is an outage too:
    /// which measures found one moves at every step and every beat
    /// that fails, and is never news.
    pub(super) fn found_as(self, was: Option<&Unmeasured>) -> Unmeasured {
        let (began, last) = was.map_or((self.began, self.last), |was| (was.began, was.last));
        Unmeasured {
            began,
            last,
            ..self
        }
    }
}

/// How a disk filled, as its status row said before a beat couldn't
/// measure it: its fill an hour, and when its next band starts, when
/// it is full and when it reaches Nix's floor, each in wall seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Aside {
    pub(super) fill_per_hour: Option<f64>,
    pub(super) next_at: Option<f64>,
    pub(super) full_at: Option<f64>,
    pub(super) floor_at: Option<f64>,
}

/// The measure of a disk as one that fails.
#[derive(Default)]
pub(super) struct Failing {
    /// What the journal is told of it for as long as it fails. A read
    /// between two failures ends none of that, or its line was said
    /// at every other step.
    outage: Outage,
    /// What the status says of it: when the first measure failed
    /// after the last that read, by the wall's clock, and why the
    /// last one did. A read between two failures does end this, as
    /// the room is then new.
    said: Option<Unmeasured>,
}

impl Watched {
    /// Takes what a step's measure of it at `tick` `found`, and gives
    /// its room where the measure read.
    pub(super) fn measured(&mut self, tick: &Tick, found: io::Result<Space>) -> Option<Space> {
        match found {
            Ok(space) => {
                self.measures(tick);
                Some(space)
            }
            Err(error) => {
                self.wont_measure(tick, &error);
                None
            }
        }
    }

    /// Takes a step's measure of it that failed at `tick` with `error`.
    /// It has no room to judge by; what the status last said of it is
    /// kept as left, the newest thing known, through every step that
    /// fails, and its band is the step's too: held as the last step
    /// to measure found it, a disk its pass then cleared was short
    /// of room to everything but the thaw for as long as the outage
    /// ran. Said as it begins and a day on, and not at every step,
    /// which come five seconds apart.
    fn wont_measure(&mut self, tick: &Tick, error: &io::Error) {
        (self.left, self.space) = (self.as_left().or(self.left), None);
        if let Some((_, band)) = self.left {
            self.band = band;
        }
        let (why, last) = (error.to_string(), Moment::now(tick.wall));
        let said = self.unmeasured.said.take();
        let (since, began) = said.map_or((tick.wall, last), |said| (said.since, said.began));
        self.unmeasured.said = Some(Unmeasured {
            since,
            why: why.clone(),
            aside: None,
            began,
            last,
        });
        let path = self.path.display();
        // A pass's last measure is a measure too; a disk nothing has
        // measured, as a guard just started finds one, is held as
        // nothing, and the status says none of it.
        let held = match self.left {
            Some(_) => "it is held as last measured",
            None => "nothing has measured it yet, so the status holds none of it",
        };
        match self.unmeasured.outage.failed(tick, &why) {
            None => {}
            Some(Told::Begins) => {
                say!("{WARNING_LEVEL}disk-guard: measuring {path}: {error}; {held}");
            }
            Some(Told::Lasts { since, failed }) => say!(
                "{WARNING_LEVEL}disk-guard: measuring {path}: {error}; {held}, {failed} steps \
                 unmeasured since {}",
                crate::clock::stamp(since)
            ),
        }
    }

    /// Takes a step's measure of it that read at `tick`, and says so
    /// once it has read on for a minute after one that failed.
    fn measures(&mut self, tick: &Tick) {
        self.read = Moment::now(tick.wall);
        self.unmeasured.said = None;
        if let Some(over) = self.unmeasured.outage.read(tick) {
            say!(
                "disk-guard: {} measures again: {}",
                self.path.display(),
                lasted(&over, "step")
            );
        }
    }

    /// What its going says of a measure of it that failed, where
    /// nothing has said that over: the last said of it was that it is
    /// held, and its row is gone. Unmeasured still only where the last
    /// measure failed: one that read since left its room new, though
    /// not yet for the minute that ends the telling.
    pub(super) fn went_unmeasured(&mut self) -> Option<String> {
        let over = self.unmeasured.outage.ends()?;
        let how = match self.unmeasured.said {
            Some(_) => "unmeasured still",
            None => "measuring it",
        };
        Some(format!("{how}, {}", lasted(&over, "step")))
    }

    /// The room and the band the status says it has, and that no step
    /// can measure it where the last couldn't: they are then as last
    /// measured. None where nothing ever measured it, which leaves no
    /// room to say.
    pub(super) fn told_by(&self) -> Option<((Space, Band), Option<Unmeasured>)> {
        if let Some(told) = self.as_left() {
            return Some((told, None));
        }
        Some((self.left?, Some(self.unmeasured.said.clone()?)))
    }
}
