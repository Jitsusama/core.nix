//! A disk a step can't measure: held as it was last measured, said in
//! the journal for as long as it lasts, and in the status.

use super::Watched;
use super::outage::{Outage, Over, Told, lasted};
use crate::WARNING_LEVEL;
use crate::band::{Band, Space};
use crate::clock::Tick;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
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
    /// What the first measure that failed set aside of how it
    /// filled, for the beat that measures it again to say: a beat's
    /// as its row then said, and a step's as of the measure that
    /// read the room it holds.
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

/// How a disk filled, as its status row said before a measure of
/// it failed: its fill an hour, and when its next band starts, when
/// it is full and when it reaches Nix's floor, each in wall seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Aside {
    pub(super) fill_per_hour: Option<f64>,
    pub(super) next_at: Option<f64>,
    pub(super) full_at: Option<f64>,
    pub(super) floor_at: Option<f64>,
}

/// What the beats since a step's last write couldn't measure of a
/// disk, for that step to tell the journal, which no beat tells:
/// when the first failed and, where one read after the last that
/// did, when it read, each in wall seconds; why the last failed, and
/// how many did.
#[derive(Debug, PartialEq)]
struct Missed {
    since: f64,
    read: Option<f64>,
    why: String,
    failed: u32,
}

/// What the beats since a step's last write couldn't measure, by
/// disk. Kept nowhere, a disk that fails its measures for part of a
/// pass leaves no line of it or of why, and one failing still as the
/// pass ends is said to begin failing at the next step's own
/// measure, hours on.
#[derive(Default)]
pub(super) struct Missing(BTreeMap<PathBuf, Missed>);

impl Missing {
    /// Takes a beat's measure of the disk at `path` at `now`, in wall
    /// seconds, which failed with `error` where it did.
    pub(super) fn beat(&mut self, path: &Path, error: Option<&io::Error>, now: f64) {
        let Some(error) = error else {
            if let Some(missed) = self.0.get_mut(path) {
                missed.read.get_or_insert(now);
            }
            return;
        };
        let before = self.0.remove(path);
        let (since, failed) = before.map_or((now, 0), |missed| (missed.since, missed.failed));
        let missed = Missed {
            since,
            read: None,
            why: error.to_string(),
            failed: failed.saturating_add(1),
        };
        self.0.insert(path.to_owned(), missed);
    }

    /// Says what the beats missed of each disk, as a step writes its
    /// status at `now`, and holds none of it after: of each of
    /// `watched` by its outage, whose telling it joins, and `still`
    /// says whether the status goes on saying a disk unmeasured.
    pub(super) fn told<'a>(
        &mut self,
        watched: impl Iterator<Item = &'a mut Watched>,
        still: impl Fn(&Path) -> bool,
        now: f64,
    ) {
        let mut missed = std::mem::take(&mut self.0);
        for watched in watched {
            if let Some(missed) = missed.remove(&watched.path) {
                watched.missed_by_beats(&missed, still(&watched.path), now);
            }
        }
        for (path, missed) in missed {
            let (path, why, lasted) = (path.display(), &missed.why, missed.lasted());
            say!(
                "{WARNING_LEVEL}disk-guard: measuring {path}: {why}; {lasted}, and it is \
                 watched no longer"
            );
        }
    }
}

impl Missed {
    /// How its beats are said to have failed.
    fn lasted(&self) -> String {
        let over = Over {
            since: self.since,
            failed: 0,
            beats: self.failed,
        };
        lasted(&over, "step")
    }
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

