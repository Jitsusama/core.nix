//! A disk a step can't measure: held as it was last measured, said in
//! the journal for as long as it lasts, and in the status.

use super::Watched;
use super::outage::{Told, lasted};
use crate::WARNING_LEVEL;
use crate::band::{Band, Space};
use crate::clock::Tick;
use std::io;

/// A disk as unmeasured, as the status file says it while no step can
/// measure it: since when, in wall seconds, and why the measure failed
/// as the journal last said.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Unmeasured {
    pub since: f64,
    pub why: String,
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
        let path = self.path.display();
        let held = "it is held in the band it was last measured in";
        match self.unmeasured.failed(tick, &error.to_string()) {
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
        if let Some(over) = self.unmeasured.read(tick) {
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
        let (since, why) = self.unmeasured.unread()?;
        let why = why.to_owned();
        Some((self.left?, Some(Unmeasured { since, why })))
    }
}
