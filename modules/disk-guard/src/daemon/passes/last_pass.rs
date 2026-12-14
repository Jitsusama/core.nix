//! What the status keeps of a pass that ended, and which later pass
//! ends what one that failed told, apart from `status` and `passes`,
//! which are each near 800 lines.

use super::super::Watched;
use crate::band::Band;
use crate::giving_way::Way;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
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
    #[serde(flatten, serialize_with = "said_under_two_keys")]
    pub gave_way: Option<Way>,
    /// The worst band a measure of the pass's own found its disk in,
    /// where it measured. The status's band of the disk is the step's,
    /// from before the pass, and a disk can fill under one; `band`
    /// holds the pass's aim as well. So a notice tells a pass by the
    /// worse of this and the status's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<Band>,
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

    /// Whether a step has measured this pass's disk, among `watched`,
    /// since the pass ended, and holds that measure: a disk watched
    /// anew has had no pass since and no measure either.
    pub(in crate::daemon) fn remeasured(&self, watched: &BTreeMap<u64, Watched>) -> bool {
        let here =
            |disk: &Watched| disk.path == self.path && !disk.passed_since && disk.space.is_some();
        watched.values().any(here)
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

/// What a pass gave way `to` as the status says it: its words and its
/// kind, each under its own key, or no key where it gave way to nothing.
#[expect(clippy::ref_option, reason = "serde hands a field over by reference")]
fn said_under_two_keys<S: Serializer>(to: &Option<Way>, serializer: S) -> Result<S::Ok, S::Error> {
    let mut said = serializer.serialize_map(None)?;
    if let Some(to) = to {
        said.serialize_entry("gave_way", &to.to())?;
        said.serialize_entry("way", &to.kind())?;
    }
    said.end()
}
