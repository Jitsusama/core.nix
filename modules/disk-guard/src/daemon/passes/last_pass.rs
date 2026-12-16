//! What the status keeps of a pass that ended, and which later pass
//! ends what one that failed told, apart from `status` and `passes`,
//! which are each near 800 lines.

use super::super::{Moment, Watched};
use crate::band::{Band, Space, Thresholds};
use crate::config::Bands;
use crate::giving_way::Way;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The last pass that ended, as the status keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LastPass {
    pub at: f64,
    #[serde(serialize_with = "crate::state::paths::shown")]
    pub path: PathBuf,
    pub band: Band,
    pub end: String,
    pub freed: u64,
    /// What it took, as listed, and never measured.
    pub unmeasured: u64,
    /// How it went wrong, if it's a pass that ought to be told.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failing: Option<crate::pass::Failing>,
    /// What it gave way to, where it ended for another disk grown
    /// short of room, a thaw or a writers' hold: such a pass stopped
    /// as it is meant to, and without this its notice reads «The
    /// guard stopped» for as long as a call keeps the next pass off.
    /// The status says it under two keys, and neither where it gave
    /// way to nothing: `gave_way`, the words a pass's line says, and
    /// `way`, which kind of thing that was in a word, for a reader
    /// that words it itself as the bar does. Kept as one thing, so no
    /// status says the words and no kind, which reads as an earlier
    /// guard's.
    #[serde(flatten)]
    pub gave_way: Option<Way>,
    /// The worst band a measure of the pass's own found its disk in,
    /// where it measured. The status's band of the disk is by the last
    /// of those measures once the pass ends, and a disk can fill and
    /// ease under one; `band` holds the pass's aim as well. So a
    /// notice tells a pass by the worse of this and the status's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<Band>,
}

impl Watched {
    /// Its room and its band as the status says them: as a pass of
    /// this step left them where one measured, and as the step
    /// measured them otherwise. None of a disk the step couldn't
    /// measure, which is said as last measured (`told_by`).
    pub(in crate::daemon) fn as_left(&self) -> Option<(Space, Band)> {
        let stepped = (self.space?, self.band);
        Some(self.left.unwrap_or(stepped))
    }

    /// Spends what a pass left for the band a step's measure moves
    /// from: the one that pass left, the newer and the one the status
    /// said, or the last step's own where none left one.
    pub(in crate::daemon) fn spend_left(&mut self) -> Band {
        self.left.take().map_or(self.band, |(_, band)| band)
    }

    /// Its band as last known, by a step's measure or a pass's since,
    /// which a thaw judges by, and whoever must tell a disk nothing
    /// has measured from a healthy one. None where nothing has
    /// measured it yet, as a guard just started finds a disk it
    /// can't measure: the band it starts in stands for no measure,
    /// and thawed by it a writer would fill a disk that may be
    /// full.
    pub(in crate::daemon) fn known_band(&self) -> Option<Band> {
        self.as_left().or(self.left).map(|(_, band)| band)
    }

    /// Its room as the step measured it, or as last left where the
    /// step couldn't, which its size and what it holds are read from
    /// by whoever weighs it beside the other disks: left out for one
    /// failed measure, a disk known short was no disk at all to a
    /// pass elsewhere, and read as holding nothing by a measure of
    /// what holds the disks. None where nothing has measured it yet.
    pub(in crate::daemon) fn known_room(&self) -> Option<Space> {
        self.space.or(self.left.map(|(space, _)| space))
    }

    /// Whether the last pass to measure it left it out of critically
    /// full, so that nobody is frozen for it at that pass's step,
    /// whose band is from before the pass.
    pub(in crate::daemon) fn left_eased(&self) -> bool {
        self.left
            .is_some_and(|(_, band)| band < Band::CriticallyFull)
    }
}

impl LastPass {
    /// The pass `report` tells of as the status keeps it, begun at `at`
    /// on the disk at `path`: what it freed and what it took and never
    /// measured, each under its own name.
    pub fn of(
        report: &crate::pass::Report,
        at: f64,
        path: PathBuf,
        end: String,
        failing: Option<crate::pass::Failing>,
    ) -> LastPass {
        let (freed, unmeasured) = (report.freed, report.unmeasured);
        let (band, measured) = (report.band, report.measured);
        LastPass {
            at,
            path,
            band,
            end,
            freed,
            unmeasured,
            failing,
            gave_way: None,
            measured,
        }
    }

    /// This pass as one that ended for `to`, where it gave way.
    #[must_use]
    pub fn gave_way(mut self, to: Option<&Way>) -> LastPass {
        self.gave_way = to.cloned();
        self
    }

    /// Whether a step has looked at this pass's disk, among `watched`,
    /// since the pass ended: measured it, whatever a later step could,
    /// or found it watched no longer. A disk watched anew has no
    /// measure yet.
    pub(in crate::daemon) fn remeasured(&self, watched: &BTreeMap<u64, Watched>) -> bool {
        let mut here = watched
            .values()
            .filter(|disk| disk.path == self.path)
            .peekable();
        here.peek().is_none() || here.any(|disk| disk.measured_since)
    }

    /// Leaves this pass's disk, among `watched`, as the pass ended: no
    /// step has measured it since, and it is left as `left`, the last
    /// measure the pass made of it, found it by `bands`. A step
    /// measures its disk before any pass of it, so without this the
    /// status said, until the next step, the room a disk had before a
    /// pass cleared it, and a writer was frozen at the very step whose
    /// pass had brought its disk out of critically full. Its band
    /// moves from the one an earlier pass of the step left, where one
    /// did. A pass that measured nothing leaves what was there.
    pub(in crate::daemon) fn leaves_its_disk(
        &self,
        watched: &mut BTreeMap<u64, Watched>,
        bands: &Bands,
        left: Option<(Space, Moment)>,
    ) {
        for disk in watched.values_mut().filter(|disk| disk.path == self.path) {
            disk.measured_since = false;
            if let Some((space, at)) = left {
                let was = disk.left.map_or(disk.band, |(_, band)| band);
                let band = Thresholds::new(bands, space.total).band(&space, was);
                (disk.left, disk.read) = (Some((space, band)), at);
            }
        }
    }

    /// Whether this pass ends what `failed` told of its disk: it freed
    /// some there by its own measure, or found the disk better than
    /// filling. What it took and never measured ends nothing: that is
    /// the survey's figure of what went, and a guess ends no failure.
    pub fn ends(&self, failed: &LastPass) -> bool {
        failed.path == self.path && (self.freed > 0 || self.band < Band::Filling)
    }

    /// The failure that stands once this pass is told, where `standing`
    /// stood before it: this pass where it failed, none where it ends
    /// the one standing, and else that one still.
    pub fn leaves(&self, standing: Option<LastPass>) -> Option<LastPass> {
        if self.failing.is_some() {
            return Some(self.clone());
        }
        standing.filter(|failed| !self.ends(failed))
    }
}
