//! The status the beats keep between a step's writes, what their
//! measures and a pass's own are told to it, and the disks a measure
//! is out on, a beat's or the step's own.

use super::super::unmeasured::{Missing, Moment, Unmeasured};
use super::super::wall_now;
use super::{FilesystemStatus, Status};
use crate::WARNING_LEVEL;
use crate::band::Space;
use crate::filesystem::Measure;
use crate::words::span;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// The status a step last wrote, none until this guard has written
/// one, which each beat writes again fresh; what those beats
/// couldn't measure since, for the next step's write to tell; and
/// each disk a measure is out on.
#[derive(Default)]
pub(in crate::daemon) struct Beaten {
    pub(in crate::daemon) status: Option<Status>,
    pub(in crate::daemon) missed: Missing,
    out: Vec<Out>,
}

/// What a beat needs beside the status to take a measure: the
/// bands a disk is judged by, and the home its words leave out.
type Judged<'a> = (&'a crate::config::Bands, Option<&'a Path>);

/// What a measure found, and its place among the guard's measures.
type Found<'a> = (&'a io::Result<Space>, Moment);

/// Whose measure of a disk is out: the step's, which is each the
/// step's own thread makes or waits on, its own of a disk, its
/// pass's and its pacer's beats; or the heartbeat's thread's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::daemon) enum By {
    Step,
    Heartbeat,
}

/// The disk at `path` asked at `since` and not heard of, how many
/// beats made since have found it so, and whose measure it is.
pub(super) struct Out {
    path: PathBuf,
    since: f64,
    found: u32,
    by: By,
}

impl Out {
    fn asked(path: &Path, since: f64, by: By) -> Out {
        Out {
            path: path.to_owned(),
            since,
            found: 0,
            by,
        }
    }

    /// What a beat that finds it out at `now` says of it: the second
    /// to, and no other. Said by none, a guard whose beats don't
    /// measure a disk for as long as it doesn't answer had no line
    /// naming it; said by the first, two beats that met for an
    /// instant warned of a disk that answers. By how many found it
    /// and not by how long it is out, so a beat apart at the least;
    /// and once a measure, so a disk slow at each is said at each.
    /// With what waits on it: the step's own thread does nothing
    /// more until its measure answers.
    fn unanswered(&mut self, now: f64) -> Option<String> {
        self.found = self.found.saturating_add(1);
        let (path, lasted) = (self.path.display(), span(now - self.since));
        let waits = match self.by {
            By::Step => "the guard's steps wait on it, and its status goes unstamped",
            By::Heartbeat => "no beat measures it",
        };
        (self.found == 2).then(|| {
            format!(
                "{WARNING_LEVEL}disk-guard: {path} hasn't answered a measure for \
                 {lasted}; until it does {waits}"
            )
        })
    }

    /// What is said as its measure returns at `now`, where it was
    /// said out: that it answered, or that it `failed` and why, as a
    /// warning. A disk that stops answering ends on a failure more
    /// often than on a read, and said to have answered, its outage
    /// read as over.
    fn answered(self, now: f64, failed: Option<&io::Error>) -> Option<String> {
        let (path, lasted) = (self.path.display(), span(now - self.since));
        (self.found >= 2).then(|| match failed {
            None => format!("disk-guard: {path} answered its measure after {lasted}"),
            Some(why) => format!(
                "{WARNING_LEVEL}disk-guard: {path} failed its measure after {lasted}: {why}"
            ),
        })
    }
}

impl Status {
    /// Stamps a beat at `now`. A band's forecast is a span from when
    /// it was made, so it counts down beat by beat through a long
    /// pass rather than standing still.
    pub fn beats(&mut self, now: f64) {
        let beaten_for = now - self.heartbeat;
        self.heartbeat = now;
        for filesystem in &mut self.filesystems {
            let left = filesystem.forecast.map(|left| left - beaten_for);
            filesystem.forecast = left.filter(|left| *left > 0.0);
        }
    }
}

