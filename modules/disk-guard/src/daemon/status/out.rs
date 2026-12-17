//! A disk a measure is out on: whose measure it is, what a beat
//! that finds it so says of it, what is said as it answers, and
//! what the step says as it goes out behind the heartbeat's.

mod lay;

use super::run::Run;
use crate::WARNING_LEVEL;
use crate::words::span;
pub(in crate::daemon) use lay::Lay;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whose measure of a disk is out: the step's, which is each the
/// step's own thread makes or waits on, its own of a disk, its
/// pass's and its pacer's beats; or the heartbeat's thread's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::daemon) enum By {
    Step,
    Heartbeat,
}

/// What a disk is asked: its room; which disk a folder lies on,
/// which a step looks up of each folder before it measures any
/// and of others as it goes; which disk a file a writer has open
/// lies on; or
/// to take a write into the guard's state, a keeper's of the
/// heartbeat's thread or a resting pass's probe. A line names
/// which, so that a folder that won't be looked up, or a state
/// that takes no write, isn't said to wait on a measure nobody
/// made. A writer's file is a kind of its own: its name is the
/// writer's to give, of a file that may be gone or another
/// namespace's, so a line says whose it is and reads no disk
/// from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::daemon) enum Asking {
    Room,
    Place,
    Open,
    Write,
}

impl Asking {
    /// What was asked, what the step does as it asks it, and what
    /// was asked with how it bears on its path.
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Asking::Room => ("measure", "measures", "measure of"),
            Asking::Place => ("lookup", "looks up", "lookup of"),
            Asking::Open => (
                "lookup",
                "looks up a writer's open file",
                "lookup of a writer's open file",
            ),
            Asking::Write => ("write", "writes into", "write into"),
        }
    }
}

/// How long the heartbeat's measure of a disk is out before a step
/// that goes out behind it warns of the disk. Sooner, the two have
/// only met, as they do on disks that answer: a resting pass
/// measures about once a second, and a heartbeat's measure is out
/// for as long as its disk takes.
const MET: f64 = 1.0;

/// The disk at `path` asked at `since` and not heard of, how many
/// beats made since have found it so, whose asking it is, what
/// it was asked, and what the step has said as it followed it
/// out: each kind of asking, with whether it was of this very
/// disk and whether it was said as a warning. An asker that says
/// itself done before it has the status to be let go in does so
/// by `done`, where it has one.
pub(super) struct Out {
    pub(super) path: PathBuf,
    since: f64,
    found: u32,
    pub(super) by: By,
    pub(super) asking: Asking,
    followed: Vec<(Asking, bool, bool)>,
    done: Option<Arc<AtomicBool>>,
}

impl Out {
    pub(super) fn asked(path: &Path, since: f64, by: By) -> Out {
        Out {
            path: path.to_owned(),
            since,
            found: 0,
            by,
            asking: Asking::Room,
            followed: Vec::new(),
            done: None,
        }
    }

    /// This asking as one of `asking`, where it isn't of its room.
    pub(super) fn of(self, asking: Asking) -> Out {
        Out { asking, ..self }
    }

    /// This asking as one whose asker says itself done by `done`,
    /// with no hold of the status.
    pub(super) fn ended_by(self, done: &Arc<AtomicBool>) -> Out {
        let done = Some(Arc::clone(done));
        Out { done, ..self }
    }

    /// What its asker says itself done by, where it has one.
    pub(super) fn done(&self) -> Option<Arc<AtomicBool>> {
        self.done.clone()
    }

    /// Whether its asker is out on it still: not once that has
    /// said itself done, though it is listed until its asker has
    /// the status to be let go in. The step holds the status
    /// through its write of it, on a disk that may take seconds,
    /// and may hold it again for its next asking before a thread
    /// that waited is given it: found out all that while, a
    /// write that had returned was warned of as unanswered, and
    /// said back after as long as the step's own write took; and
    /// a measure of the heartbeat's thread that had answered was
    /// warned of the same way, and kept a pacer's beat from its
    /// disk.
    pub(super) fn is_out(&self) -> bool {
        let done = |done: &Arc<AtomicBool>| done.load(Ordering::Acquire);
        !self.done.as_ref().is_some_and(done)
    }

