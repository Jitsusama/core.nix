//! The status the beats keep between a step's writes, what their
//! measures and a pass's own are told to it, and the disks a measure
//! is out on, a beat's or the step's own.

use super::super::unmeasured::{Missing, Moment, Unmeasured};
use super::super::wall_now;
use super::out::{Asking, By, Lay, Out};
use super::run::Run;
use super::{FilesystemStatus, Status};
use crate::band::Space;
use crate::filesystem::Measure;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

mod kept;
#[cfg(test)]
mod seen;

/// The status a step last wrote, none until this guard has written
/// one, which each beat writes again fresh; what those beats
/// couldn't measure since, for the next step's write to tell; and
/// each disk a measure is out on.
#[derive(Default)]
pub(in crate::daemon) struct Beaten {
    pub(in crate::daemon) status: Option<Status>,
    pub(in crate::daemon) missed: Missing,
    out: Vec<Out>,
    /// The heartbeat's beats since one found the step out.
    stepless: Run,
    /// Which watched disk each folder the step asks lies on.
    pub(in crate::daemon) lay: Lay,
}

/// What a beat needs beside the status to take a measure: the
/// bands a disk is judged by, and the home its words leave out.
type Judged<'a> = (&'a crate::config::Bands, Option<&'a Path>);

/// What a measure found, and its place among the guard's measures.
type Found<'a> = (&'a io::Result<Space>, Moment);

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
    /// the disk that kept a guard from its first status. Its
    /// beats from one that finds the step out, the step's thread
    /// reaching neither its status nor a beat of a pass between
    /// them, are a run (`Run`), named with what the step is out
    /// on then, though the beat before found another
    /// (`Out::found_in_run`), and said over once that thread
    /// reaches either; a pacer's beat is the step's thread at
    /// work, counted as it begins.
    /// Only the other's is heeded: a thread makes its measures
    /// one after another, so none of its own is out as its beat
    /// asks.
    pub(super) fn asks(&mut self, now: f64, by: By) -> (Vec<PathBuf>, Vec<String>) {
        let Beaten {
            status,
            out,
            stepless,
            ..
        } = self;
        let (mut asked, mut said) = (Vec::new(), Vec::new());
        let stepped = out.iter().any(|out| out.by == By::Step);
        if by == By::Step {
            stepless.worked();
        } else {
            let (run, ended) = stepless.beats(stepped, now);
            said.extend(ended);
            for out in out.iter_mut().filter(|out| out.by == By::Step) {
                let found = out.unanswered(now);
                let named = run.and_then(|run| out.found_in_run(now, run));
                if let (Some(run), Some(_)) = (run, &named) {
                    stepless.named(Run::warns(run));
                }
                said.extend(found.or(named));
            }
            if stepped {
                return (asked, said);
            }
        }
        for disk in status.iter().flat_map(|status| &status.filesystems) {
            let others = |out: &&mut Out| out.by != by && out.path == disk.path && out.is_out();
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
        let (goes, follows) = self.begun(path, now, by);
        if let Some(follows) = follows {
            say!("{follows}");
        }
        goes
    }

    /// `begins`, with what a pacer's beat says as it goes out
    /// (`steps`) handed back unsaid. It is the step's own thread
    /// as the step's measure is: out behind the heartbeat's thread
    /// with no line, on a row beside the one that thread waits on,
    /// it left no beat to name either disk.
    pub(super) fn begun(&mut self, path: &Path, now: f64, by: By) -> (bool, Option<String>) {
        let others = |out: &Out| out.by != by && (by == By::Heartbeat || out.path == path);
        if self.out.iter().any(|out| others(out) && out.is_out()) {
            return (false, None);
        }
        match by {
            By::Step => (true, self.steps((path, Asking::Room), now)),
            By::Heartbeat => {
                // Its measure says itself answered with no hold of
                // the status (`Asked::answered`), as its keepers
                // say themselves done.
                let out = Out::asked(path, now, by);
                self.out.push(out.ended_by(&Arc::default()));
                (true, None)
            }
        }
    }

    /// Holds the step's own `asking` of the disk at `path` as out
    /// from `now`, and answers what the step says where the
    /// heartbeat's thread is out on a measure (`Out::followed`).
    /// The step goes out whoever else is, as it gives up no
    /// measure, and where its disk won't answer either no beat is
    /// left to name one: the heartbeat's thread, first to a silent
    /// disk, was followed out by the step, and the guard went
    /// silent with no line of which disk.
    pub(super) fn steps(&mut self, (path, asking): (&Path, Asking), now: f64) -> Option<String> {
        let heartbeats = |out: &&mut Out| out.by == By::Heartbeat && out.is_out();
        let other = self.out.iter_mut().find(heartbeats);
        let said = other.and_then(|other| other.followed((path, asking), &self.lay, now));
        self.out.push(Out::asked(path, now, By::Step).of(asking));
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

    /// Whether the step is out on what it asks, a measure or a
    /// folder's lookup, and the guard clears nothing until it
    /// answers.
    pub(in crate::daemon) fn waits(&self) -> bool {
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

    /// Holds `beaten` for the step's thread to write its status,
    /// counted as that thread reaching it whether it then writes
    /// or not (`Run`).
    pub(super) fn stepped(beaten: &Mutex<Beaten>) -> MutexGuard<'_, Beaten> {
        let mut beaten = beaten.lock().unwrap_or_else(PoisonError::into_inner);
        beaten.stepless.worked();
        beaten
    }
}

/// A disk a measure is out on, which is held as out no longer
/// where its measure unwinds: left so, no beat after measured it,
/// and the step's own left the status unstamped for good. An answer
/// is taken by the asker itself, with the status held. Its last
/// field is what a measure of the heartbeat's thread says itself
/// answered by (`Asked::answered`).
pub(super) struct Asked<'a>(&'a Mutex<Beaten>, &'a Path, By, Option<Arc<AtomicBool>>);

impl<'a> Asked<'a> {
    /// Holds the disk at `path` as out to a beat's measure made
    /// `by`, from now, or answers nothing where the beat isn't to
    /// measure it (`Beaten::begins`).
    pub(super) fn by_beat(beaten: &'a Mutex<Beaten>, path: &'a Path, by: By) -> Option<Self> {
        let mut held = beaten.lock().unwrap_or_else(PoisonError::into_inner);
        if !held.begins(path, wall_now(), by) {
            return None;
        }
        // What `begins` listed, last and in this hold of the
        // status, so nothing has moved it.
        let done = held.out.last().and_then(Out::done);
        Some(Asked(beaten, path, by, done))
    }

    /// Says the measure answered, and answers its moment, with no
    /// hold of the status: the heartbeat's thread waits for the status
    /// to take its answer in, behind a step that holds it through
    /// its own write and may take it again first. Found out on
    /// the disk all that while, a measure that had returned was
    /// warned of as unanswered by the step that went out after
    /// it, said answered after no time at all, and kept a pacer's
    /// beat from the disk (`Out::is_out`). A pacer's beat says
    /// nothing so: it is the step's own thread, which the
    /// heartbeat's waits on while it is listed. The measure is
    /// numbered before it is said answered: said first, a
    /// pacer's measure let in by it could be numbered the
    /// earlier, and its newer word lost to this one.
    pub(super) fn answered(&self) -> Moment {
        let at = Moment::now(wall_now());
        if let Some(done) = &self.3 {
            done.store(true, Ordering::Release);
        }
        at
    }
}

impl Drop for Asked<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let mut beaten = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            beaten.returned(self.1, self.2);
        }
    }
}