impl Beaten {
    /// The disks the status says for a beat made `by` its thread
    /// at `now` to measure, each with the status let go, and what
    /// is to be said of those it leaves: one the other thread's
    /// measure is out on still isn't asked again, since a second
    /// asked of a disk that won't answer holds its thread as well,
    /// a pass's own among them. A pacer's beat measures the others
    /// all the same, or one disk that won't answer left every
    /// disk's room as old as its going out. The heartbeat's thread
    /// asks none while the step is out on any: a measure is held
    /// by the path it asks, and one disk answers to more than one,
    /// its row's and the store's on it, so asking the others it
    /// went out on the disk that held the step, and no beat was
    /// left to name it. It finds each of the step's out, whether
    /// the status says its path or not, as at a guard's first step
    /// and of a disk first watched: left uncounted, nothing named
    /// the disk that kept a guard from its first status. Only the
    /// other's is heeded: a thread makes its measures one after
    /// another, so none of its own is out as its beat asks.
    pub(super) fn asks(&mut self, now: f64, by: By) -> (Vec<PathBuf>, Vec<String>) {
        let Beaten { status, out, .. } = self;
        let (mut asked, mut said) = (Vec::new(), Vec::new());
        if by == By::Heartbeat && out.iter().any(|out| out.by == By::Step) {
            let steps = out.iter_mut().filter(|out| out.by == By::Step);
            said.extend(steps.filter_map(|out| out.unanswered(now)));
            return (asked, said);
        }
        for disk in status.iter().flat_map(|status| &status.filesystems) {
            let others = |out: &&mut Out| out.by != by && out.path == disk.path;
            match out.iter_mut().find(others) {
                Some(out) => said.extend(out.unanswered(now)),
                None => asked.push(disk.path.clone()),
            }
        }
        (asked, said)
    }

    /// Holds the disk at `path` as out from `now`, and answers
    /// whether the beat is to measure it: not where the other
    /// thread's measure of it went out since this one asked, nor,
    /// for the heartbeat's thread, where the step went out on any.
    /// A beat of a pass's pacer is made `by` the step, on its own
    /// thread.
    pub(super) fn begins(&mut self, path: &Path, now: f64, by: By) -> bool {
        let others = |out: &Out| out.by != by && (by == By::Heartbeat || out.path == path);
        let out = self.out.iter().any(others);
        if !out {
            self.out.push(Out::asked(path, now, by));
        }
        !out
    }

    /// Holds the step's own measure of the disk at `path` as out
    /// from `now`, and answers what is said where the heartbeat's
    /// thread is out on a measure no line has named. The step goes
    /// out whoever else is, as it gives up no measure, and where
    /// its disk won't answer either no beat is left to name one:
    /// the heartbeat's thread, first to a silent disk, was
    /// followed out by the step, and the guard went silent with no
    /// line of which disk. Said by the step as it goes, once of
    /// that measure, which then says its answer; two that met for
    /// an instant say it of a disk that answers.
    pub(super) fn steps(&mut self, path: &Path, now: f64) -> Option<String> {
        let unnamed = |out: &&mut Out| out.by == By::Heartbeat && out.found < 2;
        let said = self.out.iter_mut().find(unnamed).map(|other| {
            other.found = 2;
            let (silent, lasted) = (other.path.display(), span(now - other.since));
            format!(
                "{WARNING_LEVEL}disk-guard: {silent} hasn't answered the heartbeat's \
                 measure for {lasted}, and the step now measures {}: while neither \
                 answers the guard does nothing, and its status goes unstamped",
                path.display()
            )
        });
        self.out.push(Out::asked(path, now, By::Step));
        said
    }

    /// Says nothing more of the disk at `path`, watched no longer, so
    /// no beat measures it again. A measure out on it stays out: its
    /// answer finds no row to tell.
    pub(in crate::daemon) fn forgets(&mut self, path: &Path) {
        if let Some(status) = self.status.as_mut() {
            status.filesystems.retain(|said| said.path != path);
        }
    }

    /// The measure that read the room of the disk at `path`, where
    /// the status the beats keep says it measured: the one word of a
    /// beat that read with none failing since the step's last write.
    pub(in crate::daemon) fn read_of(&self, path: &Path) -> Option<Moment> {
        let mut rows = self.status.iter().flat_map(|status| &status.filesystems);
        let row = rows.find(|said| said.path == path)?;
        row.unmeasured.is_none().then_some(row.read)
    }

