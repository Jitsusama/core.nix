//! A disk a step can't measure: held as it was last measured, said in
//! the journal for as long as it lasts, and in the status.

use super::Watched;
use super::outage::{Told, lasted};
use crate::WARNING_LEVEL;
use crate::band::Space;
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
    /// Takes a step's measure of it that failed at `tick` with `error`.
    /// Its band stands, the newest thing known of it, and its room is
    /// kept for the status; said as it begins and a day on, and not at
    /// every step, which come five seconds apart.
    pub(super) fn wont_measure(&mut self, tick: &Tick, error: &io::Error) {
        if let Some(space) = self.space.take() {
            self.seen = Some(space);
        }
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
    pub(super) fn measures(&mut self, tick: &Tick) {
        if let Some(over) = self.unmeasured.read(tick) {
            say!(
                "disk-guard: {} measures again: {}",
                self.path.display(),
                lasted(&over, "step")
            );
        }
    }

    /// The room the status says it has, and that no step can measure
    /// it where the last couldn't: its room is then as a step last
    /// measured it. None where no step ever measured it, which leaves
    /// no room to say.
    pub(super) fn told_by(&self) -> Option<(Space, Option<Unmeasured>)> {
        if let Some(space) = self.space {
            return Some((space, None));
        }
        let (since, why) = self.unmeasured.unread()?;
        let unmeasured = Unmeasured {
            since,
            why: why.to_owned(),
        };
        Some((self.seen?, Some(unmeasured)))
    }
}
