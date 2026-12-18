//! A disk a step or a beat can't measure: held as it was last
//! measured, said in the status, and in the journal for as long as
//! it lasts, the beats' failures by the step that writes next.

use super::Watched;
use super::outage::{Outage, Over, Told, counted, lasted};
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
/// it is full and when it reaches Nix's floor, each in wall seconds;
/// and the first failure of whoever set it aside, a beat or a step,
/// from which the two hours it is said again for run.
#[derive(Clone, Debug, PartialEq)]
pub struct Aside {
    pub(super) fill_per_hour: Option<f64>,
    pub(super) next_at: Option<f64>,
    pub(super) full_at: Option<f64>,
    pub(super) floor_at: Option<f64>,
    pub(super) made: f64,
}

/// What the beats since a step's last write couldn't measure of a
/// disk, for that step to tell the journal, which no beat tells:
/// when the first failed, when the last did and, where one read
/// after that, when it read, each in wall seconds; why the last
/// failed, and how many did. A pass's own measure that fails is
/// counted with them and said as a beat: it is told as one is,
/// between two of the step's writes.
#[derive(Debug, PartialEq)]
struct Missed {
    since: f64,
    last: f64,
    read: Option<f64>,
    why: String,
    failed: u32,
}

/// What the beats since a step's last write couldn't measure, by
/// disk. Kept nowhere, a disk that fails its measures for part of a
/// pass leaves no line of it or of why, and one failing still as the
/// pass ends is said to begin failing at the next step's own
/// measure, hours on.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Missing(BTreeMap<PathBuf, Missed>);

impl Missing {
    /// Takes a beat's measure of the disk at `path` at `now`, in wall
    /// seconds, or a pass's own, which failed with `error` where it
    /// did.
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
            last: now,
            read: None,
            why: error.to_string(),
            failed: failed.saturating_add(1),
        };
        self.0.insert(path.to_owned(), missed);
    }

    /// Says what the beats missed of each disk, as a step writes its
    /// status at `now`, and holds none of it after: of each of
    /// `watched` by its outage, whose telling it joins, and `still`
    /// says whether the status goes on saying a disk unmeasured. A
    /// disk watched no longer has none here: its going took it.
    pub(super) fn told<'a>(
        &mut self,
        watched: impl Iterator<Item = &'a mut Watched>,
        still: impl Fn(&Path) -> bool,
        now: f64,
    ) {
        let mut missed = std::mem::take(&mut self.0);
        for watched in watched {
            let missed = missed.remove(&watched.path);
            let said = missed.and_then(|missed| {
                let still = still(&watched.path);
                watched.missed_by_beats(&missed, still, now)
            });
            if let Some(said) = said {
                let path = watched.path.display();
                say!("{WARNING_LEVEL}disk-guard: measuring {path}: {said}");
            }
        }
    }

    /// Takes what the beats missed of the disk at `path` as it goes,
    /// and gives what is said of it where no outage of the disk's
    /// counts it. Left for the step's write, it was told of whichever
    /// disk was watched at that path by then, or after a write that
    /// failed, at every step.
    pub(super) fn went(&mut self, path: &Path) -> Option<String> {
        let missed = self.0.remove(path)?;
        let (why, lasted) = (&missed.why, missed.lasted());
        Some(format!("{why}; {lasted}, and it is watched no longer"))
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
    /// Whether a pass elsewhere gave way to it at a step that
    /// couldn't measure it, until a step does.
    given: bool,
}

impl Watched {
    /// Holds that a pass elsewhere gave way to it, where this step
    /// couldn't measure it: the step after runs no pass on it and
    /// thaws by its band as last measured, unless it measures.
    pub(super) fn gave_way(&mut self) {
        self.unmeasured.given = self.space.is_none();
    }

    /// Whether a pass gave way to it with no step's measure of it
    /// since the step that couldn't.
    pub(super) fn given_way(&self) -> bool {
        self.unmeasured.given
    }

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
    /// ran. Its young generations are judged in that band too: a rate
    /// can't be said to hold on a disk that won't measure. Said as it
    /// begins and a day on, and not at every step, which come five
    /// seconds apart while a disk won't measure.
    fn wont_measure(&mut self, tick: &Tick, error: &io::Error) {
        (self.left, self.space) = (self.as_left().or(self.left), None);
        if let Some((_, band)) = self.left {
            (self.band, self.judged) = (band, band);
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
            Some(Told::Lasts {
                since,
                failed,
                beats,
            }) => {
                let over = Over {
                    since,
                    failed,
                    beats,
                };
                say!(
                    "{WARNING_LEVEL}disk-guard: measuring {path}: {error}; {held}, {} \
                     unmeasured since {}",
                    counted(&over, "step"),
                    crate::clock::stamp(since)
                );
            }
        }
    }