    /// Takes what its beats `missed` since the last write, as a step
    /// writes at `now`, and says it. Where the status goes on saying
    /// it unmeasured (`still`), or a step's measure of it failed
    /// before, the beats' failures are its outage's: they begin it
    /// from their first, said as it begins, or join the one a step
    /// found, said already. One that came and went between two
    /// writes, with every step's measure reading, is said whole.
    fn missed_by_beats(&mut self, missed: &Missed, still: bool, now: f64) {
        let (path, why, lasted) = (self.path.display(), &missed.why, missed.lasted());
        let outage = &mut self.unmeasured.outage;
        if !still && outage.unread().is_none() {
            let read = crate::clock::stamp(missed.read.unwrap_or(now));
            say!(
                "{WARNING_LEVEL}disk-guard: measuring {path}: {why}; {lasted}, and it \
                 measures again since {read}"
            );
        } else if outage.found((missed.since, missed.failed), why, now) {
            say!(
                "{WARNING_LEVEL}disk-guard: measuring {path}: {why}; it is held as last \
                 measured, {lasted}"
            );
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

#[cfg(test)]
mod tests {
    use super::super::tests::watched_at;
    use super::{Missed, Missing};
    use crate::band::{Band, Space};
    use crate::clock::Tick;
    use std::io;
    use std::path::Path;

    /// A beat's measure of `/` at `now`, which failed for `why` where
    /// one is given.
    fn beat(missing: &mut Missing, why: Option<&str>, now: f64) {
        let error = why.map(io::Error::other);
        missing.beat(Path::new("/"), error.as_ref(), now);
    }

    // What is told of the beats is since their first failure, with
    // how many failed and why the last did; a read is the first after
    // the last failure, and a read with nothing missed is nothing.
    #[test]
    fn what_the_beats_missed_is_since_the_first_with_the_first_read_after_the_last() {
        let mut missing = Missing::default();
        beat(&mut missing, None, 90.0);
        let unmissed = missing.0.is_empty();
        for (why, now) in [(Some("short"), 100.0), (Some("gone"), 110.0)] {
            beat(&mut missing, why, now);
        }
        for now in [120.0, 130.0] {
            beat(&mut missing, None, now);
        }
        let read = missing.0.get(Path::new("/")).and_then(|missed| missed.read);
        beat(&mut missing, Some("refused"), 140.0);
        let missed = Missed {
            since: 100.0,
            read: None,
            why: "refused".to_owned(),
            failed: 3,
        };
        assert_eq!(
            (unmissed, read, missing.0.get(Path::new("/"))),
            (true, Some(120.0), Some(&missed)),
            "a beat that read with nothing missed was kept as something; or what beats \
             missed isn't since the first failure, with their count, why the last failed \
             and the first read after it, which the next failure ends"
        );
    }

    // The beats' failures are the disk's outage's where it lasts:
    // they begin it from their first where the status goes on saying
    // the disk unmeasured, and join one a step found. Where every
    // step's measure read and the status says so, no outage is left
    // open for the steps to end a minute on.
    #[test]
    fn what_the_beats_missed_begins_a_disks_outage_only_where_it_lasts_and_joins_one_begun() {
        let room = Space {
            total: 1000,
            free: 200,
            btrfs: None,
        };
        let unread = |still: bool, stepped: bool| {
            let mut disk = watched_at("/", Band::Healthy, Some(room));
            if stepped {
                let now = Tick {
                    wall: 100.0,
                    monotonic: 0.0,
                    suspended: 0.0,
                    boot: String::new(),
                };
                disk.measured(&now, Err(io::Error::other("short")));
            }
            let mut missing = Missing::default();
            beat(&mut missing, Some("gone"), 50.0);
            missing.told(std::iter::once(&mut disk), |_| still, 200.0);
            let unread = disk.unmeasured.outage.unread();
            (
                unread.map(|(since, why)| (since, why.to_owned())),
                missing.0.len(),
            )
        };
        let (beats, steps) = ((50.0, "gone".to_owned()), (50.0, "short".to_owned()));
        assert_eq!(
            [
                unread(false, false),
                unread(true, false),
                unread(false, true),
                unread(true, true),
            ],
            [
                (None, 0),
                (Some(beats), 0),
                (Some(steps.clone()), 0),
                (Some(steps), 0),
            ],
            "what the beats missed of a disk that measures again left an outage open; or \
             didn't begin one from their first failure where the status goes on saying \
             it unmeasured; or didn't join the one a step found, as old as the first \
             failure of either; or was held after it was told"
        );
    }
}
