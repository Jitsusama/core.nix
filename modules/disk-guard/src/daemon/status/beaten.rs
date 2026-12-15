//! The status the beats keep between a step's writes, what their
//! measures and a pass's own are told to it, and the disk a beat is
//! out measuring.

use super::super::unmeasured::{Missing, Moment, Unmeasured};
use super::{FilesystemStatus, Status};
use crate::WARNING_LEVEL;
use crate::band::Space;
use crate::words::span;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The status a step last wrote, none until this guard has written
/// one, which each beat writes again fresh; what those beats
/// couldn't measure since, for the next step's write to tell; and
/// the disk one of them is out measuring.
#[derive(Default)]
pub(in crate::daemon) struct Beaten {
    pub(in crate::daemon) status: Option<Status>,
    pub(in crate::daemon) missed: Missing,
    out: Option<Out>,
}

/// What a beat needs beside the status to take a measure: the
/// bands a disk is judged by, and the home its words leave out.
type Judged<'a> = (&'a crate::config::Bands, Option<&'a Path>);

/// What a measure found, and its place among the guard's measures.
type Found<'a> = (&'a io::Result<Space>, Moment);

/// The disk at `path` a beat asked at `since` and hasn't heard of,
/// and whether a beat made since has said so.
struct Out {
    path: PathBuf,
    since: f64,
    said: bool,
}

impl Out {
    fn asked(path: &Path, since: f64) -> Out {
        Out {
            path: path.to_owned(),
            since,
            said: false,
        }
    }

    /// What the first beat to find it out at `now` says of it: said
    /// by none, a guard whose beats measure nothing for as long as
    /// one disk doesn't answer had no line naming the disk.
    fn unanswered(&mut self, now: f64) -> Option<String> {
        if std::mem::replace(&mut self.said, true) {
            return None;
        }
        let (path, lasted) = (self.path.display(), span(now - self.since));
        Some(format!(
            "{WARNING_LEVEL}disk-guard: measuring {path}: unanswered for {lasted}; until \
             it answers no beat measures a disk"
        ))
    }

    /// What is said as it answers at `now`, where it was said out.
    fn answered(self, now: f64) -> Option<String> {
        let (path, lasted) = (self.path.display(), span(now - self.since));
        self.said
            .then(|| format!("disk-guard: measuring {path}: answered after {lasted}"))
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
    /// Begins a beat at `now`: stamps the status, and answers each
    /// disk it says for the beat to measure with the status let go,
    /// the first held as out. Where another beat's measure is out
    /// still it answers none, since a second asked of a disk that
    /// won't answer holds its thread as well, a pass's own among
    /// them; and with none, the line to say of it, once.
    pub(super) fn asks(&mut self, now: f64) -> (Vec<PathBuf>, Option<String>) {
        let mut asked = Vec::new();
        if let Some(status) = self.status.as_mut() {
            status.beats(now);
            let disks = status.filesystems.iter();
            asked.extend(disks.map(|disk| disk.path.clone()));
        }
        if let Some(out) = self.out.as_mut() {
            return (Vec::new(), out.unanswered(now));
        }
        self.out = asked.first().map(|path| Out::asked(path, now));
        (asked, None)
    }

    /// Takes what the beat's measure of the disk at `path` found,
    /// holds `next` as the one out after it, and answers what is
    /// said of a measure that was said out.
    pub(super) fn answered(
        &mut self,
        path: &Path,
        found: Found,
        next: Option<&PathBuf>,
        judged: Judged,
    ) -> Option<String> {
        let (_, at) = found;
        let said = self.out.take().and_then(|out| out.answered(at.wall));
        self.out = next.map(|path| Out::asked(path, at.wall));
        self.told(path, found, judged);
        said
    }

    /// Tells the row of the disk at `path`, where the status has
    /// one, what a measure of it found.
    fn told(&mut self, path: &Path, found: Found, judged: Judged) {
        let Beaten { status, missed, .. } = self;
        let said = |filesystem: &&mut FilesystemStatus| filesystem.path == path;
        let filesystems = status.iter_mut().flat_map(|status| &mut status.filesystems);
        if let Some(filesystem) = filesystems.into_iter().find(said) {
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

/// Takes a measure of the disk `filesystem` says, as every beat's
/// is taken: it is said measured or unmeasured from then, and a
/// failure is kept for the next step's write to tell. One that finds
/// a newer word of the disk says nothing: asked with the status let
/// go, its answer can come after a pass's own measure was told or a
/// step wrote.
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
    use super::super::weighed::row;
    use super::{Out, takes};
    use crate::band::Space;
    use crate::config::Bands;
    use crate::daemon::tests::at;
    use crate::daemon::unmeasured::Missing;
    use crate::units::Size;
    use std::io;
    use std::path::Path;

    // A guard whose beats measure nothing while one disk doesn't
    // answer says which disk and for how long, at the first beat to
    // find it so and not at each; and that it answered, only where
    // it was said not to.
    #[test]
    fn a_measure_found_out_is_said_once_and_its_answer_after() {
        let mut out = Out::asked(Path::new("/data"), 100.0);
        let said = [
            out.unanswered(112.0),
            out.unanswered(124.0),
            out.answered(130.0),
        ];
        let unsaid = Out::asked(Path::new("/data"), 100.0).answered(130.0);
        let warns = crate::WARNING_LEVEL;
        let unanswered = format!(
            "{warns}disk-guard: measuring /data: unanswered for 12 s; until it answers no \
             beat measures a disk"
        );
        let answered = "disk-guard: measuring /data: answered after 30 s".to_owned();
        assert_eq!(
            (said, unsaid),
            ([Some(unanswered), None, Some(answered)], None),
            "a measure found out isn't said once, as a warning with its disk and for how \
             long, with its answer said after; or an answer is said of one never said out"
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
