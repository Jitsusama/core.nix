//! A disk a step can't measure: held as it was last measured, said in
//! the journal for as long as it lasts, and in the status.

use super::Watched;
use super::outage::{Outage, Told, lasted};
use crate::WARNING_LEVEL;
use crate::band::{Band, Space};
use crate::clock::Tick;
use std::io;

/// A disk as unmeasured, as the status file says it while no step can
/// measure it: since when, in wall seconds, which is how old its room
/// and its band are, and why the measure failed as the journal last
/// said.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Unmeasured {
    pub since: f64,
    pub why: String,
}

/// The measure of a disk as one that fails.
#[derive(Default)]
pub(super) struct Failing {
    /// What the journal is told of it for as long as it fails. A read
    /// between two failures ends none of that, or its line was said
    /// at every other step.
    outage: Outage,
    /// When the first measure failed after the last that read, by the
    /// wall's clock: the room the status says is that old. A read
    /// between two failures does end this, as the room is then new.
    since: Option<f64>,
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
    /// The step's band stands and it has no room to judge by; what the
    /// status last said of it is kept as left, the newest thing known,
    /// through every step that fails. Said as it begins and a day on,
    /// and not at every step, which come five seconds apart.
    fn wont_measure(&mut self, tick: &Tick, error: &io::Error) {
        (self.left, self.space) = (self.as_left().or(self.left), None);
        self.unmeasured.since.get_or_insert(tick.wall);
        let path = self.path.display();
        // A pass's last measure is a measure too; a disk nothing has
        // measured, as a guard just started finds one, is held as
        // nothing, and the status says none of it.
        let held = match self.left {
            Some(_) => "it is held as last measured",
            None => "nothing has measured it yet, so the status holds none of it",
        };
        match self.unmeasured.outage.failed(tick, &error.to_string()) {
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
        self.unmeasured.since = None;
        if let Some(over) = self.unmeasured.outage.read(tick) {
            say!(
                "disk-guard: {} measures again: {}",
                self.path.display(),
                lasted(&over, "step")
            );
        }
    }

    /// The room and the band the status says it has, and that no step
    /// can measure it where the last couldn't: they are then as last
    /// measured. None where nothing ever measured it, which leaves no
    /// room to say.
    pub(super) fn told_by(&self) -> Option<((Space, Band), Option<Unmeasured>)> {
        if let Some(told) = self.as_left() {
            return Some((told, None));
        }
        let since = self.unmeasured.since?;
        let why = self.unmeasured.outage.unread()?.1.to_owned();
        Some((self.left?, Some(Unmeasured { since, why })))
    }
}