    /// Whether the step is out on a measure, and the guard clears
    /// nothing until it answers.
    pub(super) fn waits(&self) -> bool {
        self.out.iter().any(|out| out.by == By::Step)
    }

    /// Holds the disk at `path` as out no longer to the measure made
    /// `by` its asker, which has answered or unwound. The other's,
    /// out on the same disk, stays out: the step's own goes out on
    /// a disk whoever else is.
    pub(super) fn returned(&mut self, path: &Path, by: By) -> Option<Out> {
        let its = |out: &Out| out.path == path && out.by == by;
        let nth = self.out.iter().position(its)?;
        Some(self.out.swap_remove(nth))
    }

    /// Takes what the beat's measure of the disk at `path` found,
    /// and answers what is said of a measure that was said out.
    pub(super) fn answered(
        &mut self,
        (path, by): (&Path, By),
        found: Found,
        judged: Judged,
    ) -> Option<String> {
        let (read, at) = found;
        let out = self.returned(path, by);
        let said = out.and_then(|out| out.answered(at.wall, read.as_ref().err()));
        self.told(path, found, judged);
        said
    }

    /// Tells the row of the disk at `path`, where the status has
    /// one, what a measure of it found, with each forecast counted
    /// down to the measure: a forecast is a span from the status's
    /// last stamp, and set aside or said again as of the measure
    /// uncounted, it came back out by as long as lay between them.
    fn told(&mut self, path: &Path, found: Found, judged: Judged) {
        let Beaten { status, missed, .. } = self;
        let Some(status) = status.as_mut() else {
            return;
        };
        status.beats(found.1.wall);
        let said = |filesystem: &&mut FilesystemStatus| filesystem.path == path;
        if let Some(filesystem) = status.filesystems.iter_mut().find(said) {
            takes(missed, filesystem, found, judged);
        }
    }

    /// Tells `beaten` what a pass's own measure `found` of its disk
    /// at `path`, and when, as a beat's is told, in memory alone: the beat
    /// after writes it. Untold, a pass's read ended no outage the
    /// beats held, so the next was dated from their last failure and
    /// not its first, and a pass's failed measure was no word until
    /// the step after.
    pub(in crate::daemon) fn told_by_pass(
        beaten: &Mutex<Beaten>,
        path: &Path,
        found: Found,
        judged: Judged,
    ) {
        let mut beaten = beaten.lock().unwrap_or_else(PoisonError::into_inner);
        beaten.told(path, found, judged);
    }
}

/// A disk a measure is out on, which is held as out no longer
/// where its measure unwinds: left so, no beat after measured it,
/// and the step's own left the status unstamped for good. An answer
/// is taken by the asker itself, with the status held.
pub(super) struct Asked<'a>(pub &'a Mutex<Beaten>, pub &'a Path, pub By);

impl Drop for Asked<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let mut beaten = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            beaten.returned(self.1, self.2);
        }
    }
}

/// The guard's `measure` as the step makes it, of a disk at its own
/// beginning, through its pass and for whoever it answers: held as
/// out for as long as the disk is asked, as a pacer's beat is. A
/// step waits on its measure with nothing else to do, so while one
/// is out the heartbeat's thread writes no status, asks no disk
/// and names that one at its second beat to find it so. Held as
/// out by nothing, a guard a silent disk kept at its own measure
/// was stamped as at work for good, and no line said which disk:
/// the commonest way to be held, since a guard with no pass at
/// work measures each disk every step. What is said of its answer
/// is said with the status held, as a beat's is.
pub(in crate::daemon) fn stepping(beaten: &Arc<Mutex<Beaten>>, measure: &Measure) -> Measure {
    let (beaten, measure) = (Arc::clone(beaten), Arc::clone(measure));
    Arc::new(move |path| {
        let held = || beaten.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(follows) = held().steps(path, wall_now()) {
            say!("{follows}");
        }
        let _unwound = Asked(&beaten, path, By::Step);
        let found = measure(path);
        let (mut beaten, now) = (held(), wall_now());
        let out = beaten.returned(path, By::Step);
        if let Some(answered) = out.and_then(|out| out.answered(now, found.as_ref().err())) {
            say!("{answered}");
        }
        found
    })
}

