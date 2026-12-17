//! One disk as the status file says it: its band, its room, when it
//! fills, and the sentence a reader shows. Apart from the status, which
//! is near 800 lines.

use super::super::held_off;
use super::super::unmeasured::{Aside, Moment, Unmeasured};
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
    /// The measure that read its room, a step's, a pass's last or a
    /// beat's: a step's write and the beats' are weighed by it.
    #[serde(skip)]
    pub read: Moment,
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
        at: Moment,
        home: Option<&Path>,
    ) {
        let now = at.wall;
        let band = Thresholds::new(bands, space.total).band(space, self.band);
        // A measure that read is one, whichever step or beat couldn't,
        // and what a beat set aside of its fill is said again: left
        // out, one failed beat took a filling disk's forecasts for
        // the rest of a pass. Not of a disk of another size, which is
        // another disk answering there, nor of one unmeasured for
        // longer than the fill is taken over, of which it then says
        // nothing: counted from the first failure of whoever set it
        // aside, as a row that never failed says its fill through a
        // pass of any length. Counted from a step's last read, one
        // step that failed after a long pass took the next one's.
        let (size, said) = (self.total, self.unmeasured.take());
        let holds = |aside: &Aside| space.total == size && now - aside.made <= Fill::TREND;
        if let Some(aside) = said.and_then(|said| said.aside).filter(holds) {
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
        self.read = at;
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

    /// Takes a beat's measure that failed with `error` at `last`: it is
    /// said as unmeasured since then, or since the measure before it
    /// that failed, with why this one did, as a step says it. Left as
    /// it stood, its room read as measured at every beat of a pass
    /// that runs for hours.
    pub fn unread(&mut self, error: &std::io::Error, last: Moment, home: Option<&Path>) {
        let (why, now) = (error.to_string(), last.wall);
        let (since, began, aside) = match self.unmeasured.take() {
            Some(said) => (said.since, said.began, said.aside),
            None => (now, last, Some(self.ahead_at(now))),
        };
        self.last_seen(Unmeasured {
            since,
            why,
            aside,
            began,
            last,
        });
        self.says = crate::words::filesystem(&self.told(now), home);
    }

    /// How it fills as it says at `now`, to set aside.
    pub(super) fn ahead_at(&self, now: f64) -> Aside {
        Aside {
            fill_per_hour: self.fill_per_hour,
            next_at: self.forecast.map(|left| now + left),
            full_at: self.full_at,
            floor_at: self.floor_at,
            made: now,
        }
    }

    /// Says it unmeasured by a step, held as it was last measured,
    /// with how it fills set aside as of `read`, the measure that
    /// read its room. The two hours that is said again for run from
    /// the first of the step's measures to fail, as a beat's do:
    /// run from the read, one step that failed after a pass of two
    /// hours left the disk no fill through the pass after it.
    pub(in crate::daemon) fn held_by_step(&mut self, read: f64, mut unmeasured: Unmeasured) {
        let made = unmeasured.since;
        unmeasured.aside = Some(Aside {
            made,
            ..self.ahead_at(read)
        });
        self.last_seen(unmeasured);
    }

    /// Takes what the beats since the last step's write left of it in
    /// `beaten`, for a step to write at `now`, and answers whether
    /// the two differ on whether it can be measured, which is news.
    /// The newer word stands, each way, by the place of the measure
    /// that read each row's room and of the ones that failed. A
    /// beat's failure after this one's room was read is kept: a step
    /// writes as its pass ends, hours after it measured, and said the
    /// disk measured that no beat could; a measure of the pass's own
    /// that read after that failure stands as measured. A step's
    /// failure gives way to a beat that read after it. An outage
    /// begins at the first failure after the last measure that read,
    /// whoever made either: one both found with no read between is
    /// as old as the first to find it, and one the other read in the
    /// midst of begins at the failure after that read, the last
    /// where no earlier one is known. The room is the one read last,
    /// whoever read it.
    pub(in crate::daemon) fn heeds(
        &mut self,
        beaten: &FilesystemStatus,
        now: f64,
        home: Option<&Path>,
    ) -> bool {
        let newer = beaten.read.after(self.read);
        match (self.unmeasured.take(), &beaten.unmeasured) {
            (None, Some(beat)) if beat.last.after(self.read) => {
                let mut beat = beat.clone();
                if newer {
                    self.takes_room(beaten);
                } else if self.read.after(beat.began) {
                    // This one's read ended the outage the beats found
                    // first, and of the next they hold the last failure.
                    // Its forecast is counted from its own read, and
                    // the two hours it is said again for from that
                    // failure.
                    let made = beat.last.wall;
                    (beat.since, beat.began) = (made, beat.last);
                    beat.aside = Some(Aside {
                        made,
                        ..self.ahead_at(self.read.wall)
                    });
                }
                self.last_seen(beat);
            }
            (Some(mine), None) if beaten.read.after(mine.last) => {
                // Its own failure took how it fills, which the beat
                // that read since still says.
                if newer {
                    self.takes_room(beaten);
                }
                self.fills_as(beaten);
            }
            (Some(mut mine), beat) => {
                if newer {
                    // What this step set aside is of the room it
                    // read: nothing of a disk of another size, and
                    // its next band nothing of a row a beat has
                    // since read into another.
                    let (same, stays) = (beaten.total == self.total, beaten.band == self.band);
                    mine.aside = mine.aside.take().filter(|_| same);
                    if let Some(aside) = mine.aside.as_mut().filter(|_| !stays) {
                        aside.next_at = None;
                    }
                    self.takes_room(beaten);
                }
                // A read between two failures ends the first's outage.
                let read_since = beaten.read.after(mine.began);
                match beat {
                    Some(beat) => {
                        // After that read the first failure is the
                        // beats' first, or this row's last where it
                        // came between the two.
                        let own = mine.last.after(beaten.read) && beat.began.after(mine.last);
                        if read_since && own {
                            (mine.since, mine.began) = (mine.last.wall, mine.last);
                        } else if read_since || mine.began.after(beat.began) {
                            (mine.since, mine.began) = (beat.since, beat.began);
                        }
                        mine.aside.clone_from(&beat.aside);
                        if beat.last.after(mine.last) {
                            mine.why.clone_from(&beat.why);
                            mine.last = beat.last;
                        }
                    }
                    None if read_since => {
                        // The two hours its fill is said again for
                        // run from the same failure: left at the
                        // first, a row unmeasured for seconds lost
                        // its fill as one unmeasured for hours. Only
                        // where the beats' row says a fill still:
                        // one a beat dropped as too old is no newer
                        // for this failure, and dated anew it was
                        // said again by the next beat to read.
                        (mine.since, mine.began) = (mine.last.wall, mine.last);
                        let says = beaten.fill_per_hour.is_some();
                        if let Some(aside) = mine.aside.as_mut().filter(|_| says) {
                            aside.made = mine.since;
                        }
                    }
                    None => {}
                }
                self.unmeasured = Some(mine);
            }
            // How it fills stays the step's own, worked out afresh
            // from every step's measure: a beat only counts down.
            (None, None) if newer => self.takes_room(beaten),
            (None, _) => {}
        }
        self.waiting = held_off(self.held, self.band);
        self.says = crate::words::filesystem(&self.written(now), home);
        self.unmeasured.is_some() != beaten.unmeasured.is_some()
    }

    /// Takes how `beaten` said the disk fills, for a row whose own
    /// failed measure left it none: the forecast only where both
    /// stand in one band, as one made for another no longer holds.
    fn fills_as(&mut self, beaten: &FilesystemStatus) {
        self.forecast = beaten.forecast.filter(|_| beaten.band == self.band);
        self.fill_per_hour = beaten.fill_per_hour;
        (self.full_at, self.floor_at) = (beaten.full_at, beaten.floor_at);
    }

    /// Takes the band and the room `beaten` read since this one's
    /// were read, as a measure moves them: a worse band's pass
    /// hasn't run yet, so it hasn't found nothing left, and a
    /// forecast made for another band no longer holds.
    fn takes_room(&mut self, beaten: &FilesystemStatus) {
        if beaten.band > self.band {
            self.exhausted = false;
        }
        if beaten.band != self.band {
            self.forecast = None;
        }
        (self.band, self.free, self.read) = (beaten.band, beaten.free, beaten.read);
        (self.total, self.size, self.used) = (beaten.total, beaten.size, beaten.used);
    }

    /// Says it as `unmeasured`, held as it was last measured. What it
    /// was forecast to goes: nothing says it fills as it did.
    pub(in crate::daemon) fn last_seen(&mut self, unmeasured: Unmeasured) {
        self.unmeasured = Some(unmeasured);
        (self.forecast, self.fill_per_hour) = (None, None);
        (self.full_at, self.floor_at) = (None, None);
    }

    /// The room it's told from as a step that began at `now` writes
    /// it: at the later of then and the measure that read its room,
    /// which its times are counted from. Told from `now` alone, a
    /// disk its pass just left was said to fill a pass's length
    /// later than its own `full_at`.
    pub(in crate::daemon) fn written(&self, now: f64) -> crate::words::Room<'_> {
        self.told(now.max(self.read.wall))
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