    /// Its path as a line that opens with it names it. A writer's
    /// file is said as one before its name: the name is the
    /// writer's to give, and first on the line, its words read as
    /// the guard's own.
    fn named(&self) -> String {
        let path = crate::said(&self.path);
        match self.asking {
            Asking::Open => format!("a writer's open file {path}"),
            Asking::Room | Asking::Place | Asking::Write => path,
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
    pub(super) fn unanswered(&mut self, now: f64) -> Option<String> {
        self.found = self.found.saturating_add(1);
        let asked = self.asking.words().0;
        let waits = match self.by {
            By::Step => "the guard's steps wait on it, and its status goes unstamped",
            By::Heartbeat => "no beat measures it",
        };
        // Its path is worked out for a line alone, here and where it
        // returns: nearly every asking is said nothing of.
        (self.found == 2).then(|| {
            let (path, lasted) = (self.named(), span(now - self.since));
            format!(
                "{WARNING_LEVEL}disk-guard: {path} hasn't answered a {asked} for \
                 {lasted}; until it does {waits}"
            )
        })
    }

    /// What a beat of the heartbeat's that names a run (`Run`),
    /// begun at `since`, `out` of whose last `beats` found the
    /// step out (`Run::beats`), says at `now`, where this asking
    /// is another than the beat before found: each asking is out
    /// by itself, and a step whose folders took seconds each to
    /// look up was found out at every beat on another, its
    /// status reached at none and no line of any. Said of the run
    /// and not of this asking, whose answer ends nothing: said to
    /// have answered, the run read as over with the step out
    /// still. The run began no later than `since`, so the line
    /// says at least that long. A warning where more than half
    /// those beats found the step out (`Run::warns`), and a
    /// plain line otherwise: a guard at
    /// work in a survey reaches no status for minutes, and two
    /// beats of many that each met an asking of its, warned of,
    /// read as a guard held.
    pub(super) fn found_in_run(&self, now: f64, run: (u32, u32, f64)) -> Option<String> {
        if self.found != 1 {
            return None;
        }
        let (out, beats, since) = run;
        let (path, lasted) = (crate::said(&self.path), span(now - self.since));
        let asked = self.asking.words().2;
        let level = ["", WARNING_LEVEL][usize::from(Run::warns(run))];
        Some(format!(
            "{level}disk-guard: the heartbeat's thread found the step out at \
             {out} of its last {beats} beats, the step's thread having reached \
             neither its status nor a beat of a pass for at least {}: it is out \
             now on a {asked} {path}, for {lasted}",
            span(now - since)
        ))
    }

    /// What is said as its measure returns at `now`, where it was
    /// said out: that it answered, or that it `failed` and why, as a
    /// warning. A disk that stops answering ends on a failure more
    /// often than on a read, and said to have answered, its outage
    /// read as over.
    pub(super) fn answered(self, now: f64, failed: Option<&io::Error>) -> Option<String> {
        let asked = self.asking.words().0;
        (self.found >= 2).then(|| {
            let (path, lasted) = (self.named(), span(now - self.since));
            match failed {
                None => format!("disk-guard: {path} answered its {asked} after {lasted}"),
                Some(why) => format!(
                    "{WARNING_LEVEL}disk-guard: {path} failed its {asked} after {lasted}: \
                     {why}"
                ),
            }
        })
    }

    /// What is said as a look for the disk a folder lies on
    /// returns at `now`, where it was said out: what any asking's
    /// answer is (`answered`), but that a look which `found` no
    /// folder where the last watch found one (`was`) says the
    /// folder is one no longer, as a warning. An automount that
    /// lets a folder go answers so after minutes, and a disk no
    /// other folder of the guard's is found on then leaves what
    /// it watches, with no line of its own where no failure of
    /// it is open: said to have answered, the last word of that
    /// folder read as a disk that was back. A folder the last
    /// watch found none at didn't go: a source names folders
    /// many a machine has none of, and such a look answers as
    /// any does.
    pub(super) fn looked(
        self,
        now: f64,
        found: &io::Result<Option<u64>>,
        was: bool,
    ) -> Option<String> {
        if !(was && matches!(found, Ok(None))) {
            return self.answered(now, found.as_ref().err());
        }
        (self.found >= 2).then(|| {
            let (path, lasted) = (self.named(), span(now - self.since));
            format!(
                "{WARNING_LEVEL}disk-guard: {path} is a folder no longer: its lookup \
                 found none after {lasted}"
            )
        })
    }

    /// What is said as the heartbeat's thread is done keeping at
    /// `now`, where its write was said out: that it is back from
    /// it, and not that the write answered, since a keeper says
    /// its own failure and hands none back.
    pub(super) fn back(self, now: f64) -> Option<String> {
        let asked = self.asking.words().2;
        (self.found >= 2).then(|| {
            let (path, lasted) = (crate::said(&self.path), span(now - self.since));
            format!(
                "disk-guard: the heartbeat's thread is back from its {asked} {path} after \
                 {lasted}"
            )
        })
    }

    /// What the step says as it goes out `asking` the disk at `path`
    /// at `now` behind this measure, the heartbeat's: the step gives
    /// up no measure, so where neither answers no beat is left to
    /// count a disk out, and this is the guard's last word. Said
    /// as a warning once the measure is `MET` out, with its answer
    /// said after. Sooner it is said plainly that the two met,
    /// which they do on disks that answer: warned of there, a slow
    /// disk was said silent at every beat. Either is said of the
    /// first folder the step looks up and of the first disk it
    /// measures, and once more of each as it comes to the silent
    /// disk: its measure, and the first folder it looks up that
    /// the step last found on that disk (`lay`), the one it is
    /// held at. After either, none beside it is named of that
    /// kind: four lines at the most of each kind of asking,
    /// however many folders and disks a step asks, and no plain
    /// line once any was a warning. A write into the state is on
    /// the silent disk as a folder is, where a pass's probe found
    /// it there; and what the step asks is of the heartbeat's
    /// disk too where that thread is out on a write into a state
    /// so found. What is found on no disk is said as beside the
    /// silent one, which holds whichever disk it lies on. Said
    /// of each, a disk
    /// slow at one measure was warned of once for every folder
    /// the guard watches, each line naming a folder that answered.
    /// So the last word names the silent disk, and what the step
    /// is held at only where that is the first it asked of its
    /// kind, beside the silent disk or of it. Said of a measure a
    /// pacer's second beat has named
    /// too: that line says no beat measures the disk, and nothing
    /// of a step held beside it. A writer's open file is under no
    /// disk by its name, whatever a watch noted of that name, so
    /// every writer's
    /// file asked while this is out shares a plain line and a
    /// warning, each naming the first asked then: the last word
    /// may name a file that answered, or another writer's.
    pub(super) fn followed(
        &mut self,
        (path, asking): (&Path, Asking),
        lay: &Lay,
        now: f64,
    ) -> Option<String> {
        let warns = now - self.since >= MET;
        let shared = if asking == Asking::Open {
            // Its name says nothing of where it lies.
            None
        } else {
            lay.shared((&self.path, self.asking), (path, asking))
        };
        let (onto, asked) = (shared.is_some(), crate::said(path));
        // A folder or a state is named whichever it is: only what
        // the heartbeat's thread asks of its path, the disk's room
        // or a write into the state, is asked of it "too".
        let whom = match shared {
            None => asked,
            Some(_) if self.path == path && self.asking == asking => "it too".to_owned(),
            Some(_) if self.path == path => format!("{asked} itself"),
            Some(disk) if disk == self.path => format!("{asked} on it"),
            Some(disk) if disk == path => format!("{asked}, the disk it lies on"),
            Some(_) => format!("{asked} on the same disk"),
        };
        let told = |&(asked, of_it, warned): &(Asking, bool, bool)| {
            (warned && !warns) || (asked == asking && warned == warns && (of_it || !onto))
        };
        if self.followed.iter().any(told) {
            return None;
        }
        self.followed.push((asking, onto, warns));
        let silent = crate::said(&self.path);
        let (asks, (its, _, its_of)) = (asking.words().1, self.asking.words());
        let idle = "the guard does nothing, and its status goes unstamped";
        if !warns {
            let should = ["should neither answer", "should it not answer"][usize::from(onto)];
            return Some(format!(
                "disk-guard: the heartbeat's {its_of} {silent} is out as the step \
                 {asks} {whom}: {should}, {idle}"
            ));
        }
        self.found = self.found.max(2);
        let until = ["while neither answers", "until it answers"][usize::from(onto)];
        Some(format!(
            "{WARNING_LEVEL}disk-guard: {silent} hasn't answered the heartbeat's {its} \
             for {}, and the step now {asks} {whom}: {until} {idle}",
            span(now - self.since)
        ))
    }
}

#[cfg(test)]
mod tests;
