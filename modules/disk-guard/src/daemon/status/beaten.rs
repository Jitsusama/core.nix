//! The status the beats keep between a step's writes, and what
//! their measures and a pass's own are told to it.

use super::super::unmeasured::Missing;
use super::super::wall_now;
use super::{FilesystemStatus, Status};
use crate::band::Space;
use std::io;
use std::path::Path;
use std::sync::{Mutex, TryLockError};

/// The status a step last wrote, none until this guard has written
/// one, which each beat writes again fresh; and what those beats
/// couldn't measure since, for the next step's write to tell.
#[derive(Default)]
pub(in crate::daemon) struct Beaten {
    pub(in crate::daemon) status: Option<Status>,
    pub(in crate::daemon) missed: Missing,
}

/// What a beat needs beside the status to take a measure: the
/// bands a disk is judged by, and the home its words leave out.
type Judged<'a> = (&'a crate::config::Bands, Option<&'a Path>);

impl Beaten {
    /// Takes a measure `found` of the disk `filesystem` says at
    /// `now`, as every beat's is taken: it is said measured or
    /// unmeasured from then, and a failure is kept for the next
    /// step's write to tell.
    pub(super) fn takes(
        missed: &mut Missing,
        filesystem: &mut FilesystemStatus,
        found: &io::Result<Space>,
        (bands, home): Judged,
        now: f64,
    ) {
        missed.beat(&filesystem.path, found.as_ref().err(), now);
        match found {
            Ok(space) => filesystem.measured(space, bands, now, home),
            Err(error) => filesystem.unread(error, now, home),
        }
    }

    /// Tells `beaten` what a pass's own measure `found` of its disk
    /// at `path`, as a beat's is told, in memory alone: the beat
    /// after writes it. Untold, a pass's read ended no outage the
    /// beats held, so the next was dated from their last failure and
    /// not its first, and a pass's failed measure was no word until
    /// the step after. It gives way where the status is in other
    /// hands, as a beat does.
    pub(in crate::daemon) fn told_by_pass(
        beaten: &Mutex<Beaten>,
        path: &Path,
        found: &io::Result<Space>,
        judged: Judged,
    ) {
        let mut beaten = match beaten.try_lock() {
            Ok(beaten) => beaten,
            Err(TryLockError::Poisoned(left)) => left.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        let Beaten { status, missed } = &mut *beaten;
        let said = |filesystem: &&mut FilesystemStatus| filesystem.path == path;
        let filesystems = status.iter_mut().flat_map(|status| &mut status.filesystems);
        if let Some(filesystem) = filesystems.into_iter().find(said) {
            Beaten::takes(missed, filesystem, found, judged, wall_now());
        }
    }
}