    /// Takes what its beats `missed` since the last write, as a step
    /// writes at `now`, and gives what is said of it, where anything
    /// is. Where the status goes on saying it unmeasured (`still`),
    /// or a step's measure of it failed before, the beats' failures
    /// are its outage's: they begin it from their first, said as it
    /// begins, or join the one a step found, said already. One that
    /// came and went between two writes, with every step's measure
    /// reading, is said whole, with since when it measures again: a
    /// beat's first read after it, or the measure that read its
    /// room where no beat did, a pass's own or a step's.
    fn missed_by_beats(&mut self, missed: &Missed, still: bool, now: f64) -> Option<String> {
        let (why, lasted) = (&missed.why, missed.lasted());
        let outage = &mut self.unmeasured.outage;
        if !still && outage.unread().is_none() {
            // A step's measure is dated by its step's beginning, which
            // may come before a failure it read after, the last of
            // them where not the first: no date then, or the line
            // said the disk measured before it failed.
            let room = Some(self.read.wall).filter(|read| *read >= missed.last);
            let since = missed.read.or(room).map(crate::clock::stamp);
            let since = since.map_or(String::new(), |since| format!(" since {since}"));
            Some(format!("{why}; {lasted}, and it measures again{since}"))
        } else if outage.found((missed.since, missed.failed), !still, why, now) {
            Some(format!("{why}; it is held as last measured, {lasted}"))
        } else {
            None
        }
    }

    /// Takes a step's measure of it that read at `tick`, and says so
    /// once it has read on for a minute after one that failed.
    fn measures(&mut self, tick: &Tick) {
        self.read = Moment::now(tick.wall);
        (self.unmeasured.said, self.unmeasured.given) = (None, false);
        if let Some(over) = self.unmeasured.outage.read(tick) {
            say!(
                "disk-guard: {} measures again: {}",
                self.path.display(),
                lasted(&over, "step")
            );
        }
    }

    /// Whether a measure of it failed with nothing having said that
    /// over, which its going then says.
    pub(super) fn unmeasured_open(&self) -> bool {
        self.unmeasured.outage.unread().is_some()
    }

