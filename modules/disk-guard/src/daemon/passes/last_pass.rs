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

    /// Whether this pass ends what `failed` told of its disk: it took
    /// something there, or found the disk better than filling. What a
    /// pass stopped before its measure took is taken all the same.
    pub fn ends(&self, failed: &LastPass) -> bool {
        let took = self.freed > 0 || self.unmeasured > 0;
        failed.path == self.path && (took || self.band < Band::Filling)
    }
}
