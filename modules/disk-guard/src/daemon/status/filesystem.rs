//! One disk as the status file says it: its band, its room, when it
//! fills, and the sentence a reader shows. Apart from the status, which
//! is near 800 lines.

use super::super::held_off;
use super::super::unmeasured::{Aside, Unmeasured};
use crate::band::{Band, Space, Thresholds};
use crate::decide::Fill;
use crate::state::paths::shown;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FilesystemStatus {
    #[serde(serialize_with = "shown")]
    pub path: PathBuf,
    pub band: Band,
    pub free: u64,
    /// Its size, as `size`; kept for readers of the first version.
    pub total: u64,
    pub size: u64,
    pub used: u64,
    /// Seconds until the next band at the fill's trend, if it's filling.
    pub forecast: Option<f64>,
    /// Bytes an hour it's filling at over the last two hours or so,
    /// negative when space is coming back; none until the guard has
    /// watched it ten minutes.
    pub fill_per_hour: Option<f64>,
    /// When it's full at the fill's trend, in wall seconds, if it's
    /// filling, both over the trend and now. None while it's above
    /// `nix_floor`, since Nix collects there before it fills.
    pub full_at: Option<f64>,
    /// The free space Nix keeps here by collecting its own garbage, its
    /// `min-free`, when Nix's store is on this filesystem and Nix does.
    pub nix_floor: Option<u64>,
    /// When it reaches `nix_floor` at the fill's trend, in wall seconds,
    /// if it's above it and filling.
    pub floor_at: Option<f64>,
    pub says: String,
    /// Whether the last pass here, in this band or a worse one, found
    /// nothing more it may clear.
    pub exhausted: bool,
    /// Whether a writers' hold keeps passes off this disk, as it does
    /// above nearly full, so it isn't told as clearing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub waiting: bool,
    /// Whether a writers' hold stands over this disk with no clear Joel
    /// asked for at work on it, from which each measure works out `waiting`
    /// again, since a heartbeat's measure can move the band either way.
    #[serde(skip)]
    pub held: bool,
    /// Since when no measure of it reads, a step's or a beat's, and
    /// why, where the last couldn't: its band and its room are then
    /// as last measured. A disk the status dropped while it wouldn't
    /// measure read as healthy to whatever told of it, and a notice
    /// of a full disk was taken back by a failing device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unmeasured: Option<Unmeasured>,
}

impl FilesystemStatus {
    /// Takes a fresh measure, during a pass long enough that its start's
    /// would mislead: its band is worked out as the guard's watch works it
    /// out, from the band it showed. A forecast made for another band no
    /// longer holds, so it goes; when it fills is kept, from the fill the
    /// pass began with.
    pub fn measured(
        &mut self,
        space: &Space,
        bands: &crate::config::Bands,
        now: f64,
        home: Option<&Path>,
    ) {
        let band = Thresholds::new(bands, space.total).band(space, self.band);
        // A measure that read is one, whichever step or beat couldn't,
        // and what a beat set aside of its fill is said again: left
        // out, one failed beat took a filling disk's forecasts for
        // the rest of a pass. Not of a disk of another size, which is
        // another disk answering there, nor after longer than the
        // fill is taken over, of which it then says nothing.
        let (size, said) = (self.total, self.unmeasured.take());
        let holds = |said: &Unmeasured| space.total == size && now - said.since <= Fill::TREND;
        if let Some(aside) = said.filter(holds).and_then(|said| said.aside) {
            self.forecast = aside.next_at.map(|at| at - now).filter(|left| *left > 0.0);
            self.fill_per_hour = aside.fill_per_hour;
            (self.full_at, self.floor_at) = (aside.full_at, aside.floor_at);
        }
        if band != self.band {
            self.forecast = None;
        }
        // A worse band takes more than the pass that found nothing left, and
        // its own pass hasn't run yet.
        if band > self.band {
            self.exhausted = false;
        }
        self.waiting = held_off(self.held, band);
        self.band = band;
        self.free = space.free;
        self.total = space.total;
        self.size = space.total;
        self.used = space.total.saturating_sub(space.free);
        // A forecast outlived by a long pass goes, rather than being told as
        // "full in 0 s" by every reader of the status, the bar's included.
        if self.full_at.is_some_and(|at| at <= now) {
            self.full_at = None;
        }
        // So does a time to Nix's floor, which the broker passes on as a
        // moment still to come.
        if self.floor_at.is_some_and(|at| at <= now) {
            self.floor_at = None;
        }
        self.says = crate::words::filesystem(&self.told(now), home);
    }