/// Asks the disk at `path` what the step's own thread asks of it,
/// its room, which disk a folder lies on or a write into the
/// guard's state, held as out for as long as it is asked, as a
/// pacer's beat is. A step waits on what
/// it asks with nothing else to do, so while one is out the
/// heartbeat's thread writes no status, asks no disk and names
/// that one at its second beat to find it so. Held as out by
/// nothing, a guard a silent disk kept at its own measure, or at
/// the look for a folder's disk it makes before any, was stamped
/// as at work for good, and no line said which disk: the commonest
/// way to be held, since a guard with no pass at work asks each
/// disk every step. What is said of its answer is said with the
/// status held, as a beat's is.
pub(in crate::daemon) fn held_as_out<T>(
    beaten: &Mutex<Beaten>,
    asked: (&Path, Asking),
    ask: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    let says = |out: Out, now, found: &io::Result<T>| out.answered(now, found.as_ref().err());
    held_saying(beaten, asked, ask, says)
}

/// `held_as_out`, of a watch's look for the disk the folder at
/// `path` lies on: one that finds no folder where the last watch
/// found one (`was`) is said so as it answers, where it was said
/// out (`Out::looked`).
pub(in crate::daemon) fn looked_as_out(
    beaten: &Mutex<Beaten>,
    (path, was): (&Path, bool),
    look: impl FnOnce() -> io::Result<Option<u64>>,
) -> io::Result<Option<u64>> {
    let says = |out: Out, now, found: &io::Result<Option<u64>>| out.looked(now, found, was);
    held_saying(beaten, (path, Asking::Place), look, says)
}

/// `held_as_out`, with what is said of the asking as it returns,
/// where it was said out, worked out by `says` from what it found.
fn held_saying<T>(
    beaten: &Mutex<Beaten>,
    asked: (&Path, Asking),
    ask: impl FnOnce() -> io::Result<T>,
    says: impl FnOnce(Out, f64, &io::Result<T>) -> Option<String>,
) -> io::Result<T> {
    let held = || beaten.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(follows) = held().steps(asked, wall_now()) {
        say!("{follows}");
    }
    let _unwound = Asked(beaten, asked.0, By::Step, None);
    let found = ask();
    let (mut beaten, now) = (held(), wall_now());
    let out = beaten.returned(asked.0, By::Step);
    if let Some(answered) = out.and_then(|out| says(out, now, &found)) {
        say!("{answered}");
    }
    found
}

/// The guard's `measure` as the step makes it, of a disk at its own
/// beginning, through its pass and for whoever it answers: held as
/// out for as long as the disk is asked (`held_as_out`).
pub(in crate::daemon) fn stepping(beaten: &Arc<Mutex<Beaten>>, measure: &Measure) -> Measure {
    let (beaten, measure) = (Arc::clone(beaten), Arc::clone(measure));
    Arc::new(move |path| held_as_out(&beaten, (path, Asking::Room), || measure(path)))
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
mod tests;
