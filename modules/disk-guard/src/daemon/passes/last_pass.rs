//! What the status keeps of a pass that ended, and which later pass
//! ends what one that failed told, apart from `status` and `passes`,
//! which are each near 800 lines.

use crate::band::Band;
use crate::daemon::LastPass;

impl LastPass {
    /// The pass `report` tells of as the status keeps it, begun at `at`
    /// on the disk at `path`: what it freed and what it took and never
    /// measured, each under its own name.
    pub fn of(
        report: &crate::pass::Report,
        at: f64,
        path: std::path::PathBuf,
        end: String,
        failing: Option<crate::pass::Failing>,
    ) -> LastPass {
        let (freed, unmeasured) = (report.freed, report.unmeasured);
        let band = report.band;
        LastPass {
            at,
            path,
            band,
            end,
            freed,
            unmeasured,
            failing,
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