    /// Takes a beat's measure that failed with `error` at `now`: it is
    /// said as unmeasured since then, or since the measure before it
    /// that failed, with why this one did, as a step says it. Left as
    /// it stood, its room read as measured at every beat of a pass
    /// that runs for hours.
    pub fn unread(&mut self, error: &std::io::Error, now: f64, home: Option<&Path>) {
        let (since, aside) = match self.unmeasured.take() {
            Some(said) => (said.since, said.aside),
            None => (now, Some(self.ahead_at(now))),
        };
        let why = error.to_string();
        self.last_seen(Unmeasured { since, why, aside });
        self.says = crate::words::filesystem(&self.told(now), home);
    }

    /// How it fills as it says at `now`, to set aside.
    fn ahead_at(&self, now: f64) -> Aside {
        Aside {
            fill_per_hour: self.fill_per_hour,
            next_at: self.forecast.map(|left| now + left),
            full_at: self.full_at,
            floor_at: self.floor_at,
        }
    }

    /// Takes what the beats since the last step's write left of it in
    /// `beaten`, for a step that measured at `stepped` to write, and
    /// answers whether the two differ on whether it can be measured,
    /// which is news. A beat's failure after the step began is kept,
    /// with the room the beats last measured: a step writes as its
    /// pass ends, hours after it measured, and said the disk measured
    /// that no beat could. An outage both found is as old as the
    /// first to find it, or a step failing after a beat dated it anew
    /// beside a room older than that. A step's own failure stands as
    /// the step holds it, whatever a beat read since: neither row
    /// says when its room was read, only when the step began.
    pub(in crate::daemon) fn heeds(
        &mut self,
        beaten: &FilesystemStatus,
        stepped: f64,
        home: Option<&Path>,
    ) -> bool {
        match (&mut self.unmeasured, &beaten.unmeasured) {
            (Some(mine), Some(beat)) => {
                mine.since = mine.since.min(beat.since);
                mine.aside.clone_from(&beat.aside);
            }
            (None, Some(beat)) if beat.since > stepped => {
                (self.band, self.free) = (beaten.band, beaten.free);
                (self.total, self.size, self.used) = (beaten.total, beaten.size, beaten.used);
                self.last_seen(beat.clone());
                self.waiting = held_off(self.held, self.band);
                self.says = crate::words::filesystem(&self.told(stepped), home);
            }
            _ => {}
        }
        self.unmeasured.is_some() != beaten.unmeasured.is_some()
    }

    /// Says it as `unmeasured`, held as it was last measured. What it
    /// was forecast to goes: nothing says it fills as it did.
    pub(in crate::daemon) fn last_seen(&mut self, unmeasured: Unmeasured) {
        self.unmeasured = Some(unmeasured);
        (self.forecast, self.fill_per_hour) = (None, None);
        (self.full_at, self.floor_at) = (None, None);
    }

    /// The room it's told from at `now`: until Nix's floor while it's
    /// above it with a time to reach it, and until full while it's at or
    /// under it with a time to fill. A fresh measure that crossed the floor
    /// either way since the status was worked out has neither time, so
    /// neither is told: one at or under the floor has reached it, and one
    /// back above it doesn't fill while Nix collects. Its own sentence and
    /// the machine's both come from here, so they never disagree.
    pub fn told(&self, now: f64) -> crate::words::Room<'_> {
        let above = self.nix_floor.is_some_and(|floor| self.free > floor);
        match (self.floor_at, self.full_at) {
            (Some(at), _) if above => self.ahead(Some(at - now), true),
            (None, Some(at)) if !above => self.ahead(Some(at - now), false),
            _ => self.ahead(None, false),
        }
    }

    /// Its room, with `next` seconds until it's full, or until it reaches
    /// Nix's floor when `to_floor`.
    pub(in crate::daemon) fn ahead(
        &self,
        next: Option<f64>,
        to_floor: bool,
    ) -> crate::words::Room<'_> {
        crate::words::Room {
            path: &self.path,
            band: self.band,
            free: self.free,
            size: self.size,
            full_in: next,
            nix_floor: self.nix_floor.filter(|_| to_floor),
            cleared_all: self.exhausted,
            waiting: self.waiting,
            unmeasured: self.unmeasured.is_some(),
        }
    }
}