/// Takes a measure of the disk `filesystem` says, as every beat's
/// is taken: it is said measured or unmeasured from then, and a
/// failure is kept for the next step's write to tell. One that finds
/// a newer word of the disk says nothing: a measure is numbered as
/// it returns and taken with the status had again, and a pass's own
/// measure or a step's write may be told between the two. However
/// long it was out, its answer is the newest word as it returns.
fn takes(
    missed: &mut Missing,
    filesystem: &mut FilesystemStatus,
    (found, at): Found,
    (bands, home): Judged,
) {
    let failed_since = |said: &Unmeasured| said.last.after(at);
    if filesystem.read.after(at) || filesystem.unmeasured.as_ref().is_some_and(failed_since) {
        return;
    }
    missed.beat(&filesystem.path, found.as_ref().err(), at.wall);
    match found {
        Ok(space) => filesystem.measured(space, bands, at, home),
        Err(error) => filesystem.unread(error, at, home),
    }
}

#[cfg(test)]
mod tests {
    use super::super::stepped::{of_two_disks, room};
    use super::super::weighed::row;
    use super::{Beaten, By, Moment, Out, takes};
    use crate::band::Space;
    use crate::config::Bands;
    use crate::daemon::tests::at;
    use crate::daemon::unmeasured::Missing;
    use crate::units::Size;
    use std::io;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};

    // A guard whose beats don't measure a disk while it doesn't
    // answer says which disk and for how long, at the second beat to
    // find it so and at no other; and that it answered, only where
    // it was said not to: one beat that met another's measure for an
    // instant says nothing, of the measure or of its answer.
    #[test]
    fn a_measure_found_out_twice_is_said_once_and_its_answer_after() {
        let mut out = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let said = [
            out.unanswered(100.0),
            out.unanswered(112.0),
            out.unanswered(124.0),
            out.answered(130.0, None),
        ];
        let mut met = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let unsaid = [met.unanswered(110.0), met.answered(130.0, None)];
        let warns = crate::WARNING_LEVEL;
        let unanswered = format!(
            "{warns}disk-guard: /data hasn't answered a measure for 12 s; until it does \
             no beat measures it"
        );
        let answered = "disk-guard: /data answered its measure after 30 s".to_owned();
        assert_eq!(
            (said, unsaid),
            ([None, Some(unanswered), None, Some(answered)], [None, None]),
            "a measure found out isn't said at the second beat to find it so and no \
             other, as a warning with its disk and for how long, with its answer said \
             after; or one beat that met it said it, or its answer"
        );
        // The step's own thread out on it, and a measure that came
        // back failed: each is said as what it is.
        let mut stepped = Out::asked(Path::new("/data"), 100.0, By::Step);
        stepped.unanswered(105.0);
        let short = io::Error::other("short");
        assert_eq!(
            (
                stepped.unanswered(140.0),
                stepped.answered(150.0, Some(&short))
            ),
            (
                Some(format!(
                    "{warns}disk-guard: /data hasn't answered a measure for 40 s; until it \
                     does the guard's steps wait on it, and its status goes unstamped"
                )),
                Some(format!(
                    "{warns}disk-guard: /data failed its measure after 50 s: short"
                ))
            ),
            "a measure the step's own thread is out on isn't said with what waits on \
             it, or one that came back failed is said to have answered"
        );
    }

    // One disk that won't answer keeps no beat from the others, nor
    // the status from a step: a beat measures every disk the status
    // says but one a measure is out on, each with the status let
    // go, goes out on no disk another went out on, and measures
    // that disk again once its measure has returned. Held through a
    // measure, the status is found held here, where a step would
    // wait behind it for as long as the disk doesn't answer.
    #[test]
    fn a_beat_measures_each_disk_no_measure_is_out_on_with_the_status_let_go() {
        let (_home, mut guard) = of_two_disks();
        let beaten = Arc::clone(&guard.beaten);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (held, asks) = (Arc::clone(&beaten), Arc::clone(&asked));
        guard.measure_with(Arc::new(move |path| {
            let let_go = held.try_lock().is_ok();
            asks.lock().unwrap().push((path.to_owned(), let_go));
            Ok(room(60))
        }));
        let read = || {
            let status = beaten.lock().unwrap().status.clone().unwrap();
            let rooms: Vec<_> = status.filesystems.iter().map(|row| row.free).collect();
            (std::mem::take(&mut *asked.lock().unwrap()), rooms)
        };
        let out = Path::new("/one");
        let (asked_by, pacer) = (By::Heartbeat, By::Step);
        let began = [asked_by, pacer].map(|by| beaten.lock().unwrap().begins(out, 0.0, by));
        let mut beat = guard.beating();
        beat();
        let within = read();
        beaten.lock().unwrap().returned(out, asked_by);
        beat();
        let (one, two) = (PathBuf::from("/one"), PathBuf::from("/two"));
        assert_eq!(
            (began, within, read()),
            (
                [true, false],
                (vec![(two.clone(), true)], vec![50, 60]),
                (vec![(one, true), (two, true)], vec![60, 60]),
            ),
            "a beat went out on a disk another is out on, or didn't measure the other \
             disk the status says, or held the status through a measure, or didn't \
             measure the disk again once its measure had returned"
        );
    }

    // A beat lists its disks at once and goes out on each in turn,
    // so another's measure may go out on one in between: asked all
    // the same, one silent disk held both threads, and the first to
    // answer took the other's place among those out. Each thread's
    // beat, with the other's gone out on the second disk since. The
    // heartbeat's is held as out by hand: its thread goes out on
    // none while the step is out, and a case's one way into a beat
    // is its measure, which the step is out at.
    #[test]
    fn a_beat_leaves_a_disk_anothers_measure_went_out_on_since_it_asked() {
        type GoesOut = fn(&mut Beaten);
        let goes_out: [(By, GoesOut); 2] = [
            (By::Step, |held| {
                let two = Out::asked(Path::new("/two"), 0.0, By::Heartbeat);
                held.out.push(two);
            }),
            (By::Heartbeat, |held| {
                held.begins(Path::new("/two"), 0.0, By::Step);
            }),
        ];
        for (by, others) in goes_out {
            let (_home, mut guard) = of_two_disks();
            let beaten = Arc::clone(&guard.beaten);
            let asked = Arc::new(Mutex::new(Vec::new()));
            let (held, asks) = (Arc::clone(&beaten), Arc::clone(&asked));
            guard.measure_with(Arc::new(move |path| {
                asks.lock().unwrap().push(path.to_owned());
                others(&mut held.lock().unwrap());
                Ok(room(60))
            }));
            match by {
                By::Step => guard.beating()(),
                By::Heartbeat => guard.beats()(),
            }
            let mut beaten = beaten.lock().unwrap();
            let status = beaten.status.clone().unwrap();
            let rooms: Vec<_> = status.filesystems.iter().map(|row| row.free).collect();
            let out = !beaten.begins(Path::new("/two"), 1.0, by);
            assert_eq!(
                (std::mem::take(&mut *asked.lock().unwrap()), rooms, out),
                (vec![PathBuf::from("/one")], vec![60, 50], true),
                "a beat made by {by:?} measured a disk the other went out on once it \
                 had asked, or didn't measure the one before it, or held the other's \
                 disk as out no longer"
            );
        }
    }

    // The heartbeat's thread stamps the status so that a guard at
    // work reads as one. With the step's own thread out on a measure
    // the guard clears nothing: stamped all the while, a guard one
    // silent disk held for a day read as at work, where the desktop
    // called it silent while that measure held the status. It
    // measures no disk then, where a pacer's beat measures the
    // disks the heartbeat's thread isn't out on all the same; and
    // each once with nothing out, where a place won't say which
    // disk it is on as well: the case's places are on no disk,
    // which it holds itself to.
    #[test]
    fn the_heartbeats_thread_writes_nothing_while_the_steps_own_is_out_on_a_measure() {
        let (home, mut guard) = of_two_disks();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let asks = Arc::clone(&asked);
        guard.measure_with(Arc::new(move |path| {
            asks.lock().unwrap().push(path.to_owned());
            Ok(room(60))
        }));
        let (written, out) = (home.path().join("status.json"), Path::new("/one"));
        let (mut beat, mut pacers) = (guard.beats(), guard.beating());
        let mut within = Vec::new();
        for by in [By::Step, By::Heartbeat] {
            guard.beaten.lock().unwrap().begins(out, 0.0, by);
            // Each thread's beat, made while the other's is out.
            match by {
                By::Step => beat(),
                By::Heartbeat => pacers(),
            }
            within.push((
                std::mem::take(&mut *asked.lock().unwrap()),
                written.exists(),
            ));
            guard.beaten.lock().unwrap().returned(out, by);
        }
        beat();
        let (one, two) = (PathBuf::from("/one"), PathBuf::from("/two"));
        let unsaid = crate::pool::pool(&two).is_err();
        assert_eq!(
            (within, std::mem::take(&mut *asked.lock().unwrap()), unsaid),
            (
                vec![(vec![], false), (vec![two.clone()], true)],
                vec![one, two],
                true
            ),
            "the heartbeat's thread wrote a status, or measured a disk, while the \
             step's own was out on a measure; or a pacer's beat wrote none while the \
             heartbeat's was, or measured the disk that was out or not the other; or \
             a beat with nothing out measured a disk more than once or not at all; \
             or the case's place says which disk it is on, and so proves nothing of \
             one that won't"
        );
    }

    // A pass's pacer beats on the step's own thread, so a measure
    // its beat is out on is the step's: held as any beat's, the
    // heartbeat's thread went on stamping the status of a guard
    // that one silent disk kept from every step.
    #[test]
    fn a_pacers_beat_out_on_a_measure_is_the_steps_own_thread_out() {
        type Beat = Box<dyn FnMut() + Send>;
        let (home, mut guard) = of_two_disks();
        let heartbeat: Arc<Mutex<Option<Beat>>> = Arc::default();
        let (within, wrote) = (Arc::clone(&heartbeat), Arc::new(Mutex::new(None)));
        let (written, found) = (home.path().join("status.json"), Arc::clone(&wrote));
        guard.measure_with(Arc::new(move |_| {
            let beat = within.lock().unwrap().take();
            if let Some(mut beat) = beat {
                beat();
                *found.lock().unwrap() = Some(written.exists());
            }
            Ok(room(60))
        }));
        *heartbeat.lock().unwrap() = Some(guard.beats());
        guard.beating()();
        let after = home.path().join("status.json").exists();
        assert_eq!(
            (*wrote.lock().unwrap(), after),
            (Some(false), true),
            "the heartbeat's thread wrote a status while a pacer's beat was out on a \
             measure, or made no beat there; or the pacer's beat wrote none once its \
             measures had answered"
        );
    }

    // A forecast is a span from the status's last stamp, and a
    // measure is taken as of its own moment: uncounted down to it, a
    // forecast a failed measure set aside was said again late by as
    // long as lay between the stamp and the failure, and counted
    // down twice over from the stamp to the read. One said out that
    // comes back failed is said to have failed.
    #[test]
    fn a_measure_is_taken_with_each_forecast_counted_down_to_it() {
        let (_home, guard) = of_two_disks();
        let mut beaten = guard.beaten.lock().unwrap();
        let status = beaten.status.as_mut().unwrap();
        status.heartbeat = 1000.0;
        for disk in &mut status.filesystems {
            disk.forecast = Some(60.0);
        }
        let (judged, one) = (
            (&guard.config.bands, None),
            (Path::new("/one"), By::Heartbeat),
        );
        let short = Err(io::Error::other("short"));
        beaten.begins(one.0, 1000.0, one.1);
        for found in [1010.0, 1020.0] {
            beaten.asks(found, By::Step);
        }
        let failed = beaten.answered(one, (&short, Moment::now(1030.0)), judged);
        beaten.answered(one, (&Ok(room(50)), Moment::now(1035.0)), judged);
        let status = beaten.status.as_mut().unwrap();
        status.beats(1040.0);
        let warns = crate::WARNING_LEVEL;
        let forecasts: Vec<_> = (status.filesystems.iter().map(|disk| disk.forecast)).collect();
        assert_eq!(
            (forecasts, failed),
            (
                vec![Some(20.0), Some(20.0)],
                Some(format!(
                    "{warns}disk-guard: /one failed its measure after 30 s: short"
                ))
            ),
            "a forecast of a minute, set aside half a minute on by a measure that \
             failed and said again by one that read, isn't twenty seconds forty on, \
             or the other disk's, which no measure touched, isn't; or a measure \
             said out that came back failed isn't said to have"
        );
    }

    // A pass's own measure is told to the row of its disk alone,
    // and of a disk the status says no row of to nothing: told to
    // another's row, a pass's failure said a disk unmeasured that
    // measured, and kept for the journal with no row, it was
    // counted of a disk the status never said.
    #[test]
    fn a_passes_measure_is_told_to_its_disks_row_and_of_a_disk_with_no_row_to_nothing() {
        let (_home, guard) = of_two_disks();
        let short = Err(io::Error::other("short"));
        let told = |path: &str| {
            let (found, judged) = ((&short, Moment::now(10.0)), (&guard.config.bands, None));
            Beaten::told_by_pass(&guard.beaten, Path::new(path), found, judged);
            let beaten = guard.beaten.lock().unwrap();
            let rows = &beaten.status.as_ref().unwrap().filesystems;
            let unmeasured: Vec<_> = (rows.iter().map(|row| row.unmeasured.is_some())).collect();
            (unmeasured, beaten.missed != Missing::default())
        };
        assert_eq!(
            [told("/three"), told("/two")],
            [(vec![false, false], false), (vec![false, true], true)],
            "a pass's measure that failed was told to a row of a disk the status says \
             none of, or kept for the journal; or one of the second disk wasn't told \
             to its row alone and kept for the step's write to tell"
        );
    }

    // A measure that unwinds returns no answer to take: left held
    // as out, its disk was measured by no beat after it for as long
    // as the guard ran. The thread it unwinds ends with it, so the
    // beat after is another's: a pass's pacer's, where the
    // heartbeat's own thread went.
    #[test]
    fn a_disk_whose_measure_unwound_is_measured_by_the_beat_after() {
        let (_home, mut guard) = of_two_disks();
        let asked = Arc::new(AtomicU32::new(0));
        let asks = Arc::clone(&asked);
        guard.measure_with(Arc::new(move |_| {
            let nth = asks.fetch_add(1, Ordering::Relaxed);
            assert!(
                nth > 0,
                "the first measure unwinds, as the case means it to"
            );
            Ok(room(60))
        }));
        let mut beat = guard.beating();
        let unwound = catch_unwind(AssertUnwindSafe(&mut beat)).is_err();
        beat();
        assert_eq!(
            (unwound, asked.load(Ordering::Relaxed)),
            (true, 3),
            "the first measure didn't unwind, or the beat after it didn't measure both \
             disks, the one whose measure unwound among them"
        );
    }

    // Asked with the status let go, a beat's answer can reach the
    // status after a pass's own measure was told or a step wrote:
    // taken all the same, a failure from before that read said the
    // disk unmeasured, and a read from before a failure said it
    // measured, each counted or ending what the beats missed.
    #[test]
    fn an_answer_that_finds_a_newer_word_of_its_disk_says_nothing() {
        let bands = Bands {
            filling: Size::Percent(30.0),
            nearly_full: Size::Percent(16.0),
            critically_full: Size::Percent(5.0),
            target: Size::Percent(40.0),
        };
        let taken = |failed: Option<(u32, u32)>, reads: bool, turn: u32| {
            let room = Space {
                total: 1000,
                free: 400,
                btrfs: None,
            };
            let found = reads
                .then_some(room)
                .ok_or_else(|| io::Error::other("short"));
            let (mut missing, mut disk) = (Missing::default(), row(500, 50, failed));
            takes(&mut missing, &mut disk, (&found, at(turn)), (&bands, None));
            let counted = missing != Missing::default();
            (disk.free, disk.unmeasured.is_some(), counted)
        };
        assert_eq!(
            [
                // A failure and a read from before the row's own read.
                taken(None, false, 40),
                taken(None, true, 40),
                // A read from before the row's last failure.
                taken(Some((55, 60)), true, 58),
                // And each made after the row's word, which stands.
                taken(None, false, 70),
                taken(Some((55, 60)), true, 70),
            ],
            [
                (500, false, false),
                (500, false, false),
                (500, true, false),
                (500, true, true),
                (400, false, false),
            ],
            "a measure's answer wasn't left unsaid where the row holds a newer read or \
             failure, or wasn't taken where it is the newer: the room, whether the disk \
             is unmeasured, and whether a failure is kept for the journal"
        );
    }
}