    /// What its going says of a measure of it that failed, where
    /// nothing has said that over: the last said of it was that it is
    /// held, and its row is gone. Unmeasured still only where the last
    /// measure failed, a step's or a beat's: one that read since left
    /// its room new, though not yet for the minute that ends the
    /// telling. What its beats couldn't measure since the last write,
    /// in `missing`, is that outage's and counted in it: left for the
    /// step's write, it was said in a line of its own, as a second
    /// going. With no outage open it is left there, for the line
    /// `Missing::went` gives. A beat that read with none failing
    /// since the last write is in no record of what they missed, so
    /// `read` is the measure that read the room the beats' row says,
    /// where that row says the disk measured and is this disk's
    /// still: the beats' last word of it then. Where a step's own
    /// measure failed, only such a read after it is newer: one the
    /// record holds may be from before it, a step that failed short
    /// of its write leaving the record unemptied. Where none did,
    /// the beats began the outage, and their row says how it stands,
    /// or their record where the row says nothing: weighed against a
    /// step's failure alone, a read after an outage the beats began
    /// went as unmeasured still. Row and record are both words of
    /// the place, so a read in either is heeded only where the disk
    /// is `here`, at its place still: the record's heeded of a disk
    /// that had left, a beat that failed and then read the folder
    /// left behind had it go as measuring. Its failures are the
    /// disk's own and counted wherever it is.
    pub(super) fn went_unmeasured(
        &mut self,
        missing: &mut Missing,
        (here, read): (bool, Option<Moment>),
    ) -> Option<String> {
        let outage = &mut self.unmeasured.outage;
        outage.unread()?;
        let read = read.filter(|_| here);
        if let Some(missed) = missing.0.remove(&self.path) {
            let read = here && missed.read.is_some();
            let beats = (missed.since, missed.failed);
            outage.found(beats, read, &missed.why, missed.since);
        }
        let failed = self.unmeasured.said.as_ref().map(|said| said.last);
        let reads = match (failed, read) {
            (Some(failed), read) => read.is_some_and(|read| read.after(failed)),
            (None, Some(_)) => true,
            (None, None) => !outage.failing(),
        };
        let how = if reads {
            "measuring it"
        } else {
            "unmeasured still"
        };
        let over = outage.ends()?;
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
    use super::{Missed, Missing, Moment};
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

    // A collect asked at a step that can't measure the store's disk
    // reads what that step holds of it. Left as the last step to
    // measure it judged them, a disk its pass then cleared would let
    // its young generations go for a band it was no longer in.
    #[test]
    fn a_disk_that_wont_measure_judges_its_young_generations_as_its_last_pass_left_it() {
        let room = Space {
            total: 1000,
            free: 500,
            btrfs: None,
        };
        let mut disk = watched_at("/", Band::Filling, Some(room));
        disk.left = Some((room, Band::Healthy));
        let now = Tick {
            wall: 100.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        disk.measured(&now, Err(io::Error::other("short")));
        assert_eq!((disk.band, disk.judged), (Band::Healthy, Band::Healthy));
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
            last: 140.0,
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

    /// Two beats that failed at 100 seconds and at 110, the last as
    /// `gone`, with the beat that first `read` after them.
    fn two_missed(read: Option<f64>) -> Missed {
        Missed {
            since: 100.0,
            last: 110.0,
            read,
            why: "gone".to_owned(),
            failed: 2,
        }
    }

    // The line is the record of a bad night, read for when: a step's
    // time is its beginning's, hours before the beats of the pass it
    // ran, and dated by that a disk measured again before it failed.
    #[test]
    fn an_outage_that_came_and_went_is_said_with_when_the_disk_measured_again() {
        let said = |read: Option<f64>, room: f64| {
            let mut disk = watched_at("/", Band::Healthy, None);
            disk.read = Moment {
                turn: 1,
                wall: room,
            };
            disk.missed_by_beats(&two_missed(read), false, 10.0)
        };
        let stamp = crate::clock::stamp;
        let lasted = format!("gone; 2 beats went unread, the first at {}", stamp(100.0));
        let since = |read: f64| format!("{lasted}, and it measures again since {}", stamp(read));
        assert_eq!(
            [
                said(Some(120.0), 130.0),
                said(None, 130.0),
                said(None, 110.0),
                said(None, 105.0),
                said(None, 90.0)
            ],
            [
                Some(since(120.0)),
                Some(since(130.0)),
                Some(since(110.0)),
                Some(format!("{lasted}, and it measures again")),
                Some(format!("{lasted}, and it measures again")),
            ],
            "an outage of the beats that came and went isn't said with when a beat first \
             read after it; or, where none did, with when the measure that read the \
             disk's room did, and with no date where that is before the last failure"
        );
    }

    // A device that fails and then loses its folder goes with its
    // outage open, and the beats that failed since the last write are
    // that outage's: said apart, one going read as two. The last
    // heard of it is the beats', whatever the steps' own measures did.
    #[test]
    fn a_disk_that_goes_counts_what_its_beats_missed_in_the_outage_it_says() {
        let mut disk = watched_at("/", Band::Healthy, None);
        let began = disk.missed_by_beats(&two_missed(None), true, 10.0);
        let mut missing = Missing::default();
        beat(&mut missing, Some("short"), 150.0);
        let went = disk.went_unmeasured(&mut missing, (true, None));
        let untold = missing.0.len();
        // With no outage open the beats' line is the going's only one.
        beat(&mut missing, Some("short"), 150.0);
        let unopened =
            watched_at("/", Band::Healthy, None).went_unmeasured(&mut missing, (true, None));
        let first = format!("the first at {}", crate::clock::stamp(100.0));
        assert_eq!(
            (began, went, untold, unopened, missing.0.len()),
            (
                Some(format!(
                    "gone; it is held as last measured, 2 beats went unread, {first}"
                )),
                Some(format!("unmeasured still, 3 beats went unread, {first}")),
                0,
                None,
                1
            ),
            "beats that began a disk's outage weren't said as its beginning; or the disk's \
             going didn't say it unmeasured still with the beats not yet told counted \
             in; or kept them for a second line; or took them where no outage was open"
        );
        let alone = missing.went(Path::new("/"));
        let at = crate::clock::stamp(150.0);
        assert_eq!(
            (alone, missing.went(Path::new("/"))),
            (
                Some(format!(
                    "short; 1 beat went unread, at {at}, and it is watched no longer"
                )),
                None
            ),
            "what the beats missed of a disk that went with no outage open wasn't said \
             as its going, or was kept to be said again"
        );
    }

    // A beat that read after the last that failed is the last heard
    // of its disk, and its going says so.
    #[test]
    fn a_disk_whose_last_beat_read_goes_as_measuring() {
        let mut disk = watched_at("/", Band::Healthy, None);
        disk.missed_by_beats(&two_missed(None), true, 10.0);
        let mut missing = Missing::default();
        beat(&mut missing, Some("short"), 150.0);
        beat(&mut missing, None, 160.0);
        let first = format!("the first at {}", crate::clock::stamp(100.0));
        assert_eq!(
            disk.went_unmeasured(&mut missing, (true, None)),
            Some(format!("measuring it, 3 beats went unread, {first}")),
            "a disk a beat measured after the last that couldn't went as unmeasured still"
        );
    }

    /// Has a step's measure of `disk` fail, and gives that failure's
    /// place among the measures.
    fn failed_by_its_step(disk: &mut super::Watched) -> Moment {
        let tick = Tick {
            wall: 100.0,
            monotonic: 100.0,
            suspended: 0.0,
            boot: String::new(),
        };
        disk.measured(&tick, Err(io::Error::other("short")));
        disk.unmeasured.said.as_ref().unwrap().last
    }

    /// The place of the measure `turns` after the one before `failed`:
    /// none on is before it, two on after.
    fn turns_from(failed: Moment, turns: u64) -> Moment {
        Moment {
            turn: failed.turn - 1 + turns,
            wall: 0.0,
        }
    }

    // A beat that reads with none failing since the step's last write
    // leaves nothing in the record of what the beats missed: only the
    // row they keep says a step's failure was read after. Its read is
    // weighed by its place against the step's last failure, so a row
    // left measured from before that failure says nothing.
    #[test]
    fn a_disk_the_beats_row_says_read_since_its_steps_failure_goes_as_measuring() {
        let went = |read: Option<u64>| {
            let mut disk = watched_at("/", Band::Healthy, None);
            let failed = failed_by_its_step(&mut disk);
            let read = read.map(|turns| turns_from(failed, turns));
            let went = disk.went_unmeasured(&mut Missing::default(), (true, read));
            went.map(|went| went.split_once(',').unwrap().0.to_owned())
        };
        assert_eq!(
            [went(Some(2)), went(Some(0)), went(None)].map(Option::unwrap),
            ["measuring it", "unmeasured still", "unmeasured still"],
            "a disk whose row the beats keep says a read after its step's last failure \
             went as unmeasured still; or one whose row says a read from before that \
             failure, or says it unmeasured, went as measuring"
        );
    }

    // An outage the beats began has no failure of a step's to weigh a
    // read against: the row the beats keep says it measured only once
    // a beat has read, so its word stands. And a read the record
    // holds is no newer than a step's failure after it, which a step
    // that failed short of its write leaves beside it.
    #[test]
    fn a_going_weighs_the_beats_row_alone_and_no_read_from_before_a_steps_failure() {
        let how = |went: Option<String>| went.unwrap().split_once(',').unwrap().0.to_owned();
        let begun_by_beats = |read: Option<Moment>| {
            let mut disk = watched_at("/", Band::Healthy, None);
            disk.missed_by_beats(&two_missed(None), true, 10.0);
            how(disk.went_unmeasured(&mut Missing::default(), (true, read)))
        };
        let failed_after_a_read = |read: Option<u64>| {
            let mut missing = Missing::default();
            beat(&mut missing, Some("short"), 50.0);
            beat(&mut missing, None, 60.0);
            let mut disk = watched_at("/", Band::Healthy, None);
            let failed = failed_by_its_step(&mut disk);
            let read = read.map(|turns| turns_from(failed, turns));
            how(disk.went_unmeasured(&mut missing, (true, read)))
        };
        assert_eq!(
            [
                begun_by_beats(Some(Moment::default())),
                begun_by_beats(None),
                failed_after_a_read(None),
                failed_after_a_read(Some(0)),
                failed_after_a_read(Some(2))
            ],
            [
                "measuring it",
                "unmeasured still",
                "unmeasured still",
                "unmeasured still",
                "measuring it"
            ],
            "a disk whose outage the beats began, its row saying it measured, went as \
             unmeasured still, or as measuring with its row unmeasured; or a read the \
             record held from before a step's failure, with no row or a row's read from \
             before it, went as measuring; or a row's read after that failure didn't"
        );
    }
}
